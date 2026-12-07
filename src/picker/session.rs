//! The pending picked rule in the rule model: insert, rewrite, cancel.
//!
//! The pending rule lives in the [`WorkingFilter`] like any rule; this module only issues
//! [`RowAction`]s. No GUI, no IO.

use super::spec::RuleSpec;
use crate::dynamic::blocking_errors;
use crate::filter::BlockId;
use crate::filter::group::{canonical_texts, cover};
use crate::overlay::rules::{DocSnapshot, LineKind, RowAction, WorkingFilter};

/// Why a session that lost its rule refuses to continue.
pub const SESSION_ENDED_REASON: &str = "The picked rule is gone (reverted, reloaded or deleted).";

/// What a [`PickSession::sync`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncOutcome {
    Unchanged,
    Rewritten,
}

/// What a [`PickSession::cancel`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CancelOutcome {
    /// The picked rule was removed.
    Deleted,
    /// The rule was already gone; nothing was touched.
    Ended,
    /// The rule is still there: its Delete was refused, for the reason given.
    Refused(String),
}

/// The spec as a scratch document: one block per Simple Defences constraint, or one block.
fn scratch_text(spec: &RuleSpec) -> String {
    let mask = spec.defence_mask.unwrap_or(0);
    let mut variants: Vec<Vec<String>> = Vec::new();
    if mask == 0 {
        variants.push(Vec::new());
    } else {
        for c in cover(mask) {
            variants.push(canonical_texts(*c));
        }
    }
    let mut out = String::new();
    for extra in variants {
        out.push_str("Show\n");
        for l in spec.condition_lines.iter().chain(extra.iter()) {
            out.push_str("  ");
            out.push_str(l);
            out.push('\n');
        }
        out.push('\n');
    }
    out
}

/// Why a spec whose name could not be written as one `# ff:name` line is refused.
pub const BAD_NAME_REASON: &str = "The rule name contains a line break or control character.";

/// Why Simple Defences without a class or base condition is refused (it would also match every
/// item with no defences at all).
pub const DEFENCES_NEED_CLASS_REASON: &str =
    "Defences need a Base or Class condition: turn the Base chip on.";

/// Check a spec against the grammar gate on a scratch document; the model is not touched.
pub fn gate(spec: &RuleSpec) -> Result<(), String> {
    spec.confirmable()?;
    if spec.name.chars().any(char::is_control) {
        return Err(BAD_NAME_REASON.to_string());
    }
    let has_class = spec.condition_lines.iter().any(|l| {
        let kw = l.split_whitespace().next().unwrap_or("");
        kw == "BaseType" || kw == "Class"
    });
    if spec.defence_mask.unwrap_or(0) != 0 && !has_class {
        return Err(DEFENCES_NEED_CLASS_REASON.to_string());
    }
    let text = scratch_text(spec);
    let doc = crate::filter::parse(text.as_bytes()).map_err(|e| e.to_string())?;
    match blocking_errors(&doc).first() {
        Some(e) => Err(e.diagnostic.message.clone()),
        None => Ok(()),
    }
}

/// What identifies the rule the session wrote: ids restart at 0 on a re-parse, so the id alone
/// is not proof.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Fingerprint {
    name: Option<String>,
    group_size: usize,
    simple_mask: Option<u8>,
    body: Vec<String>,
}

fn fingerprint(wf: &WorkingFilter, id: BlockId) -> Option<Fingerprint> {
    let row = wf.row(id)?;
    Some(Fingerprint {
        name: row.name.clone(),
        group_size: row.group_size,
        simple_mask: row.simple_mask,
        body: wf.body_view(id).into_iter().map(|e| e.text).collect(),
    })
}

/// Build the rule through row actions. A refusal leaves the half-built rule in place: the caller
/// rolls the document back to its snapshot, which is byte-exact where a Delete is not.
fn write(wf: &mut WorkingFilter, spec: &RuleSpec) -> Result<BlockId, String> {
    let out = wf.apply_action(RowAction::AddRule);
    let Some(id) = out.focus.filter(|_| out.changed) else {
        return Err(out
            .status
            .unwrap_or_else(|| "The rule could not be added.".to_string()));
    };
    let mut actions: Vec<RowAction> = Vec::new();
    for l in &spec.condition_lines {
        actions.push(RowAction::AddLine {
            id,
            kind: LineKind::Condition,
            text: l.clone(),
        });
    }
    actions.push(RowAction::SetName(id, spec.name.clone()));
    actions.push(RowAction::ApplyStyle(id, spec.style.clone()));
    if let Some(m) = spec.defence_mask.filter(|m| *m != 0) {
        actions.push(RowAction::SetDefenceSelection { id, mask: m });
    }
    for a in actions {
        let o = wf.apply_action(a);
        if !o.changed {
            return Err(o
                .status
                .unwrap_or_else(|| "The rule could not be written.".to_string()));
        }
    }
    Ok(id)
}

/// The pending picked rule and how to find it again.
#[derive(Debug)]
pub struct PickSession {
    id: BlockId,
    spec: RuleSpec,
    print: Fingerprint,
    /// The document load the rule was written into: a re-read (Revert, Apply, Reload) restarts
    /// block ids, so id plus fingerprint alone could name a rule the session did not write.
    /// Any re-read ends the session, Apply included.
    epoch: u64,
    /// The document without the picked rule, and the text the session last left it in: while
    /// nothing else changed, Cancel puts the snapshot back, which is byte-exact even where
    /// "+ Add rule" added a separator that a plain Delete keeps. Invariant: it
    /// holds every edit the session did not make. `start` takes it before the pick; a `sync`
    /// replaces it with the document right before the rewrite, so an edit kept by a Delete-path
    /// sync is never thrown away by a later restore.
    before: DocSnapshot,
    last_text: String,
    /// The row ids the session last left: equal text alone does not prove equal ids (duplicate a
    /// rule, delete the original), and a restore would orphan UI state keyed by the new id.
    last_ids: Vec<BlockId>,
}

/// The row ids of `wf`, in order.
fn row_ids(wf: &WorkingFilter) -> Vec<BlockId> {
    wf.rows().iter().map(|r| r.id).collect()
}

impl PickSession {
    /// Insert the picked rule at the top. A refused spec changes nothing, byte for byte (a
    /// style that cannot be applied included: the document is rolled back to its snapshot).
    pub fn start(wf: &mut WorkingFilter, spec: &RuleSpec) -> Result<PickSession, String> {
        gate(spec)?;
        let before = wf.snapshot();
        let written = write(wf, spec)
            .and_then(|id| Ok((id, fingerprint(wf, id).ok_or(SESSION_ENDED_REASON)?)));
        let (id, print) = match written {
            Ok(v) => v,
            Err(e) => {
                wf.rollback_snapshot(before);
                return Err(e);
            }
        };
        Ok(PickSession {
            id,
            spec: spec.clone(),
            print,
            epoch: wf.epoch(),
            before,
            last_text: wf.text(),
            last_ids: row_ids(wf),
        })
    }

    /// Rewrite the rule to `spec`. While nothing but the session changed the document, the rule
    /// is rebuilt from the pre-pick snapshot, so the bytes around it are exactly what `start`
    /// left; otherwise it is deleted and rebuilt (other edits are kept). On any refusal (a bad
    /// spec, a refused Delete, a style that can no longer be applied) the document is rolled back
    /// byte for byte, the old rule stays and the session stays live; the error says why.
    pub fn sync(&mut self, wf: &mut WorkingFilter, spec: &RuleSpec) -> Result<SyncOutcome, String> {
        if !self.is_live(wf) {
            return Err(SESSION_ENDED_REASON.to_string());
        }
        if *spec == self.spec {
            return Ok(SyncOutcome::Unchanged);
        }
        gate(spec)?;
        let undo = wf.snapshot();
        let fail = |wf: &mut WorkingFilter, e: String| {
            wf.rollback_snapshot(undo.clone());
            Err(e)
        };
        if self.untouched(wf) {
            if !wf.rollback_snapshot(self.before.clone()) {
                return fail(wf, SESSION_ENDED_REASON.to_string());
            }
        } else {
            // A refused Delete must not lead to a second picked rule the session no longer owns.
            let del = wf.apply_action(RowAction::Delete(self.id));
            if !del.changed {
                let e = del
                    .status
                    .unwrap_or_else(|| "The picked rule could not be rewritten.".to_string());
                return fail(wf, e);
            }
        }
        // The document with no picked rule and every other edit kept: the next restore point.
        // Committed only once the rewrite succeeds.
        let base = wf.snapshot();
        let id = match write(wf, spec) {
            Ok(id) => id,
            Err(e) => return fail(wf, e),
        };
        let Some(print) = fingerprint(wf, id) else {
            return fail(wf, SESSION_ENDED_REASON.to_string());
        };
        self.print = print;
        self.id = id;
        self.spec = spec.clone();
        self.before = base;
        self.last_text = wf.text();
        self.last_ids = row_ids(wf);
        Ok(SyncOutcome::Rewritten)
    }

    /// Nothing but the session changed `wf` since its last write (same text, same row ids), so
    /// the snapshot may be put back.
    fn untouched(&self, wf: &WorkingFilter) -> bool {
        wf.text() == self.last_text && row_ids(wf) == self.last_ids
    }

    /// Whether `wf` holds rule edits besides the picked rule, i.e. Confirm would write more than
    /// the pick. An edit made since the last write counts; otherwise the snapshot (the document
    /// without the picked rule, every other edit kept) is compared with the applied text, so
    /// edits made before the pick or during it still count after a rewrite.
    pub fn others_pending(&self, wf: &WorkingFilter) -> bool {
        !self.untouched(wf) || wf.snapshot_edited(&self.before)
    }

    /// Whether the rule this session wrote is still in `wf`, unchanged, in the same document
    /// load. Revert, Apply, Reload and a filter switch all end the session.
    pub fn is_live(&self, wf: &WorkingFilter) -> bool {
        wf.epoch() == self.epoch && fingerprint(wf, self.id).is_some_and(|p| p == self.print)
    }

    /// The block id of the picked rule. It changes on each rewrite, so re-expand the row by
    /// `session.id()` after every sync.
    pub fn id(&self) -> BlockId {
        self.id
    }

    pub fn spec(&self) -> &RuleSpec {
        &self.spec
    }

    /// Delete the whole picked rule; a rule that is gone is left alone. When nothing but the
    /// session changed the document since its last write, the snapshot is restored exactly;
    /// otherwise the rule is deleted like a row Delete (other edits are kept), and a refused
    /// Delete is reported as [`CancelOutcome::Refused`] with the rule still in place and the
    /// session still live, so the caller can retry. After
    /// [`CancelOutcome::Deleted`] the session is ended: a restore starts a new epoch, and a
    /// deleted id is never reused within one.
    pub fn cancel(&mut self, wf: &mut WorkingFilter) -> CancelOutcome {
        if !self.is_live(wf) {
            return CancelOutcome::Ended;
        }
        if self.untouched(wf) && wf.restore_snapshot(self.before.clone()) {
            return CancelOutcome::Deleted;
        }
        let out = wf.apply_action(RowAction::Delete(self.id));
        if out.changed {
            CancelOutcome::Deleted
        } else {
            CancelOutcome::Refused(
                out.status
                    .unwrap_or_else(|| "The picked rule could not be deleted.".to_string()),
            )
        }
    }
}

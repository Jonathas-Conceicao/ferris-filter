//! Glue for the pick hotkey: gate a press, start the worker that copies the hovered item, and
//! turn every outcome into one status line.
//!
//! A successful pick parses the copied text into an [`Item`] and opens the inspect view
//! ([`InspectFlow`]): the rules that catch the item, re-evaluated whenever the document changes,
//! with Close and New rule. New rule opens the picker flow ([`PickFlow`]): the pending
//! `Picked: <base>` rule is written into the working filter and rewritten on every chip change,
//! Cancel removes it again and ends the pick, Confirm is the normal Apply. The
//! copied text is dropped right after parsing (not stored, not logged). In-game outcomes reveal a
//! hidden overlay; the `Path of Exile 2 isn't in front` notice does not. Kept out of `app.rs`,
//! like `throttle_glue.rs`. No drawing here: the picker window calls these methods.

use crate::filter::BlockId;
use crate::item_icons::pick_dictionary;
use crate::overlay::chat::{self, PickFailure};
use crate::overlay::chord::Chord;
use crate::overlay::hotkey::Slot;
use crate::overlay::inspect_view::{InspectContent, inspect_rows};
use crate::overlay::rules::EconomyPlan;
use crate::overlay::shell::ShellTab;
use crate::overlay::visibility::Visibility;
use crate::overlay::{apply, shell, win};
use crate::picker::entries::{Ctx, EntryId};
use crate::picker::matcher::{Subject, match_item_with};
use crate::picker::parse::parse_item;
use crate::picker::session::{CancelOutcome, PickSession, SyncOutcome};
use crate::picker::state::{PickerState, Step};
use crate::picker::{Item, NO_CONDITIONS_REASON};
use crate::skin::widgets as w;

pub(super) const NOT_IN_FRONT: &str = "Path of Exile 2 isn't in front";
pub(super) const NO_FILTER: &str = "Load a filter first";
pub(super) const KEYS_HELD: &str = "Release the pick keys, then press again";
pub(super) const NOTHING_COPIED_MSG: &str = "Nothing copied";
pub(super) const NOT_AN_ITEM_MSG: &str = "Not an item";
const NOTHING_COPIED_TIP: &str =
    "No item under the cursor, chat is open, or the game runs as administrator.";
const NOT_AN_ITEM_TIP: &str =
    "The copied text is not an English item. Set the game language to English.";
const KEYS_HELD_TIP: &str = "The pick keys were still down, so no key was sent.";
const OVERLAY_NOT_READY: &str = "Could not copy: the overlay window is not ready";

/// A pick in flight and a notice waiting to be shown.
#[derive(Default)]
pub(super) struct PickState {
    job: chat::PickJob,
    /// Text, kind and whether it reveals a hidden overlay. Written at press time, shown by
    /// `poll_pick` (a press handled before the frame's conceal must not be cleared by it).
    notice: Option<(String, w::StatusKind, bool)>,
    /// The open new-rule view, if any.
    pub(super) flow: Option<PickFlow>,
    /// The open inspect view, if any (never together with `flow`).
    pub(super) inspect: Option<InspectFlow>,
}

/// An open inspect view: the item and the last match, kept until the document changes.
pub(super) struct InspectFlow {
    pub item: Item,
    /// The base's inventory footprint from the icon index, for `Width` / `Height`.
    pub footprint: Option<(u8, u8)>,
    /// The content for a document (epoch, generation, economy revision).
    cache: Option<((u64, u64, u64), InspectContent)>,
}

/// Where the overlay was before the first pick, put back by Cancel.
#[derive(Debug, Clone, Copy)]
pub(super) struct Restore {
    pub tab: ShellTab,
    pub expanded: Option<BlockId>,
    pub scroll_y: f32,
}

/// An open pick: the item, the chips, the pending rule in the document and how to leave.
pub(super) struct PickFlow {
    pub item: Item,
    pub state: PickerState,
    pub session: PickSession,
    pub restore: Restore,
    /// Why the current chips could not be written; the document then holds the last good rule.
    pub sync_error: Option<String>,
    /// Why the last Confirm did not apply, shown inline.
    pub confirm_error: Option<(String, w::StatusKind)>,
}

/// One change to the picker's lines, rarity, style or name.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum PickEdit {
    /// Click on a line: the next stage, or a slider's toggle.
    Advance(EntryId),
    /// Right-click on a line: the previous stage, or a slider's toggle.
    Retreat(EntryId),
    /// A slider moved; `None` is `Any`.
    Slider(EntryId, Option<u32>),
    RarityOp(Step),
    RarityValue(Step),
    Style(String),
    Name(String),
}

/// Whether Confirm is live and what its tooltip says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ConfirmView {
    pub enabled: bool,
    pub tooltip: String,
}

/// The Confirm button's state. Precedence: sync error, a spec the document does not hold,
/// an unconfirmable spec, a blocked Apply.
pub(super) fn confirm_view(
    sync_error: Option<&str>,
    spec_matches: bool,
    spec_confirmable: Result<(), String>,
    preflight: Result<(), String>,
    others: usize,
    reload: bool,
) -> ConfirmView {
    let off = |reason: String| ConfirmView {
        enabled: false,
        tooltip: reason,
    };
    if let Some(e) = sync_error {
        return off(e.to_string());
    }
    if !spec_matches {
        return off(NO_CONDITIONS_REASON.to_string());
    }
    if let Err(e) = spec_confirmable {
        return off(e);
    }
    if let Err(r) = preflight {
        return off(format!("Apply is blocked: {r}"));
    }
    let mut tooltip = if reload {
        "Adds the rule, applies the filter and reloads it in game.".to_string()
    } else {
        "Adds the rule, applies the filter.".to_string()
    };
    match others {
        0 => {}
        1 => tooltip.push_str("\nAlso applies 1 other change"),
        n => tooltip.push_str(&format!("\nAlso applies {n} other changes")),
    }
    ConfirmView {
        enabled: true,
        tooltip,
    }
}

#[cfg(test)]
impl PickState {
    /// Start a test worker in place of the real one.
    pub(super) fn start_for_test<W>(&mut self, work: W) -> bool
    where
        W: FnOnce() -> Result<String, PickFailure> + Send + 'static,
    {
        self.job.start(work, || {})
    }
}

/// What the gate looks at.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct GateFlags {
    pub filter_loaded: bool,
    pub pick_running: bool,
    pub reload_running: bool,
    pub capturing: bool,
    pub rule_drag: bool,
    pub style_drag: bool,
    pub folder_dialog: bool,
    pub popup: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PickGate {
    Go,
    Busy,
    NoFilter,
}

pub(super) fn gate_from(f: GateFlags) -> PickGate {
    if !f.filter_loaded {
        return PickGate::NoFilter;
    }
    if f.pick_running
        || f.reload_running
        || f.capturing
        || f.rule_drag
        || f.style_drag
        || f.folder_dialog
        || f.popup
    {
        return PickGate::Busy;
    }
    PickGate::Go
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum PressDecision {
    Start,
    Drop,
    Notice(String, w::StatusKind, bool),
}

/// What a press of the pick chord does, given the gate and who is in front.
pub(super) fn press_decision(
    gate: PickGate,
    game_in_front: bool,
    overlay_in_front: bool,
    chord: Chord,
) -> PressDecision {
    match gate {
        PickGate::Busy => PressDecision::Drop,
        PickGate::NoFilter => {
            PressDecision::Notice(NO_FILTER.to_string(), w::StatusKind::Info, game_in_front)
        }
        PickGate::Go if game_in_front => PressDecision::Start,
        PickGate::Go if overlay_in_front => PressDecision::Notice(
            format!("Hover an item in game, then press {chord}"),
            w::StatusKind::Info,
            false,
        ),
        PickGate::Go => {
            PressDecision::Notice(NOT_IN_FRONT.to_string(), w::StatusKind::Warning, false)
        }
    }
}

/// The status text, kind and reveal rule of a worker outcome.
pub(super) fn outcome_message(r: &PickFailure) -> (String, w::StatusKind, bool) {
    use w::StatusKind::Warning;
    match r {
        PickFailure::KeysHeld => (KEYS_HELD.to_string(), Warning, true),
        PickFailure::NothingCopied => (NOTHING_COPIED_MSG.to_string(), Warning, true),
        PickFailure::NotAnItem => (NOT_AN_ITEM_MSG.to_string(), Warning, true),
        PickFailure::NotInFront => (NOT_IN_FRONT.to_string(), Warning, false),
        PickFailure::Failed(e) => (format!("Could not copy: {e}"), Warning, true),
    }
}

/// Hover text for the short pick warnings.
pub(crate) fn pick_tip(text: &str) -> Option<&'static str> {
    match text {
        NOTHING_COPIED_MSG => Some(NOTHING_COPIED_TIP),
        NOT_AN_ITEM_MSG => Some(NOT_AN_ITEM_TIP),
        KEYS_HELD => Some(KEYS_HELD_TIP),
        _ => None,
    }
}

impl super::OverlayApp {
    /// Whether a pick press may start now.
    pub(super) fn can_start_pick(&self) -> PickGate {
        gate_from(GateFlags {
            filter_loaded: self.working.is_some(),
            pick_running: self.pick.job.is_running(),
            reload_running: self.reload.is_running() || self.reload_pending.is_some(),
            capturing: self.capture.is_some(),
            rule_drag: self.list.drag.is_some(),
            style_drag: self.config_ui.drag.is_some(),
            folder_dialog: self.folder_pick.is_open(),
            popup: shell::active_popup(self.popup_flags(false)).is_some(),
        })
    }

    /// Whether keys or the clipboard are being used by a pick or an in-game reload.
    pub(super) fn keys_in_flight(&self) -> bool {
        self.reload.is_running() || self.pick.job.is_running()
    }

    /// The pick chord was pressed (a `Pressed` event only).
    pub(super) fn on_pick_pressed(&mut self, ctx: &egui::Context) {
        if self.capture_live_press(Slot::Pick) {
            ctx.request_repaint();
            return;
        }
        let Some(chord) = self.hotkey.live_of(Slot::Pick) else {
            return;
        };
        let game = win::foreground_game();
        let overlay_focused = self.visibility == Visibility::ShownFocused;
        match press_decision(
            self.can_start_pick(),
            game.is_some(),
            overlay_focused,
            chord,
        ) {
            PressDecision::Drop => {}
            PressDecision::Notice(text, kind, reveal) => {
                self.pick.notice = Some((text, kind, reveal));
            }
            PressDecision::Start => {
                // A pick ends the toast at once.
                self.toast = None;
                let (Some(game), Some(owner)) =
                    (game, self.window.as_ref().map(win::clipboard_owner))
                else {
                    self.pick.notice =
                        Some((OVERLAY_NOT_READY.to_string(), w::StatusKind::Warning, true));
                    return;
                };
                let vk = chord.key.vk();
                let repaint = ctx.clone();
                self.pick.job.start(
                    move || {
                        let mut sink = chat::WinSink::for_pick(game, owner, vk);
                        chat::run_pick(&mut sink)
                    },
                    move || repaint.request_repaint(),
                );
            }
        }
        ctx.request_repaint();
    }

    /// Ctrl+V in the overlay with no text field focused: item text on the clipboard (copied
    /// in game earlier, or from another tool) opens the picker exactly like a pick, with no key
    /// sent anywhere. Anything else is not ours and is ignored. Returns whether it was item
    /// text.
    pub(super) fn on_paste(&mut self, ctx: &egui::Context, text: &str) -> bool {
        let text = text.trim_start();
        if !chat::is_item_text(text) {
            return false;
        }
        match self.can_start_pick() {
            PickGate::Busy => {}
            PickGate::NoFilter => {
                self.apply_message = Some((NO_FILTER.to_string(), w::StatusKind::Info));
            }
            PickGate::Go => {
                self.toast = None;
                self.open_pick_text(text.to_string());
            }
        }
        ctx.request_repaint();
        true
    }

    /// Show a waiting notice and a landed pick result on the status line.
    pub(super) fn poll_pick(&mut self, ctx: &egui::Context) {
        let mut shown = self.pick.notice.take();
        let mut text_in = None;
        if let Some(r) = self.pick.job.poll() {
            match r {
                Ok(text) => text_in = Some(text),
                Err(f) => shown = Some(outcome_message(&f)),
            }
        }
        if let Some((text, kind, reveal)) = shown {
            self.apply_message = Some((text, kind));
            if reveal && self.visibility == Visibility::Hidden {
                self.toggle_requested = true;
            }
            ctx.request_repaint();
        }
        if let Some(text) = text_in {
            self.open_pick_text(text);
            ctx.request_repaint();
        }
    }

    /// A warning on the status line that also reveals a hidden overlay.
    fn pick_warn(&mut self, text: String) {
        self.apply_message = Some((text, w::StatusKind::Warning));
        if self.visibility == Visibility::Hidden {
            self.toggle_requested = true;
        }
    }

    /// Parse the copied item text and open the picker on it. The text is taken by value and
    /// dropped here: only the parsed [`Item`] is kept.
    pub(super) fn open_pick_text(&mut self, text: String) {
        let dict = match pick_dictionary(self.icons.clone()) {
            Ok(d) => d,
            Err(e) => return self.pick_warn(e),
        };
        let parsed = parse_item(&text, &dict);
        drop(text);
        match parsed {
            Ok(item) => self.open_pick(item),
            Err(e) => self.pick_warn(e.reason),
        }
    }

    /// Open the inspect view on `item`. A pending rule from an earlier pick is removed first
    /// (its other edits kept), so every pick starts at the inspect view.
    pub(super) fn open_pick(&mut self, item: Item) {
        if self.classes.is_err() {
            return self.pick_warn("Class list unavailable".to_string());
        }
        if self.working.is_none() {
            self.apply_message = Some((NO_FILTER.to_string(), w::StatusKind::Info));
            return;
        }
        // A pick whose rule is already gone (Revert, Reload, a filter switch earlier this frame,
        // before `pick_frame_check` saw it) has nothing to remove.
        let dead = self
            .pick
            .flow
            .as_ref()
            .is_some_and(|f| !self.working.as_ref().is_some_and(|w| f.session.is_live(w)));
        if dead {
            self.end_pick();
        }
        if self.pick.flow.is_some()
            && let Err(r) = self.drop_pending_rule(false)
        {
            return self.pick_warn(r);
        }
        let footprint = item
            .display_base()
            .and_then(|b| self.icons.lookup(b))
            .map(|i| i.cells);
        self.pick.inspect = Some(InspectFlow {
            item,
            footprint,
            cache: None,
        });
        if self.visibility == Visibility::Hidden {
            self.toggle_requested = true;
        }
    }

    /// New rule: leave the inspect view for the picker flow, writing the pending rule as the
    /// first block. A refused rule keeps the inspect view and says why.
    pub(super) fn pick_new_rule(&mut self) {
        let Ok(classes) = &self.classes else {
            return self.pick_warn("Class list unavailable".to_string());
        };
        let Some(inspect) = self.pick.inspect.as_ref() else {
            return;
        };
        let state = PickerState::new(&inspect.item, &Ctx { classes });
        let spec = state.rule_spec();
        let restore = Restore {
            tab: self.tab,
            expanded: self.list.expanded,
            scroll_y: self.list.last_scroll_y,
        };
        let Some(working) = self.working.as_mut() else {
            return;
        };
        let session = match PickSession::start(working, &spec) {
            Ok(s) => s,
            Err(e) => return self.pick_warn(e),
        };
        let id = session.id();
        let Some(inspect) = self.pick.inspect.take() else {
            return;
        };
        self.pick.flow = Some(PickFlow {
            item: inspect.item,
            state,
            session,
            restore,
            sync_error: None,
            confirm_error: None,
        });
        self.clear_events_on_edit();
        // The picked rule shows on RULES, no search, at the top.
        self.tab = ShellTab::Rules;
        self.query.clear();
        self.list.scroll_top = true;
        self.list.expanded = Some(id);
        self.list.locked = Some(id);
    }

    /// Close (or Escape) in the inspect view: end the pick, nothing changed.
    pub(super) fn pick_close(&mut self) {
        self.pick.inspect = None;
    }

    /// A row of the inspect view: show that rule on RULES (search cleared, its section opened,
    /// scrolled to and expanded). The inspect view stays open.
    pub(super) fn pick_open_rule(&mut self, id: BlockId, economy: bool) {
        let Some(working) = &self.working else {
            return;
        };
        if economy {
            if !working.economy_rows().iter().any(|r| r.id == id) {
                return;
            }
            let name = crate::overlay::rules::ECONOMY_DISPLAY_NAME;
            self.set_section_collapsed(name, true, false);
        } else {
            if working.row(id).is_none() {
                return;
            }
            self.reveal_rule(id);
        }
        self.tab = ShellTab::Rules;
        self.query.clear();
        self.list.expanded = Some(id);
        self.list.confirm_delete = None;
        self.list.pending_scroll = Some(id);
    }

    /// What the inspect view lists now: matched against the edited document's user rules and the
    /// economy rules RULES shows (none while a remove is staged, the re-priced preview while one
    /// shows), recomputed only when either changed (an edit, Apply, Reload, a filter switch, a
    /// style change, a staged economy add/remove, a new preview).
    pub(super) fn inspect_content(&mut self) -> Option<InspectContent> {
        let inspect = self.pick.inspect.as_mut()?;
        let Some(working) = self.working.as_ref() else {
            inspect.cache = None;
            return Some(InspectContent::NoFilter);
        };
        let key = (
            working.epoch(),
            working.generation(),
            working.economy_revision(),
        );
        if let Some((k, c)) = &inspect.cache
            && *k == key
        {
            return Some(c.clone());
        }
        let m = match_item_with(
            working.document(),
            working.economy_blocks(),
            Subject::new(&inspect.item, inspect.footprint),
        );
        let c = inspect_rows(working, &m);
        inspect.cache = Some((key, c.clone()));
        Some(c)
    }

    /// Whether a pick is open (the inspect view or the new-rule view).
    pub(super) fn pick_open(&self) -> bool {
        self.pick.flow.is_some() || self.pick.inspect.is_some()
    }

    /// Apply one chip / rarity / style / name change and rewrite the pending rule.
    pub(super) fn pick_edit(&mut self, edit: PickEdit) {
        let Some(flow) = self.pick.flow.as_mut() else {
            return;
        };
        match edit {
            PickEdit::Advance(id) => {
                flow.state.advance(id);
            }
            PickEdit::Retreat(id) => {
                flow.state.retreat(id);
            }
            PickEdit::Slider(id, v) => {
                flow.state.set_slider(id, v);
            }
            PickEdit::RarityOp(step) => {
                flow.state.cycle_rarity_op(step);
            }
            PickEdit::RarityValue(step) => {
                flow.state.cycle_rarity_value(step);
            }
            PickEdit::Style(s) => flow.state.set_style(&s),
            PickEdit::Name(n) => flow.state.set_name(&n),
        }
        flow.confirm_error = None;
        self.pick_sync();
    }

    /// The one place the pending rule is rewritten from the chips. A refused spec keeps the last
    /// good rule in the document and records why.
    fn pick_sync(&mut self) {
        let (Some(flow), Some(working)) = (self.pick.flow.as_mut(), self.working.as_mut()) else {
            return;
        };
        let old = flow.session.id();
        let spec = flow.state.rule_spec();
        match flow.session.sync(working, &spec) {
            Ok(SyncOutcome::Unchanged) => flow.sync_error = None,
            Ok(SyncOutcome::Rewritten) => {
                flow.sync_error = None;
                let new = flow.session.id();
                if self.list.expanded == Some(old) {
                    self.list.expanded = Some(new);
                }
                self.list.locked = Some(new);
            }
            Err(e) => flow.sync_error = Some(e),
        }
    }

    /// Cancel: remove only the picked rule, put the tab, expansion and scroll back and end the
    /// pick (it does not go back to the inspect view).
    pub(super) fn pick_cancel(&mut self) {
        if let Err(r) = self.drop_pending_rule(true)
            && let Some(flow) = self.pick.flow.as_mut()
        {
            flow.confirm_error = Some((r, w::StatusKind::Warning));
        }
    }

    /// Remove the pending rule and end the new-rule view; with `restore`, also put the view back
    /// as it was at New rule. A refused delete keeps everything and says why.
    fn drop_pending_rule(&mut self, restore: bool) -> Result<(), String> {
        let (Some(flow), Some(working)) = (self.pick.flow.as_mut(), self.working.as_mut()) else {
            self.end_pick();
            return Ok(());
        };
        match flow.session.cancel(working) {
            CancelOutcome::Deleted => {
                let r = flow.restore;
                if restore {
                    self.tab = r.tab;
                    self.list.expanded = r.expanded.filter(|id| working.row(*id).is_some());
                    self.list.scroll_to = Some(r.scroll_y);
                } else if self
                    .list
                    .expanded
                    .is_some_and(|id| working.row(id).is_none())
                {
                    self.list.expanded = None;
                }
                let still_dirty = working.is_dirty();
                self.end_pick();
                let config_dirty = self.config.as_ref().is_ok_and(|c| c.is_dirty());
                self.apply_state = apply::state_after_revert(
                    self.applied_this_session,
                    config_dirty || still_dirty || self.source_pending(),
                );
                Ok(())
            }
            CancelOutcome::Ended => {
                self.end_pick();
                Ok(())
            }
            CancelOutcome::Refused(r) => Err(r),
        }
    }

    fn end_pick(&mut self) {
        self.pick.flow = None;
        self.list.locked = None;
    }

    /// Confirm: the normal Apply. A refusal keeps the picker open with the reason inline.
    pub(super) fn pick_confirm(&mut self, ctx: &egui::Context, enabled: bool) {
        if !enabled || self.pick.flow.is_none() {
            return;
        }
        if self.run_apply(ctx, false) {
            // The picked rule is a normal rule now: collapse it, so the next reveal shows every
            // rule folded.
            self.list.expanded = None;
            return;
        }
        let (text, kind) = self
            .apply_message
            .clone()
            .unwrap_or_else(|| ("Apply failed".to_string(), w::StatusKind::Error));
        let kind = if self.changed_popup {
            w::StatusKind::Warning
        } else {
            kind
        };
        let msg = format!("Not applied: {}", text.trim_end_matches('.'));
        if let Some(flow) = self.pick.flow.as_mut() {
            flow.confirm_error = Some((msg, kind));
        }
    }

    /// A successful Apply re-reads the document, which ends a new-rule pick without a message
    /// (a Confirm closes the pick: New rule already ended its inspect view). An inspect view
    /// open during an Apply from the bottom bar stays and re-evaluates.
    pub(super) fn note_pick_applied(&mut self) {
        self.end_pick();
    }

    /// End a pick whose rule is gone (Revert, Reload, a filter switch, a deleted row).
    pub(super) fn pick_frame_check(&mut self) {
        let Some(flow) = &self.pick.flow else {
            return;
        };
        let live = self
            .working
            .as_ref()
            .is_some_and(|w| flow.session.is_live(w));
        if !live {
            self.end_pick();
            self.list_status = Some("Pick ended".to_string());
        }
    }

    /// Pending areas besides the picked rule that Confirm also applies.
    pub(super) fn pick_other_changes(&self) -> usize {
        let (Some(flow), Some(working)) = (&self.pick.flow, &self.working) else {
            return 0;
        };
        let mut n = 0;
        n += usize::from(flow.session.others_pending(working));
        if let Ok(c) = &self.config {
            n += usize::from(c.styles_dirty());
            n += usize::from(c.tiers_dirty());
            n += usize::from(c.chords_dirty());
        }
        n += usize::from(matches!(
            working.economy_plan(),
            EconomyPlan::Add | EconomyPlan::Remove
        ));
        n += usize::from(self.source_pending());
        n
    }

    /// The Confirm button state, with `preflight` the Apply gate's verdict.
    pub(super) fn pick_confirm_view(&self, preflight: Result<(), String>) -> Option<ConfirmView> {
        let flow = self.pick.flow.as_ref()?;
        let spec = flow.state.rule_spec();
        Some(confirm_view(
            flow.sync_error.as_deref(),
            spec == *flow.session.spec(),
            spec.confirmable(),
            preflight,
            self.pick_other_changes(),
            self.settings.reload_after_apply(),
        ))
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::overlay::chord::{self, Chord};
    use w::StatusKind::{Info, Warning};

    fn ctrl_shift_f() -> Chord {
        chord::PICK_DEFAULT
    }

    #[test]
    fn gate_each_flag_alone() {
        let on = GateFlags {
            filter_loaded: true,
            ..Default::default()
        };
        assert_eq!(gate_from(GateFlags::default()), PickGate::NoFilter);
        assert_eq!(gate_from(on), PickGate::Go);
        let cases: [fn(&mut GateFlags); 7] = [
            |f| f.pick_running = true,
            |f| f.reload_running = true,
            |f| f.capturing = true,
            |f| f.rule_drag = true,
            |f| f.style_drag = true,
            |f| f.folder_dialog = true,
            |f| f.popup = true,
        ];
        for set in cases {
            let mut f = on;
            set(&mut f);
            assert_eq!(gate_from(f), PickGate::Busy);
        }
    }

    #[test]
    fn decisions() {
        let c = ctrl_shift_f();
        assert_eq!(
            press_decision(PickGate::Busy, true, true, c),
            PressDecision::Drop
        );
        assert_eq!(
            press_decision(PickGate::NoFilter, true, false, c),
            PressDecision::Notice("Load a filter first".into(), Info, true)
        );
        assert_eq!(
            press_decision(PickGate::NoFilter, false, false, c),
            PressDecision::Notice("Load a filter first".into(), Info, false)
        );
        assert_eq!(
            press_decision(PickGate::Go, true, false, c),
            PressDecision::Start
        );
        assert_eq!(
            press_decision(PickGate::Go, false, true, c),
            PressDecision::Notice(
                "Hover an item in game, then press Ctrl+Shift+F".into(),
                Info,
                false
            )
        );
        assert_eq!(
            press_decision(PickGate::Go, false, false, c),
            PressDecision::Notice("Path of Exile 2 isn't in front".into(), Warning, false)
        );
    }

    #[test]
    fn outcomes() {
        let m = |r| outcome_message(&r);
        assert_eq!(
            m(PickFailure::KeysHeld),
            (
                "Release the pick keys, then press again".into(),
                Warning,
                true
            )
        );
        assert_eq!(
            m(PickFailure::NothingCopied),
            ("Nothing copied".into(), Warning, true)
        );
        assert_eq!(
            m(PickFailure::NotAnItem),
            ("Not an item".into(), Warning, true)
        );
        assert_eq!(
            m(PickFailure::NotInFront),
            ("Path of Exile 2 isn't in front".into(), Warning, false)
        );
        assert_eq!(
            m(PickFailure::Failed("x".into())),
            ("Could not copy: x".into(), Warning, true)
        );
    }

    #[test]
    fn tips() {
        assert_eq!(
            pick_tip("Nothing copied"),
            Some("No item under the cursor, chat is open, or the game runs as administrator.")
        );
        assert_eq!(
            pick_tip("Not an item"),
            Some("The copied text is not an English item. Set the game language to English.")
        );
        assert_eq!(
            pick_tip("Release the pick keys, then press again"),
            Some("The pick keys were still down, so no key was sent.")
        );
        assert_eq!(pick_tip("other"), None);
    }

    fn app_in(
        game: Option<std::path::PathBuf>,
    ) -> (super::super::OverlayApp, egui::Context, tempfile::TempDir) {
        use crate::overlay::tray::TrayHandles;
        let ctx = egui::Context::default();
        crate::skin::fonts::install(&ctx);
        let skin = crate::skin::install(&ctx);
        let home = tempfile::tempdir().unwrap();
        let game_dir = game.unwrap_or_else(|| home.path().join("absent-game"));
        let app = super::super::OverlayApp::build(
            TrayHandles::inert(),
            crate::overlay::hotkey::HotkeyRuntime::inert_both(
                chord::DEFAULT,
                chord::PICK_DEFAULT,
                "test",
            ),
            None,
            None,
            skin,
            Ok(home.path().to_path_buf()),
            Some(game_dir),
        );
        (app, ctx, home)
    }

    #[test]
    fn app_gate_and_keys_in_flight() {
        let (mut app, _ctx, _home) = app_in(None);
        // An absent filter file is an empty new filter; only a failed load has no document.
        app.working = None;
        assert_eq!(app.can_start_pick(), PickGate::NoFilter);
        assert!(!app.keys_in_flight());

        let game = tempfile::tempdir().unwrap();
        std::fs::write(game.path().join("dynamic.filter"), "Show\n").unwrap();
        let (mut app, ctx, _home) = app_in(Some(game.path().to_path_buf()));
        assert_eq!(app.can_start_pick(), PickGate::Go);
        app.capture = Some(crate::overlay::chord::CaptureState::default());
        assert_eq!(app.can_start_pick(), PickGate::Busy);
        app.capture = None;

        let (tx, rx) = std::sync::mpsc::channel::<()>();
        app.pick.job.start(
            move || {
                let _ = rx.recv();
                Err(PickFailure::NothingCopied)
            },
            || {},
        );
        assert!(app.keys_in_flight());
        assert_eq!(app.can_start_pick(), PickGate::Busy);
        tx.send(()).unwrap();
        let mut tries = 0;
        while app.keys_in_flight() && tries < 200 {
            app.poll_pick(&ctx);
            std::thread::sleep(std::time::Duration::from_millis(10));
            tries += 1;
        }
        assert!(!app.keys_in_flight());
        let (text, kind) = app.apply_message.clone().unwrap();
        assert_eq!((text.as_str(), kind), ("Nothing copied", Warning));
    }

    #[test]
    fn poll_flushes_notice_and_reveals_when_hidden() {
        let (mut app, ctx, _home) = app_in(None);
        app.visibility = Visibility::Hidden;
        app.pick.notice = Some(("Load a filter first".into(), Info, true));
        app.poll_pick(&ctx);
        assert_eq!(app.apply_message.as_ref().unwrap().0, "Load a filter first");
        assert!(app.toggle_requested);
        app.toggle_requested = false;
        app.pick.notice = Some((NOT_IN_FRONT.into(), Warning, false));
        app.poll_pick(&ctx);
        assert!(!app.toggle_requested);
    }

    // ---- the pick flow ----

    use super::super::OverlayApp;
    use crate::overlay::inspect_view::InspectContent;
    use crate::overlay::rules::RowAction;

    const FILTER: &str = "Show\n\tClass \"Rings\"\n\tSetFontSize 30\n\nHide\n\tClass \"Belts\"\n";

    pub(in crate::overlay::app) fn item_text(name: &str) -> String {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/item-text")
            .join(name);
        std::fs::read_to_string(p).unwrap()
    }

    pub(in crate::overlay::app) fn pick_app(
        filter: &str,
    ) -> (
        OverlayApp,
        egui::Context,
        tempfile::TempDir,
        tempfile::TempDir,
    ) {
        let game = tempfile::tempdir().unwrap();
        std::fs::write(game.path().join("dynamic.filter"), filter).unwrap();
        let (mut app, ctx, home) = app_in(Some(game.path().to_path_buf()));
        let pack = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/poe2/items");
        app.icons = std::sync::Arc::new(crate::item_icons::ItemIcons::with_index(
            vec![pack],
            crate::item_icons::EMBEDDED_INDEX,
        ));
        assert!(app.classes.is_ok(), "{:?}", app.classes.as_ref().err());
        (app, ctx, home, game)
    }

    pub(in crate::overlay::app) fn text(app: &OverlayApp) -> String {
        app.working.as_ref().unwrap().text()
    }

    /// Pick `name` and press New rule: the new-rule view with its pending rule.
    pub(in crate::overlay::app) fn open_new(app: &mut OverlayApp, name: &str) {
        app.open_pick_text(item_text(name));
        assert!(app.pick.inspect.is_some(), "a pick opens the inspect view");
        app.pick_new_rule();
        assert!(app.pick.flow.is_some() && app.pick.inspect.is_none());
    }

    fn first_chip(app: &OverlayApp) -> EntryId {
        app.pick.flow.as_ref().unwrap().state.chips()[0].id
    }

    fn chip_off(app: &OverlayApp, id: EntryId) -> bool {
        app.pick
            .flow
            .as_ref()
            .unwrap()
            .state
            .chip(id)
            .unwrap()
            .stage()
            .is_off()
    }

    fn turn_off(app: &mut OverlayApp, id: EntryId) {
        for _ in 0..30 {
            if chip_off(app, id) {
                return;
            }
            app.pick_edit(PickEdit::Advance(id));
        }
        panic!("chip never reached Off");
    }

    fn all_off(app: &mut OverlayApp) {
        let ids: Vec<EntryId> = app
            .pick
            .flow
            .as_ref()
            .unwrap()
            .state
            .chips()
            .iter()
            .map(|c| c.id)
            .collect();
        // Defences first: Base may not sit at Off while it is on.
        if ids.contains(&EntryId::Defences) {
            turn_off(app, EntryId::Defences);
        }
        for id in ids {
            turn_off(app, id);
        }
        for _ in 0..5 {
            if app
                .pick
                .flow
                .as_ref()
                .unwrap()
                .state
                .rarity_value()
                .is_none()
            {
                break;
            }
            app.pick_edit(PickEdit::RarityValue(Step::Next));
        }
    }

    #[test]
    fn a_pick_opens_the_inspect_view_without_edits() {
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        let before = text(&app);
        app.tab = ShellTab::Config;
        app.query = "rin".into();
        app.visibility = Visibility::Hidden;
        app.open_pick_text(item_text("rare-body-armour-sockets.txt"));
        assert!(app.pick_open());
        assert!(app.pick.flow.is_none());
        assert_eq!(text(&app), before);
        assert!(!app.working.as_ref().unwrap().is_dirty());
        assert!(!app.quit_dirty());
        // The view stays where it was; the overlay is revealed.
        assert_eq!(app.tab, ShellTab::Config);
        assert_eq!(app.query, "rin");
        assert_eq!(app.list.locked, None);
        assert!(app.toggle_requested);
        // Close ends the pick, nothing changed.
        app.pick_close();
        assert!(!app.pick_open());
        assert_eq!(text(&app), before);
    }

    #[test]
    fn new_rule_creates_the_pending_rule_as_the_first_row() {
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        let before = text(&app);
        app.tab = ShellTab::Config;
        app.query = "rin".into();
        app.apply_message = Some(("old".into(), Info));
        open_new(&mut app, "rare-body-armour-sockets.txt");
        assert!(app.pick_open());
        let wf = app.working.as_ref().unwrap();
        assert_eq!(
            wf.rows()[0].name.as_deref(),
            Some("Picked: Soldier Cuirass")
        );
        assert_eq!(app.tab, ShellTab::Rules);
        assert!(app.query.is_empty());
        assert!(app.list.scroll_top);
        let id = app.pick.flow.as_ref().unwrap().session.id();
        assert_eq!((app.list.expanded, app.list.locked), (Some(id), Some(id)));
        assert!(
            app.apply_message
                .as_ref()
                .is_none_or(|(t, _)| !t.contains("Copied"))
        );
        assert!(text(&app).ends_with(&before), "{}", text(&app));
        assert_ne!(text(&app), before);
        // Cancel ends the pick as a whole: no way back to the inspect view.
        app.pick_cancel();
        assert_eq!(text(&app), before);
        assert!(!app.pick_open());
        assert!(app.pick.inspect.is_none());
        assert_eq!(app.tab, ShellTab::Config);
    }

    fn chain_ids(app: &mut OverlayApp) -> Vec<usize> {
        match app.inspect_content().unwrap() {
            InspectContent::Chain { rows, .. } => rows.iter().map(|r| r.index).collect(),
            InspectContent::NoFilter => panic!("no filter"),
        }
    }

    const INSPECT_FILTER: &str = "# ff:name All\nShow\n\tContinue\n\n\
        Show\n\tClass \"Belts\"\n\n\
        ################################################################################\n\
        # ff:section Armour\n\
        ################################################################################\n\
        Hide\n\tClass \"Body Armours\"\n\n\
        Show\n";

    #[test]
    fn inspect_lists_the_chain_and_follows_edits() {
        let (mut app, _ctx, _h, _g) = pick_app(INSPECT_FILTER);
        app.open_pick_text(item_text("rare-body-armour-sockets.txt"));
        assert_eq!(chain_ids(&mut app), vec![1, 3]);
        // An edit re-evaluates: disabling rule 3 lets the item fall to rule 4.
        let id3 = app.working.as_ref().unwrap().rows()[2].id;
        app.run_row_actions(vec![RowAction::SetEnabled(id3, false)]);
        assert_eq!(chain_ids(&mut app), vec![1, 4]);
        // Reload re-reads the file: back to the saved rules, the pick still open.
        app.reload();
        app.pick_frame_check();
        assert!(app.pick.inspect.is_some());
        assert_eq!(chain_ids(&mut app), vec![1, 3]);
        // No document: the view says so.
        app.working = None;
        assert_eq!(app.inspect_content(), Some(InspectContent::NoFilter));
    }

    #[test]
    fn apply_keeps_the_inspect_view() {
        let (mut app, ctx, _h, _g) = pick_app(INSPECT_FILTER);
        app.set_reload_after_apply(false);
        app.open_pick_text(item_text("rare-body-armour-sockets.txt"));
        let id3 = app.working.as_ref().unwrap().rows()[2].id;
        app.run_row_actions(vec![RowAction::SetEnabled(id3, false)]);
        assert!(app.run_apply(&ctx, false));
        assert!(app.pick.inspect.is_some());
        assert_eq!(chain_ids(&mut app), vec![1, 4]);
    }

    #[test]
    fn a_row_opens_its_rule_and_the_view_stays() {
        let (mut app, _ctx, _h, _g) = pick_app(INSPECT_FILTER);
        let before = text(&app);
        let id3 = app.working.as_ref().unwrap().rows()[2].id;
        app.set_section_collapsed("Armour", false, true);
        app.tab = ShellTab::Economy;
        app.query = "zzz".into();
        app.open_pick_text(item_text("rare-body-armour-sockets.txt"));
        app.pick_open_rule(id3, false);
        assert_eq!(app.tab, ShellTab::Rules);
        assert!(app.query.is_empty());
        assert_eq!(app.list.expanded, Some(id3));
        assert_eq!(app.list.pending_scroll, Some(id3));
        assert_eq!(app.list.locked, None, "a user rule opens editable");
        assert!(!app.settings.section_collapsed(
            app.settings.filter_name(),
            &crate::settings::section_key("Armour", false),
            false
        ));
        assert!(app.pick.inspect.is_some());
        assert_eq!(text(&app), before);
    }

    #[test]
    fn an_economy_row_opens_read_only() {
        let econ = format!(
            "Show\n\tClass \"Belts\"\n\n{r}\n{b}\n{r}\n# ff:name S tier Currency\nShow\n\tBaseType == \"Divine Orb\"\n",
            r = crate::filter::section::RULE_LINE,
            b = crate::filter::section::BEGIN_LINE,
        );
        let (mut app, _ctx, _h, _g) = pick_app(&econ);
        app.open_pick_text(item_text("currency-divine-orb.txt"));
        let InspectContent::Chain { rows, .. } = app.inspect_content().unwrap() else {
            panic!()
        };
        assert_eq!(rows.len(), 1);
        assert!(rows[0].economy);
        app.pick_open_rule(rows[0].id, true);
        assert_eq!(app.list.expanded, Some(rows[0].id));
        let name = crate::overlay::rules::ECONOMY_DISPLAY_NAME;
        assert!(!app.settings.section_collapsed(
            app.settings.filter_name(),
            &crate::settings::section_key(name, true),
            true
        ));
        assert!(app.pick.inspect.is_some());
    }

    /// A FerrisFilter folder holding the frozen seed prices, so the economy is live-priced
    /// (Divine Orb at 220 chaos: S tier with the default cutoffs).
    fn priced_root(app: &mut OverlayApp) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::copy(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/seed-prices.json"),
            dir.path().join("prices.json"),
        )
        .unwrap();
        app.root = Ok(dir.path().to_path_buf());
        dir
    }

    fn priced_economy(root: &std::path::Path) -> String {
        let body =
            super::super::staged_economy_body(root, None, crate::compile::PriceSourcePolicy::Auto)
                .unwrap();
        crate::filter::section::add("Show\n\tClass \"Belts\"\n", &body).unwrap()
    }

    /// The inspect view's economy rows, each with its label, checked against the RULES rows.
    fn economy_labels(app: &mut OverlayApp) -> Vec<String> {
        let InspectContent::Chain { rows, .. } = app.inspect_content().unwrap() else {
            panic!("no filter")
        };
        let w = app.working.as_ref().unwrap();
        rows.iter()
            .filter(|r| r.economy)
            .map(|r| {
                let row = w.economy_rows().iter().find(|e| e.id == r.id).unwrap();
                assert_eq!(row.name.as_deref(), Some(r.label.as_str()));
                r.label.clone()
            })
            .collect()
    }

    fn starts(labels: &[String], prefix: &str) -> bool {
        matches!(labels, [l] if l.starts_with(prefix))
    }

    #[test]
    fn inspect_follows_a_pending_tier_edit() {
        let (mut app, _ctx, _h, _g) = pick_app("Show\n");
        let root = priced_root(&mut app);
        let text = priced_economy(root.path());
        app.working = Some(crate::overlay::rules::WorkingFilter::from_text(&text));
        app.open_pick_text(item_text("currency-divine-orb.txt"));
        let labels = economy_labels(&mut app);
        assert!(starts(&labels, "S tier Currency"), "{labels:?}");
        // A huge S cutoff moves the orb to A in the re-priced preview RULES shows.
        app.config.as_mut().unwrap().set_tier_text("S", "100000000");
        app.refresh_staged_economy();
        assert!(app.working.as_ref().unwrap().has_economy_preview());
        let labels = economy_labels(&mut app);
        assert!(starts(&labels, "A tier Currency"), "{labels:?}");
        // Dropping the edit shows the file's blocks again.
        app.config.as_mut().unwrap().set_tier_text("S", "30");
        app.refresh_staged_economy();
        let labels = economy_labels(&mut app);
        assert!(starts(&labels, "S tier Currency"), "{labels:?}");
    }

    #[test]
    fn inspect_follows_a_staged_economy_add() {
        let (mut app, _ctx, _h, _g) = pick_app("Show\n\tClass \"Belts\"\n");
        let _root = priced_root(&mut app);
        app.open_pick_text(item_text("currency-divine-orb.txt"));
        assert!(economy_labels(&mut app).is_empty());
        app.stage_add_economy();
        let labels = economy_labels(&mut app);
        assert!(starts(&labels, "S tier Currency"), "{labels:?}");
        // The row opens the preview row it shows.
        let InspectContent::Chain { rows, result } = app.inspect_content().unwrap() else {
            panic!()
        };
        assert!(crate::overlay::rules::is_preview_id(rows[0].id));
        assert_eq!(result, Some(rows[0].keyword));
        app.pick_open_rule(rows[0].id, true);
        assert_eq!(app.list.expanded, Some(rows[0].id));
        // Unstaging drops it again.
        app.stage_remove_economy();
        assert!(economy_labels(&mut app).is_empty());
    }

    #[test]
    fn inspect_leaves_out_a_staged_economy_remove() {
        let (mut app, _ctx, _h, _g) = pick_app("Show\n");
        let root = priced_root(&mut app);
        let text = priced_economy(root.path()).replace(
            "Show\n\tClass \"Belts\"\n",
            "Hide\n\tClass \"Stackable Currency\"\n\tContinue\n",
        );
        app.working = Some(crate::overlay::rules::WorkingFilter::from_text(&text));
        app.open_pick_text(item_text("currency-divine-orb.txt"));
        let InspectContent::Chain { rows, result } = app.inspect_content().unwrap() else {
            panic!()
        };
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert_eq!(result, Some(rows[1].keyword));
        assert_eq!(result, Some(crate::filter::BlockKeyword::Show));
        app.stage_remove_economy();
        let InspectContent::Chain { rows, result } = app.inspect_content().unwrap() else {
            panic!()
        };
        // Only the user rule takes part: its Hide is what Apply leaves.
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(!rows[0].economy);
        assert_eq!(result, Some(crate::filter::BlockKeyword::Hide));
    }

    #[test]
    fn unparsable_text_and_missing_classes_open_nothing() {
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        let before = text(&app);
        app.open_pick_text(item_text("negative-plain-sentence.txt"));
        assert!(!app.pick_open());
        let (msg, kind) = app.apply_message.clone().unwrap();
        assert!(!msg.is_empty());
        assert_eq!(kind, Warning);
        assert_eq!(text(&app), before);

        app.classes = Err("x".into());
        app.open_pick_text(item_text("rare-body-armour-sockets.txt"));
        assert!(!app.pick_open());
        assert_eq!(
            app.apply_message,
            Some(("Class list unavailable".into(), Warning))
        );
        assert_eq!(text(&app), before);
    }

    #[test]
    fn a_landed_pick_opens_the_flow() {
        let (mut app, ctx, _h, _g) = pick_app(FILTER);
        let t = item_text("rare-body-armour-sockets.txt");
        assert!(app.pick.start_for_test(move || Ok(t)));
        let mut tries = 0;
        while !app.pick_open() && tries < 300 {
            app.poll_pick(&ctx);
            std::thread::sleep(std::time::Duration::from_millis(10));
            tries += 1;
        }
        assert!(app.pick_open());
    }

    #[test]
    fn chip_edits_rewrite_the_rule_and_follow_the_id() {
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        open_new(&mut app, "rare-body-armour-sockets.txt");
        let t0 = text(&app);
        let chip = first_chip(&app);
        app.pick_edit(PickEdit::Advance(chip));
        let t1 = text(&app);
        assert_ne!(t0, t1);
        let id = app.pick.flow.as_ref().unwrap().session.id();
        assert_eq!((app.list.expanded, app.list.locked), (Some(id), Some(id)));
        app.pick_edit(PickEdit::Retreat(chip));
        assert_eq!(text(&app), t0);
        app.pick_edit(PickEdit::Style("hidden".into()));
        let t = text(&app);
        assert!(
            t.contains("Hide") && t.contains("# ff:style") && t.contains("hidden"),
            "{t}"
        );
        app.pick_edit(PickEdit::Name("Mine".into()));
        assert!(text(&app).contains("# ff:name Mine"), "{}", text(&app));
    }

    #[test]
    fn no_conditions_keeps_the_last_good_rule() {
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        open_new(&mut app, "rare-body-armour-sockets.txt");
        all_off(&mut app);
        let flow = app.pick.flow.as_ref().unwrap();
        assert_eq!(flow.sync_error.as_deref(), Some(NO_CONDITIONS_REASON));
        assert!(app.working.as_ref().unwrap().rows()[0].name.is_some());
        let view = app.pick_confirm_view(Ok(())).unwrap();
        assert!(!view.enabled);
        assert_eq!(view.tooltip, NO_CONDITIONS_REASON);
        let chip = first_chip(&app);
        app.pick_edit(PickEdit::Advance(chip));
        assert!(app.pick.flow.as_ref().unwrap().sync_error.is_none());
        assert!(app.pick_confirm_view(Ok(())).unwrap().enabled);
    }

    #[test]
    fn a_second_pick_removes_the_pending_rule_and_inspects() {
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        let before = text(&app);
        app.tab = ShellTab::Economy;
        open_new(&mut app, "rare-body-armour-sockets.txt");
        app.tab = ShellTab::Config;
        app.open_pick_text(item_text("currency-divine-orb.txt"));
        assert!(app.pick.flow.is_none());
        assert_eq!(text(&app), before, "the pending rule is gone, byte-exact");
        assert!(!app.quit_dirty());
        assert_eq!(app.list.locked, None);
        assert_eq!(app.tab, ShellTab::Config, "the view is not moved");
        app.pick_new_rule();
        let t = text(&app);
        assert_eq!(t.matches("Picked:").count(), 1, "{t}");
        assert!(t.contains("Picked: Divine Orb"));
        let flow = app.pick.flow.as_ref().unwrap();
        assert_eq!(flow.restore.tab, ShellTab::Config);
        assert_eq!(flow.item.name, "Divine Orb");
        assert!(app.quit_dirty());
        assert!(app.working.as_ref().unwrap().rules_edited());
    }

    #[test]
    fn cancel_is_byte_exact_and_restores_the_view() {
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        let before = text(&app);
        app.tab = ShellTab::Config;
        app.list.last_scroll_y = 42.0;
        app.apply_message = Some(("keep".into(), Info));
        open_new(&mut app, "rare-body-armour-sockets.txt");
        let chip = first_chip(&app);
        app.pick_edit(PickEdit::Advance(chip));
        app.pick_edit(PickEdit::Name("Other".into()));
        app.apply_message = Some(("keep".into(), Info));
        app.list_status = Some("status".into());
        app.pick_cancel();
        assert!(!app.pick_open());
        assert_eq!(text(&app), before);
        assert!(!app.working.as_ref().unwrap().is_dirty());
        assert_eq!(app.tab, ShellTab::Config);
        assert_eq!(app.list.scroll_to, Some(42.0));
        assert_eq!(app.list.locked, None);
        assert_eq!(app.apply_message, Some(("keep".into(), Info)));
        assert_eq!(app.list_status.as_deref(), Some("status"));
    }

    #[test]
    fn cancel_keeps_edits_made_before_and_during_the_pick() {
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        let id0 = app.working.as_ref().unwrap().rows()[0].id;
        app.run_row_actions(vec![RowAction::SetName(id0, "Before".into())]);
        let before = text(&app);
        assert!(before.contains("Before"));
        open_new(&mut app, "rare-body-armour-sockets.txt");
        app.pick_cancel();
        assert_eq!(text(&app), before);

        open_new(&mut app, "rare-body-armour-sockets.txt");
        let other = app.working.as_ref().unwrap().rows()[1].id;
        app.run_row_actions(vec![RowAction::SetEnabled(other, false)]);
        let during = text(&app);
        app.pick_cancel();
        let t = text(&app);
        assert!(!t.contains("Picked:"), "{t}");
        assert!(t.contains("# Show") || t.contains("#Show"), "{t}");
        assert_ne!(t, before);
        assert!(during.contains("Picked:"));
    }

    /// A pick's Defences chip has one stage, so a pick never writes a `# ff:group` run itself;
    /// every corpus item still cancels byte-exactly, whatever chips it was edited through.
    #[test]
    fn every_corpus_item_cancels_byte_exact() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/item-text");
        let mut opened = 0;
        for e in std::fs::read_dir(dir).unwrap() {
            let path = e.unwrap().path();
            if path.extension().is_none_or(|x| x != "txt") {
                continue;
            }
            let (mut app, _ctx, _h, _g) = pick_app(FILTER);
            let before = text(&app);
            app.open_pick_text(std::fs::read_to_string(&path).unwrap());
            if !app.pick_open() {
                continue;
            }
            app.pick_new_rule();
            opened += 1;
            let chip = first_chip(&app);
            app.pick_edit(PickEdit::Advance(chip));
            app.pick_edit(PickEdit::Style("hidden".into()));
            app.pick_cancel();
            assert_eq!(text(&app), before, "{}", path.display());
        }
        assert!(opened >= 5, "{opened}");
    }

    #[test]
    fn a_dead_session_ends_the_pick_without_a_second_delete() {
        // Revert.
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        open_new(&mut app, "rare-body-armour-sockets.txt");
        app.revert();
        app.pick_frame_check();
        assert!(!app.pick_open());
        assert_eq!(app.list.locked, None);
        assert_eq!(app.list_status.as_deref(), Some("Pick ended"));
        assert!(!text(&app).contains("Picked:"));

        // Reload.
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        open_new(&mut app, "rare-body-armour-sockets.txt");
        app.reset_filter_state();
        app.pick_frame_check();
        assert!(!app.pick_open());
        assert_eq!(app.list_status.as_deref(), Some("Pick ended"));

        // No document.
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        open_new(&mut app, "rare-body-armour-sockets.txt");
        app.working = None;
        app.pick_frame_check();
        assert!(!app.pick_open());

        // The row deleted directly.
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        open_new(&mut app, "rare-body-armour-sockets.txt");
        let n = app.working.as_ref().unwrap().rows().len();
        let id = app.pick.flow.as_ref().unwrap().session.id();
        let out = app
            .working
            .as_mut()
            .unwrap()
            .apply_action(RowAction::Delete(id));
        assert!(out.changed);
        app.pick_frame_check();
        assert!(!app.pick_open());
        assert_eq!(app.working.as_ref().unwrap().rows().len(), n - 1);
        assert_eq!(app.list_status.as_deref(), Some("Pick ended"));
    }

    /// A pick landing in the frame after Revert / Reload, before `pick_frame_check` ran, opens
    /// a fresh picker instead of being refused.
    #[test]
    fn a_pick_after_a_revert_or_reload_opens_normally() {
        for reload in [false, true] {
            let (mut app, _ctx, _h, _g) = pick_app(FILTER);
            open_new(&mut app, "rare-body-armour-sockets.txt");
            if reload {
                app.reload();
            } else {
                app.revert();
            }
            app.apply_message = None;
            open_new(&mut app, "currency-divine-orb.txt");
            assert!(app.pick_open(), "reload={reload}");
            assert_eq!(app.apply_message, None, "reload={reload}");
            let t = text(&app);
            assert_eq!(t.matches("Picked:").count(), 1, "{t}");
            assert!(t.contains("Picked: Divine Orb"), "{t}");
            let id = app.pick.flow.as_ref().unwrap().session.id();
            assert_eq!((app.list.expanded, app.list.locked), (Some(id), Some(id)));
            app.pick_frame_check();
            assert!(app.pick_open(), "the new pick is live, reload={reload}");
            assert_ne!(app.list_status.as_deref(), Some("Pick ended"));
        }
    }

    #[test]
    fn pasted_item_text_opens_the_picker() {
        let (mut app, ctx, _h, _game) = pick_app(FILTER);
        // Not item text: ignored, nothing opens.
        assert!(!app.on_paste(&ctx, "hello"));
        assert!(!app.pick_open());
        // Item text, also with LF line endings and leading blank space (other tools).
        let text = item_text("rare-body-armour-sockets.txt").replace("\r\n", "\n");
        assert!(app.on_paste(&ctx, &format!("\n  {text}")));
        assert!(app.pick_open());
        assert_eq!(
            app.pick.inspect.as_ref().unwrap().item.display_base(),
            Some("Soldier Cuirass")
        );
        // A second paste replaces the pick.
        assert!(app.on_paste(&ctx, &item_text("currency-divine-orb.txt")));
        assert_eq!(
            app.pick.inspect.as_ref().unwrap().item.display_base(),
            Some("Divine Orb")
        );
    }

    #[test]
    fn confirm_applies_and_ends_the_pick_silently() {
        let (mut app, ctx, _h, game) = pick_app(FILTER);
        app.set_reload_after_apply(false);
        open_new(&mut app, "rare-body-armour-sockets.txt");
        app.pick_confirm(&ctx, false);
        assert!(app.pick_open(), "disabled Confirm does nothing");
        app.pick_confirm(&ctx, true);
        assert!(!app.pick_open());
        assert_eq!(app.list.expanded, None, "the new rule is collapsed");
        assert_ne!(app.list_status.as_deref(), Some("Pick ended"));
        assert!(app.apply_message.is_some());
        let on_disk = std::fs::read_to_string(game.path().join("dynamic.filter")).unwrap();
        assert!(on_disk.contains("Picked: Soldier Cuirass"), "{on_disk}");

        // The bottom-bar Apply ends a pick the same way.
        open_new(&mut app, "currency-divine-orb.txt");
        assert!(app.pick_open());
        assert!(app.run_apply(&ctx, false));
        assert!(!app.pick_open());
        assert_ne!(app.list_status.as_deref(), Some("Pick ended"));
    }

    #[test]
    fn a_refused_confirm_keeps_the_pick_open() {
        let (mut app, ctx, _h, game) = pick_app(FILTER);
        app.set_reload_after_apply(false);
        open_new(&mut app, "rare-body-armour-sockets.txt");
        std::fs::write(game.path().join("dynamic.filter"), "Show\n# changed\n").unwrap();
        app.pick_confirm(&ctx, true);
        assert!(app.pick_open());
        let (msg, kind) = app
            .pick
            .flow
            .as_ref()
            .unwrap()
            .confirm_error
            .clone()
            .unwrap();
        assert!(msg.starts_with("Not applied: "), "{msg}");
        assert!(!msg.ends_with('.'));
        assert_eq!(kind, Warning);
        assert!(app.changed_popup);
    }

    #[test]
    fn confirm_view_precedence_and_copy() {
        let ok = || Ok(());
        let v = confirm_view(Some("bad"), true, ok(), ok(), 0, true);
        assert_eq!((v.enabled, v.tooltip.as_str()), (false, "bad"));
        let v = confirm_view(None, false, ok(), ok(), 0, true);
        assert_eq!(v.tooltip, NO_CONDITIONS_REASON);
        let v = confirm_view(None, true, Err("nope".into()), ok(), 0, true);
        assert_eq!((v.enabled, v.tooltip.as_str()), (false, "nope"));
        let v = confirm_view(None, true, ok(), Err("tier".into()), 0, true);
        assert_eq!(
            (v.enabled, v.tooltip.as_str()),
            (false, "Apply is blocked: tier")
        );
        let v = confirm_view(None, true, ok(), ok(), 0, true);
        assert!(v.enabled);
        assert_eq!(
            v.tooltip,
            "Adds the rule, applies the filter and reloads it in game."
        );
        let v = confirm_view(None, true, ok(), ok(), 1, false);
        assert_eq!(
            v.tooltip,
            "Adds the rule, applies the filter.\nAlso applies 1 other change"
        );
        let v = confirm_view(None, true, ok(), ok(), 3, false);
        assert!(v.tooltip.ends_with("Also applies 3 other changes"));
    }

    #[test]
    fn other_changes_count_one_per_area() {
        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        open_new(&mut app, "rare-body-armour-sockets.txt");
        assert_eq!(app.pick_other_changes(), 0);
        let other = app.working.as_ref().unwrap().rows()[1].id;
        app.run_row_actions(vec![RowAction::SetEnabled(other, false)]);
        assert_eq!(app.pick_other_changes(), 1);
        // A chip change rewrites the pick; the outside edit is still written by Confirm.
        let chip = first_chip(&app);
        app.pick_edit(PickEdit::Advance(chip));
        assert_eq!(
            app.pick_other_changes(),
            1,
            "still counted after a pick edit"
        );
        app.config.as_mut().unwrap().set_tier_text("A", "7");
        assert_eq!(app.pick_other_changes(), 2);

        let (mut app, _ctx, _h, _g) = pick_app(FILTER);
        let id0 = app.working.as_ref().unwrap().rows()[0].id;
        app.run_row_actions(vec![RowAction::SetName(id0, "X".into())]);
        open_new(&mut app, "rare-body-armour-sockets.txt");
        assert_eq!(app.pick_other_changes(), 1, "edits before the pick count");
        let chip = first_chip(&app);
        app.pick_edit(PickEdit::Advance(chip));
        assert_eq!(
            app.pick_other_changes(),
            1,
            "and keep counting after a pick edit"
        );
        // Undoing the earlier edit during the pick stops counting it.
        app.run_row_actions(vec![RowAction::SetName(id0, String::new())]);
        app.pick_edit(PickEdit::Retreat(chip));
        assert_eq!(app.pick_other_changes(), 0, "an undone edit is not counted");
    }
}

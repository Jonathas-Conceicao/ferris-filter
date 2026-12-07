//! The combined Apply (UAT2-10): CONFIG edits and RULES edits saved and applied as one step.
//!
//! Validate everything, then write all-or-none. [`prepare`] is pure with respect to the files it
//! will replace: it validates the CONFIG edits, renders the filter from the in-memory (pending)
//! styles and tier cutoffs, runs the grammar and economy-marker gates, and compares every
//! participating file with its load baseline. Any refusal happens there, before a single byte or
//! backup is written. [`commit`] then writes `styles.json`, `tiers.json` and the filter, in that
//! order, through [`crate::safe_write::write_all_or_none`]: a failed later rename restores the
//! earlier files from the in-memory baselines. Baselines in [`ConfigState`] and [`LoadedFilter`]
//! move only after the write succeeded.
//!
//! The config files live in the FerrisFilter folder (`root`); the defaults are built in, so the
//! folder may be missing or empty. It is created only when a config file is actually written.
//!
//! Layer rule (same as `config_state.rs` / `apply.rs`): no GUI-framework types here, so every
//! rule is provable with temp roots.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::compile::{InputPaths, PriceSource, PriceSourcePolicy};
use crate::dynamic::{self, DynamicError, EconomyOp, LoadedFilter};
use crate::overlay::apply::invalid_blocks_message;
use crate::overlay::chord::Chord;
use crate::overlay::config_state::{ConfigState, ConfigWrite};
use crate::overlay::rules::EconomyPlan;
use crate::safe_write::{self, AllOrNoneError, Target, WriteError, WriteOutcome};
use crate::settings;

/// Refusal when a chord edit is pending but `ff-settings.json` exists and cannot be used: the
/// file is never replaced, so nothing is applied.
pub const SETTINGS_UNUSABLE: &str = "ff-settings.json could not be read, so the hotkey cannot be saved; nothing was applied. Fix or delete the file, then Reload.";

/// One of the (up to) three files an Apply writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskFile {
    Styles,
    Tiers,
    Filter,
}

impl DiskFile {
    /// The name the user sees: the two config file names, or the filter's own file name.
    pub fn label(&self, filter_path: &Path) -> String {
        match self {
            DiskFile::Styles => "styles.json".to_string(),
            DiskFile::Tiers => "tiers.json".to_string(),
            DiskFile::Filter => filter_path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| filter_path.display().to_string()),
        }
    }
}

/// The RULES half of an Apply.
pub struct FilterInput<'a> {
    pub loaded: &'a LoadedFilter,
    /// The working document's text rendered with the pending styles, or why that failed.
    pub styled: Result<String, String>,
    pub plan: EconomyPlan,
    /// The price source the economy section is priced with. The overlay passes the saved
    /// Live/Fallback choice (Live = `Auto`).
    pub policy: PriceSourcePolicy,
}

/// Why an Apply did not happen. Nothing was changed in any of these cases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyAllError {
    /// A finished sentence: invalid config, grammar errors, damaged markers, no prices, ...
    Invalid(String),
    /// These files changed since they were loaded.
    ChangedOnDisk(Vec<DiskFile>),
    /// The write itself failed (and was rolled back where needed). A finished sentence.
    Write(String),
}

impl ApplyAllError {
    /// The refusal as one sentence. `ChangedOnDisk` names the files by their conventional
    /// names; the caller may use [`DiskFile::label`] for the real filter name.
    pub fn message(&self) -> String {
        match self {
            ApplyAllError::Invalid(text) | ApplyAllError::Write(text) => text.clone(),
            ApplyAllError::ChangedOnDisk(files) => {
                let names: Vec<&str> = files
                    .iter()
                    .map(|f| match f {
                        DiskFile::Styles => "styles.json",
                        DiskFile::Tiers => "tiers.json",
                        DiskFile::Filter => "The filter",
                    })
                    .collect();
                format!("Changed on disk since it was loaded: {}.", names.join(", "))
            }
        }
    }
}

struct ConfigPart {
    write: ConfigWrite,
    styles_path: PathBuf,
    tiers_path: PathBuf,
    styles_guard: Option<Vec<u8>>,
    tiers_guard: Option<Vec<u8>>,
}

/// The pending chords (show / hide and pick item) written into `ff-settings.json` in one write,
/// every other key kept. Not part
/// of the changed-on-disk check (the file has no load baseline): its guard is the bytes read in
/// [`prepare`].
struct SettingsPart {
    path: PathBuf,
    guard: Option<Vec<u8>>,
    new: Vec<u8>,
    chord: Option<Chord>,
    pick: Option<Chord>,
}

struct FilterPart {
    path: PathBuf,
    text: String,
    migrated: bool,
    guard: Option<Vec<u8>>,
}

/// A fully validated Apply, ready for [`commit`].
pub struct Prepared {
    config: Option<ConfigPart>,
    filter: Option<FilterPart>,
    settings: Option<SettingsPart>,
    used_fallback: bool,
}

impl Prepared {
    /// The chord this Apply saves into `ff-settings.json`, if a hotkey edit is pending.
    pub fn hotkey(&self) -> Option<Chord> {
        self.settings.as_ref().and_then(|s| s.chord)
    }

    /// The pick item chord this Apply saves into `ff-settings.json`, if one is pending.
    pub fn pick_hotkey(&self) -> Option<Chord> {
        self.settings.as_ref().and_then(|s| s.pick)
    }

    /// Keeps the two saved chords apart. Only pending chords are written, so the other key keeps
    /// its saved text, which can be a stale chord the overlay is not using (a start-up fallback
    /// ran on another one). When that stale text equals the pending chord, the next launch would
    /// drop `pick_hotkey` as the same as `hotkey`; the other key is then also written, as the
    /// chord its row shows (`toggle_shown` / `pick_shown`), which the capture check already keeps
    /// different from the pending one.
    pub fn keep_saved_chords_apart(
        &mut self,
        toggle_shown: Option<Chord>,
        pick_shown: Option<Chord>,
    ) {
        let Some(s) = self.settings.as_mut() else {
            return;
        };
        let (toggle, pick) = settings::saved_chords(&s.new);
        let toggle = toggle.unwrap_or(crate::overlay::chord::DEFAULT);
        if pick != Some(toggle) {
            return;
        }
        let (hotkey, pick) = match (s.chord, s.pick) {
            (None, Some(p)) => (toggle_shown.filter(|c| *c != p), None),
            (Some(t), None) => (None, pick_shown.filter(|c| *c != t)),
            _ => return,
        };
        if hotkey.is_none() && pick.is_none() {
            return;
        }
        if let Ok(new) = settings::render_chords(
            Some(&s.new),
            hotkey.map(|c| c.text()).as_deref(),
            pick.map(|c| c.text()).as_deref(),
        ) {
            s.new = new;
        }
    }

    /// The economy section was priced from the early-league fallback pair.
    pub fn used_fallback(&self) -> bool {
        self.used_fallback
    }
}

/// What the filter half of a commit did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterCommitted {
    pub path: PathBuf,
    /// False when the new bytes equalled the file's bytes.
    pub written: bool,
    /// Set when this commit created the one-time `.ffbak`.
    pub backup: Option<PathBuf>,
    /// The loaded filter was a v0.4 file migrated in memory before this write.
    pub migrated: bool,
}

/// What a commit did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Committed {
    pub styles_written: bool,
    pub tiers_written: bool,
    /// `None` when there was no filter part (none loaded, or nothing to write).
    pub filter: Option<FilterCommitted>,
    pub used_fallback: bool,
    /// The chord saved into `ff-settings.json` (written, or already holding those exact bytes);
    /// `None` when no hotkey edit was part of the Apply.
    pub hotkey_saved: Option<Chord>,
    /// The pick item chord saved into `ff-settings.json` (same rules as `hotkey_saved`).
    pub pick_saved: Option<Chord>,
    /// The usable `hotkey` / `pick_hotkey` chords of the settings bytes this commit wrote (as
    /// [`settings::saved_chords`] reads them); `None` when `ff-settings.json` was not part of the
    /// Apply. It can hold a key `hotkey_saved` / `pick_saved` does not report: the other chord
    /// [`Prepared::keep_saved_chords_apart`] also wrote.
    pub saved_pair: Option<(Option<Chord>, Option<Chord>)>,
}

fn read_now(path: &Path) -> Result<Option<Vec<u8>>, ApplyAllError> {
    match fs::read(path) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(ApplyAllError::Write(format!(
            "Nothing was applied: cannot read {}: {e}.",
            path.display()
        ))),
    }
}

/// Validate everything an Apply will write, without writing or backing up anything.
///
/// `config` is the CONFIG state (`None` = no config part); `filter` is the RULES half (`None` =
/// no filter loaded). With `overwrite`, files that changed on disk are not a refusal: their
/// current bytes become the guard baseline for the write (the states themselves move only on a
/// successful [`commit`]).
pub fn prepare(
    root: &Path,
    config: Option<&ConfigState>,
    filter: Option<FilterInput<'_>>,
    overwrite: bool,
) -> Result<Prepared, ApplyAllError> {
    // 1. CONFIG: validity and rendering.
    let config_write = match config {
        Some(c) => Some(
            c.prepare_write()
                .map_err(|e| ApplyAllError::Invalid(e.message()))?,
        ),
        None => None,
    };

    // 2. RULES: styled text, economy pricing from the pending config, grammar and markers.
    let mut used_fallback = false;
    let mut filter_part: Option<FilterPart> = None;
    if let Some(input) = filter {
        let edited = input.styled.map_err(ApplyAllError::Invalid)?;
        // Damaged economy markers refuse whatever the plan (a Keep plan never inspects them).
        if let Err(e) = input.loaded.has_section() {
            return Err(ApplyAllError::Invalid(e.to_string()));
        }
        let body = match input.plan {
            EconomyPlan::Refresh | EconomyPlan::Add => {
                let paths = InputPaths::in_home(root);
                let priced = match config {
                    Some(c) => dynamic::economy_body_with(
                        &paths,
                        input.policy,
                        c.pending_styles(),
                        c.pending_tiers(),
                    ),
                    None => dynamic::economy_body(&paths, input.policy),
                };
                let (text, source) = priced.map_err(|e| ApplyAllError::Invalid(e.to_string()))?;
                used_fallback = matches!(source, PriceSource::Fallback(_));
                Some(text)
            }
            EconomyPlan::Keep | EconomyPlan::Remove => None,
        };
        let op = match (input.plan, body.as_deref()) {
            (EconomyPlan::Refresh, Some(b)) => EconomyOp::Refresh(b),
            (EconomyPlan::Add, Some(b)) => EconomyOp::Add(b),
            (EconomyPlan::Remove, _) => EconomyOp::Remove,
            _ => EconomyOp::Keep,
        };
        match dynamic::prepare_edited(input.loaded, &edited, op) {
            Ok(text) => {
                filter_part = Some(FilterPart {
                    path: input.loaded.path().to_path_buf(),
                    text,
                    migrated: input.loaded.migrated(),
                    guard: input.loaded.disk().map(<[u8]>::to_vec),
                });
            }
            // Nothing to write to a filter that does not exist and has no rules: skip the filter
            // part, the config part still applies.
            Err(DynamicError::FilterNotFound { .. }) if !input.loaded.existed() => {}
            Err(DynamicError::InvalidBlocks {
                count,
                first_rule,
                first_line,
                ..
            }) => {
                return Err(ApplyAllError::Invalid(invalid_blocks_message(
                    count, first_rule, first_line,
                )));
            }
            Err(other) => return Err(ApplyAllError::Invalid(other.to_string())),
        }
    }

    // 3. Changed on disk: every participating file against its baseline. A config file without a
    // pending change does not participate: it is neither guarded nor written (CR-01). The guard
    // compares the LIVE file with its live baseline, `None` meaning it was absent at load (the
    // config was read from the built-in default): still absent is no conflict and the write creates
    // it; created or deleted since is a conflict (DEF-03). The defaults are never guarded or
    // written.
    let mut changed = Vec::new();
    let mut config_part = None;
    if let (Some(c), Some(write)) = (config, config_write) {
        let styles_path = c.styles_path();
        let tiers_path = c.tiers_path();
        let (styles_base, tiers_base) = c.live_baselines();
        let styles_now = read_now(&styles_path)?;
        let tiers_now = read_now(&tiers_path)?;
        if write.styles_changed() && styles_now.as_deref() != styles_base {
            changed.push(DiskFile::Styles);
        }
        if write.tiers_changed() && tiers_now.as_deref() != tiers_base {
            changed.push(DiskFile::Tiers);
        }
        let (styles_guard, tiers_guard) = if overwrite {
            (styles_now, tiers_now)
        } else {
            (
                styles_base.map(<[u8]>::to_vec),
                tiers_base.map(<[u8]>::to_vec),
            )
        };
        config_part = Some(ConfigPart {
            write,
            styles_path,
            tiers_path,
            styles_guard,
            tiers_guard,
        });
    }
    if let Some(f) = filter_part.as_mut() {
        let now = read_now(&f.path)?;
        if now != f.guard {
            changed.push(DiskFile::Filter);
        }
        if overwrite {
            f.guard = now;
        }
    }
    if !overwrite && !changed.is_empty() {
        return Err(ApplyAllError::ChangedOnDisk(changed));
    }

    // 4. The pending hotkey: rendered into ff-settings.json keeping every other key. A file that
    // exists but cannot be used refuses the Apply and is never replaced.
    let pending_chord = config.and_then(ConfigState::hotkey_pending);
    let pending_pick = config.and_then(ConfigState::pick_hotkey_pending);
    let settings_part = match pending_chord.or(pending_pick) {
        Some(_) => {
            let path = settings::path(root);
            let guard = match fs::read(&path) {
                Ok(b) => Some(b),
                Err(e) if e.kind() == io::ErrorKind::NotFound => None,
                Err(_) => return Err(ApplyAllError::Invalid(SETTINGS_UNUSABLE.to_string())),
            };
            let new = settings::render_chords(
                guard.as_deref(),
                pending_chord.map(|c| c.text()).as_deref(),
                pending_pick.map(|c| c.text()).as_deref(),
            )
            .map_err(|()| ApplyAllError::Invalid(SETTINGS_UNUSABLE.to_string()))?;
            Some(SettingsPart {
                path,
                guard,
                new,
                chord: pending_chord,
                pick: pending_pick,
            })
        }
        None => None,
    };

    Ok(Prepared {
        config: config_part,
        filter: filter_part,
        settings: settings_part,
        used_fallback,
    })
}

/// Write a [`Prepared`] Apply: styles, tiers and filter all-or-none, with the one-time filter
/// backup made once every refusal is behind us, just before the first rename. States adopt their
/// new baselines only on success.
pub fn commit(
    p: Prepared,
    config: Option<&mut ConfigState>,
    loaded: Option<&mut LoadedFilter>,
) -> Result<Committed, ApplyAllError> {
    commit_with(p, config, loaded, |targets, before| {
        safe_write::write_all_or_none_before(targets, before)
    })
}

/// The pre-persist step [`commit_with`] hands its writer.
pub(crate) type BeforePersist<'a> = &'a mut dyn FnMut() -> Result<(), WriteError>;

pub(crate) fn commit_with(
    p: Prepared,
    config: Option<&mut ConfigState>,
    loaded: Option<&mut LoadedFilter>,
    write: impl FnOnce(&[Target], BeforePersist<'_>) -> Result<Vec<WriteOutcome>, AllOrNoneError>,
) -> Result<Committed, ApplyAllError> {
    let Prepared {
        config: config_part,
        filter: filter_part,
        settings: settings_part,
        used_fallback,
    } = p;

    // The FerrisFilter folder may not exist yet (nothing is created before the first real config
    // write). Only the parent of a config file that is actually written is created.
    if let Some(c) = &config_part {
        let written = [
            (c.write.styles_changed(), &c.styles_path),
            (c.write.tiers_changed(), &c.tiers_path),
        ];
        for (changed, path) in written {
            if let Some(dir) = path.parent().filter(|_| changed) {
                fs::create_dir_all(dir).map_err(|e| {
                    ApplyAllError::Write(format!(
                        "Nothing was applied: could not create {}: {e}.",
                        dir.display()
                    ))
                })?;
            }
        }
    }

    if let Some(dir) = settings_part.as_ref().and_then(|s| s.path.parent()) {
        fs::create_dir_all(dir).map_err(|e| {
            ApplyAllError::Write(format!(
                "Nothing was applied: could not create {}: {e}.",
                dir.display()
            ))
        })?;
    }

    // Targets in write order; remember which slot is which.
    let mut targets: Vec<Target> = Vec::new();
    let (mut styles_at, mut tiers_at, mut filter_at) = (None, None, None);
    if let Some(c) = &config_part {
        if c.write.styles_changed() {
            styles_at = Some(targets.len());
            targets.push(Target {
                path: &c.styles_path,
                loaded: c.styles_guard.as_deref(),
                new: &c.write.styles_new,
            });
        }
        if c.write.tiers_changed() {
            tiers_at = Some(targets.len());
            targets.push(Target {
                path: &c.tiers_path,
                loaded: c.tiers_guard.as_deref(),
                new: &c.write.tiers_new,
            });
        }
    }
    if let Some(f) = &filter_part {
        filter_at = Some(targets.len());
        targets.push(Target {
            path: &f.path,
            loaded: f.guard.as_deref(),
            new: f.text.as_bytes(),
        });
    }
    // ff-settings.json last (styles, tiers, filter, settings), in the same all-or-none write.
    if let Some(s) = &settings_part {
        targets.push(Target {
            path: &s.path,
            loaded: s.guard.as_deref(),
            new: &s.new,
        });
    }

    // The one-time `.ffbak` is a copy of bytes already on disk, so it never needs a rollback. It is
    // made only once the writer has guarded, staged and preflighted every target, so a refused
    // write never leaves one behind (WR-02).
    let mut backup = None;
    let mut make_backup = || -> Result<(), WriteError> {
        if let Some(f) = &filter_part
            && let Some(original) = f.guard.as_deref()
            && original != f.text.as_bytes()
        {
            backup = safe_write::ensure_backup(&f.path, original)?;
        }
        Ok(())
    };
    let written = write(&targets, &mut make_backup);
    let outcomes = match written {
        Ok(o) => o,
        Err(e) => {
            if let Some(path) = e.changed_on_disk_path() {
                let which = [
                    (styles_at, DiskFile::Styles),
                    (tiers_at, DiskFile::Tiers),
                    (filter_at, DiskFile::Filter),
                ]
                .into_iter()
                .find(|(at, _)| at.is_some_and(|i| targets[i].path == Path::new(path)))
                .map(|(_, f)| f);
                if let Some(f) = which {
                    return Err(ApplyAllError::ChangedOnDisk(vec![f]));
                }
            }
            return Err(ApplyAllError::Write(match &e {
                AllOrNoneError::NothingWritten(w) => {
                    format!(
                        "Nothing was applied: {}.",
                        w.to_string().trim_end_matches('.')
                    )
                }
                other => other.to_string(),
            }));
        }
    };
    let written = |at: Option<usize>| {
        at.is_some_and(|i| matches!(outcomes.get(i), Some(WriteOutcome::Written { .. })))
    };
    let (styles_written, tiers_written, filter_was_written) =
        (written(styles_at), written(tiers_at), written(filter_at));

    // Success: only now do the baselines move.
    // The settings target was committed (written, or unchanged with identical bytes).
    let hotkey_saved = settings_part.as_ref().and_then(|s| s.chord);
    let pick_saved = settings_part.as_ref().and_then(|s| s.pick);
    let saved_pair = settings_part
        .as_ref()
        .map(|s| settings::saved_chords(&s.new));
    if let (Some(part), Some(state)) = (config_part, config) {
        state.adopt(part.write);
        if hotkey_saved.is_some() {
            state.clear_hotkey();
        }
        if pick_saved.is_some() {
            state.clear_pick_hotkey();
        }
    }
    let filter = filter_part.map(|f| {
        if let Some(l) = loaded {
            l.adopt_written(f.text);
        }
        FilterCommitted {
            path: f.path,
            written: filter_was_written,
            backup,
            migrated: f.migrated,
        }
    });
    Ok(Committed {
        styles_written,
        tiers_written,
        filter,
        used_fallback,
        hotkey_saved,
        pick_saved,
        saved_pair,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::section;
    use crate::models::tiers::TierEntry;
    use crate::overlay::config_state::StyleEdit;

    const RULES: &str = "Show # a\n\tRarity Rare\n";

    fn repo_file(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name)
    }

    /// Temp app root (styles, tiers, seed prices) + temp game dir holding a filter with an
    /// economy section. Never the real game folder or the repo's committed files.
    struct Fixture {
        root: tempfile::TempDir,
        game: tempfile::TempDir,
        filter: PathBuf,
    }

    impl Fixture {
        /// The defaults copied in as the live `styles.json` / `tiers.json`.
        fn new() -> Fixture {
            Fixture::build(&[
                ("tests/fixtures/seed-styles.json", "styles.json"),
                ("tiers-default.json", "tiers.json"),
            ])
        }

        /// Only the committed defaults under their own names: no live file (DEF-03).
        fn with_defaults() -> Fixture {
            Fixture::build(&[
                ("tests/fixtures/seed-styles.json", "styles-default.json"),
                ("tiers-default.json", "tiers-default.json"),
            ])
        }

        fn build(files: &[(&str, &str)]) -> Fixture {
            let root = tempfile::tempdir().unwrap();
            for (src, dst) in files {
                fs::copy(repo_file(src), root.path().join(dst)).unwrap();
            }
            fs::copy(
                repo_file("tests/fixtures/seed-prices.json"),
                root.path().join("prices.json"),
            )
            .unwrap();
            let game = tempfile::tempdir().unwrap();
            let filter = game.path().join("dynamic.filter");
            let paths = InputPaths::relative_to(root.path());
            let (body, _) = dynamic::economy_body(&paths, PriceSourcePolicy::Auto).unwrap();
            fs::write(&filter, section::add(RULES, &body).unwrap()).unwrap();
            Fixture { root, game, filter }
        }

        fn config(&self) -> ConfigState {
            ConfigState::load(self.root.path()).unwrap()
        }

        fn loaded(&self) -> LoadedFilter {
            LoadedFilter::load(&self.filter).unwrap()
        }

        fn bytes(&self) -> [Vec<u8>; 3] {
            [
                fs::read(self.root.path().join("styles.json")).unwrap(),
                fs::read(self.root.path().join("tiers.json")).unwrap(),
                fs::read(&self.filter).unwrap(),
            ]
        }

        fn no_ffbak(&self) {
            for dir in [self.root.path(), self.game.path()] {
                for e in fs::read_dir(dir).unwrap() {
                    let name = e.unwrap().file_name().to_string_lossy().into_owned();
                    assert!(!name.ends_with(".ffbak"), "unexpected backup {name}");
                }
            }
        }
    }

    fn input(l: &LoadedFilter, plan: EconomyPlan) -> FilterInput<'_> {
        FilterInput {
            loaded: l,
            styled: Ok(l.text().to_string()),
            plan,
            policy: PriceSourcePolicy::Auto,
        }
    }

    fn file_names(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn first_run_apply_writes_only_the_filter() {
        let root = tempfile::tempdir().unwrap();
        let game = tempfile::tempdir().unwrap();
        let filter = game.path().join("dynamic.filter");
        fs::write(&filter, RULES).unwrap();

        let mut cfg = ConfigState::load(root.path()).unwrap();
        assert!(!cfg.is_dirty());
        let mut lf = LoadedFilter::load(&filter).unwrap();
        let prepared = prepare(
            root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Add)),
            false,
        )
        .unwrap();
        assert!(
            prepared.used_fallback(),
            "no prices.json: built-in fallback"
        );
        let done = commit(prepared, Some(&mut cfg), Some(&mut lf)).unwrap();
        assert!(!done.styles_written && !done.tiers_written);

        let text = fs::read_to_string(&filter).unwrap();
        assert!(text.contains("# ff:economy-begin"), "{text}");
        assert!(file_names(root.path()).is_empty(), "root must stay empty");
    }

    #[test]
    fn apply_creates_the_folder_for_config_edits() {
        let parent = tempfile::tempdir().unwrap();
        let root = parent.path().join("FerrisFilter");
        let game = tempfile::tempdir().unwrap();
        let filter = game.path().join("dynamic.filter");
        fs::write(&filter, RULES).unwrap();

        let mut cfg = ConfigState::load(&root).unwrap();
        assert!(!root.exists(), "load creates nothing");
        assert!(cfg.edit_style("S", StyleEdit::Font(Some(41))));
        let mut lf = LoadedFilter::load(&filter).unwrap();
        let prepared = prepare(
            &root,
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Keep)),
            false,
        )
        .unwrap();
        let done = commit(prepared, Some(&mut cfg), Some(&mut lf)).unwrap();
        assert!(done.styles_written && !done.tiers_written);
        assert_eq!(file_names(&root), vec!["styles.json".to_string()]);
    }

    /// Refreshes the fixture's economy section under `policy`; returns (used fallback, filter text).
    fn refresh_with(fx: &Fixture, policy: PriceSourcePolicy) -> (bool, String) {
        let mut cfg = fx.config();
        let mut lf = fx.loaded();
        let mut inp = input(&lf, EconomyPlan::Refresh);
        inp.policy = policy;
        let prepared = prepare(fx.root.path(), Some(&cfg), Some(inp), false).unwrap();
        let used = prepared.used_fallback();
        commit(prepared, Some(&mut cfg), Some(&mut lf)).unwrap();
        (used, fs::read_to_string(&fx.filter).unwrap())
    }

    #[test]
    fn policy_decides_the_price_pair_of_the_economy_section() {
        let auto = Fixture::new();
        let (used_auto, auto_text) = refresh_with(&auto, PriceSourcePolicy::Auto);
        assert!(!used_auto, "usable live prices.json under Auto");

        let forced = Fixture::new();
        let (used_forced, forced_text) = refresh_with(&forced, PriceSourcePolicy::ForceFallback);
        assert!(used_forced, "ForceFallback prices from the fallback pair");
        assert_ne!(auto_text, forced_text);
    }

    #[test]
    fn auto_without_prices_json_uses_the_fallback() {
        let fx = Fixture::new();
        fs::remove_file(fx.root.path().join("prices.json")).unwrap();
        let (used, _) = refresh_with(&fx, PriceSourcePolicy::Auto);
        assert!(used);
    }

    fn tier(s: &ConfigState, name: &str) -> f64 {
        s.pending_tiers()
            .iter()
            .find(|e| e.tier == name)
            .unwrap()
            .min
    }

    #[test]
    fn config_only_edit_rerenders_with_pending_tiers() {
        let fx = Fixture::new();
        let mut cfg = fx.config();
        let mut lf = fx.loaded();
        let before = fx.bytes();

        cfg.set_tier_text("S", "1000000");
        let prepared = prepare(
            fx.root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Refresh)),
            false,
        )
        .unwrap();
        let done = commit(prepared, Some(&mut cfg), Some(&mut lf)).unwrap();
        assert!(done.tiers_written);
        assert!(!done.styles_written);
        assert!(done.filter.as_ref().unwrap().written);

        let after = fx.bytes();
        assert_eq!(after[0], before[0], "styles.json untouched");
        let tiers: Vec<TierEntry> = serde_json::from_slice(&after[1]).unwrap();
        assert_eq!(
            tiers.iter().find(|t| t.tier == "S").unwrap().min,
            1_000_000.0
        );
        assert_ne!(after[2], before[2]);

        // The economy section is the one priced from the pending tiers.
        let (body, _) = dynamic::economy_body_with(
            &InputPaths::relative_to(fx.root.path()),
            PriceSourcePolicy::Auto,
            cfg.pending_styles(),
            cfg.pending_tiers(),
        )
        .unwrap();
        let expect =
            section::refresh(&String::from_utf8(before[2].clone()).unwrap(), &body).unwrap();
        assert_eq!(String::from_utf8(after[2].clone()).unwrap(), expect);
        // Baselines moved.
        assert_eq!(lf.disk(), Some(&after[2][..]));
        assert_eq!(cfg.baselines().1, &after[1][..]);
        assert!(!cfg.is_dirty());
    }

    #[test]
    fn any_refusal_writes_nothing() {
        let fx = Fixture::new();
        let before = fx.bytes();
        let lf = fx.loaded();

        // (i) invalid tier text with a valid filter edit.
        let mut cfg = fx.config();
        cfg.set_tier_text("S", "abc");
        let r = prepare(
            fx.root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Keep)),
            false,
        );
        assert!(matches!(r, Err(ApplyAllError::Invalid(_))));

        // (ii) valid config edit, enabled rule with a grammar error.
        let mut cfg = fx.config();
        cfg.set_tier_text("S", "35");
        let bad = FilterInput {
            loaded: &lf,
            styled: Ok(format!("Show # bad\n\tRarity =< Rare\n\n{}", lf.text())),
            plan: EconomyPlan::Refresh,
            policy: PriceSourcePolicy::Auto,
        };
        let r = prepare(fx.root.path(), Some(&cfg), Some(bad), false);
        assert!(matches!(r, Err(ApplyAllError::Invalid(ref m)) if m.contains("grammar")));

        // (iii) styled text unavailable.
        let nostyle = FilterInput {
            loaded: &lf,
            styled: Err("styles are unreadable".to_string()),
            plan: EconomyPlan::Keep,
            policy: PriceSourcePolicy::Auto,
        };
        let r = prepare(fx.root.path(), Some(&cfg), Some(nostyle), false);
        assert_eq!(
            r.err(),
            Some(ApplyAllError::Invalid("styles are unreadable".to_string()))
        );

        // (iv) damaged economy markers with a Refresh plan.
        let damaged = FilterInput {
            loaded: &lf,
            styled: Ok(lf.text().replacen(
                &format!("{}\n{}", section::RULE_LINE, section::BEGIN_LINE),
                section::BEGIN_LINE,
                1,
            )),
            plan: EconomyPlan::Refresh,
            policy: PriceSourcePolicy::Auto,
        };
        let r = prepare(fx.root.path(), Some(&cfg), Some(damaged), false);
        assert!(matches!(r, Err(ApplyAllError::Invalid(_))));

        assert_eq!(fx.bytes(), before);
        fx.no_ffbak();
    }

    #[test]
    fn commit_time_refusal_leaves_no_ffbak() {
        let fx = Fixture::new();
        let mut cfg = fx.config();
        let mut lf = fx.loaded();
        cfg.set_tier_text("S", "1000000");
        let before = fx.bytes();
        let prepare_refresh = |cfg: &ConfigState, lf: &LoadedFilter| {
            prepare(
                fx.root.path(),
                Some(cfg),
                Some(FilterInput {
                    loaded: lf,
                    styled: Ok(lf.text().to_string()),
                    plan: EconomyPlan::Refresh,
                    policy: PriceSourcePolicy::Auto,
                }),
                false,
            )
            .unwrap()
        };

        // (i) tiers.json turns read-only after prepare: the preflight refuses.
        let tiers_path = fx.root.path().join("tiers.json");
        let mut perms = fs::metadata(&tiers_path).unwrap().permissions();
        let p = prepare_refresh(&cfg, &lf);
        perms.set_readonly(true);
        fs::set_permissions(&tiers_path, perms.clone()).unwrap();
        let r = commit(p, Some(&mut cfg), Some(&mut lf));
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        fs::set_permissions(&tiers_path, perms).unwrap();
        assert!(
            matches!(r, Err(ApplyAllError::Write(ref m)) if m.starts_with("Nothing was applied")),
            "{r:?}"
        );
        assert_eq!(fx.bytes(), before);
        fx.no_ffbak();

        // (ii) the filter changes between prepare and commit: the guard refuses.
        let p = prepare_refresh(&cfg, &lf);
        let mut outside = before[2].clone();
        outside.extend_from_slice(b"# outside\n");
        fs::write(&fx.filter, &outside).unwrap();
        let r = commit(p, Some(&mut cfg), Some(&mut lf));
        assert_eq!(
            r.err(),
            Some(ApplyAllError::ChangedOnDisk(vec![DiskFile::Filter]))
        );
        fx.no_ffbak();
        assert!(cfg.is_dirty());
    }

    #[test]
    fn third_rename_failure_rolls_back_all() {
        let fx = Fixture::new();
        let mut cfg = fx.config();
        let mut lf = fx.loaded();
        let before = fx.bytes();

        cfg.set_tier_text("S", "1000000");
        assert!(cfg.edit_style("S", crate::overlay::config_state::StyleEdit::Font(Some(12))));
        let tier_before = tier(&cfg, "S");

        let prepared = prepare(
            fx.root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Refresh)),
            false,
        )
        .unwrap();
        let mut calls = 0;
        let r = commit_with(
            prepared,
            Some(&mut cfg),
            Some(&mut lf),
            |targets, before| {
                assert_eq!(targets.len(), 3);
                safe_write::write_all_or_none_with_hook(
                    targets,
                    |file, target| {
                        calls += 1;
                        if calls == 3 {
                            Err(tempfile::PersistError {
                                error: io::Error::from_raw_os_error(2),
                                file,
                            })
                        } else {
                            file.persist(target)
                        }
                    },
                    |_| {},
                    before,
                )
            },
        );
        assert!(matches!(r, Err(ApplyAllError::Write(_))), "{r:?}");
        assert_eq!(
            fx.bytes(),
            before,
            "all three files hold their original bytes"
        );
        // Baselines unchanged: still dirty, still pointing at the old bytes.
        assert!(cfg.is_dirty());
        assert_eq!(tier(&cfg, "S"), tier_before);
        assert_eq!(lf.disk(), Some(&before[2][..]));
        assert_eq!(cfg.baselines().0, &before[0][..]);

        // A following normal prepare + commit succeeds.
        let prepared = prepare(
            fx.root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Refresh)),
            false,
        )
        .unwrap();
        let done = commit(prepared, Some(&mut cfg), Some(&mut lf)).unwrap();
        assert!(done.styles_written && done.tiers_written);
        assert!(done.filter.unwrap().written);
    }

    #[test]
    fn changed_on_disk_names_files_and_overwrite_writes_all() {
        let fx = Fixture::new();
        let mut cfg = fx.config();
        let mut lf = fx.loaded();
        cfg.set_tier_text("S", "35");

        // Outside edits to tiers.json (still valid) and the filter.
        let tiers_path = fx.root.path().join("tiers.json");
        let mut other: Vec<TierEntry> =
            serde_json::from_slice(&fs::read(&tiers_path).unwrap()).unwrap();
        other.iter_mut().find(|t| t.tier == "F").unwrap().min += 0.01;
        fs::write(&tiers_path, crate::loader::render_tiers(&other)).unwrap();
        let outside_filter = format!("{}# outside\n", fs::read_to_string(&fx.filter).unwrap());
        fs::write(&fx.filter, &outside_filter).unwrap();
        let before = fx.bytes();

        let r = prepare(
            fx.root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Keep)),
            false,
        );
        assert_eq!(
            r.err(),
            Some(ApplyAllError::ChangedOnDisk(vec![
                DiskFile::Tiers,
                DiskFile::Filter
            ]))
        );
        assert_eq!(fx.bytes(), before, "nothing written by a refusal");

        let prepared = prepare(
            fx.root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Keep)),
            true,
        )
        .unwrap();
        // The states have not moved yet.
        assert!(cfg.is_dirty());
        let done = commit(prepared, Some(&mut cfg), Some(&mut lf)).unwrap();
        assert!(done.tiers_written);
        let after = fx.bytes();
        let tiers: Vec<TierEntry> = serde_json::from_slice(&after[1]).unwrap();
        assert_eq!(tiers.iter().find(|t| t.tier == "S").unwrap().min, 35.0);
        // The in-memory (pre-outside-edit) filter text replaced the outside change.
        assert!(
            !String::from_utf8(after[2].clone())
                .unwrap()
                .contains("# outside")
        );
        assert_eq!(cfg.baselines().1, &after[1][..]);
        assert_eq!(lf.disk(), Some(&after[2][..]));
        // The overwritten outside edit is preserved in the one-time backup.
        assert_eq!(
            fs::read(safe_write::backup_path(&fx.filter)).unwrap(),
            outside_filter.as_bytes()
        );
    }

    #[test]
    fn damaged_markers_refuse_even_a_config_only_apply() {
        let fx = Fixture::new();
        let damaged = fs::read_to_string(&fx.filter).unwrap().replacen(
            &format!("{}\n{}", section::RULE_LINE, section::BEGIN_LINE),
            section::BEGIN_LINE,
            1,
        );
        fs::write(&fx.filter, &damaged).unwrap();
        let lf = fx.loaded();
        let mut cfg = fx.config();
        cfg.set_tier_text("S", "35");
        let before = fx.bytes();
        // A damaged filter's plan is Keep, which never inspects the markers.
        for overwrite in [false, true] {
            let r = prepare(
                fx.root.path(),
                Some(&cfg),
                Some(input(&lf, EconomyPlan::Keep)),
                overwrite,
            );
            assert!(matches!(r, Err(ApplyAllError::Invalid(_))), "{overwrite}");
        }
        assert_eq!(fx.bytes(), before);
        fx.no_ffbak();
    }

    #[test]
    fn clean_config_is_neither_guarded_nor_written() {
        let fx = Fixture::new();
        let mut cfg = fx.config();
        let mut lf = fx.loaded();
        // Outside edit to tiers.json while CONFIG holds no edits.
        let tiers_path = fx.root.path().join("tiers.json");
        let mut outside = fs::read(&tiers_path).unwrap();
        outside.push(b'\n');
        fs::write(&tiers_path, &outside).unwrap();
        let before = fx.bytes();

        for overwrite in [false, true] {
            let p = prepare(
                fx.root.path(),
                Some(&cfg),
                Some(input(&lf, EconomyPlan::Keep)),
                overwrite,
            )
            .unwrap();
            let done = commit(p, Some(&mut cfg), Some(&mut lf)).unwrap();
            assert!(!done.styles_written && !done.tiers_written, "{overwrite}");
            assert_eq!(fx.bytes(), before, "{overwrite}");
        }
    }

    #[test]
    fn no_filter_writes_config_only() {
        let fx = Fixture::new();
        let mut cfg = fx.config();
        let before = fx.bytes();
        cfg.set_tier_text("S", "35");
        let prepared = prepare(fx.root.path(), Some(&cfg), None, false).unwrap();
        let done = commit(prepared, Some(&mut cfg), None).unwrap();
        assert!(done.tiers_written);
        assert!(done.filter.is_none());
        let after = fx.bytes();
        assert_ne!(after[1], before[1]);
        assert_eq!(after[2], before[2]);
        fx.no_ffbak();
    }

    #[test]
    fn first_write_of_foreign_filter_keeps_ffbak() {
        let game = tempfile::tempdir().unwrap();
        let path = game.path().join("foreign.filter");
        let original = "Show # foreign\n\tRarity Rare\n";
        fs::write(&path, original).unwrap();
        let mut lf = LoadedFilter::load(&path).unwrap();
        let root = tempfile::tempdir().unwrap();

        fn edit<'a>(lf: &'a LoadedFilter, text: &str) -> FilterInput<'a> {
            FilterInput {
                loaded: lf,
                styled: Ok(text.to_string()),
                plan: EconomyPlan::Keep,
                policy: PriceSourcePolicy::Auto,
            }
        }

        let p = prepare(root.path(), None, Some(edit(&lf, "Show # one\n")), false).unwrap();
        let done = commit(p, None, Some(&mut lf)).unwrap();
        let f = done.filter.unwrap();
        assert!(f.written);
        assert_eq!(f.backup, Some(safe_write::backup_path(&path)));
        assert_eq!(
            fs::read(safe_write::backup_path(&path)).unwrap(),
            original.as_bytes()
        );

        // A second edit does not replace the backup.
        let p = prepare(root.path(), None, Some(edit(&lf, "Show # two\n")), false).unwrap();
        let done = commit(p, None, Some(&mut lf)).unwrap();
        let f = done.filter.unwrap();
        assert!(f.written);
        assert_eq!(f.backup, None);
        assert_eq!(
            fs::read(safe_write::backup_path(&path)).unwrap(),
            original.as_bytes()
        );

        // Identical bytes: Ok, but not written.
        let p = prepare(root.path(), None, Some(edit(&lf, "Show # two\n")), false).unwrap();
        let done = commit(p, None, Some(&mut lf)).unwrap();
        assert!(!done.filter.unwrap().written);
        assert_eq!(fs::read_to_string(&path).unwrap(), "Show # two\n");
    }

    #[test]
    fn absent_empty_filter_is_skipped_not_refused() {
        let fx = Fixture::new();
        let mut cfg = fx.config();
        let missing = fx.game.path().join("none.filter");
        let mut lf = LoadedFilter::load(&missing).unwrap();
        cfg.set_tier_text("S", "35");
        let filter = FilterInput {
            loaded: &lf,
            styled: Ok(String::new()),
            plan: EconomyPlan::Keep,
            policy: PriceSourcePolicy::Auto,
        };
        let p = prepare(fx.root.path(), Some(&cfg), Some(filter), false).unwrap();
        let done = commit(p, Some(&mut cfg), Some(&mut lf)).unwrap();
        assert!(done.tiers_written);
        assert!(done.filter.is_none());
        assert!(!missing.exists());
        assert!(!cfg.is_dirty());
    }

    #[test]
    fn rule_only_apply_persists_load_assigned_ids() {
        let fx = Fixture::new();
        // An id-less styles.json: ids are assigned at load and written by the next Apply.
        let mut v: serde_json::Value =
            serde_json::from_slice(&fs::read(fx.root.path().join("styles.json")).unwrap()).unwrap();
        for (_, s) in v.as_object_mut().unwrap() {
            s.as_object_mut().unwrap().remove("id");
        }
        fs::write(
            fx.root.path().join("styles.json"),
            serde_json::to_vec_pretty(&v).unwrap(),
        )
        .unwrap();
        let mut cfg = fx.config();
        let mut lf = fx.loaded();
        assert!(!cfg.is_dirty());
        let p = prepare(
            fx.root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Keep)),
            false,
        )
        .unwrap();
        let done = commit(p, Some(&mut cfg), Some(&mut lf)).unwrap();
        assert!(done.styles_written);
        assert!(
            String::from_utf8(fx.bytes()[0].clone())
                .unwrap()
                .contains("\"id\"")
        );
        assert!(!cfg.is_dirty());
        // Persisted: the next Apply does not rewrite styles.json.
        let p = prepare(
            fx.root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Keep)),
            false,
        )
        .unwrap();
        let done = commit(p, Some(&mut cfg), Some(&mut lf)).unwrap();
        assert!(!done.styles_written);
    }

    // -- DEF-01 / DEF-03: defaults are read, never written; the guard watches the live path -----

    fn live(fx: &Fixture, name: &str) -> PathBuf {
        fx.root.path().join(name)
    }

    fn default_bytes(fx: &Fixture) -> [Vec<u8>; 2] {
        [
            fs::read(live(fx, "styles-default.json")).unwrap(),
            fs::read(live(fx, "tiers-default.json")).unwrap(),
        ]
    }

    fn assert_no_live(fx: &Fixture) {
        assert!(!live(fx, "styles.json").exists(), "styles.json created");
        assert!(!live(fx, "tiers.json").exists(), "tiers.json created");
    }

    fn edit_s(cfg: &mut ConfigState) {
        assert!(cfg.edit_style("S", StyleEdit::Font(Some(41))));
    }

    #[test]
    fn first_config_apply_from_defaults_creates_live_and_keeps_defaults() {
        let fx = Fixture::with_defaults();
        let defaults = default_bytes(&fx);
        let mut cfg = fx.config();
        let mut lf = fx.loaded();
        assert_no_live(&fx);
        edit_s(&mut cfg);
        let p = prepare(
            fx.root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Refresh)),
            false,
        )
        .unwrap();
        assert_no_live(&fx);
        let done = commit(p, Some(&mut cfg), Some(&mut lf)).unwrap();
        assert!(done.styles_written && !done.tiers_written);
        let written = fs::read(live(&fx, "styles.json")).unwrap();
        let set: crate::models::config::StyleSet = serde_json::from_slice(&written).unwrap();
        assert_eq!(set.get("S").unwrap().font, Some(41));
        assert!(
            !live(&fx, "tiers.json").exists(),
            "unedited tiers not created"
        );
        assert_eq!(default_bytes(&fx), defaults, "defaults never written");
        assert_eq!(cfg.live_baselines(), (Some(&written[..]), None));

        // The next edit guards against the file just created.
        assert!(cfg.edit_style("S", StyleEdit::Font(Some(40))));
        let p = prepare(fx.root.path(), Some(&cfg), None, false).unwrap();
        commit(p, Some(&mut cfg), None).unwrap();
        assert_eq!(default_bytes(&fx), defaults);
    }

    #[test]
    fn unedited_config_from_defaults_writes_nothing() {
        let fx = Fixture::with_defaults();
        let defaults = default_bytes(&fx);
        let mut cfg = fx.config();
        let filter_before = fs::read(&fx.filter).unwrap();
        let p = prepare(fx.root.path(), Some(&cfg), None, false).unwrap();
        let done = commit(p, Some(&mut cfg), None).unwrap();
        assert!(!done.styles_written && !done.tiers_written);
        assert_no_live(&fx);
        assert_eq!(default_bytes(&fx), defaults);
        assert_eq!(fs::read(&fx.filter).unwrap(), filter_before);
    }

    #[test]
    fn guard_live_absent_and_still_absent_is_no_conflict() {
        let fx = Fixture::with_defaults();
        let mut cfg = fx.config();
        edit_s(&mut cfg);
        cfg.set_tier_text("S", "35");
        let p = prepare(fx.root.path(), Some(&cfg), None, false).unwrap();
        let done = commit(p, Some(&mut cfg), None).unwrap();
        assert!(done.styles_written && done.tiers_written);
        assert!(live(&fx, "styles.json").exists() && live(&fx, "tiers.json").exists());
    }

    #[test]
    fn guard_live_created_since_load_is_a_conflict_and_overwrite_writes() {
        let fx = Fixture::with_defaults();
        let defaults = default_bytes(&fx);
        let mut cfg = fx.config();
        edit_s(&mut cfg);
        // Someone creates styles.json between load and Apply.
        let outside = b"{ \"outside\": true }".to_vec();
        fs::write(live(&fx, "styles.json"), &outside).unwrap();
        let r = prepare(fx.root.path(), Some(&cfg), None, false);
        assert_eq!(
            r.err(),
            Some(ApplyAllError::ChangedOnDisk(vec![DiskFile::Styles]))
        );
        assert_eq!(fs::read(live(&fx, "styles.json")).unwrap(), outside);

        let p = prepare(fx.root.path(), Some(&cfg), None, true).unwrap();
        let done = commit(p, Some(&mut cfg), None).unwrap();
        assert!(done.styles_written);
        let written = fs::read(live(&fx, "styles.json")).unwrap();
        assert_ne!(written, outside);
        assert_eq!(cfg.live_baselines().0, Some(&written[..]));
        assert!(!live(&fx, "tiers.json").exists());
        assert_eq!(default_bytes(&fx), defaults);
    }

    #[test]
    fn guard_live_deleted_since_load_is_a_conflict() {
        let fx = Fixture::with_defaults();
        fs::copy(live(&fx, "styles-default.json"), live(&fx, "styles.json")).unwrap();
        let mut cfg = fx.config();
        assert!(cfg.live_baselines().0.is_some());
        edit_s(&mut cfg);
        fs::remove_file(live(&fx, "styles.json")).unwrap();
        let r = prepare(fx.root.path(), Some(&cfg), None, false);
        assert_eq!(
            r.err(),
            Some(ApplyAllError::ChangedOnDisk(vec![DiskFile::Styles]))
        );
        assert!(
            !live(&fx, "styles.json").exists(),
            "a refusal writes nothing"
        );
    }

    // -- the show / hide hotkey as the fourth target ----------------------------------------------

    use crate::overlay::chord::{ChordKey, DEFAULT};

    const CTRL_ALT_K: Chord = Chord {
        ctrl: true,
        shift: false,
        alt: true,
        key: ChordKey::Letter(b'K'),
    };

    const CTRL_ALT_P: Chord = Chord {
        ctrl: true,
        shift: false,
        alt: true,
        key: ChordKey::Letter(b'P'),
    };

    fn settings_file(root: &Path) -> PathBuf {
        settings::path(root)
    }

    #[test]
    fn hotkey_edit_creates_the_folder_and_writes_ff_settings() {
        let parent = tempfile::tempdir().unwrap();
        let root = parent.path().join("FerrisFilter");
        let mut cfg = ConfigState::load(&root).unwrap();
        cfg.set_hotkey(CTRL_ALT_K, Some(DEFAULT));
        let p = prepare(&root, Some(&cfg), None, false).unwrap();
        assert_eq!(p.hotkey(), Some(CTRL_ALT_K));
        let done = commit(p, Some(&mut cfg), None).unwrap();
        assert_eq!(done.hotkey_saved, Some(CTRL_ALT_K));
        assert!(!done.styles_written && !done.tiers_written);
        assert_eq!(
            fs::read(settings_file(&root)).unwrap(),
            b"{\n  \"hotkey\": \"Ctrl+Alt+K\"\n}\n".to_vec()
        );
        assert_eq!(cfg.hotkey_pending(), None);
        assert!(!cfg.is_dirty());
        assert_eq!(file_names(&root), ["ff-settings.json"]);
    }

    #[test]
    fn hotkey_with_identical_bytes_counts_as_saved() {
        let fx = Fixture::new();
        let path = settings_file(fx.root.path());
        let text = b"{\n  \"hotkey\": \"Ctrl+Alt+K\"\n}\n".to_vec();
        fs::write(&path, &text).unwrap();
        let mut cfg = fx.config();
        cfg.set_hotkey(CTRL_ALT_K, Some(DEFAULT));
        let p = prepare(fx.root.path(), Some(&cfg), None, false).unwrap();
        let done = commit(p, Some(&mut cfg), None).unwrap();
        assert_eq!(done.hotkey_saved, Some(CTRL_ALT_K));
        assert_eq!(fs::read(&path).unwrap(), text);
        assert_eq!(cfg.hotkey_pending(), None);
    }

    #[test]
    fn hotkey_keeps_every_other_settings_key() {
        let fx = Fixture::new();
        let path = settings_file(fx.root.path());
        fs::write(
            &path,
            r#"{"filter":"a.filter","collapsed_sections":{"a.filter":{"X":true}},"future":[1,2]}"#,
        )
        .unwrap();
        let mut cfg = fx.config();
        let mut lf = fx.loaded();
        cfg.set_hotkey(CTRL_ALT_K, Some(DEFAULT));
        let p = prepare(
            fx.root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Keep)),
            false,
        )
        .unwrap();
        let done = commit(p, Some(&mut cfg), Some(&mut lf)).unwrap();
        assert_eq!(done.hotkey_saved, Some(CTRL_ALT_K));
        let v: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(v["hotkey"], "Ctrl+Alt+K");
        assert_eq!(v["filter"], "a.filter");
        assert_eq!(v["collapsed_sections"]["a.filter"]["X"], true);
        assert_eq!(v["future"], serde_json::json!([1, 2]));
    }

    #[test]
    fn a_pick_edit_writes_only_pick_hotkey_and_keeps_other_keys() {
        use crate::overlay::chord::PICK_DEFAULT;
        let fx = Fixture::new();
        let path = settings_file(fx.root.path());
        fs::write(&path, br#"{"league":"X"}"#).unwrap();
        let mut cfg = fx.config();
        cfg.set_pick_hotkey(CTRL_ALT_P, Some(PICK_DEFAULT));
        let p = prepare(fx.root.path(), Some(&cfg), None, false).unwrap();
        assert_eq!(p.pick_hotkey(), Some(CTRL_ALT_P));
        assert_eq!(p.hotkey(), None);
        let done = commit(p, Some(&mut cfg), None).unwrap();
        assert_eq!(done.pick_saved, Some(CTRL_ALT_P));
        assert_eq!(done.hotkey_saved, None);
        let v: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(v["pick_hotkey"], "Ctrl+Alt+P");
        assert_eq!(v["league"], "X");
        assert!(v.get("hotkey").is_none());
        assert_eq!(cfg.pick_hotkey_pending(), None);
    }

    #[test]
    fn a_pending_chord_equal_to_the_other_keys_stale_text_also_writes_the_other_key() {
        use crate::overlay::chord::PICK_DEFAULT;
        // The saved hotkey Ctrl+Alt+K was in use at start-up, so show / hide runs on the default;
        // the pick row takes Ctrl+Alt+K. The stale hotkey text is replaced with the shown chord.
        let fx = Fixture::new();
        let path = settings_file(fx.root.path());
        fs::write(&path, br#"{"hotkey":"Ctrl+Alt+K","league":"X"}"#).unwrap();
        let mut cfg = fx.config();
        cfg.set_pick_hotkey(CTRL_ALT_K, Some(PICK_DEFAULT));
        let mut p = prepare(fx.root.path(), Some(&cfg), None, false).unwrap();
        p.keep_saved_chords_apart(Some(DEFAULT), Some(PICK_DEFAULT));
        assert_eq!(p.hotkey(), None, "only the pick chord is registered anew");
        commit(p, Some(&mut cfg), None).unwrap();
        let bytes = fs::read(&path).unwrap();
        assert_eq!(
            settings::saved_chords(&bytes),
            (Some(DEFAULT), Some(CTRL_ALT_K))
        );
        let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(v["league"], "X");

        // The mirror: a stale saved pick chord equal to the pending show / hide chord.
        let fx = Fixture::new();
        let path = settings_file(fx.root.path());
        fs::write(&path, br#"{"pick_hotkey":"Ctrl+Alt+K"}"#).unwrap();
        let mut cfg = fx.config();
        cfg.set_hotkey(CTRL_ALT_K, Some(DEFAULT));
        let mut p = prepare(fx.root.path(), Some(&cfg), None, false).unwrap();
        p.keep_saved_chords_apart(Some(DEFAULT), Some(PICK_DEFAULT));
        commit(p, Some(&mut cfg), None).unwrap();
        assert_eq!(
            settings::saved_chords(&fs::read(&path).unwrap()),
            (Some(CTRL_ALT_K), Some(PICK_DEFAULT))
        );

        // No collision: the other key is left as it was.
        let fx = Fixture::new();
        let path = settings_file(fx.root.path());
        fs::write(&path, br#"{"hotkey":"Ctrl+Alt+K"}"#).unwrap();
        let mut cfg = fx.config();
        cfg.set_pick_hotkey(CTRL_ALT_P, Some(PICK_DEFAULT));
        let mut p = prepare(fx.root.path(), Some(&cfg), None, false).unwrap();
        p.keep_saved_chords_apart(Some(DEFAULT), Some(PICK_DEFAULT));
        commit(p, Some(&mut cfg), None).unwrap();
        assert_eq!(
            settings::saved_chords(&fs::read(&path).unwrap()),
            (Some(CTRL_ALT_K), Some(CTRL_ALT_P))
        );
    }

    #[test]
    fn both_chord_edits_are_one_write() {
        use crate::overlay::chord::PICK_DEFAULT;
        let fx = Fixture::new();
        let mut cfg = fx.config();
        cfg.set_hotkey(CTRL_ALT_K, Some(DEFAULT));
        cfg.set_pick_hotkey(CTRL_ALT_P, Some(PICK_DEFAULT));
        let p = prepare(fx.root.path(), Some(&cfg), None, false).unwrap();
        let done = commit(p, Some(&mut cfg), None).unwrap();
        assert_eq!(done.hotkey_saved, Some(CTRL_ALT_K));
        assert_eq!(done.pick_saved, Some(CTRL_ALT_P));
        let v: serde_json::Value =
            serde_json::from_slice(&fs::read(settings_file(fx.root.path())).unwrap()).unwrap();
        assert_eq!(v["hotkey"], "Ctrl+Alt+K");
        assert_eq!(v["pick_hotkey"], "Ctrl+Alt+P");
        assert!(!cfg.chords_dirty());
    }

    #[test]
    fn an_unusable_settings_file_refuses_a_pick_apply() {
        use crate::overlay::chord::PICK_DEFAULT;
        for bad in [&b"{not json"[..], &b"[1]"[..]] {
            let fx = Fixture::new();
            let path = settings_file(fx.root.path());
            fs::write(&path, bad).unwrap();
            let mut cfg = fx.config();
            cfg.set_pick_hotkey(CTRL_ALT_P, Some(PICK_DEFAULT));
            let r = prepare(fx.root.path(), Some(&cfg), None, false);
            assert_eq!(
                r.err(),
                Some(ApplyAllError::Invalid(SETTINGS_UNUSABLE.to_string()))
            );
            assert_eq!(fs::read(&path).unwrap(), bad);
            assert!(cfg.pick_hotkey_dirty());
        }
    }

    #[test]
    fn an_unusable_settings_file_refuses_a_hotkey_apply() {
        for bad in [&b"{not json"[..], &b"[1]"[..]] {
            let fx = Fixture::new();
            let path = settings_file(fx.root.path());
            fs::write(&path, bad).unwrap();
            let mut cfg = fx.config();
            assert!(cfg.edit_style("S", StyleEdit::Font(Some(12))));
            cfg.set_hotkey(CTRL_ALT_K, Some(DEFAULT));
            let before = fx.bytes();
            let r = prepare(fx.root.path(), Some(&cfg), None, false);
            assert_eq!(
                r.err(),
                Some(ApplyAllError::Invalid(
                    "ff-settings.json could not be read, so the hotkey cannot be saved; nothing was applied. Fix or delete the file, then Reload.".to_string()
                ))
            );
            assert_eq!(fs::read(&path).unwrap(), bad);
            assert_eq!(fx.bytes(), before);
            assert!(cfg.hotkey_dirty());
        }
    }

    #[test]
    fn no_hotkey_edit_leaves_ff_settings_alone() {
        let fx = Fixture::new();
        let mut cfg = fx.config();
        cfg.set_tier_text("S", "35");
        let p = prepare(fx.root.path(), Some(&cfg), None, false).unwrap();
        assert_eq!(p.hotkey(), None);
        let done = commit(p, Some(&mut cfg), None).unwrap();
        assert_eq!(done.hotkey_saved, None);
        assert!(!settings_file(fx.root.path()).exists());
    }

    #[test]
    fn a_failed_write_keeps_ff_settings_and_the_pending_hotkey() {
        let fx = Fixture::new();
        let path = settings_file(fx.root.path());
        fs::write(&path, br#"{"filter":"dynamic.filter"}"#).unwrap();
        let settings_before = fs::read(&path).unwrap();
        let mut cfg = fx.config();
        let mut lf = fx.loaded();
        assert!(cfg.edit_style("S", StyleEdit::Font(Some(12))));
        cfg.set_hotkey(CTRL_ALT_K, Some(DEFAULT));
        let before = fx.bytes();
        let p = prepare(
            fx.root.path(),
            Some(&cfg),
            Some(input(&lf, EconomyPlan::Refresh)),
            false,
        )
        .unwrap();
        let mut calls = 0;
        let r = commit_with(p, Some(&mut cfg), Some(&mut lf), |targets, before| {
            // styles, filter, settings (tiers unchanged).
            assert_eq!(targets.len(), 3);
            assert_eq!(targets[2].path, path.as_path());
            safe_write::write_all_or_none_with_hook(
                targets,
                |file, target| {
                    calls += 1;
                    if calls == 3 {
                        Err(tempfile::PersistError {
                            error: io::Error::from_raw_os_error(2),
                            file,
                        })
                    } else {
                        file.persist(target)
                    }
                },
                |_| {},
                before,
            )
        });
        assert!(matches!(r, Err(ApplyAllError::Write(_))), "{r:?}");
        assert_eq!(fs::read(&path).unwrap(), settings_before);
        assert_eq!(fx.bytes(), before);
        assert_eq!(cfg.hotkey_pending(), Some(CTRL_ALT_K));
    }
}

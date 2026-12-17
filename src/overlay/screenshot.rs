//! Debug-only screenshot mode for `ff`: `ff --screenshot <png> [--tab t] [--popup p] [--status s]
//! [--filter f] [--expand n] [--expand-economy n] [--search text] [--rename-section n] [--expand-style name]
//! [--picker text|border|background|rule] [--dropdown sound] [--tier-text TIER=TEXT] [--stage-economy add|remove]
//! [--leagues <names>|none|loading] [--league <name>] [--price-source live|fallback]
//! [--update-state idle|checking|downloading|ready:<ver>:<YYYY-MM-DD>] [--hotkey <chord>]
//! [--capture-hotkey] [--icon-gallery] [--pick-hotkey <chord>] [--capture-pick-hotkey]
//! [--pick-item <file> [--pick-new-rule] [--pick-stage LINE=N]... [--pick-style <name>]
//! [--pick-name <text>] [--pick-error <text>]] [--toast]` renders the
//! shell once, saves the frame as a PNG and exits. `--toast` saves the start-up toast's composed
//! plate instead (no window opens), with the show / hide chord `--hotkey` saves.
//!
//! The whole module is compiled out of release builds. The mode skips the single-instance guard,
//! the hotkey and the tray, never applies, reloads or syncs, and refuses to run unless
//! `FERRISFILTER_HOME` and `FERRISFILTER_GAME_DIR` are both set and live under the
//! system temp directory, which must itself have a `Temp`/`tmp` component (`TMP`/`TEMP` are
//! environment variables too) -- so it can never read or write the real game folder or the user's
//! live `styles.json` / `tiers.json` / `prices.json`. `--filter` is staged under the filter name
//! the temp home selects and never overwrites a file in a game folder this mode did not create.

use std::path::{Path, PathBuf};

use super::shell::ShellTab;
use crate::picker::entries::EntryId;

/// The popups `--popup` can open.
pub(crate) const POPUPS: [&str; 10] = [
    "changed",
    "switch",
    "quit",
    "delete-rule",
    "delete-style",
    "remove-economy",
    "reset-styles",
    "reset-tiers",
    "discard-config",
    "discard-rules",
];

/// The colour pickers `--picker` can open (the `colour_popup` tags).
pub(crate) const PICKERS: [&str; 4] = ["text", "border", "background", "rule"];

/// The dropdowns `--dropdown` can open: `sound` is the first drawn style editor's Alert sound
/// list (expand a style or a Custom rule too).
pub(crate) const DROPDOWNS: [&str; 1] = ["sound"];

/// The price sources `--price-source` accepts.
pub(crate) const PRICE_SOURCES: [&str; 2] = ["live", "fallback"];

/// The league list `--leagues` injects (the list is never fetched in screenshot mode).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ShotLeagues {
    List(Vec<String>),
    Failed,
    Loading,
}

/// Fake poe.ninja leagues for the given names. The slug is the lower-case name without spaces;
/// a name starting with `HC ` or equal to `Hardcore` is hardcore. `indexed` is always false.
pub(crate) fn fake_leagues(names: &[String]) -> Vec<crate::sync::models::EconomyLeague> {
    names
        .iter()
        .map(|n| crate::sync::models::EconomyLeague {
            name: n.clone(),
            url: n.to_lowercase().replace(' ', ""),
            hardcore: n == "Hardcore" || n.starts_with("HC "),
            indexed: false,
        })
        .collect()
}

/// The parsed command line of the screenshot mode.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ShotArgs {
    /// Where the PNG goes.
    pub png: PathBuf,
    /// The tab to show.
    pub tab: ShellTab,
    /// A popup to open before the first frame (one of [`POPUPS`]).
    pub popup: Option<String>,
    /// A status line text to show in place of the computed one (to see truncation).
    pub status: Option<String>,
    /// A filter file copied into the temp game folder as `dynamic.filter` before the app starts.
    pub filter: Option<PathBuf>,
    /// Expand the n-th rule (1-based) of the RULES tab.
    pub expand: Option<usize>,
    /// Open the economy section and expand its n-th rule (1-based), shown read-only.
    pub expand_economy: Option<usize>,
    /// Stage the economy section add or remove (`add` or `remove`) before the first frame, as the
    /// Economy tab button does; nothing is written.
    pub stage_economy: Option<String>,
    /// Text for the RULES search box.
    pub search: Option<String>,
    /// Open the n-th user section header (1-based, economy skipped) in rename mode.
    pub rename_section: Option<usize>,
    /// Expand this style in the CONFIG tab's Styles tables.
    pub expand_style: Option<String>,
    /// Inject a rule drag on the n-th user rule (1-based) with the pointer on boundary `slot` of
    /// the list entries; painted only, never committed.
    pub drag: Option<(usize, usize)>,
    /// Inject a style drag on this custom style with the pointer on gap `gap` of the custom rows.
    pub drag_style: Option<(String, usize)>,
    /// Open the colour picker with this tag (one of [`PICKERS`]).
    pub picker: Option<String>,
    /// Open this dropdown (one of [`DROPDOWNS`]).
    pub dropdown: Option<String>,
    /// Seed this tier cutoff text on ECONOMY, e.g. `S=abc`, to show the inline validation.
    pub tier_text: Option<(String, String)>,
    /// Inject this league list instead of fetching one.
    pub leagues: Option<ShotLeagues>,
    /// Save this league as the chosen one (temp root only).
    pub league: Option<String>,
    /// Save this price source (`live` or `fallback`) as the chosen one.
    pub price_source: Option<String>,
    /// The About tab's update button state (`idle`, `checking`, `downloading` or
    /// `ready:<ver>:<YYYY-MM-DD>`); injected, no worker runs and nothing can be installed.
    pub update_state: Option<String>,
    /// Save this raw text as `hotkey` in the temp home's `ff-settings.json` before start-up, so
    /// the Config tab shows that chord (or, when it is not usable, the fallback and its warning).
    pub hotkey: Option<String>,
    /// Open the Config tab with the Show / hide overlay button capturing.
    pub capture_hotkey: bool,
    /// Draw the item icon gallery (real icons next to the fallback) instead of the tab body.
    pub icon_gallery: bool,
    /// Save this raw text as `pick_hotkey`, like `hotkey`.
    pub pick_hotkey: Option<String>,
    /// Open the Config tab with the Pick item button capturing (not with `--capture-hotkey`).
    pub capture_pick_hotkey: bool,
    /// Pick this copied-item text file: the inspect view (a panel over the shell).
    pub pick_item: Option<PathBuf>,
    /// Press New rule: the new-rule view (implied by the other `--pick-*` flags).
    pub pick_new_rule: bool,
    /// Click this picker line `n` times after the picker opens (repeatable).
    pub pick_stage: Vec<(PickTarget, usize)>,
    /// Pick this style in the picker.
    pub pick_style: Option<String>,
    /// Type this name in the picker.
    pub pick_name: Option<String>,
    /// Show this `Not applied:`-style line in the picker.
    pub pick_error: Option<String>,
    /// Save the start-up toast's plate instead of a frame of the shell.
    pub toast: bool,
}

/// What one `--pick-stage` click lands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PickTarget {
    /// A line (a cycle's next stage, a slider's toggle).
    Entry(EntryId),
    /// The Rarity operator.
    RarityOp,
    /// The Rarity value.
    Rarity,
}

/// The line names `--pick-stage` accepts: the `EntryId` variants lower-cased, plus `rarityop`
/// and `rarity`.
fn target_from_arg(name: &str) -> Option<PickTarget> {
    Some(PickTarget::Entry(match name {
        "base" => EntryId::Base,
        "quality" => EntryId::Quality,
        "sockets" => EntryId::Sockets,
        "stacksize" => EntryId::StackSize,
        "unidentifiedtier" => EntryId::UnidentifiedTier,
        "waystonetier" => EntryId::WaystoneTier,
        "corrupted" => EntryId::Corrupted,
        "defences" => EntryId::Defences,
        "rarityop" => return Some(PickTarget::RarityOp),
        "rarity" => return Some(PickTarget::Rarity),
        _ => return None,
    }))
}

/// Parses the arguments after the program name. `Ok(None)` when `--screenshot` is absent: a
/// normal launch, which ignores its arguments like a release `ff` does (review WR-08). With
/// `--screenshot`, an unknown flag or a missing value is an `Err`.
pub(crate) fn parse(args: impl Iterator<Item = String>) -> Result<Option<ShotArgs>, String> {
    let args: Vec<String> = args.collect();
    if !args.iter().any(|a| a == "--screenshot") {
        return Ok(None);
    }
    let mut png = None;
    let mut tab = ShellTab::Rules;
    let mut popup = None;
    let mut status = None;
    let mut filter = None;
    let mut expand = None;
    let mut expand_economy = None;
    let mut stage_economy = None;
    let mut search = None;
    let mut rename_section = None;
    let mut expand_style = None;
    let mut drag = None;
    let mut drag_style = None;
    let mut picker = None;
    let mut dropdown = None;
    let mut tier_text = None;
    let mut leagues = None;
    let mut league = None;
    let mut price_source = None;
    let mut update_state = None;
    let mut hotkey = None;
    let mut capture_hotkey = false;
    let mut icon_gallery = false;
    let mut pick_hotkey = None;
    let mut capture_pick_hotkey = false;
    let mut pick_item = None;
    let mut pick_new_rule = false;
    let mut pick_stage = Vec::new();
    let mut pick_style = None;
    let mut pick_name = None;
    let mut pick_error = None;
    let mut toast = false;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--screenshot" => png = Some(PathBuf::from(value("--screenshot")?)),
            "--tab" => {
                let t = value("--tab")?;
                tab = ShellTab::from_arg(&t)
                    .ok_or_else(|| format!("unknown tab `{t}` (rules|config|economy|about)"))?;
            }
            "--popup" => {
                let p = value("--popup")?;
                if !POPUPS.contains(&p.as_str()) {
                    return Err(format!("unknown popup `{p}` ({})", POPUPS.join("|")));
                }
                popup = Some(p);
            }
            "--status" => status = Some(value("--status")?),
            "--filter" => filter = Some(PathBuf::from(value("--filter")?)),
            "--expand" => {
                let n = value("--expand")?;
                expand = match n.parse::<usize>() {
                    Ok(v) if v >= 1 => Some(v),
                    _ => return Err(format!("--expand needs a rule number >= 1, got `{n}`")),
                };
            }
            "--expand-economy" => {
                let n = value("--expand-economy")?;
                expand_economy = match n.parse::<usize>() {
                    Ok(v) if v >= 1 => Some(v),
                    _ => {
                        return Err(format!(
                            "--expand-economy needs a rule number >= 1, got `{n}`"
                        ));
                    }
                };
            }
            "--stage-economy" => {
                let v = value("--stage-economy")?;
                if v != "add" && v != "remove" {
                    return Err(format!("--stage-economy needs add or remove, got `{v}`"));
                }
                stage_economy = Some(v);
            }
            "--rename-section" => {
                let n = value("--rename-section")?;
                rename_section = match n.parse::<usize>() {
                    Ok(v) if v >= 1 => Some(v),
                    _ => {
                        return Err(format!(
                            "--rename-section needs a section number >= 1, got `{n}`"
                        ));
                    }
                };
            }
            "--expand-style" => expand_style = Some(value("--expand-style")?),
            "--drag" => {
                let v = value("--drag")?;
                let bad = || format!("--drag needs <row>:<slot> (row >= 1), got `{v}`");
                let (r, s) = v.split_once(':').ok_or_else(bad)?;
                let r = r.parse::<usize>().map_err(|_| bad())?;
                let s = s.parse::<usize>().map_err(|_| bad())?;
                if r < 1 {
                    return Err(bad());
                }
                drag = Some((r, s));
            }
            "--drag-style" => {
                let v = value("--drag-style")?;
                let bad = || format!("--drag-style needs <name>:<gap>, got `{v}`");
                let (n, g) = v.rsplit_once(':').ok_or_else(bad)?;
                if n.is_empty() {
                    return Err(bad());
                }
                drag_style = Some((n.to_string(), g.parse::<usize>().map_err(|_| bad())?));
            }
            "--picker" => {
                let p = value("--picker")?;
                if !PICKERS.contains(&p.as_str()) {
                    return Err(format!("unknown picker `{p}` ({})", PICKERS.join("|")));
                }
                picker = Some(p);
            }
            "--dropdown" => {
                let d = value("--dropdown")?;
                if !DROPDOWNS.contains(&d.as_str()) {
                    return Err(format!("unknown dropdown `{d}` ({})", DROPDOWNS.join("|")));
                }
                dropdown = Some(d);
            }
            "--tier-text" => {
                let t = value("--tier-text")?;
                tier_text = match t.split_once('=') {
                    Some((tier, text)) if !tier.is_empty() => {
                        Some((tier.to_string(), text.to_string()))
                    }
                    _ => return Err(format!("--tier-text needs TIER=TEXT, got `{t}`")),
                };
            }
            "--leagues" => {
                let v = value("--leagues")?;
                leagues = Some(match v.trim() {
                    "none" => ShotLeagues::Failed,
                    "loading" => ShotLeagues::Loading,
                    t => {
                        let names: Vec<String> = t
                            .split(',')
                            .map(|n| n.trim().to_string())
                            .filter(|n| !n.is_empty())
                            .collect();
                        if names.is_empty() {
                            return Err(
                                "--leagues needs a comma-separated list, none or loading".into()
                            );
                        }
                        ShotLeagues::List(names)
                    }
                });
            }
            "--league" => {
                let v = value("--league")?;
                if v.trim().is_empty() {
                    return Err("--league needs a league name".into());
                }
                league = Some(v);
            }
            "--price-source" => {
                let v = value("--price-source")?;
                if !PRICE_SOURCES.contains(&v.as_str()) {
                    return Err(format!(
                        "unknown price source `{v}` ({})",
                        PRICE_SOURCES.join("|")
                    ));
                }
                price_source = Some(v);
            }
            "--update-state" => {
                let s = value("--update-state")?;
                let ok = match s.as_str() {
                    "idle" | "checking" | "downloading" => true,
                    _ => s.strip_prefix("ready:").is_some_and(|rest| {
                        rest.split_once(':')
                            .is_some_and(|(ver, date)| !ver.is_empty() && date.len() == 10)
                    }),
                };
                if !ok {
                    return Err(format!(
                        "unknown update state `{s}` (idle|checking|downloading|ready:<ver>:<date>)"
                    ));
                }
                update_state = Some(s);
            }
            "--search" => search = Some(value("--search")?),
            "--hotkey" => {
                let v = value("--hotkey")?;
                if v.trim().is_empty() {
                    return Err("--hotkey needs a key combination such as Ctrl+Alt+K".into());
                }
                hotkey = Some(v);
            }
            "--capture-hotkey" => capture_hotkey = true,
            "--icon-gallery" => icon_gallery = true,
            "--pick-hotkey" => {
                let v = value("--pick-hotkey")?;
                if v.trim().is_empty() {
                    return Err("--pick-hotkey needs a key combination such as Ctrl+Alt+P".into());
                }
                pick_hotkey = Some(v);
            }
            "--capture-pick-hotkey" => capture_pick_hotkey = true,
            "--pick-item" => pick_item = Some(PathBuf::from(value("--pick-item")?)),
            "--pick-new-rule" => pick_new_rule = true,
            "--pick-stage" => {
                let v = value("--pick-stage")?;
                let bad = || format!("--pick-stage needs LINE=N (e.g. base=2), got `{v}`");
                let (name, n) = v.split_once('=').ok_or_else(bad)?;
                let id = target_from_arg(name).ok_or_else(bad)?;
                pick_stage.push((id, n.parse::<usize>().map_err(|_| bad())?));
            }
            "--pick-style" => pick_style = Some(value("--pick-style")?),
            "--pick-name" => pick_name = Some(value("--pick-name")?),
            "--pick-error" => pick_error = Some(value("--pick-error")?),
            "--toast" => toast = true,
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    if capture_hotkey && capture_pick_hotkey {
        return Err("--capture-hotkey and --capture-pick-hotkey cannot be used together".into());
    }
    if pick_item.is_none() {
        for (flag, set) in [
            ("--pick-new-rule", pick_new_rule),
            ("--pick-stage", !pick_stage.is_empty()),
            ("--pick-style", pick_style.is_some()),
            ("--pick-name", pick_name.is_some()),
            ("--pick-error", pick_error.is_some()),
        ] {
            if set {
                return Err(format!("{flag} needs --pick-item"));
            }
        }
    }
    // Every picker-line flag edits the new-rule view, so it implies New rule.
    let pick_new_rule = pick_new_rule
        || !pick_stage.is_empty()
        || pick_style.is_some()
        || pick_name.is_some()
        || pick_error.is_some();
    Ok(png.map(|png| ShotArgs {
        png,
        tab,
        popup,
        status,
        filter,
        expand,
        expand_economy,
        stage_economy,
        search,
        rename_section,
        expand_style,
        drag,
        drag_style,
        picker,
        dropdown,
        tier_text,
        leagues,
        league,
        price_source,
        update_state,
        hotkey,
        capture_hotkey,
        icon_gallery,
        pick_hotkey,
        capture_pick_hotkey,
        pick_item,
        pick_new_rule,
        pick_stage,
        pick_style,
        pick_name,
        pick_error,
        toast,
    }))
}

/// Saves `--hotkey` / `--pick-hotkey` into the temp home's `ff-settings.json` (call only after
/// [`guard_env`] succeeded), so the normal load path reads them.
pub(crate) fn seed_chords(root: &Result<PathBuf, String>, shot: &ShotArgs) {
    if shot.hotkey.is_none() && shot.pick_hotkey.is_none() {
        return;
    }
    let Ok(dir) = root else {
        return;
    };
    let path = crate::settings::path(dir);
    let existing = std::fs::read(&path).ok();
    match crate::settings::render_chords(
        existing.as_deref(),
        shot.hotkey.as_deref(),
        shot.pick_hotkey.as_deref(),
    ) {
        Ok(bytes) => {
            if let Err(e) = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&path, bytes))
            {
                eprintln!(
                    "ff: --hotkey / --pick-hotkey: could not write {}: {e}",
                    path.display()
                );
            }
        }
        Err(()) => eprintln!(
            "ff: --hotkey / --pick-hotkey: {} is not a JSON object; left as it is",
            path.display()
        ),
    }
}

/// `--toast`: composes the start-up toast for the chord a real launch would register (the saved
/// one, else the default) at 100 % scale and saves it as a PNG with its transparency. Call only
/// after [`guard_env`] succeeded.
pub(crate) fn save_toast(shot: &ShotArgs) -> Result<(), String> {
    let root = super::app::resolve_root();
    seed_chords(&root, shot);
    let chord = root
        .as_ref()
        .ok()
        .and_then(|dir| crate::settings::load(dir).0.saved_hotkey())
        .unwrap_or(super::chord::DEFAULT);
    let text = super::toast::content(Some(&chord.to_string()));
    let img = super::toast::compose(&text, 1.0).to_rgba_image();
    img.save_with_format(&shot.png, image::ImageFormat::Png)
        .map_err(|e| format!("cannot save {}: {e}", shot.png.display()))
}

/// `path` made absolute even when it does not exist yet: the nearest existing ancestor is
/// canonicalised and the rest appended.
fn canonical_lossy(path: &Path) -> PathBuf {
    let mut rest = Vec::new();
    let mut cur = path.to_path_buf();
    loop {
        if let Ok(real) = std::fs::canonicalize(&cur) {
            return rest.iter().rev().fold(real, |acc, part| acc.join(part));
        }
        match (cur.file_name().map(|n| n.to_owned()), cur.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                cur = parent.to_path_buf();
            }
            _ => return path.to_path_buf(),
        }
    }
}

/// Whether `temp` looks like a real temp folder: one of its components is named `Temp` or
/// `tmp` (any case). `std::env::temp_dir()` comes from the same kind of environment variable
/// (`TMP`/`TEMP`) the guard distrusts, so `TEMP=C:\Users\me` or `TEMP=C:\` must not make the
/// real profile, and with it the real game folder, count as "under temp" (review WR-07).
pub(crate) fn temp_looks_real(temp: &Path) -> bool {
    temp.components().any(|c| match c {
        std::path::Component::Normal(name) => name
            .to_str()
            .is_some_and(|n| n.eq_ignore_ascii_case("temp") || n.eq_ignore_ascii_case("tmp")),
        _ => false,
    })
}

/// Pure core of [`guard_env`]: every path must lie under `temp`, which must itself look like a
/// temp folder ([`temp_looks_real`]).
pub(crate) fn paths_under_temp(home: &Path, game_dir: &Path, temp: &Path) -> Result<(), String> {
    let temp = canonical_lossy(temp);
    if !temp_looks_real(&temp) {
        return Err(format!(
            "screenshot mode refuses to run: the temp folder ({}) has no Temp or tmp component; \
             check TMP/TEMP",
            temp.display()
        ));
    }
    for (name, path) in [
        ("FERRISFILTER_HOME", home),
        ("FERRISFILTER_GAME_DIR", game_dir),
    ] {
        // A `..` could climb out of temp after the check; refuse such paths outright.
        let climbs = path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir));
        if climbs || !canonical_lossy(path).starts_with(&temp) {
            return Err(format!(
                "screenshot mode refuses to run: {name} ({}) is not under the temp folder ({})",
                path.display(),
                temp.display()
            ));
        }
    }
    Ok(())
}

/// Requires `FERRISFILTER_HOME` and `FERRISFILTER_GAME_DIR` to be set and under the system temp
/// folder.
pub(crate) fn guard_env() -> Result<(), String> {
    let home = std::env::var_os(crate::locations::HOME_ENV)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| {
            "screenshot mode needs FERRISFILTER_HOME set to a temp folder".to_string()
        })?;
    let game_dir = game_dir()?;
    paths_under_temp(Path::new(&home), &game_dir, &std::env::temp_dir())
}

/// The game folder screenshot mode stages into: `FERRISFILTER_GAME_DIR`, verbatim. There is no
/// fallback to the real default folder.
fn game_dir() -> Result<PathBuf, String> {
    std::env::var_os(crate::locations::GAME_DIR_ENV)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| {
            "screenshot mode needs FERRISFILTER_GAME_DIR set to a temp folder".to_string()
        })
}

/// The marker file the screenshot mode leaves in a game folder it created, so later runs may
/// overwrite the filter they staged there.
const STAGED_MARKER: &str = ".ff-screenshot-staged";

/// Copies `--filter` into the temp game folder under the filter name the temp home's
/// `ff-settings.json` selects (default `dynamic.filter`), which is the file the app then loads.
/// Call only after [`guard_env`] succeeded.
pub(crate) fn stage_filter(args: &ShotArgs) -> Result<(), String> {
    let Some(src) = &args.filter else {
        return Ok(());
    };
    let home = std::env::var_os(crate::locations::HOME_ENV)
        .ok_or_else(|| "screenshot mode needs FERRISFILTER_HOME set".to_string())?;
    let (settings, _) = crate::settings::load(Path::new(&home));
    stage_into(src, &game_dir()?, settings.filter_name())
}

/// Copies `src` to `dir/name`. A game folder this mode did not create (no [`STAGED_MARKER`])
/// never has an existing file overwritten (review WR-07).
fn stage_into(src: &Path, dir: &Path, name: &str) -> Result<(), String> {
    let marker = dir.join(STAGED_MARKER);
    if !dir.exists() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        std::fs::write(&marker, b"")
            .map_err(|e| format!("cannot write {}: {e}", marker.display()))?;
    }
    let dest = dir.join(name);
    if dest.exists() && !marker.exists() {
        return Err(format!(
            "screenshot mode refuses to overwrite {}: its folder was not created by screenshot mode",
            dest.display()
        ));
    }
    std::fs::copy(src, &dest)
        .map(|_| ())
        .map_err(|e| format!("cannot copy {} to {}: {e}", src.display(), dest.display()))
}

/// Saves a captured frame as a PNG.
pub(crate) fn save_png(image: &egui::ColorImage, path: &Path) -> Result<(), String> {
    let [w, h] = image.size;
    let mut buf = Vec::with_capacity(w * h * 4);
    for c in &image.pixels {
        buf.extend_from_slice(&c.to_srgba_unmultiplied());
    }
    image::RgbaImage::from_raw(w as u32, h as u32, buf)
        .ok_or_else(|| "the screenshot had an unexpected size".to_string())?
        .save(path)
        .map_err(|e| format!("cannot save {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(args: &[&str]) -> Result<Option<ShotArgs>, String> {
        parse(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn pick_flags_parse() {
        let a = p(&[
            "--screenshot",
            "a.png",
            "--pick-item",
            "x.txt",
            "--pick-stage",
            "base=2",
            "--pick-stage",
            "corrupted=1",
            "--pick-stage",
            "rarityop=3",
            "--pick-stage",
            "rarity=1",
            "--pick-style",
            "hidden",
            "--pick-name",
            "My rule",
            "--pick-error",
            "the filter changed on disk",
        ])
        .unwrap()
        .unwrap();
        assert_eq!(a.pick_item, Some(PathBuf::from("x.txt")));
        assert_eq!(
            a.pick_stage,
            vec![
                (PickTarget::Entry(EntryId::Base), 2),
                (PickTarget::Entry(EntryId::Corrupted), 1),
                (PickTarget::RarityOp, 3),
                (PickTarget::Rarity, 1)
            ]
        );
        assert_eq!(a.pick_style.as_deref(), Some("hidden"));
        assert_eq!(a.pick_name.as_deref(), Some("My rule"));
        assert_eq!(a.pick_error.as_deref(), Some("the filter changed on disk"));
        assert!(a.pick_new_rule, "the line flags imply New rule");
        let a = p(&["--screenshot", "a.png", "--pick-item", "x.txt"])
            .unwrap()
            .unwrap();
        assert!(!a.pick_new_rule, "a bare pick is the inspect view");
        let a = p(&[
            "--screenshot",
            "a.png",
            "--pick-item",
            "x.txt",
            "--pick-new-rule",
        ])
        .unwrap()
        .unwrap();
        assert!(a.pick_new_rule);
        let a = p(&["--screenshot", "a.png", "--picker", "text"])
            .unwrap()
            .unwrap();
        assert_eq!(a.picker.as_deref(), Some("text"));
        assert!(a.pick_item.is_none());
    }

    #[test]
    fn pick_flag_errors() {
        let base = ["--screenshot", "a.png", "--pick-item", "x.txt"];
        for bad in ["bogus=1", "base", "base=x", "itemlevel=1"] {
            let mut v = base.to_vec();
            v.extend(["--pick-stage", bad]);
            let e = p(&v).unwrap_err();
            assert!(e.contains("--pick-stage"), "{e}");
        }
        let e = p(&["--screenshot", "a.png", "--pick-new-rule"]).unwrap_err();
        assert!(e.contains("--pick-new-rule"), "{e}");
        for flag in [
            "--pick-item",
            "--pick-stage",
            "--pick-style",
            "--pick-name",
            "--pick-error",
        ] {
            let e = p(&["--screenshot", "a.png", flag]).unwrap_err();
            assert!(e.contains(flag), "{e}");
        }
        for (flag, val) in [
            ("--pick-stage", "base=1"),
            ("--pick-style", "S"),
            ("--pick-name", "n"),
            ("--pick-error", "e"),
        ] {
            assert_eq!(
                p(&["--screenshot", "a.png", flag, val]),
                Err(format!("{flag} needs --pick-item"))
            );
        }
    }

    #[test]
    fn no_screenshot_flag_is_a_normal_launch() {
        assert_eq!(p(&[]), Ok(None));
        // Other arguments (a shortcut, a launcher) do not stop a normal launch.
        assert_eq!(p(&["--nope"]), Ok(None));
        assert_eq!(p(&["foo", "--tab", "x"]), Ok(None));
    }

    #[test]
    fn every_flag_is_read() {
        let a = p(&[
            "--screenshot",
            "out.png",
            "--tab",
            "economy",
            "--popup",
            "quit",
            "--status",
            "hello",
            "--filter",
            "f.filter",
            "--expand",
            "3",
            "--expand-economy",
            "2",
            "--stage-economy",
            "add",
            "--search",
            "ring",
            "--rename-section",
            "2",
            "--expand-style",
            "S",
            "--picker",
            "text",
        ])
        .unwrap()
        .unwrap();
        assert_eq!(a.rename_section, Some(2));
        assert_eq!(a.expand_style.as_deref(), Some("S"));
        assert_eq!(a.picker.as_deref(), Some("text"));
        assert_eq!(a.drag, None);
        let d = p(&[
            "--screenshot",
            "o.png",
            "--drag",
            "3:6",
            "--drag-style",
            "mine:0",
        ])
        .unwrap()
        .unwrap();
        assert_eq!(d.drag, Some((3, 6)));
        assert_eq!(d.drag_style, Some(("mine".to_string(), 0)));
        for bad in [
            &["--drag"][..],
            &["--drag", "x:1"],
            &["--drag", "3"],
            &["--drag", "0:1"],
            &["--drag-style", ":1"],
            &["--drag-style", "a:b"],
            &["--drag-style", "a"],
        ] {
            let mut v = vec!["--screenshot", "o.png"];
            v.extend_from_slice(bad);
            assert!(p(&v).is_err(), "{bad:?}");
        }
        assert_eq!(a.dropdown, None);
        for name in DROPDOWNS {
            let d = p(&["--screenshot", "o.png", "--dropdown", name])
                .unwrap()
                .unwrap();
            assert_eq!(d.dropdown.as_deref(), Some(name));
        }
        for slot in PICKERS {
            assert!(p(&["--screenshot", "o.png", "--picker", slot]).is_ok());
        }
        assert_eq!(a.expand, Some(3));
        assert_eq!(a.expand_economy, Some(2));
        assert_eq!(a.stage_economy.as_deref(), Some("add"));
        assert_eq!(a.search.as_deref(), Some("ring"));
        assert_eq!(a.png, PathBuf::from("out.png"));
        assert_eq!(a.tab, ShellTab::Economy);
        assert_eq!(a.popup.as_deref(), Some("quit"));
        assert_eq!(a.status.as_deref(), Some("hello"));
        assert_eq!(a.filter, Some(PathBuf::from("f.filter")));
        let b = p(&["--screenshot", "o.png"]).unwrap().unwrap();
        assert_eq!(b.tab, ShellTab::Rules);
    }

    #[test]
    fn every_popup_name_parses() {
        for name in POPUPS {
            let a = p(&["--screenshot", "o.png", "--popup", name])
                .unwrap()
                .unwrap();
            assert_eq!(a.popup.as_deref(), Some(name));
        }
        assert!(POPUPS.contains(&"discard-rules"));
    }

    #[test]
    fn bad_input_is_an_error() {
        assert!(p(&["--screenshot", "o.png", "--nope"]).is_err());
        assert!(p(&["--screenshot"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--tab", "x"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--popup", "nope"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--expand", "0"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--expand-economy", "0"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--expand-economy"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--stage-economy", "x"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--stage-economy"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--expand", "x"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--expand"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--search"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--rename-section", "0"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--rename-section", "x"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--rename-section"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--picker", "foo"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--picker"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--dropdown", "foo"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--dropdown"]).is_err());
        assert!(p(&["--screenshot", "o.png", "--expand-style"]).is_err());
        let e = p(&["--screenshot", "o.png", "--tier-text", "noequals"]).unwrap_err();
        assert!(e.contains("--tier-text needs TIER=TEXT"), "{e}");
        assert!(p(&["--screenshot", "o.png", "--tier-text", "=x"]).is_err());
    }

    #[test]
    fn league_flags_are_read() {
        let names = "Forbidden Rites, Runes of Aldur,HC Forbidden Rites,HC Runes of Aldur,Standard,Hardcore";
        let a = p(&[
            "--screenshot",
            "o.png",
            "--leagues",
            names,
            "--league",
            "Runes of Aldur",
            "--price-source",
            "fallback",
        ])
        .unwrap()
        .unwrap();
        let Some(ShotLeagues::List(l)) = &a.leagues else {
            panic!("list expected");
        };
        assert_eq!(l.len(), 6);
        assert_eq!(l[1], "Runes of Aldur");
        assert_eq!(a.league.as_deref(), Some("Runes of Aldur"));
        assert_eq!(a.price_source.as_deref(), Some("fallback"));
        let n = p(&["--screenshot", "o.png", "--leagues", "none"])
            .unwrap()
            .unwrap();
        assert_eq!(n.leagues, Some(ShotLeagues::Failed));
        let l = p(&["--screenshot", "o.png", "--leagues", "loading"])
            .unwrap()
            .unwrap();
        assert_eq!(l.leagues, Some(ShotLeagues::Loading));
        let e = p(&["--screenshot", "o.png", "--leagues", ""]).unwrap_err();
        assert!(e.contains("--leagues"), "{e}");
        assert!(p(&["--screenshot", "o.png", "--leagues", " , "]).is_err());
        let e = p(&["--screenshot", "o.png", "--price-source", "maybe"]).unwrap_err();
        assert!(e.contains("live|fallback"), "{e}");
        let live = p(&["--screenshot", "o.png", "--price-source", "live"])
            .unwrap()
            .unwrap();
        assert_eq!(live.price_source.as_deref(), Some("live"));
        let none = p(&["--screenshot", "o.png"]).unwrap().unwrap();
        assert_eq!(
            (none.leagues, none.league, none.price_source),
            (None, None, None)
        );
    }

    #[test]
    fn toast_flag_is_read() {
        let a = p(&["--screenshot", "o.png", "--toast", "--hotkey", "Ctrl+Alt+K"])
            .unwrap()
            .unwrap();
        assert!(a.toast);
        assert_eq!(a.hotkey.as_deref(), Some("Ctrl+Alt+K"));
        assert!(!p(&["--screenshot", "o.png"]).unwrap().unwrap().toast);
        assert_eq!(p(&["--toast"]), Ok(None));
    }

    #[test]
    fn icon_gallery_flag_is_read() {
        let a = p(&["--screenshot", "o.png", "--icon-gallery"])
            .unwrap()
            .unwrap();
        assert!(a.icon_gallery);
        let b = p(&["--screenshot", "o.png"]).unwrap().unwrap();
        assert!(!b.icon_gallery);
        // Without --screenshot it is a normal launch, like every other screenshot-only flag.
        assert_eq!(p(&["--icon-gallery"]), Ok(None));
    }

    #[test]
    fn hotkey_flags_are_read() {
        let a = p(&["--screenshot", "o.png", "--hotkey", "Ctrl+Alt+K"])
            .unwrap()
            .unwrap();
        assert_eq!(a.hotkey.as_deref(), Some("Ctrl+Alt+K"));
        assert!(!a.capture_hotkey);
        let c = p(&["--screenshot", "o.png", "--capture-hotkey"])
            .unwrap()
            .unwrap();
        assert!(c.capture_hotkey);
        assert_eq!(c.hotkey, None);
        // An unusable chord is still passed on: start-up shows its fallback warning.
        let z = p(&["--screenshot", "o.png", "--hotkey", "Z"])
            .unwrap()
            .unwrap();
        assert_eq!(z.hotkey.as_deref(), Some("Z"));
        let e = p(&["--screenshot", "o.png", "--hotkey"]).unwrap_err();
        assert!(e.contains("--hotkey"), "{e}");
        assert!(p(&["--screenshot", "o.png", "--hotkey", " "]).is_err());

        let k = p(&["--screenshot", "o.png", "--pick-hotkey", "Ctrl+Alt+P"])
            .unwrap()
            .unwrap();
        assert_eq!(k.pick_hotkey.as_deref(), Some("Ctrl+Alt+P"));
        assert!(!k.capture_pick_hotkey);
        let c = p(&["--screenshot", "o.png", "--capture-pick-hotkey"])
            .unwrap()
            .unwrap();
        assert!(c.capture_pick_hotkey && c.pick_hotkey.is_none());
        assert!(p(&["--screenshot", "o.png", "--pick-hotkey", " "]).is_err());
        assert!(p(&["--screenshot", "o.png", "--pick-hotkey"]).is_err());
    }

    #[test]
    fn the_two_capture_flags_conflict() {
        let e = p(&[
            "--screenshot",
            "o.png",
            "--capture-hotkey",
            "--capture-pick-hotkey",
        ])
        .unwrap_err();
        assert!(e.contains("cannot be used together"), "{e}");
    }

    #[test]
    fn fake_leagues_have_slugs_and_hardcore_flags() {
        let names: Vec<String> = [
            "Forbidden Rites",
            "HC Forbidden Rites",
            "Standard",
            "Hardcore",
            "Runes of Aldur",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let l = fake_leagues(&names);
        assert_eq!(
            (l[0].url.as_str(), l[0].hardcore),
            ("forbiddenrites", false)
        );
        assert_eq!(
            (l[1].url.as_str(), l[1].hardcore),
            ("hcforbiddenrites", true)
        );
        assert_eq!((l[2].url.as_str(), l[2].hardcore), ("standard", false));
        assert_eq!((l[3].url.as_str(), l[3].hardcore), ("hardcore", true));
        assert_eq!(l[4].url, "runesofaldur");
        assert!(l.iter().all(|x| !x.indexed));
        assert_eq!(
            crate::sync::league::default_league(&l).map(|x| x.name.clone()),
            Some("Forbidden Rites".to_string())
        );
    }

    #[test]
    fn tier_text_is_read() {
        let a = p(&["--screenshot", "o.png", "--tier-text", "S=abc"])
            .unwrap()
            .unwrap();
        assert_eq!(a.tier_text, Some(("S".into(), "abc".into())));
        let b = p(&["--screenshot", "o.png"]).unwrap().unwrap();
        assert_eq!(b.tier_text, None);
    }

    #[test]
    fn update_state_is_read_and_validated() {
        for ok in ["idle", "checking", "downloading", "ready:0.8.0:2026-11-02"] {
            let a = p(&["--screenshot", "o.png", "--update-state", ok])
                .unwrap()
                .unwrap();
            assert_eq!(a.update_state.as_deref(), Some(ok));
        }
        for bad in [
            "bogus",
            "ready:",
            "ready:0.8.0",
            "ready:0.8.0:2026",
            "ready::2026-11-02",
        ] {
            assert!(p(&["--screenshot", "o.png", "--update-state", bad]).is_err());
        }
        let b = p(&["--screenshot", "o.png"]).unwrap().unwrap();
        assert_eq!(b.update_state, None);
    }

    #[test]
    fn a_temp_folder_without_a_temp_component_is_refused() {
        assert!(temp_looks_real(Path::new("C:/Users/me/AppData/Local/Temp")));
        assert!(temp_looks_real(Path::new("/tmp")));
        assert!(temp_looks_real(Path::new(
            "C:/Users/me/AppData/Local/Temp/2"
        )));
        assert!(!temp_looks_real(Path::new("C:/Users/me")));
        assert!(!temp_looks_real(Path::new("C:/")));
        // TEMP pointed at the profile: the real game folder would otherwise pass.
        let profile = Path::new("C:/Users/me");
        let game = profile.join("Documents/My Games/Path of Exile 2");
        let err = paths_under_temp(&profile.join("ff"), &game, profile).unwrap_err();
        assert!(err.contains("TEMP"), "{err}");
    }

    #[test]
    fn staging_never_overwrites_a_file_in_a_folder_it_did_not_create() {
        let tmp = tempfile::tempdir().unwrap();
        let src = tmp.path().join("src.filter");
        std::fs::write(&src, "Show\n").unwrap();

        // A folder this mode creates is marked, and later runs may overwrite the staged file.
        let fresh = tmp.path().join("fresh");
        stage_into(&src, &fresh, "x.filter").unwrap();
        assert!(fresh.join(STAGED_MARKER).exists());
        std::fs::write(&src, "Hide\n").unwrap();
        stage_into(&src, &fresh, "x.filter").unwrap();
        assert_eq!(
            std::fs::read_to_string(fresh.join("x.filter")).unwrap(),
            "Hide\n"
        );

        // A pre-existing folder: a new file is fine, an existing one is never replaced.
        let existing = tmp.path().join("existing");
        std::fs::create_dir_all(&existing).unwrap();
        std::fs::write(existing.join("dynamic.filter"), "mine").unwrap();
        assert!(stage_into(&src, &existing, "dynamic.filter").is_err());
        assert_eq!(
            std::fs::read_to_string(existing.join("dynamic.filter")).unwrap(),
            "mine"
        );
        stage_into(&src, &existing, "other.filter").unwrap();
    }

    #[test]
    fn only_temp_paths_pass_the_guard() {
        let temp = std::env::temp_dir();
        let ok_home = temp.join("ff-shot-test/home");
        let ok_game = temp.join("ff-shot-test/game");
        assert!(paths_under_temp(&ok_home, &ok_game, &temp).is_ok());

        // A game folder outside temp is refused, naming the variable.
        let real = Path::new("C:/Users/someone");
        let real_game = real.join("Documents/My Games/Path of Exile 2");
        let err = paths_under_temp(&ok_home, &real_game, &temp).unwrap_err();
        assert!(err.contains("FERRISFILTER_GAME_DIR"), "{err}");
        let err = paths_under_temp(real, &ok_game, &temp).unwrap_err();
        assert!(err.contains("FERRISFILTER_HOME"), "{err}");
        // A game folder that escapes temp via `..` is refused.
        let sneaky = ok_game.join("../../../Windows");
        assert!(paths_under_temp(&ok_home, &sneaky, &temp).is_err());
    }
}

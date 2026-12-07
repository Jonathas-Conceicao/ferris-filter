//! The show / hide and pick hotkeys (configurable, defaults `Ctrl+Shift+Z` and `Ctrl+Shift+F`):
//! registration through the [`HotkeyRegistrar`] seam, the live [`HotkeyRuntime`] the overlay
//! keeps (start-up fallback, register-new-before-unregister-old swap at Apply, release at Quit),
//! and a status value a caller can surface without a console. One registrar holds both chords
//! (a [`Slot`] each); a press is told apart by its event id ([`HotkeyRuntime::slot_for_id`]).
//!
//! Thread affinity: `GlobalHotKeyManager::new()` creates a hidden window on the calling thread,
//! and Windows refuses `RegisterHotKey` for a window created by another thread. Start-up
//! registration and every swap at Apply must run on the main thread that created the manager
//! (the Win32 message loop thread, the same constraint `tray::build` documents). Never move
//! registration to a worker.

use global_hotkey::GlobalHotKeyManager;
use global_hotkey::hotkey::HotKey;

use crate::overlay::chord::{self, Chord};

/// Why a chord could not be registered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegisterError {
    /// Another application (or this one) already owns the keystrokes.
    InUse,
    /// Any other failure, with its text.
    Other(String),
}

/// Registers and unregisters chords. The real implementation is `GlobalHotKeyManager`; tests use
/// a fake, so no test ever registers a real OS hotkey.
pub trait HotkeyRegistrar {
    fn register(&mut self, chord: Chord) -> Result<(), RegisterError>;
    /// Gives the chord up; a failure means it is already gone and is ignored.
    fn unregister(&mut self, chord: Chord);
}

impl HotkeyRegistrar for GlobalHotKeyManager {
    fn register(&mut self, chord: Chord) -> Result<(), RegisterError> {
        let hotkey = HotKey::new(Some(chord.modifiers()), chord.code());
        match GlobalHotKeyManager::register(self, hotkey) {
            Ok(()) => Ok(()),
            Err(global_hotkey::Error::AlreadyRegistered(_)) => Err(RegisterError::InUse),
            Err(err) => Err(RegisterError::Other(err.to_string())),
        }
    }

    fn unregister(&mut self, chord: Chord) {
        let _ = GlobalHotKeyManager::unregister(
            self,
            HotKey::new(Some(chord.modifiers()), chord.code()),
        );
    }
}

/// Reason shown when no registrar exists (the manager could not be created).
const NO_SERVICE: &str = "the hotkey service is unavailable";
/// Reason shown when a chord is owned elsewhere.
const IN_USE: &str = "in use by another app";
/// Reason shown when the pick chord equals the show / hide chord.
const SAME_AS_TOGGLE: &str = "the same as show / hide";

/// Which of the two chords.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// Show / hide the overlay.
    Toggle,
    /// Pick the hovered item.
    Pick,
}

impl Slot {
    /// The name the Config tab gives the row, for refusal sentences.
    fn row_name(self) -> &'static str {
        match self {
            Slot::Toggle => "Show / hide",
            Slot::Pick => "Pick item",
        }
    }
}

/// One chord's state.
#[derive(Debug)]
struct SlotState {
    live: Option<Chord>,
    shown: Chord,
    failure: Option<String>,
}

impl SlotState {
    fn inert(shown: Chord, reason: &str) -> SlotState {
        SlotState {
            live: None,
            shown,
            failure: Some(reason.to_string()),
        }
    }

    /// `<chord> to <verb>` when live, else `<chord> unavailable: <reason>`.
    fn part(&self, verb: &str) -> String {
        if self.live.is_some() {
            format!("{} to {verb}", self.shown)
        } else {
            self.unavailable()
        }
    }

    fn unavailable(&self) -> String {
        let reason = self.failure.as_deref().unwrap_or(NO_SERVICE);
        format!("{} unavailable: {reason}", self.shown)
    }
}

/// The plan of a begun two-chord swap.
#[derive(Debug, Default)]
struct Pending {
    new_toggle: Option<Chord>,
    new_pick: Option<Chord>,
    /// Registered by the swap (given back on abort).
    registered: Vec<Chord>,
    /// Old chords unregistered up front (exchange), re-registered on abort.
    freed: Vec<Chord>,
}

/// The live hotkeys: which chords are registered (if any), which the UI calls the applied ones,
/// and why a registration failed. Owns the registrar, so keeping the runtime keeps the hotkeys; a
/// failed registration keeps the registrar so a later Apply can still register.
pub struct HotkeyRuntime {
    registrar: Option<Box<dyn HotkeyRegistrar>>,
    toggle: SlotState,
    /// `None` for runtimes from [`HotkeyRuntime::startup`] / [`HotkeyRuntime::inert`], which keep
    /// their toggle-only texts.
    pick: Option<SlotState>,
    pending: Option<Pending>,
}

impl std::fmt::Debug for HotkeyRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HotkeyRuntime")
            .field("registrar", &self.registrar.is_some())
            .field("toggle", &self.toggle)
            .field("pick", &self.pick)
            .finish()
    }
}

/// The warning for a wanted chord that had to be replaced by the default.
fn fallback_warning(name: &str, wanted: Chord, default: Chord, err: &RegisterError) -> String {
    match err {
        RegisterError::InUse => {
            format!("`{name}` {wanted} is in use by another app, so {default} is used")
        }
        RegisterError::Other(e) => {
            format!("`{name}` {wanted} could not be registered ({e}), so {default} is used")
        }
    }
}

/// Registers `wanted` for a slot, falling back to `default`. `other` is the chord the other slot
/// already holds, which this one may not take.
fn place(
    reg: &mut dyn HotkeyRegistrar,
    name: &str,
    wanted: Chord,
    default: Chord,
    other: Option<Chord>,
) -> (SlotState, Option<String>) {
    let mut state = SlotState {
        live: None,
        shown: wanted,
        failure: None,
    };
    let mut warning = None;
    let mut candidate = wanted;
    if other == Some(wanted) {
        if wanted == default {
            // Said on the status line, or the pick silently does nothing.
            state.failure = Some(SAME_AS_TOGGLE.to_string());
            let warning = format!(
                "`{name}` has no free chord: {default} is the show / hide chord; pick another in Config"
            );
            return (state, Some(warning));
        }
        warning = Some(format!(
            "`{name}` {wanted} is the same as show / hide, so {default} is used"
        ));
        candidate = default;
        state.shown = default;
        if other == Some(default) {
            state.failure = Some(SAME_AS_TOGGLE.to_string());
            return (state, warning);
        }
    }
    match reg.register(candidate) {
        Ok(()) => state.live = Some(candidate),
        Err(err) if candidate == default => state.failure = Some(reason(&err)),
        Err(err) => {
            let first = fallback_warning(name, candidate, default, &err);
            state.shown = default;
            if other == Some(default) {
                state.failure = Some(SAME_AS_TOGGLE.to_string());
            } else {
                match reg.register(default) {
                    Ok(()) => state.live = Some(default),
                    Err(err) => state.failure = Some(reason(&err)),
                }
            }
            warning = Some(first);
        }
    }
    (state, warning)
}

impl HotkeyRuntime {
    /// Registers the saved chord (absent: `Ctrl+Shift+Z`). A saved chord that cannot be
    /// registered falls back to `Ctrl+Shift+Z`, with a warning for the status line. When nothing
    /// registers, the runtime holds no live chord and [`HotkeyRuntime::failure_line`] names the
    /// chord tried last. Never panics.
    pub fn startup(
        registrar: Option<Box<dyn HotkeyRegistrar>>,
        saved: Option<Chord>,
    ) -> (HotkeyRuntime, Option<String>) {
        let wanted = saved.unwrap_or(chord::DEFAULT);
        let Some(mut reg) = registrar else {
            return (HotkeyRuntime::inert(wanted, NO_SERVICE), None);
        };
        let first = reg.register(wanted);
        let mut rt = HotkeyRuntime {
            registrar: None,
            toggle: SlotState {
                live: None,
                shown: wanted,
                failure: None,
            },
            pick: None,
            pending: None,
        };
        let warning = match first {
            Ok(()) => {
                rt.toggle.live = Some(wanted);
                None
            }
            Err(err) if wanted == chord::DEFAULT => {
                rt.toggle.failure = Some(reason(&err));
                None
            }
            Err(err) => match reg.register(chord::DEFAULT) {
                Ok(()) => {
                    rt.toggle.live = Some(chord::DEFAULT);
                    rt.toggle.shown = chord::DEFAULT;
                    Some(match err {
                        RegisterError::InUse => format!(
                            "`hotkey` {wanted} is in use by another app, so {} is used",
                            chord::DEFAULT
                        ),
                        RegisterError::Other(e) => format!(
                            "`hotkey` {wanted} could not be registered ({e}), so {} is used",
                            chord::DEFAULT
                        ),
                    })
                }
                Err(err) => {
                    rt.toggle.shown = chord::DEFAULT;
                    rt.toggle.failure = Some(reason(&err));
                    None
                }
            },
        };
        rt.registrar = Some(reg);
        (rt, warning)
    }

    /// [`HotkeyRuntime::startup`] for both chords: the show / hide chord first (exactly as
    /// `startup`), then the pick chord (absent: `Ctrl+Shift+F`), which may not equal the show /
    /// hide chord. Each falls back to its own default with a warning naming its key; the
    /// warnings are joined with `; `.
    pub fn startup_both(
        registrar: Option<Box<dyn HotkeyRegistrar>>,
        saved_toggle: Option<Chord>,
        saved_pick: Option<Chord>,
    ) -> (HotkeyRuntime, Option<String>) {
        let wanted_toggle = saved_toggle.unwrap_or(chord::DEFAULT);
        let wanted_pick = saved_pick.unwrap_or(chord::PICK_DEFAULT);
        let Some(mut reg) = registrar else {
            return (
                HotkeyRuntime::inert_both(wanted_toggle, wanted_pick, NO_SERVICE),
                None,
            );
        };
        let (toggle, w1) = place(reg.as_mut(), "hotkey", wanted_toggle, chord::DEFAULT, None);
        let (pick, w2) = place(
            reg.as_mut(),
            "pick_hotkey",
            wanted_pick,
            chord::PICK_DEFAULT,
            toggle.live,
        );
        let warning = match (w1, w2) {
            (None, None) => None,
            (Some(a), None) | (None, Some(a)) => Some(a),
            (Some(a), Some(b)) => Some(format!("{a}; {b}")),
        };
        (
            HotkeyRuntime {
                registrar: Some(reg),
                toggle,
                pick: Some(pick),
                pending: None,
            },
            warning,
        )
    }

    /// A runtime that registers nothing (screenshot mode, no manager): shows `shown` and reports
    /// `reason` as the failure.
    pub fn inert(shown: Chord, reason: &str) -> HotkeyRuntime {
        HotkeyRuntime {
            registrar: None,
            toggle: SlotState::inert(shown, reason),
            pick: None,
            pending: None,
        }
    }

    /// [`HotkeyRuntime::inert`] with a pick slot.
    pub fn inert_both(toggle_shown: Chord, pick_shown: Chord, reason: &str) -> HotkeyRuntime {
        HotkeyRuntime {
            registrar: None,
            toggle: SlotState::inert(toggle_shown, reason),
            pick: Some(SlotState::inert(pick_shown, reason)),
            pending: None,
        }
    }

    fn slot(&self, slot: Slot) -> Option<&SlotState> {
        match slot {
            Slot::Toggle => Some(&self.toggle),
            Slot::Pick => self.pick.as_ref(),
        }
    }

    /// The registered show / hide chord, if any.
    pub fn live(&self) -> Option<Chord> {
        self.toggle.live
    }

    /// The registered chord of a slot, if any.
    pub fn live_of(&self, slot: Slot) -> Option<Chord> {
        self.slot(slot).and_then(|s| s.live)
    }

    /// The chord the UI calls the applied one for a slot (`None` for a missing pick slot).
    pub fn shown_of(&self, slot: Slot) -> Option<Chord> {
        self.slot(slot).map(|s| s.shown)
    }

    /// Whether this runtime has a pick slot.
    pub fn has_pick(&self) -> bool {
        self.pick.is_some()
    }

    /// Which slot a `GlobalHotKeyEvent::id` belongs to (its live chord's id), if any.
    pub fn slot_for_id(&self, id: u32) -> Option<Slot> {
        if self.toggle.live.is_some_and(|c| c.id() == id) {
            Some(Slot::Toggle)
        } else if self
            .pick
            .as_ref()
            .and_then(|p| p.live)
            .is_some_and(|c| c.id() == id)
        {
            Some(Slot::Pick)
        } else {
            None
        }
    }

    /// Whether a later Apply can register a chord at all (a registrar exists): false for an
    /// inert runtime and after [`HotkeyRuntime::release`].
    pub fn can_register(&self) -> bool {
        self.registrar.is_some()
    }

    /// The `GlobalHotKeyEvent::id` of a press of the registered show / hide chord.
    pub fn live_id(&self) -> Option<u32> {
        self.toggle.live.map(|c| c.id())
    }

    /// The show / hide chord the UI calls the applied one: the registered chord, else the one
    /// tried last.
    pub fn shown(&self) -> Chord {
        self.toggle.shown
    }

    /// First half of an Apply swap: registers `new` while the old chord stays registered, so a
    /// refusal leaves the old binding untouched. `new` equal to the live chord is a no-op (the OS
    /// would refuse the same keystrokes twice). The error is the finished status sentence.
    pub fn begin_swap(&mut self, new: Chord) -> Result<(), String> {
        if self.toggle.live == Some(new) {
            return Ok(());
        }
        let Some(reg) = self.registrar.as_mut() else {
            return Err(format!(
                "{new} could not be registered ({NO_SERVICE}); nothing was applied."
            ));
        };
        match reg.register(new) {
            Ok(()) => Ok(()),
            Err(err) => Err(refusal(new, &err, self.toggle.live)),
        }
    }

    /// Second half of a successful swap (every write succeeded): unregisters the old chord and
    /// makes `new` the live one.
    pub fn finish_swap(&mut self, new: Chord) {
        if self.toggle.live == Some(new) {
            return;
        }
        if let (Some(reg), Some(old)) = (self.registrar.as_mut(), self.toggle.live) {
            reg.unregister(old);
        }
        self.toggle.live = Some(new);
        self.toggle.shown = new;
        self.toggle.failure = None;
    }

    /// A failed swap (a write failed after [`HotkeyRuntime::begin_swap`]): gives `new` back and
    /// keeps the old chord.
    pub fn abort_swap(&mut self, new: Chord) {
        if self.toggle.live == Some(new) {
            return;
        }
        if let Some(reg) = self.registrar.as_mut() {
            reg.unregister(new);
        }
    }

    /// First half of a two-chord Apply swap, all or none: registers the new chords (`None` = that
    /// slot is unchanged) while the old ones stay, except that when the two chords are exchanged
    /// (each new chord is the other slot's live one) the old chords are given up first, since
    /// the OS refuses a chord twice. Any refusal undoes everything this call did and returns
    /// the finished status sentence. Finish with [`HotkeyRuntime::finish_swap_all`] or
    /// [`HotkeyRuntime::abort_swap_all`].
    pub fn begin_swap_all(
        &mut self,
        toggle: Option<Chord>,
        pick: Option<Chord>,
    ) -> Result<(), String> {
        self.pending = None;
        let new_toggle = toggle.filter(|c| Some(*c) != self.toggle.live);
        let new_pick = pick.filter(|c| Some(*c) != self.pick.as_ref().and_then(|p| p.live));
        if new_toggle.is_none() && new_pick.is_none() {
            self.pending = Some(Pending::default());
            return Ok(());
        }
        if self.registrar.is_none() || (new_pick.is_some() && self.pick.is_none()) {
            let first = new_toggle.or(new_pick).unwrap_or(chord::DEFAULT);
            return Err(format!(
                "{first} could not be registered ({NO_SERVICE}); nothing was applied."
            ));
        }
        let final_toggle = toggle.or(self.toggle.live);
        let final_pick = pick.or(self.pick.as_ref().and_then(|p| p.live));
        if let (Some(t), Some(p)) = (final_toggle, final_pick)
            && t == p
        {
            let other = if new_toggle == Some(t) {
                Slot::Pick
            } else {
                Slot::Toggle
            };
            return Err(format!(
                "{t} is already the {} chord; nothing was applied.",
                other.row_name()
            ));
        }
        // Exchange: a changing slot's new chord is the other slot's live chord, and that slot
        // is changing away from it. Give those old chords up first.
        let mut freed = Vec::new();
        if let (Some(nt), Some(old_pick)) = (new_toggle, self.pick.as_ref().and_then(|p| p.live))
            && nt == old_pick
            && new_pick.is_some()
        {
            freed.push(old_pick);
        }
        if let (Some(np), Some(old_toggle)) = (new_pick, self.toggle.live)
            && np == old_toggle
            && new_toggle.is_some()
        {
            freed.push(old_toggle);
        }
        let reg = self.registrar.as_mut().expect("checked above");
        for c in &freed {
            reg.unregister(*c);
        }
        let mut registered: Vec<Chord> = Vec::new();
        let steps = [
            (new_toggle, self.toggle.live),
            (new_pick, self.pick.as_ref().and_then(|p| p.live)),
        ];
        for (new, old) in steps {
            let Some(new) = new else { continue };
            if let Err(err) = reg.register(new) {
                for c in &registered {
                    reg.unregister(*c);
                }
                let lost = self.restore_freed(&freed);
                let old = old.filter(|o| !lost.contains(o));
                let mut message = refusal(new, &err, old);
                if let Some(note) = lost_note(&lost) {
                    message.push(' ');
                    message.push_str(&note);
                }
                return Err(message);
            }
            registered.push(new);
        }
        self.pending = Some(Pending {
            new_toggle,
            new_pick,
            registered,
            freed,
        });
        Ok(())
    }

    /// Second half of a successful [`HotkeyRuntime::begin_swap_all`]: gives up the old chords
    /// (those not already freed) and makes the new ones live.
    pub fn finish_swap_all(&mut self) {
        let Some(p) = self.pending.take() else { return };
        if let Some(new) = p.new_toggle {
            if let (Some(reg), Some(old)) = (self.registrar.as_mut(), self.toggle.live)
                && !p.freed.contains(&old)
            {
                reg.unregister(old);
            }
            self.toggle.live = Some(new);
            self.toggle.shown = new;
            self.toggle.failure = None;
        }
        if let (Some(new), Some(slot)) = (p.new_pick, self.pick.as_mut()) {
            if let (Some(reg), Some(old)) = (self.registrar.as_mut(), slot.live)
                && !p.freed.contains(&old)
            {
                reg.unregister(old);
            }
            slot.live = Some(new);
            slot.shown = new;
            slot.failure = None;
        }
    }

    /// After a finished swap: a pick slot left without a chord because its chord was the show /
    /// hide one (start-up `the same as show / hide`) registers that chord now that show / hide
    /// has moved off it, so the row that shows it again also works.
    /// Returns `None` when there was nothing to retake, otherwise the chord made live or the
    /// status sentence for a chord that could not be registered (the slot then names the reason).
    pub fn retake_pick(&mut self) -> Option<Result<Chord, String>> {
        let toggle_live = self.toggle.live;
        let slot = self.pick.as_mut()?;
        if slot.live.is_some()
            || slot.failure.as_deref() != Some(SAME_AS_TOGGLE)
            || toggle_live == Some(slot.shown)
        {
            return None;
        }
        let reg = self.registrar.as_mut()?;
        let chord = slot.shown;
        Some(match reg.register(chord) {
            Ok(()) => {
                slot.live = Some(chord);
                slot.failure = None;
                Ok(chord)
            }
            Err(err) => {
                let why = reason(&err);
                slot.failure = Some(why.clone());
                Err(format!("Pick item {chord} could not be registered: {why}."))
            }
        })
    }

    /// A failed Apply after [`HotkeyRuntime::begin_swap_all`]: gives the new chords back and
    /// re-registers the ones freed up front. Returns a sentence for the status line when a
    /// freed chord could not be taken back (see [`HotkeyRuntime::restore_freed`]).
    pub fn abort_swap_all(&mut self) -> Option<String> {
        let p = self.pending.take()?;
        if let Some(reg) = self.registrar.as_mut() {
            for c in &p.registered {
                reg.unregister(*c);
            }
        }
        lost_note(&self.restore_freed(&p.freed))
    }

    /// Re-registers chords an exchange gave up front. One that cannot be taken back (another app
    /// grabbed it in the moment it was free) is no longer live in its slot: the slot keeps showing
    /// it with the reason as its failure, so the tray and the failure line say it is unavailable
    /// and no press is listened for under its id. Returns the chords lost.
    fn restore_freed(&mut self, freed: &[Chord]) -> Vec<Chord> {
        let mut lost = Vec::new();
        let Some(reg) = self.registrar.as_mut() else {
            return lost;
        };
        for c in freed {
            if let Err(err) = reg.register(*c) {
                let why = reason(&err);
                for slot in [Some(&mut self.toggle), self.pick.as_mut()]
                    .into_iter()
                    .flatten()
                {
                    if slot.live == Some(*c) {
                        slot.live = None;
                        slot.shown = *c;
                        slot.failure = Some(why.clone());
                    }
                }
                lost.push(*c);
            }
        }
        lost
    }

    /// Gives up the live chords and drops the registrar (tray Quit), so a relaunch can register
    /// them. The chords are unregistered explicitly: `global-hotkey`'s `Drop` only destroys its
    /// hidden window. A second call does nothing.
    pub fn release(&mut self) {
        if let Some(mut reg) = self.registrar.take() {
            if let Some(live) = self.toggle.live.take() {
                reg.unregister(live);
            }
            if let Some(live) = self.pick.as_mut().and_then(|p| p.live.take()) {
                reg.unregister(live);
            }
        }
        self.toggle.live = None;
        if let Some(p) = self.pick.as_mut() {
            p.live = None;
        }
        self.pending = None;
    }

    /// The tray tooltip: `FerrisFilter — <chord> to toggle` (with a pick slot also
    /// `, <chord> to pick`), an unavailable chord naming its reason instead.
    pub fn tooltip(&self) -> String {
        match &self.pick {
            None => match self.failure_line() {
                Some(line) => line,
                None => format!("FerrisFilter — {} to toggle", self.toggle.shown),
            },
            Some(pick) => format!(
                "FerrisFilter — {}, {}",
                self.toggle.part("toggle"),
                pick.part("pick")
            ),
        }
    }

    /// `FerrisFilter — <chord> unavailable: <reason>` when a chord is not registered (both
    /// problems joined with `; ` when there are two).
    pub fn failure_line(&self) -> Option<String> {
        let mut parts = Vec::new();
        if self.toggle.live.is_none() {
            parts.push(self.toggle.unavailable());
        }
        if let Some(pick) = &self.pick
            && pick.live.is_none()
        {
            parts.push(pick.unavailable());
        }
        if parts.is_empty() {
            None
        } else {
            Some(format!("FerrisFilter — {}", parts.join("; ")))
        }
    }
}

/// The status sentence for a refused registration of `new` while `old` (if any) stays.
fn refusal(new: Chord, err: &RegisterError, old: Option<Chord>) -> String {
    match (err, old) {
        (RegisterError::InUse, Some(old)) => {
            format!("{new} is in use by another app. {old} still works; nothing was applied.")
        }
        (RegisterError::InUse, None) => {
            format!("{new} is in use by another app; nothing was applied.")
        }
        (RegisterError::Other(e), Some(old)) => {
            format!("{new} could not be registered ({e}). {old} still works; nothing was applied.")
        }
        (RegisterError::Other(e), None) => {
            format!("{new} could not be registered ({e}); nothing was applied.")
        }
    }
}

/// The status sentence for chords an exchange could not take back, if any.
fn lost_note(lost: &[Chord]) -> Option<String> {
    let names: Vec<String> = lost.iter().map(Chord::text).collect();
    match names.as_slice() {
        [] => None,
        [one] => Some(format!("{one} could not be registered again.")),
        _ => Some(format!(
            "{} could not be registered again.",
            names.join(" and ")
        )),
    }
}

fn reason(err: &RegisterError) -> String {
    match err {
        RegisterError::InUse => IN_USE.to_string(),
        RegisterError::Other(e) => e.clone(),
    }
}

/// A registrar for tests: refuses chords in `taken` with `InUse`, and logs every call as
/// `register <chord>` / `unregister <chord>`.
#[cfg(test)]
pub(crate) struct FakeRegistrar {
    pub taken: std::collections::HashSet<Chord>,
    pub log: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
}

#[cfg(test)]
impl HotkeyRegistrar for FakeRegistrar {
    fn register(&mut self, chord: Chord) -> Result<(), RegisterError> {
        self.log.borrow_mut().push(format!("register {chord}"));
        if self.taken.contains(&chord) {
            Err(RegisterError::InUse)
        } else {
            Ok(())
        }
    }

    fn unregister(&mut self, chord: Chord) {
        self.log.borrow_mut().push(format!("unregister {chord}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_chord_is_ctrl_shift_z() {
        assert_eq!(chord::DEFAULT.text(), "Ctrl+Shift+Z");
    }

    use crate::overlay::chord::{ChordKey, DEFAULT};
    use std::cell::RefCell;
    use std::collections::HashSet;
    use std::rc::Rc;

    type Log = Rc<RefCell<Vec<String>>>;

    const CTRL_ALT_K: Chord = Chord {
        ctrl: true,
        shift: false,
        alt: true,
        key: ChordKey::Letter(b'K'),
    };
    const ALT_J: Chord = Chord {
        ctrl: false,
        shift: false,
        alt: true,
        key: ChordKey::Letter(b'J'),
    };

    fn fake(taken: &[Chord]) -> (Box<dyn HotkeyRegistrar>, Log) {
        let log: Log = Rc::default();
        let reg = FakeRegistrar {
            taken: taken.iter().copied().collect::<HashSet<_>>(),
            log: log.clone(),
        };
        (Box::new(reg), log)
    }

    fn entries(log: &Log) -> Vec<String> {
        log.borrow().clone()
    }

    #[test]
    fn startup_default_registers_ctrl_shift_z() {
        let (reg, log) = fake(&[]);
        let (rt, w) = HotkeyRuntime::startup(Some(reg), None);
        assert_eq!(w, None);
        assert_eq!(rt.live(), Some(DEFAULT));
        assert_eq!(rt.live_id(), Some(DEFAULT.id()));
        assert_eq!(rt.shown(), DEFAULT);
        assert_eq!(entries(&log), ["register Ctrl+Shift+Z"]);
        assert_eq!(rt.tooltip(), "FerrisFilter — Ctrl+Shift+Z to toggle");
        assert_eq!(rt.failure_line(), None);
    }

    #[test]
    fn startup_saved_chord_registers() {
        let (reg, log) = fake(&[]);
        let (rt, w) = HotkeyRuntime::startup(Some(reg), Some(CTRL_ALT_K));
        assert_eq!(w, None);
        assert_eq!(rt.live(), Some(CTRL_ALT_K));
        assert_eq!(rt.shown(), CTRL_ALT_K);
        assert_eq!(entries(&log), ["register Ctrl+Alt+K"]);
    }

    #[test]
    fn startup_saved_chord_taken_falls_back_with_warning() {
        let (reg, log) = fake(&[CTRL_ALT_K]);
        let (rt, w) = HotkeyRuntime::startup(Some(reg), Some(CTRL_ALT_K));
        assert_eq!(
            w.as_deref(),
            Some("`hotkey` Ctrl+Alt+K is in use by another app, so Ctrl+Shift+Z is used")
        );
        assert_eq!(rt.live(), Some(DEFAULT));
        assert_eq!(rt.shown(), DEFAULT);
        assert_eq!(
            entries(&log),
            ["register Ctrl+Alt+K", "register Ctrl+Shift+Z"]
        );
    }

    #[test]
    fn startup_saved_default_taken_is_not_retried() {
        let (reg, log) = fake(&[DEFAULT]);
        let (rt, w) = HotkeyRuntime::startup(Some(reg), Some(DEFAULT));
        assert_eq!(w, None);
        assert_eq!(rt.live(), None);
        assert_eq!(entries(&log), ["register Ctrl+Shift+Z"]);
    }

    #[test]
    fn startup_both_taken_fails_naming_the_default() {
        let (reg, _log) = fake(&[CTRL_ALT_K, DEFAULT]);
        let (rt, w) = HotkeyRuntime::startup(Some(reg), Some(CTRL_ALT_K));
        assert_eq!(w, None);
        assert_eq!(rt.live(), None);
        assert_eq!(rt.live_id(), None);
        assert_eq!(rt.shown(), DEFAULT);
        let line = rt.failure_line().unwrap();
        assert_eq!(
            line,
            format!("FerrisFilter — Ctrl+Shift+Z unavailable: {IN_USE}")
        );
        assert!(line.starts_with("FerrisFilter — Ctrl+Shift+Z unavailable: "));
        assert_eq!(rt.tooltip(), line);
    }

    #[test]
    fn startup_without_a_manager_registers_nothing() {
        let (rt, w) = HotkeyRuntime::startup(None, Some(CTRL_ALT_K));
        assert_eq!(w, None);
        assert_eq!(rt.live(), None);
        let line = rt.failure_line().unwrap();
        assert!(
            line.contains("unavailable: the hotkey service is unavailable"),
            "{line}"
        );
    }

    #[test]
    fn swap_registers_new_before_unregistering_old() {
        let (reg, log) = fake(&[]);
        let (mut rt, _) = HotkeyRuntime::startup(Some(reg), None);
        log.borrow_mut().clear();
        assert_eq!(rt.begin_swap(CTRL_ALT_K), Ok(()));
        assert_eq!(entries(&log), ["register Ctrl+Alt+K"]);
        assert_eq!(rt.live(), Some(DEFAULT));
        rt.finish_swap(CTRL_ALT_K);
        assert_eq!(
            entries(&log),
            ["register Ctrl+Alt+K", "unregister Ctrl+Shift+Z"]
        );
        assert_eq!(rt.live(), Some(CTRL_ALT_K));
        assert_eq!(rt.live_id(), Some(CTRL_ALT_K.id()));
        assert_eq!(rt.tooltip(), "FerrisFilter — Ctrl+Alt+K to toggle");
    }

    #[test]
    fn swap_to_a_taken_chord_is_refused_and_keeps_the_old_one() {
        let (reg, log) = fake(&[CTRL_ALT_K]);
        let (mut rt, _) = HotkeyRuntime::startup(Some(reg), None);
        log.borrow_mut().clear();
        assert_eq!(
            rt.begin_swap(CTRL_ALT_K),
            Err("Ctrl+Alt+K is in use by another app. Ctrl+Shift+Z still works; nothing was applied."
                .to_string())
        );
        assert!(!entries(&log).iter().any(|e| e.starts_with("unregister")));
        assert_eq!(rt.live(), Some(DEFAULT));
    }

    #[test]
    fn swap_refusal_without_a_live_chord() {
        let (reg, _log) = fake(&[DEFAULT, CTRL_ALT_K]);
        let (mut rt, _) = HotkeyRuntime::startup(Some(reg), None);
        assert_eq!(
            rt.begin_swap(CTRL_ALT_K),
            Err("Ctrl+Alt+K is in use by another app; nothing was applied.".to_string())
        );
    }

    #[test]
    fn swap_from_failed_start_up_registers_and_clears_the_failure() {
        let (reg, log) = fake(&[DEFAULT]);
        let (mut rt, _) = HotkeyRuntime::startup(Some(reg), None);
        assert!(rt.failure_line().is_some());
        assert_eq!(rt.begin_swap(ALT_J), Ok(()));
        rt.finish_swap(ALT_J);
        assert_eq!(rt.live(), Some(ALT_J));
        assert_eq!(rt.failure_line(), None);
        assert!(!entries(&log).iter().any(|e| e.starts_with("unregister")));
    }

    #[test]
    fn swap_to_the_live_chord_makes_no_call() {
        let (reg, log) = fake(&[]);
        let (mut rt, _) = HotkeyRuntime::startup(Some(reg), None);
        log.borrow_mut().clear();
        assert_eq!(rt.begin_swap(DEFAULT), Ok(()));
        rt.finish_swap(DEFAULT);
        rt.abort_swap(DEFAULT);
        assert!(entries(&log).is_empty());
        assert_eq!(rt.live(), Some(DEFAULT));
    }

    #[test]
    fn abort_swap_releases_only_the_new_chord() {
        let (reg, log) = fake(&[]);
        let (mut rt, _) = HotkeyRuntime::startup(Some(reg), None);
        log.borrow_mut().clear();
        rt.begin_swap(CTRL_ALT_K).unwrap();
        rt.abort_swap(CTRL_ALT_K);
        assert_eq!(
            entries(&log),
            ["register Ctrl+Alt+K", "unregister Ctrl+Alt+K"]
        );
        assert_eq!(rt.live(), Some(DEFAULT));
    }

    #[test]
    fn swap_without_a_registrar_is_refused() {
        let mut rt = HotkeyRuntime::inert(DEFAULT, "screenshot mode");
        let err = rt.begin_swap(CTRL_ALT_K).unwrap_err();
        assert!(err.contains("nothing was applied"), "{err}");
        assert!(
            err.starts_with("Ctrl+Alt+K could not be registered"),
            "{err}"
        );
    }

    #[test]
    fn release_unregisters_the_live_chord_once() {
        let (reg, log) = fake(&[]);
        let (mut rt, _) = HotkeyRuntime::startup(Some(reg), Some(CTRL_ALT_K));
        log.borrow_mut().clear();
        rt.release();
        assert_eq!(entries(&log), ["unregister Ctrl+Alt+K"]);
        assert_eq!(rt.live(), None);
        rt.release();
        assert_eq!(entries(&log), ["unregister Ctrl+Alt+K"]);
    }

    use crate::overlay::chord::PICK_DEFAULT;

    const CTRL_ALT_P: Chord = Chord {
        ctrl: true,
        shift: false,
        alt: true,
        key: ChordKey::Letter(b'P'),
    };

    /// Like the OS: refuses a chord that is already registered. Shares `held` with the test.
    struct Strict {
        held: Rc<RefCell<HashSet<Chord>>>,
        log: Log,
        taken: HashSet<Chord>,
    }

    impl HotkeyRegistrar for Strict {
        fn register(&mut self, chord: Chord) -> Result<(), RegisterError> {
            self.log.borrow_mut().push(format!("register {chord}"));
            if self.taken.contains(&chord) || !self.held.borrow_mut().insert(chord) {
                Err(RegisterError::InUse)
            } else {
                Ok(())
            }
        }

        fn unregister(&mut self, chord: Chord) {
            self.log.borrow_mut().push(format!("unregister {chord}"));
            self.held.borrow_mut().remove(&chord);
        }
    }

    fn strict(taken: &[Chord]) -> (Box<dyn HotkeyRegistrar>, Log, Rc<RefCell<HashSet<Chord>>>) {
        let log: Log = Rc::default();
        let held: Rc<RefCell<HashSet<Chord>>> = Rc::default();
        let reg = Strict {
            held: held.clone(),
            log: log.clone(),
            taken: taken.iter().copied().collect(),
        };
        (Box::new(reg), log, held)
    }

    #[test]
    fn startup_both_registers_both_and_dispatches_by_id() {
        let (reg, log) = fake(&[]);
        let (rt, w) = HotkeyRuntime::startup_both(Some(reg), None, None);
        assert_eq!(w, None);
        assert_eq!(
            entries(&log),
            ["register Ctrl+Shift+Z", "register Ctrl+Shift+F"]
        );
        assert_eq!(rt.slot_for_id(DEFAULT.id()), Some(Slot::Toggle));
        assert_eq!(rt.slot_for_id(PICK_DEFAULT.id()), Some(Slot::Pick));
        assert_eq!(rt.slot_for_id(CTRL_ALT_K.id()), None);
        assert!(rt.has_pick());
        assert_eq!(rt.live_of(Slot::Pick), Some(PICK_DEFAULT));
        assert_eq!(rt.shown_of(Slot::Toggle), Some(DEFAULT));
        assert_eq!(
            rt.tooltip(),
            "FerrisFilter — Ctrl+Shift+Z to toggle, Ctrl+Shift+F to pick"
        );
        assert_eq!(rt.failure_line(), None);
    }

    #[test]
    fn startup_both_taken_pick_falls_back_with_warning() {
        let (reg, _log) = fake(&[CTRL_ALT_P]);
        let (rt, w) = HotkeyRuntime::startup_both(Some(reg), None, Some(CTRL_ALT_P));
        assert_eq!(
            w.as_deref(),
            Some("`pick_hotkey` Ctrl+Alt+P is in use by another app, so Ctrl+Shift+F is used")
        );
        assert_eq!(rt.live_of(Slot::Pick), Some(PICK_DEFAULT));
    }

    #[test]
    fn startup_both_pick_default_equal_to_toggle_has_no_live_pick() {
        let (reg, _log) = fake(&[]);
        let (rt, w) = HotkeyRuntime::startup_both(Some(reg), Some(PICK_DEFAULT), None);
        assert_eq!(
            w.as_deref(),
            Some(
                "`pick_hotkey` has no free chord: Ctrl+Shift+F is the show / hide chord; pick another in Config"
            )
        );
        assert_eq!(rt.live_of(Slot::Toggle), Some(PICK_DEFAULT));
        assert_eq!(rt.live_of(Slot::Pick), None);
        let line = rt.failure_line().unwrap();
        assert!(line.contains("Ctrl+Shift+F unavailable"), "{line}");
        assert!(rt.tooltip().contains("Ctrl+Shift+F to toggle"));
    }

    #[test]
    fn moving_show_hide_off_the_pick_chord_registers_it_for_the_pick() {
        let (reg, log, held) = strict(&[]);
        let (mut rt, _) = HotkeyRuntime::startup_both(Some(reg), Some(PICK_DEFAULT), None);
        assert_eq!(rt.live_of(Slot::Pick), None);
        // Nothing to retake while show / hide still holds the chord.
        assert_eq!(rt.retake_pick(), None);
        log.borrow_mut().clear();
        rt.begin_swap_all(Some(CTRL_ALT_K), None).unwrap();
        rt.finish_swap_all();
        assert_eq!(rt.retake_pick(), Some(Ok(PICK_DEFAULT)));
        assert_eq!(
            entries(&log),
            [
                "register Ctrl+Alt+K",
                "unregister Ctrl+Shift+F",
                "register Ctrl+Shift+F"
            ]
        );
        assert_eq!(rt.live_of(Slot::Toggle), Some(CTRL_ALT_K));
        assert_eq!(rt.live_of(Slot::Pick), Some(PICK_DEFAULT));
        assert_eq!(rt.failure_line(), None);
        assert_eq!(
            rt.tooltip(),
            "FerrisFilter — Ctrl+Alt+K to toggle, Ctrl+Shift+F to pick"
        );
        assert!(held.borrow().contains(&PICK_DEFAULT));
        // Once live, a later swap has nothing to retake.
        assert_eq!(rt.retake_pick(), None);
    }

    #[test]
    fn a_retaken_pick_chord_grabbed_by_another_app_names_the_reason() {
        let (reg, _log, held) = strict(&[]);
        let (mut rt, _) = HotkeyRuntime::startup_both(Some(reg), Some(PICK_DEFAULT), None);
        rt.begin_swap_all(Some(CTRL_ALT_K), None).unwrap();
        rt.finish_swap_all();
        // Another app takes the chord in the moment it is free.
        held.borrow_mut().insert(PICK_DEFAULT);
        assert_eq!(
            rt.retake_pick(),
            Some(Err(
                "Pick item Ctrl+Shift+F could not be registered: in use by another app."
                    .to_string()
            ))
        );
        assert_eq!(rt.live_of(Slot::Pick), None);
        assert_eq!(
            rt.failure_line().as_deref(),
            Some("FerrisFilter — Ctrl+Shift+F unavailable: in use by another app")
        );
        // Not the same-as-show / hide state any more: no second attempt.
        assert_eq!(rt.retake_pick(), None);
    }

    #[test]
    fn startup_both_joins_two_warnings() {
        let (reg, _log) = fake(&[CTRL_ALT_K, CTRL_ALT_P]);
        let (_, w) = HotkeyRuntime::startup_both(Some(reg), Some(CTRL_ALT_K), Some(CTRL_ALT_P));
        let w = w.unwrap();
        assert!(w.contains("`hotkey` Ctrl+Alt+K"), "{w}");
        assert!(w.contains("; `pick_hotkey` Ctrl+Alt+P"), "{w}");
    }

    #[test]
    fn startup_both_without_a_manager_is_inert_with_a_pick_slot() {
        let (rt, w) = HotkeyRuntime::startup_both(None, Some(CTRL_ALT_K), Some(CTRL_ALT_P));
        assert_eq!(w, None);
        assert!(rt.has_pick());
        assert_eq!(rt.shown_of(Slot::Toggle), Some(CTRL_ALT_K));
        assert_eq!(rt.shown_of(Slot::Pick), Some(CTRL_ALT_P));
        assert_eq!(rt.live_of(Slot::Pick), None);
        assert!(!rt.can_register());
    }

    #[test]
    fn swap_all_toggle_only_commit_and_abort() {
        let (reg, log) = fake(&[]);
        let (mut rt, _) = HotkeyRuntime::startup_both(Some(reg), None, None);
        log.borrow_mut().clear();
        rt.begin_swap_all(Some(CTRL_ALT_K), None).unwrap();
        assert_eq!(entries(&log), ["register Ctrl+Alt+K"]);
        rt.abort_swap_all();
        assert_eq!(
            entries(&log),
            ["register Ctrl+Alt+K", "unregister Ctrl+Alt+K"]
        );
        log.borrow_mut().clear();
        rt.begin_swap_all(Some(CTRL_ALT_K), None).unwrap();
        rt.finish_swap_all();
        assert_eq!(
            entries(&log),
            ["register Ctrl+Alt+K", "unregister Ctrl+Shift+Z"]
        );
        assert_eq!(rt.live_of(Slot::Toggle), Some(CTRL_ALT_K));
        assert_eq!(rt.live_of(Slot::Pick), Some(PICK_DEFAULT));
    }

    #[test]
    fn swap_all_second_failure_rolls_back_the_first() {
        let (reg, log) = fake(&[CTRL_ALT_P]);
        let (mut rt, _) = HotkeyRuntime::startup_both(Some(reg), None, None);
        log.borrow_mut().clear();
        let err = rt
            .begin_swap_all(Some(CTRL_ALT_K), Some(CTRL_ALT_P))
            .unwrap_err();
        assert_eq!(
            err,
            "Ctrl+Alt+P is in use by another app. Ctrl+Shift+F still works; nothing was applied."
        );
        assert_eq!(
            entries(&log),
            [
                "register Ctrl+Alt+K",
                "register Ctrl+Alt+P",
                "unregister Ctrl+Alt+K"
            ]
        );
        assert_eq!(rt.live_of(Slot::Toggle), Some(DEFAULT));
        assert_eq!(rt.live_of(Slot::Pick), Some(PICK_DEFAULT));
    }

    #[test]
    fn swap_all_exchange_commits_and_aborts() {
        for commit in [true, false] {
            let (reg, _log, held) = strict(&[]);
            let (mut rt, _) = HotkeyRuntime::startup_both(Some(reg), None, None);
            rt.begin_swap_all(Some(PICK_DEFAULT), Some(DEFAULT))
                .unwrap();
            if commit {
                rt.finish_swap_all();
                assert_eq!(rt.live_of(Slot::Toggle), Some(PICK_DEFAULT));
                assert_eq!(rt.live_of(Slot::Pick), Some(DEFAULT));
            } else {
                rt.abort_swap_all();
                assert_eq!(rt.live_of(Slot::Toggle), Some(DEFAULT));
                assert_eq!(rt.live_of(Slot::Pick), Some(PICK_DEFAULT));
            }
            let expect: HashSet<Chord> = [DEFAULT, PICK_DEFAULT].into_iter().collect();
            assert_eq!(*held.borrow(), expect, "commit={commit}");
        }
    }

    /// Refuses chords in a set the test can change after start-up (another app grabbing a chord).
    struct Grabbable {
        taken: Rc<RefCell<HashSet<Chord>>>,
    }

    impl HotkeyRegistrar for Grabbable {
        fn register(&mut self, chord: Chord) -> Result<(), RegisterError> {
            if self.taken.borrow().contains(&chord) {
                Err(RegisterError::InUse)
            } else {
                Ok(())
            }
        }

        fn unregister(&mut self, _chord: Chord) {}
    }

    #[test]
    fn swap_all_rollback_that_cannot_retake_a_chord_stops_reporting_it_live() {
        // Refusal path: in an exchange, the new pick chord (the old show / hide chord) was grabbed
        // while free, so neither it nor its rollback registers.
        let taken: Rc<RefCell<HashSet<Chord>>> = Rc::default();
        let reg = Box::new(Grabbable {
            taken: taken.clone(),
        });
        let (mut rt, _) = HotkeyRuntime::startup_both(Some(reg), None, None);
        taken.borrow_mut().insert(DEFAULT);
        let err = rt
            .begin_swap_all(Some(PICK_DEFAULT), Some(DEFAULT))
            .unwrap_err();
        assert_eq!(
            err,
            "Ctrl+Shift+Z is in use by another app. Ctrl+Shift+F still works; nothing was applied. Ctrl+Shift+Z could not be registered again."
        );
        assert_eq!(rt.live_of(Slot::Toggle), None);
        assert_eq!(rt.slot_for_id(DEFAULT.id()), None);
        assert_eq!(rt.live_of(Slot::Pick), Some(PICK_DEFAULT));
        assert!(
            rt.failure_line()
                .is_some_and(|l| l.contains("Ctrl+Shift+Z unavailable"))
        );

        // Abort path: the exchange registered, then a write failed and a freed chord was gone.
        let taken: Rc<RefCell<HashSet<Chord>>> = Rc::default();
        let reg = Box::new(Grabbable {
            taken: taken.clone(),
        });
        let (mut rt, _) = HotkeyRuntime::startup_both(Some(reg), None, None);
        rt.begin_swap_all(Some(PICK_DEFAULT), Some(DEFAULT))
            .unwrap();
        taken.borrow_mut().insert(PICK_DEFAULT);
        assert_eq!(
            rt.abort_swap_all().as_deref(),
            Some("Ctrl+Shift+F could not be registered again.")
        );
        assert_eq!(rt.live_of(Slot::Toggle), Some(DEFAULT));
        assert_eq!(rt.live_of(Slot::Pick), None);
        assert!(rt.tooltip().contains("Ctrl+Shift+F unavailable"));
    }

    #[test]
    fn swap_all_to_the_other_slots_chord_without_it_moving_is_refused() {
        let (reg, log) = fake(&[]);
        let (mut rt, _) = HotkeyRuntime::startup_both(Some(reg), None, None);
        log.borrow_mut().clear();
        assert_eq!(
            rt.begin_swap_all(Some(PICK_DEFAULT), None),
            Err("Ctrl+Shift+F is already the Pick item chord; nothing was applied.".to_string())
        );
        assert!(entries(&log).is_empty());
    }

    #[test]
    fn swap_all_unchanged_slot_makes_no_call() {
        let (reg, log) = fake(&[]);
        let (mut rt, _) = HotkeyRuntime::startup_both(Some(reg), None, None);
        log.borrow_mut().clear();
        rt.begin_swap_all(Some(DEFAULT), Some(PICK_DEFAULT))
            .unwrap();
        rt.finish_swap_all();
        assert!(entries(&log).is_empty());
    }

    #[test]
    fn swap_all_on_a_toggle_only_runtime_matches_the_single_swap() {
        let (reg, log) = fake(&[CTRL_ALT_K]);
        let (mut rt, _) = HotkeyRuntime::startup(Some(reg), None);
        log.borrow_mut().clear();
        assert_eq!(
            rt.begin_swap_all(Some(CTRL_ALT_K), None),
            Err("Ctrl+Alt+K is in use by another app. Ctrl+Shift+Z still works; nothing was applied."
                .to_string())
        );
        rt.begin_swap_all(Some(ALT_J), None).unwrap();
        rt.finish_swap_all();
        assert_eq!(
            entries(&log),
            [
                "register Ctrl+Alt+K",
                "register Alt+J",
                "unregister Ctrl+Shift+Z"
            ]
        );
        let err = rt.begin_swap_all(None, Some(CTRL_ALT_P)).unwrap_err();
        assert_eq!(
            err,
            "Ctrl+Alt+P could not be registered (the hotkey service is unavailable); nothing was applied."
        );
    }

    #[test]
    fn release_unregisters_both_chords_once() {
        let (reg, log) = fake(&[]);
        let (mut rt, _) = HotkeyRuntime::startup_both(Some(reg), None, None);
        log.borrow_mut().clear();
        rt.release();
        assert_eq!(
            entries(&log),
            ["unregister Ctrl+Shift+Z", "unregister Ctrl+Shift+F"]
        );
        rt.release();
        assert_eq!(entries(&log).len(), 2);
    }

    #[test]
    fn inert_runtime_shows_without_registering() {
        let rt = HotkeyRuntime::inert(CTRL_ALT_K, "screenshot mode");
        assert_eq!(rt.live(), None);
        assert_eq!(rt.shown(), CTRL_ALT_K);
        assert_eq!(
            rt.failure_line().as_deref(),
            Some("FerrisFilter — Ctrl+Alt+K unavailable: screenshot mode")
        );
    }
}

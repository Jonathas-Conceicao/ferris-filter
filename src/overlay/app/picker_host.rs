//! Hosts the picker view: an immediate viewport (`Pick item`) over the game in the product, a
//! centred panel inside the root window in screenshots and tests.
//!
//! The viewport is placed and styled with the Win32 wrappers of `overlay::win` (tool window, topmost,
//! shown without activation) and is never shown, hidden or closed with egui viewport commands: it
//! lives exactly as long as `show_viewport_immediate` is called each frame, and a raw hide keeps it
//! alive while a root popup is up or the overlay is concealed. An OS close request (Alt+F4) is
//! answered with `CancelClose` and handled as Cancel, so the window only goes away when the pick
//! ends; a cached handle that no longer names a live window of ours is dropped and found again.
//! The window is moved and resized with Win32 to fit the picker's lines (the viewport builder
//! never changes, so egui never recreates it). It stays opaque: eframe 0.36's wgpu painter only
//! offers a transparent surface when the root window is transparent too, and even then a
//! transparent child viewport shows white on Windows.
//! The view returns deferred actions; they are applied once, after it returns. The inspect view
//! (a pick's first view) is drawn in the same window, so New rule does not recreate it.

use egui::{
    Area, Context, Id, Order, Sense, UiBuilder, ViewportBuilder, ViewportCommand, ViewportId, pos2,
};

use crate::overlay::inspect_view::{InspectOutput, InspectViewIn, inspect_size, inspect_view};
use crate::overlay::picker_view::{
    PICKER_SIZE, PICKER_TITLE, PickerOutput, PickerViewIn, PickerViewState, picker_size,
    picker_view,
};
use crate::overlay::visibility::Visibility;
use crate::overlay::win;
use crate::skin::widgets::StatusKind;
use crate::skin::window::{DockPx, bottom_anchored_rect_px};

use super::picker_glue::{ConfirmView, PickEdit};

/// What to do to the picker's OS window this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HostEffect {
    None,
    Show,
    Hide,
}

/// Raw-hide the picker while the overlay is concealed or a root popup is up (so a popup is never
/// covered), show it again afterwards.
pub(super) fn host_effect(
    open: bool,
    root_visible: bool,
    popup_active: bool,
    shown: bool,
) -> HostEffect {
    if open && root_visible && !popup_active && !shown {
        HostEffect::Show
    } else if shown && (!open || !root_visible || popup_active) {
        HostEffect::Hide
    } else {
        HostEffect::None
    }
}

/// The host's own state.
#[derive(Default)]
pub(super) struct PickerHost {
    /// The picker's OS window, found by title once egui created it.
    window: Option<win::PickerWindow>,
    /// Whether the window is raw-shown (egui creates it visible).
    shown: bool,
    /// The picker size the window was last placed for; it follows the size while shown.
    placed: Option<egui::Vec2>,
    /// Draw as a panel in the root window (screenshots and tests).
    pub(super) panel: bool,
    /// Whether the root window was on screen when this frame started (see `show_picker`).
    pub(super) root_on_screen: bool,
    view: PickerViewState,
    #[cfg(test)]
    pub(super) inspect_probe: crate::overlay::inspect_view::InspectProbe,
}

impl PickerHost {
    /// Forget the window and the view state; called every frame no pick is open, so a stale
    /// handle is never reused.
    pub(super) fn reset(&mut self) {
        self.window = None;
        self.shown = false;
        self.placed = None;
        self.view = PickerViewState::default();
    }
}

/// Whether Confirm (a RULES-tab Apply that applies every tab's edits) may run. `rules` is the
/// RULES tab's bar; the Config and Economy refusals are read from the flags, because their bars
/// also go quiet when there is merely nothing to apply, which must not block a pick.
pub(in crate::overlay) fn picker_preflight(
    rules: &crate::overlay::shell::BarState,
    inputs: &crate::overlay::shell::ConfigBarInputs,
) -> Result<(), String> {
    if rules.apply.overwrite {
        return Err("the filter changed on disk".to_string());
    }
    if !rules.apply.enabled {
        return Err(rules.apply.tip.unwrap_or("Apply is blocked").to_string());
    }
    if inputs.tier_errors {
        return Err(crate::overlay::config_state::APPLY_BLOCKED_TOOLTIP.to_string());
    }
    if inputs.load_error {
        return Err(crate::overlay::shell::APPLY_LOAD_ERROR_TIP.to_string());
    }
    if inputs.config_invalid {
        return Err(crate::overlay::shell::OVERWRITE_CONFIG_INVALID_TIP.to_string());
    }
    Ok(())
}

fn picker_id() -> ViewportId {
    ViewportId::from_hash_of("ff-picker")
}

/// The picker window's builder; never changes, so egui never recreates the window (the inspect
/// view and the new-rule view share it).
fn picker_builder() -> ViewportBuilder {
    ViewportBuilder::default()
        .with_title(PICKER_TITLE)
        .with_always_on_top()
        .with_decorations(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_active(false)
        .with_inner_size(PICKER_SIZE)
}

/// How far below the monitor's centre the picker's bottom edge (the item icon) sits.
const ANCHOR_BELOW_CENTRE: f32 = 260.0;

/// The picker's physical-pixel rect for `size` on the game's monitor (else the primary one):
/// centred horizontally, its bottom edge fixed, so it grows upwards as lines open.
fn placement(size: egui::Vec2) -> Option<DockPx> {
    let m = win::target_monitor()?;
    let work = win::monitor_work_area_px(&m)?;
    Some(bottom_anchored_rect_px(
        work,
        win::monitor_scale(&m),
        size,
        ANCHOR_BELOW_CENTRE,
    ))
}

impl super::OverlayApp {
    pub(super) fn picker_window(&self) -> Option<&win::PickerWindow> {
        self.picker_host.window.as_ref()
    }

    /// Draw the picker for an open pick and apply what it returns. `preflight` is the Apply
    /// gate's verdict for Confirm.
    pub(super) fn show_picker(
        &mut self,
        ctx: &Context,
        preflight: Result<(), String>,
        popup_active: bool,
    ) {
        if self.pick.flow.is_none() {
            if self.pick.inspect.is_some() {
                self.show_inspect(ctx, popup_active);
            } else {
                self.picker_host.reset();
            }
            return;
        }
        let Some(confirm) = self.pick_confirm_view(preflight) else {
            return;
        };
        let skin = self.skin.clone();
        let style_names = self
            .working
            .as_ref()
            .map(|w| w.style_names())
            .unwrap_or_default();
        let panel = self.picker_host.panel;
        let root_visible = self.visibility != Visibility::Hidden;
        // eframe paints a root that was hidden or minimized when the frame was scheduled
        // outside its event loop, where a new viewport's window cannot be created (egui then
        // panics). So the picker's window is first created on a frame that started with the
        // root on screen (a reveal during this frame does not count); once it exists, frames
        // with the root hidden keep it alive as before.
        if !panel && self.picker_host.window.is_none() && !self.picker_host.root_on_screen {
            ctx.request_repaint();
            return;
        }
        let mut out = PickerOutput::default();
        let mut close = false;
        let size;
        {
            let Some(flow) = self.pick.flow.as_ref() else {
                return;
            };
            size = picker_size(&flow.item, &flow.state, &self.icons);
            let style_look = self.working.as_ref().and_then(|w| {
                w.style(flow.state.style()).map(|st| {
                    crate::overlay::style_lines::label_look(
                        &crate::overlay::style_lines::StyleView::from_style(st),
                        true,
                    )
                })
            });
            let sync_error = flow.sync_error.clone();
            let inline = match (&flow.confirm_error, &sync_error) {
                (Some((text, kind)), _) => Some((text.as_str(), *kind)),
                (None, Some(e)) => Some((e.as_str(), StatusKind::Warning)),
                _ => None,
            };
            let icons = &*self.icons;
            let cache = &mut self.icon_cache;
            let view = &mut self.picker_host.view;
            let mut input = PickerViewIn {
                item: &flow.item,
                state: &flow.state,
                style_names: &style_names,
                style_look,
                summary: flow.state.rule_spec().summary(),
                confirm_enabled: confirm.enabled,
                confirm_tooltip: &confirm.tooltip,
                inline,
                icons,
                icon_cache: cache,
                skin: &skin,
                keys_live: false,
            };
            if panel {
                let root = ctx.content_rect();
                let size = size.min(root.size());
                let at = root.center() - size / 2.0;
                Area::new(Id::new("ff-picker-panel"))
                    .order(Order::Foreground)
                    .fixed_pos(pos2(at.x, at.y))
                    .show(ctx, |ui| {
                        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                        let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
                        out = picker_view(&mut child, &mut input, view);
                    });
            } else {
                ctx.show_viewport_immediate(picker_id(), picker_builder(), |ui, _class| {
                    let (f, c) = ui.ctx().input(|i| {
                        (
                            i.viewport().focused == Some(true),
                            i.viewport().close_requested(),
                        )
                    });
                    close = c;
                    if c {
                        // Cancel decides; a refused Cancel must keep this very window.
                        ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
                    }
                    input.keys_live = f;
                    out = picker_view(ui, &mut input, view);
                });
            }
        }
        if close {
            out.cancel = true;
        }
        if !panel {
            self.place_picker(popup_active, root_visible, size);
            // Keep the picker repainting (also while raw-hidden, so egui keeps the window).
            ctx.request_repaint();
        }
        self.apply_picker_output(ctx, out, &confirm);
    }

    /// Draw the inspect view (in the same window as the picker, so New rule keeps it) and apply
    /// what it returns.
    fn show_inspect(&mut self, ctx: &Context, popup_active: bool) {
        let Some(content) = self.inspect_content() else {
            return;
        };
        let panel = self.picker_host.panel;
        let root_visible = self.visibility != Visibility::Hidden;
        // See `show_picker`: the window is first created on a frame that started on screen.
        if !panel && self.picker_host.window.is_none() && !self.picker_host.root_on_screen {
            ctx.request_repaint();
            return;
        }
        let skin = self.skin.clone();
        let mut out = InspectOutput::default();
        let mut close = false;
        let size;
        {
            let Some(inspect) = self.pick.inspect.as_ref() else {
                return;
            };
            size = inspect_size(&inspect.item, &content, &self.icons);
            let mut input = InspectViewIn {
                item: &inspect.item,
                content: &content,
                icons: &self.icons,
                icon_cache: &mut self.icon_cache,
                skin: &skin,
                keys_live: false,
            };
            #[cfg(test)]
            let probe = &mut self.picker_host.inspect_probe;
            if panel {
                let root = ctx.content_rect();
                let size = size.min(root.size());
                let at = root.center() - size / 2.0;
                Area::new(Id::new("ff-picker-panel"))
                    .order(Order::Foreground)
                    .fixed_pos(pos2(at.x, at.y))
                    .show(ctx, |ui| {
                        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                        let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
                        out = inspect_view(
                            &mut child,
                            &mut input,
                            #[cfg(test)]
                            probe,
                        );
                    });
            } else {
                ctx.show_viewport_immediate(picker_id(), picker_builder(), |ui, _class| {
                    let (f, c) = ui.ctx().input(|i| {
                        (
                            i.viewport().focused == Some(true),
                            i.viewport().close_requested(),
                        )
                    });
                    close = c;
                    if c {
                        ui.ctx().send_viewport_cmd(ViewportCommand::CancelClose);
                    }
                    input.keys_live = f;
                    out = inspect_view(
                        ui,
                        &mut input,
                        #[cfg(test)]
                        probe,
                    );
                });
            }
        }
        if close {
            out.close = true;
        }
        if !panel {
            self.place_picker(popup_active, root_visible, size);
            ctx.request_repaint();
        }
        self.apply_inspect_output(out);
    }

    /// Apply what the inspect view returned: a row click, then New rule, else Close.
    pub(super) fn apply_inspect_output(&mut self, out: InspectOutput) {
        if let Some((id, economy)) = out.open {
            self.pick_open_rule(id, economy);
        }
        if out.new_rule {
            self.pick_new_rule();
        } else if out.close {
            self.pick_close();
        }
    }

    /// Find the picker's OS window, place it and show or hide it as the host table says; while
    /// shown it follows `size` (the lines it holds).
    fn place_picker(&mut self, popup_active: bool, root_visible: bool, size: egui::Vec2) {
        // A window egui recreated has a new handle: never keep styling or hiding the old one.
        if self
            .picker_host
            .window
            .as_ref()
            .is_some_and(|h| !win::owns_window(h))
        {
            self.picker_host.window = None;
            self.picker_host.shown = false;
        }
        if self.picker_host.window.is_none() {
            if let Some(h) = win::find_own_window_by_title(PICKER_TITLE) {
                // egui created it visible.
                self.picker_host.shown = true;
                if root_visible
                    && !popup_active
                    && let Some(p) = placement(size)
                {
                    win::show_tool_noactivate(&h, p);
                    self.picker_host.placed = Some(size);
                }
                self.picker_host.window = Some(h);
            }
        }
        let Some(h) = self.picker_host.window.as_ref() else {
            return;
        };
        match host_effect(true, root_visible, popup_active, self.picker_host.shown) {
            HostEffect::Show => {
                if let Some(p) = placement(size) {
                    win::show_tool_noactivate(h, p);
                    self.picker_host.placed = Some(size);
                }
                self.picker_host.shown = true;
            }
            HostEffect::Hide => {
                win::hide_window(h);
                self.picker_host.shown = false;
            }
            HostEffect::None => {
                // The monitor is only asked when the size changed (a line opened or closed).
                if self.picker_host.shown
                    && self.picker_host.placed != Some(size)
                    && let Some(p) = placement(size)
                {
                    win::move_window(h, p);
                    self.picker_host.placed = Some(size);
                }
            }
        }
    }

    /// Apply what the picker returned, once: edits in order, then Cancel, else Confirm.
    pub(super) fn apply_picker_output(
        &mut self,
        ctx: &Context,
        out: PickerOutput,
        confirm: &ConfirmView,
    ) {
        if let Some(step) = out.rarity_op {
            self.pick_edit(PickEdit::RarityOp(step));
        }
        if let Some(step) = out.rarity_value {
            self.pick_edit(PickEdit::RarityValue(step));
        }
        if let Some((id, v)) = out.slider {
            self.pick_edit(PickEdit::Slider(id, v));
        }
        if let Some(s) = out.style {
            self.pick_edit(PickEdit::Style(s));
        }
        if let Some(n) = out.name {
            self.pick_edit(PickEdit::Name(n));
        }
        if let Some(id) = out.advance {
            self.pick_edit(PickEdit::Advance(id));
        }
        if let Some(id) = out.retreat {
            self.pick_edit(PickEdit::Retreat(id));
        }
        // Escape: hide both windows and keep the pick, as the show / hide chord does.
        if out.hide && self.visibility != Visibility::Hidden {
            self.toggle_requested = true;
        }
        if out.cancel {
            self.pick_cancel();
        } else if out.confirm {
            // `confirm` predates this frame's edits: an edit the model refused, or a spec the
            // document does not hold, must not be applied as the last good rule.
            // The Apply gate's own verdict stays the one computed before the view ran.
            let still = self.pick_confirm_view(Ok(())).is_some_and(|v| v.enabled);
            self.pick_confirm(ctx, confirm.enabled && still);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::picker_glue::tests::{item_text, open_new, pick_app, text};
    use super::*;

    #[test]
    fn effect_table() {
        for bits in 0..16u8 {
            let (open, vis, pop, shown) =
                (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0, bits & 8 != 0);
            let want = if open && vis && !pop && !shown {
                HostEffect::Show
            } else if shown && (!open || !vis || pop) {
                HostEffect::Hide
            } else {
                HostEffect::None
            };
            assert_eq!(host_effect(open, vis, pop, shown), want, "{bits:04b}");
        }
        assert_eq!(host_effect(true, true, false, false), HostEffect::Show);
        assert_eq!(host_effect(true, true, true, true), HostEffect::Hide);
    }

    const FILTER: &str = "Show\n\tClass \"Rings\"\n\tSetFontSize 30\n\nHide\n\tClass \"Belts\"\n";

    fn opened() -> (
        super::super::OverlayApp,
        egui::Context,
        tempfile::TempDir,
        tempfile::TempDir,
    ) {
        let (mut app, ctx, h, g) = pick_app(FILTER);
        app.picker_host.panel = true;
        open_new(&mut app, "rare-body-armour-sockets.txt");
        assert!(app.pick_open());
        (app, ctx, h, g)
    }

    fn on() -> ConfirmView {
        ConfirmView {
            enabled: true,
            tooltip: String::new(),
        }
    }

    #[test]
    fn advance_changes_the_pending_rule() {
        let (mut app, ctx, _h, _g) = opened();
        let before = text(&app);
        let id = app.pick.flow.as_ref().unwrap().state.chips()[0].id;
        app.apply_picker_output(
            &ctx,
            PickerOutput {
                advance: Some(id),
                ..Default::default()
            },
            &on(),
        );
        assert!(app.pick_open());
        assert_ne!(text(&app), before);
    }

    #[test]
    fn cancel_ends_the_flow_byte_exactly() {
        let (mut app, ctx, _h, _g) = pick_app(FILTER);
        app.picker_host.panel = true;
        let before = text(&app);
        open_new(&mut app, "rare-body-armour-sockets.txt");
        app.apply_picker_output(
            &ctx,
            PickerOutput {
                cancel: true,
                ..Default::default()
            },
            &on(),
        );
        assert!(!app.pick_open());
        assert_eq!(text(&app), before);
    }

    #[test]
    fn disabled_confirm_does_nothing() {
        let (mut app, ctx, _h, g) = opened();
        let disk = std::fs::read_to_string(g.path().join("dynamic.filter")).unwrap();
        app.apply_picker_output(
            &ctx,
            PickerOutput {
                confirm: true,
                ..Default::default()
            },
            &ConfirmView {
                enabled: false,
                tooltip: "no".into(),
            },
        );
        assert!(app.pick_open());
        assert_eq!(
            std::fs::read_to_string(g.path().join("dynamic.filter")).unwrap(),
            disk
        );
    }

    #[test]
    fn confirm_applies_and_name_goes_first() {
        let (mut app, ctx, _h, g) = opened();
        app.apply_picker_output(
            &ctx,
            PickerOutput {
                name: Some("Mine".into()),
                confirm: true,
                ..Default::default()
            },
            &on(),
        );
        assert!(!app.pick_open());
        let disk = std::fs::read_to_string(g.path().join("dynamic.filter")).unwrap();
        assert!(disk.contains("# ff:name Mine"), "{disk}");
    }

    /// An edit in the same frame as Confirm that leaves the rule unwritable keeps the pick open
    /// and writes nothing.
    #[test]
    fn confirm_after_a_refused_edit_in_the_same_frame_does_nothing() {
        let (mut app, ctx, _h, g) = opened();
        let chips: Vec<_> = app
            .pick
            .flow
            .as_ref()
            .unwrap()
            .state
            .chips()
            .iter()
            .map(|c| c.id)
            .collect();
        let off = |app: &super::super::OverlayApp, id| {
            app.pick
                .flow
                .as_ref()
                .unwrap()
                .state
                .chip(id)
                .unwrap()
                .stage()
                .is_off()
        };
        // Defences first: Base may not sit at Off while it is on.
        let mut order = chips.clone();
        order.sort_by_key(|id| *id != crate::picker::entries::EntryId::Defences);
        for id in order {
            for _ in 0..30 {
                if off(&app, id) {
                    break;
                }
                app.pick_edit(PickEdit::Advance(id));
            }
        }
        while app
            .pick
            .flow
            .as_ref()
            .unwrap()
            .state
            .rarity_value()
            .is_some()
        {
            app.pick_edit(PickEdit::RarityValue(crate::picker::state::Step::Next));
        }
        let chip = chips[0];
        app.pick_edit(PickEdit::Advance(chip));
        assert!(app.pick_confirm_view(Ok(())).unwrap().enabled);
        let disk = std::fs::read_to_string(g.path().join("dynamic.filter")).unwrap();
        app.apply_picker_output(
            &ctx,
            PickerOutput {
                retreat: Some(chip),
                confirm: true,
                ..Default::default()
            },
            &on(),
        );
        assert!(off(&app, chip));
        assert!(app.pick_open());
        assert!(app.pick.flow.as_ref().unwrap().sync_error.is_some());
        assert_eq!(
            std::fs::read_to_string(g.path().join("dynamic.filter")).unwrap(),
            disk
        );
    }

    /// Draw one frame of the open pick as a panel.
    fn frame(app: &mut super::super::OverlayApp, ctx: &egui::Context) {
        ctx.run_ui(egui::RawInput::default(), |ui| {
            app.show_picker(ui.ctx(), Ok(()), false);
        })
        .drop_without_applying_deltas();
    }

    #[test]
    fn inspect_panel_draws_rows_and_its_buttons_lead_on() {
        let (mut app, ctx, _h, _g) = pick_app(FILTER.replace("Belts", "Body Armours").as_str());
        app.picker_host.panel = true;
        let before = text(&app);
        app.open_pick_text(item_text("rare-body-armour-sockets.txt"));
        frame(&mut app, &ctx);
        let probe = &app.picker_host.inspect_probe;
        assert_eq!(probe.rows.len(), 1, "the Hide rule catches the armour");
        assert!(probe.new_rule.is_some() && probe.close.is_some());
        // A row click keeps the view open.
        let id = probe.rows[0].0;
        app.apply_inspect_output(InspectOutput {
            open: Some((id, false)),
            ..Default::default()
        });
        assert!(app.pick.inspect.is_some());
        assert_eq!(app.list.expanded, Some(id));
        // New rule moves to the picker in the same window.
        app.apply_inspect_output(InspectOutput {
            new_rule: true,
            ..Default::default()
        });
        assert!(app.pick.flow.is_some() && app.pick.inspect.is_none());
        frame(&mut app, &ctx);
        assert_ne!(text(&app), before);
        // Cancel from there ends the pick as a whole.
        app.apply_picker_output(
            &ctx,
            PickerOutput {
                cancel: true,
                ..Default::default()
            },
            &on(),
        );
        assert!(!app.pick_open());
        assert_eq!(text(&app), before);
    }

    #[test]
    fn inspect_close_ends_the_pick() {
        let (mut app, ctx, _h, _g) = pick_app(FILTER);
        app.picker_host.panel = true;
        let before = text(&app);
        app.open_pick_text(item_text("rare-body-armour-sockets.txt"));
        frame(&mut app, &ctx);
        app.apply_inspect_output(InspectOutput {
            close: true,
            ..Default::default()
        });
        assert!(!app.pick_open());
        assert_eq!(text(&app), before);
    }

    #[test]
    fn reset_clears_the_cached_state() {
        let mut h = PickerHost {
            shown: true,
            panel: true,
            placed: Some(egui::vec2(420.0, 500.0)),
            ..Default::default()
        };
        h.reset();
        assert!(h.window.is_none() && !h.shown && h.placed.is_none());
        assert!(h.panel);
    }
}

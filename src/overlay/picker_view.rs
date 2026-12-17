//! The picker view, drawn like the game's item tooltip: the header plate of the item's frame
//! type (name, base), centred lines separated by the frame's separators, the Style / Name /
//! summary / Cancel / Confirm footer, and the item icon under the tooltip, its top edge covered
//! like the item the game's tooltip hovers over. Drawn against a plain `&mut Ui` so any host can
//! show it (the picker viewport in the product, a panel in screenshots and tests).
//!
//! The view never mutates the model. It reads a [`PickerViewIn`] and returns a [`PickerOutput`]
//! of deferred actions that the host applies once (house rule: collect, then apply). Its only own
//! state is [`PickerViewState`] (the name field's draft). [`picker_size`] is the size the lines
//! need, so the host can fit the window to them.

use egui::text::LayoutJob;
use egui::{
    Align, Color32, FontId, Id, Key, Layout, Rect, Sense, TextFormat, Ui, UiBuilder, Vec2, pos2,
    vec2,
};

use crate::item_icons::ItemIcons;
use crate::picker::entries::{ANY_LABEL, EntryId};
use crate::picker::item::{Item, ItemRarity};
use crate::picker::state::{Chip, PickerState, RarityOp, Step};
use crate::skin::Skin;
use crate::skin::editor::{LabelLook, ff_item_label};
use crate::skin::fonts::small_caps;
use crate::skin::item_icon::{IconCache, fallback_cells, item_icon_size, paint_item_icon_of};
use crate::skin::slice;
use crate::skin::textures::ThreeSlice;
use crate::skin::widgets::{
    StatusKind, ff_button_ex, ff_dropdown, ff_slider, ff_status, ff_text_field_id,
};

/// The tooltip's width.
pub(crate) const TOOLTIP_W: f32 = 420.0;
/// The size the picker viewport is created with; the host then fits it to [`picker_size`].
pub(crate) const PICKER_SIZE: Vec2 = vec2(TOOLTIP_W, 600.0);

/// The accessible window name. It must not contain "path of exile": the game-title matcher would
/// take the picker for the game.
pub(crate) const PICKER_TITLE: &str = "Pick item";

/// Side padding of the lines and footer inside the tooltip.
pub(crate) const PAD: f32 = 16.0;
/// A text line.
pub(crate) const LINE_H: f32 = 24.0;
/// A slider under its number line.
const SLIDER_H: f32 = 26.0;
/// Width of a number line's slider.
const SLIDER_W: f32 = 280.0;
/// A separator line (art plus the space around it).
pub(crate) const SEP_H: f32 = 16.0;
/// A footer control row.
pub(crate) const CONTROL_H: f32 = 34.0;
/// The summary line.
const SUMMARY_H: f32 = 22.0;
/// Space under the header plate and above the tooltip's bottom edge.
pub(crate) const GAP_TOP: f32 = 6.0;
pub(crate) const GAP_BOTTOM: f32 = 10.0;
/// Space between footer rows.
pub(crate) const FOOTER_GAP: f32 = 6.0;
/// One inventory cell of the item icon.
const ICON_CELL: f32 = 36.0;
/// The divider between the tooltip and the icon under it.
const ICON_DIVIDER_H: f32 = 16.0;
/// Space under the icon.
const ICON_GAP_BOTTOM: f32 = 8.0;
/// The style dropdown's width; the label preview takes the rest of the row.
const STYLE_W: f32 = 170.0;

/// The tooltip's ground (the game's is a near-black, slightly translucent plate).
pub(crate) const GROUND: Color32 = Color32::from_rgba_premultiplied(4, 4, 4, 235);
/// The picker window's own ground around the icon, the same near-black as the tooltip so the
/// two read as one plate (the viewport is opaque: eframe 0.36 on Windows draws a transparent
/// viewport white).
pub(crate) const WINDOW_GROUND: Color32 = Color32::from_rgb(4, 4, 4);
/// A line's label (the game's grey).
pub(crate) const LABEL: Color32 = Color32::from_rgb(127, 127, 127);
/// A line's value (the game's augmented blue).
pub(crate) const VALUE: Color32 = Color32::from_rgb(136, 136, 255);
/// `Any`: no condition.
pub(crate) const ANY: Color32 = Color32::from_rgb(80, 80, 80);
/// `Corrupted: Yes` (the game's red).
pub(crate) const CORRUPTED: Color32 = Color32::from_rgb(210, 0, 0);
/// `Corrupted: No`.
pub(crate) const NOT_CORRUPTED: Color32 = Color32::from_rgb(230, 230, 230);
/// The band under a hovered line.
const HOVER_BAND: Color32 = Color32::from_rgba_premultiplied(28, 26, 20, 28);
/// Its outline.
const HOVER_EDGE: Color32 = Color32::from_rgba_premultiplied(60, 52, 30, 60);
/// How long a still pointer waits for a line's tooltip.
pub(crate) const TIP_DELAY: f32 = 0.25;

const CYCLE_TIP: &str = "Click: next · Right-click: previous";
const SLIDER_TIP: &str = "Click: Any / item value";

/// What a host passes in each frame.
pub(crate) struct PickerViewIn<'a> {
    pub(crate) item: &'a Item,
    pub(crate) state: &'a PickerState,
    /// Every style name the picker may choose, in file order.
    pub(crate) style_names: &'a [String],
    /// How the chosen style draws a label (for the preview), when the style is known.
    pub(crate) style_look: Option<LabelLook>,
    /// The one-line rule summary.
    pub(crate) summary: String,
    pub(crate) confirm_enabled: bool,
    /// The Confirm button's tooltip (the reason when it is disabled).
    pub(crate) confirm_tooltip: &'a str,
    /// The `Not applied:` line, which replaces the summary in its slot.
    pub(crate) inline: Option<(&'a str, StatusKind)>,
    pub(crate) icons: &'a ItemIcons,
    pub(crate) icon_cache: &'a mut IconCache,
    pub(crate) skin: &'a Skin,
    /// Whether Escape / Enter belong to this view this frame (the host passes the picker
    /// viewport's own focus; never a global key hook).
    pub(crate) keys_live: bool,
}

/// The view's own state.
#[derive(Default)]
pub(crate) struct PickerViewState {
    /// The name field's text while it is being edited.
    name_draft: Option<String>,
    #[cfg(test)]
    pub(crate) probe: Probe,
}

/// Where the last frame put the controls, for tests.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct Probe {
    /// Every clickable line (the Base line in the header too).
    pub(crate) lines: Vec<(EntryId, Rect)>,
    pub(crate) sliders: Vec<(EntryId, Rect)>,
    pub(crate) op: Option<Rect>,
    pub(crate) value: Option<Rect>,
    pub(crate) style: Option<Rect>,
    pub(crate) name: Option<Rect>,
    pub(crate) confirm: Option<Rect>,
    pub(crate) cancel: Option<Rect>,
    pub(crate) tooltip: Option<Rect>,
    pub(crate) icon: Option<Rect>,
}

/// What the user asked for this frame; the host applies it.
#[derive(Default, Debug, PartialEq)]
pub(crate) struct PickerOutput {
    /// A click on a line: the next stage, or a slider's toggle.
    pub(crate) advance: Option<EntryId>,
    /// A right-click on a line: the previous stage, or a slider's toggle.
    pub(crate) retreat: Option<EntryId>,
    /// A slider moved; `None` is `Any`.
    pub(crate) slider: Option<(EntryId, Option<u32>)>,
    pub(crate) rarity_op: Option<Step>,
    pub(crate) rarity_value: Option<Step>,
    pub(crate) style: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) confirm: bool,
    pub(crate) cancel: bool,
    /// Escape: hide both windows, keeping the pick (like the show / hide chord).
    pub(crate) hide: bool,
}

// ---- pure layout decisions ----

/// The tooltip frame type (`data/balance/itemframetype.datc64`), which picks the header plate,
/// the separator and the name colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FrameType {
    Normal,
    Magic,
    Rare,
    Unique,
    Gem,
    Currency,
    Quest,
}

/// The item's frame type, as the game picks it.
pub(crate) fn frame_type(item: &Item) -> FrameType {
    let quest =
        |c: &Option<String>| c.as_deref() == Some(crate::picker::entries::QUEST_ITEMS_CLASS);
    if quest(&item.filter_class) || quest(&item.item_class) {
        return FrameType::Quest;
    }
    match item.rarity {
        ItemRarity::Normal => FrameType::Normal,
        ItemRarity::Magic => FrameType::Magic,
        ItemRarity::Rare => FrameType::Rare,
        ItemRarity::Unique => FrameType::Unique,
        ItemRarity::Gem => FrameType::Gem,
        ItemRarity::Currency => FrameType::Currency,
    }
}

/// The frame type's name colour (from the frame table).
pub(crate) fn name_colour(f: FrameType) -> Color32 {
    match f {
        FrameType::Normal => Color32::from_rgb(200, 200, 200),
        FrameType::Magic => Color32::from_rgb(123, 151, 255),
        FrameType::Rare => Color32::from_rgb(255, 225, 87),
        FrameType::Unique => Color32::from_rgb(241, 107, 34),
        FrameType::Gem => Color32::from_rgb(27, 162, 155),
        FrameType::Currency => Color32::from_rgb(170, 158, 130),
        FrameType::Quest => Color32::from_rgb(74, 230, 58),
    }
}

/// What the header plate holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HeaderKind {
    /// The name, then the Base line (a Rare or Unique with its own name).
    NameAndBase,
    /// The Base line only (an unidentified Rare or Unique: no name).
    BaseOnly,
    /// The full name; the Base line follows under the plate.
    NameOnly,
}

pub(crate) fn header_kind(item: &Item) -> HeaderKind {
    match frame_type(item) {
        FrameType::Rare | FrameType::Unique => {
            if !item.unidentified && item.base_line.is_some() && !item.name.is_empty() {
                HeaderKind::NameAndBase
            } else {
                HeaderKind::BaseOnly
            }
        }
        // A name that is just the base (currency, most normal items, gems) would read twice:
        // the header itself is then the Base line.
        _ if item.name.is_empty() || Some(item.name.as_str()) == item.display_base() => {
            HeaderKind::BaseOnly
        }
        _ => HeaderKind::NameOnly,
    }
}

/// The header plate's height: the 4K art at half size.
pub(crate) fn header_h(kind: HeaderKind) -> f32 {
    match kind {
        HeaderKind::NameAndBase => 119.0 / 2.0,
        _ => 74.0 / 2.0,
    }
}

/// One row of the tooltip below the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Row {
    /// The Base line under a one-line header.
    Base,
    Rarity,
    Line(EntryId),
    /// A number line's slider (only while it is not `Any`).
    Slider(EntryId),
    Separator,
    Style,
    Name,
    Summary,
    Buttons,
}

impl Row {
    fn height(self) -> f32 {
        match self {
            Row::Base | Row::Rarity | Row::Line(_) => LINE_H,
            Row::Slider(_) => SLIDER_H,
            Row::Separator => SEP_H,
            Row::Style | Row::Name | Row::Buttons => CONTROL_H + FOOTER_GAP,
            Row::Summary => SUMMARY_H + FOOTER_GAP,
        }
    }
}

/// The number lines, in order.
const NUMBER_LINES: [EntryId; 5] = [
    EntryId::Quality,
    EntryId::Sockets,
    EntryId::StackSize,
    EntryId::WaystoneTier,
    EntryId::UnidentifiedTier,
];

/// The rows under the header, top to bottom.
pub(crate) fn rows(item: &Item, state: &PickerState) -> Vec<Row> {
    let mut v = Vec::new();
    if header_kind(item) == HeaderKind::NameOnly && state.chip(EntryId::Base).is_some() {
        v.push(Row::Base);
    }
    if state.rarity_available() {
        v.push(Row::Rarity);
    }
    if state.chip(EntryId::Defences).is_some() {
        v.push(Row::Line(EntryId::Defences));
    }
    let numbers: Vec<&Chip> = NUMBER_LINES
        .iter()
        .filter_map(|id| state.chip(*id))
        .collect();
    if !numbers.is_empty() {
        v.push(Row::Separator);
        for c in numbers {
            v.push(Row::Line(c.id));
            if c.slider().is_some_and(|s| s.value.is_some()) {
                v.push(Row::Slider(c.id));
            }
        }
    }
    if state.chip(EntryId::Corrupted).is_some() {
        v.push(Row::Separator);
        v.push(Row::Line(EntryId::Corrupted));
    }
    v.push(Row::Separator);
    v.extend([Row::Style, Row::Name, Row::Summary, Row::Buttons]);
    v
}

/// The item icon's size (its inventory footprint).
fn icon_size(item: &Item, icons: &ItemIcons) -> Vec2 {
    // A unique fills its base's footprint; its own cells only stand in for an unknown base.
    let known_base = item.display_base().and_then(|b| icons.lookup(b)).is_some();
    let cells = match item.unique_name().and_then(|u| icons.lookup_unique(u)) {
        Some(u) if !known_base => u.cells,
        _ => fallback_cells(icons, item.display_base(), item.filter_class.as_deref()),
    };
    item_icon_size(cells, ICON_CELL)
}

/// The tooltip's height (header plate to bottom edge).
fn tooltip_h(item: &Item, state: &PickerState) -> f32 {
    header_h(header_kind(item))
        + GAP_TOP
        + rows(item, state).iter().map(|r| r.height()).sum::<f32>()
        + GAP_BOTTOM
}

/// The whole picker: the tooltip, the divider and the icon under it.
pub(crate) fn picker_size(item: &Item, state: &PickerState, icons: &ItemIcons) -> Vec2 {
    shell_size(item, icons, tooltip_h(item, state))
}

/// The name shown in the header: the item's name, else its base.
pub(crate) fn shown_name(item: &Item) -> &str {
    if item.name.is_empty() {
        item.display_base().unwrap_or("Item")
    } else {
        &item.name
    }
}

/// The Rarity operator as drawn: `==` reads `=`.
pub(crate) fn op_text(op: RarityOp) -> &'static str {
    match op {
        RarityOp::Eq => "=",
        o => o.symbol(),
    }
}

/// Whether a line is `Corrupted: Yes`.
fn corrupted_yes(chip: &Chip) -> bool {
    chip.id == EntryId::Corrupted && chip.is_on() && chip.stage().label() == "Yes"
}

/// A line's value text and colour: `Any` dim, Corrupted Yes red and No white, else the value
/// colour.
pub(crate) fn line_value(chip: &Chip) -> (String, Color32) {
    let stage = chip.stage();
    if stage.is_off() {
        return (ANY_LABEL.to_string(), ANY);
    }
    let colour = if corrupted_yes(chip) {
        CORRUPTED
    } else if chip.id == EntryId::Corrupted {
        NOT_CORRUPTED
    } else {
        VALUE
    };
    (stage.label().to_string(), colour)
}

/// The tooltip text of a clickable line.
pub(crate) fn line_tip(chip: &Chip) -> &'static str {
    if chip.slider().is_some() {
        SLIDER_TIP
    } else {
        CYCLE_TIP
    }
}

/// One row of text, cut with an ellipsis past `width`; line breaks flattened to spaces.
pub(crate) fn one_line(text: &str, font: FontId, color: Color32, width: f32) -> LayoutJob {
    let mut job = LayoutJob::single_section(
        text.replace(['\n', '\r'], " "),
        TextFormat::simple(font, color),
    );
    job.wrap = egui::text::TextWrapping {
        max_width: width.max(0.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    job
}

pub(crate) fn line_font() -> FontId {
    small_caps(18.0)
}

// ---- drawing ----

/// Draws the picker into `ui` (its `max_rect` is the whole window) and returns what the user
/// asked for.
pub(crate) fn picker_view(
    ui: &mut Ui,
    input: &mut PickerViewIn,
    view: &mut PickerViewState,
) -> PickerOutput {
    let mut out = PickerOutput::default();
    let state = input.state;
    let item = input.item;
    let ctx = ui.ctx().clone();
    let name_id: Id = ui.id().with("picker-name");
    #[cfg(test)]
    {
        view.probe = Probe::default();
    }

    // Keys first, before any dropdown of this frame is drawn: a dropdown closed by this very
    // Escape press still counts as open, so the press does not also cancel.
    let popup_open = egui::Popup::is_any_open(&ctx);
    let name_focused = ctx.memory(|m| m.has_focus(name_id));
    if input.keys_live {
        let (esc, enter) = ctx.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::Enter)));
        // Escape hides, from the Name field too; it never cancels or confirms. With a dropdown
        // open it only closes the dropdown.
        if esc && !popup_open {
            out.hide = true;
        }
        if enter && input.confirm_enabled && !popup_open && !name_focused {
            out.confirm = true;
        }
    }

    // The hover band shows at once; the line's tooltip follows shortly, also while moving.
    ui.style_mut().interaction.tooltip_delay = TIP_DELAY;
    ui.style_mut().interaction.show_tooltips_only_when_still = false;

    let shell = paint_shell(
        ui,
        input.skin,
        input.icons,
        input.icon_cache,
        item,
        tooltip_h(item, state),
    );
    let painter = ui.painter().clone();
    let (frame, kind, tip_rect, plate) = (shell.frame, shell.kind, shell.tip_rect, shell.plate);
    #[cfg(test)]
    {
        view.probe.tooltip = Some(tip_rect);
        view.probe.icon = Some(shell.icon_rect);
    }
    let colour = name_colour(frame);
    let text_w = TOOLTIP_W - 2.0 * 44.0;
    match kind {
        HeaderKind::NameAndBase => {
            let half = plate.height() / 2.0;
            let top = Rect::from_min_size(plate.min + vec2(0.0, 3.0), vec2(TOOLTIP_W, half - 2.0));
            let bottom = Rect::from_min_size(
                pos2(plate.min.x, plate.min.y + half - 1.0),
                vec2(TOOLTIP_W, half - 2.0),
            );
            // Name and base are one click target: both lines light up together, and the
            // name dims once the Base line no longer names this exact base.
            let exact = state.chip(EntryId::Base).is_none_or(|c| c.at() == 0);
            let name_colour = if exact { colour } else { ANY };
            centred_text(
                ui,
                top,
                shown_name(item),
                small_caps(20.0),
                name_colour,
                text_w,
            );
            let band = plate.shrink2(vec2(PAD, 2.0));
            base_line(ui, bottom, band, state, colour, text_w, &mut out, view);
        }
        HeaderKind::BaseOnly if state.chip(EntryId::Base).is_some() => {
            let band = line_band(plate);
            base_line(ui, plate, band, state, colour, text_w, &mut out, view);
        }
        HeaderKind::BaseOnly => {
            centred_text(
                ui,
                plate,
                shown_name(item),
                small_caps(20.0),
                colour,
                text_w,
            );
        }
        HeaderKind::NameOnly => {
            centred_text(
                ui,
                plate,
                shown_name(item),
                small_caps(20.0),
                colour,
                text_w,
            );
        }
    }

    // Lines.
    let inner_w = TOOLTIP_W - 2.0 * PAD;
    let mut y = plate.max.y + GAP_TOP;
    let footer_ui_rect =
        |y: f32, h: f32| Rect::from_min_size(pos2(tip_rect.min.x + PAD, y), vec2(inner_w, h));
    for row in rows(item, state) {
        let h = row.height();
        let rect = Rect::from_min_size(pos2(tip_rect.min.x, y), vec2(TOOLTIP_W, h));
        match row {
            Row::Base => base_line(
                ui,
                rect,
                line_band(rect),
                state,
                colour,
                text_w,
                &mut out,
                view,
            ),
            Row::Rarity => rarity_line(ui, rect, state, &mut out, view),
            Row::Line(id) => {
                if let Some(chip) = state.chip(id) {
                    chip_line(ui, rect, chip, &mut out, view);
                }
            }
            Row::Slider(id) => {
                if let Some(chip) = state.chip(id) {
                    slider_row(ui, input.skin, rect, chip, &mut out, view);
                }
            }
            Row::Separator => {
                let tex = separator_art(input.skin, frame);
                let r = Rect::from_center_size(rect.center(), vec2(TOOLTIP_W - 40.0, 6.0));
                slice::paint_image(&painter, tex, r, Color32::WHITE);
            }
            Row::Style => style_row(
                ui,
                input,
                footer_ui_rect(y, CONTROL_H),
                colour,
                &mut out,
                view,
            ),
            Row::Name => name_row(
                ui,
                input,
                footer_ui_rect(y, CONTROL_H),
                name_id,
                &mut out,
                view,
            ),
            Row::Summary => {
                let slot = footer_ui_rect(y, SUMMARY_H);
                match input.inline {
                    Some((text, kind)) => ff_status(ui, slot, text, kind),
                    None => ff_status(ui, slot, &input.summary, StatusKind::Info),
                };
            }
            Row::Buttons => buttons_row(ui, input, footer_ui_rect(y, CONTROL_H), &mut out, view),
        }
        y += h;
    }
    out
}

/// Where [`paint_shell`] put the tooltip's parts.
pub(crate) struct Shell {
    pub(crate) frame: FrameType,
    pub(crate) kind: HeaderKind,
    /// The tooltip, header plate to bottom edge.
    pub(crate) tip_rect: Rect,
    /// The header plate (its text is the caller's).
    pub(crate) plate: Rect,
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) icon_rect: Rect,
}

/// The parts every picker view shares: the window ground, the tooltip ground `tooltip_h` tall
/// with the item's header plate art, and under it the divider and the item icon.
pub(crate) fn paint_shell(
    ui: &mut Ui,
    skin: &Skin,
    icons: &ItemIcons,
    icon_cache: &mut IconCache,
    item: &Item,
    tooltip_h: f32,
) -> Shell {
    let area = ui.max_rect();
    let painter = ui.painter().clone();
    painter.rect_filled(area, 0.0, WINDOW_GROUND);
    let frame = frame_type(item);
    let kind = header_kind(item);
    let tip_rect = Rect::from_min_size(
        pos2(area.center().x - TOOLTIP_W / 2.0, area.min.y),
        vec2(TOOLTIP_W, tooltip_h),
    );
    // Under the tooltip: a divider, then the icon.
    let divider = Rect::from_center_size(
        pos2(tip_rect.center().x, tip_rect.max.y + ICON_DIVIDER_H / 2.0),
        vec2(TOOLTIP_W - 40.0, 6.0),
    );
    slice::paint_image(
        &painter,
        separator_art(skin, FrameType::Rare),
        divider,
        Color32::WHITE,
    );
    let icon = icon_size(item, icons);
    let icon_rect = Rect::from_min_size(
        pos2(
            tip_rect.center().x - icon.x / 2.0,
            tip_rect.max.y + ICON_DIVIDER_H,
        ),
        icon,
    );
    paint_item_icon_of(
        ui,
        icon_rect,
        icons,
        icon_cache,
        item.unique_name(),
        item.display_base().unwrap_or(""),
        item.filter_class.as_deref(),
    );
    painter.rect_filled(tip_rect, 0.0, GROUND);
    let plate = Rect::from_min_size(tip_rect.min, vec2(TOOLTIP_W, header_h(kind)));
    paint_header(&painter, header_art(skin, frame, kind), plate);
    Shell {
        frame,
        kind,
        tip_rect,
        plate,
        icon_rect,
    }
}

/// The size of a picker view whose tooltip is `tooltip_h` tall: the tooltip, the divider and
/// the icon under it.
pub(crate) fn shell_size(item: &Item, icons: &ItemIcons, tooltip_h: f32) -> Vec2 {
    let icon = icon_size(item, icons);
    vec2(
        TOOLTIP_W.max(icon.x),
        tooltip_h + ICON_DIVIDER_H + icon.y + ICON_GAP_BOTTOM,
    )
}

/// The header art for a frame type and header kind.
fn header_art(skin: &Skin, frame: FrameType, kind: HeaderKind) -> &ThreeSlice {
    let t = &skin.tooltip;
    match (frame, kind) {
        (FrameType::Rare, HeaderKind::NameAndBase) => &t.rare,
        (FrameType::Rare, _) => &t.rare_single,
        (FrameType::Unique, HeaderKind::NameAndBase) => &t.unique,
        (FrameType::Unique, _) => &t.unique_single,
        (FrameType::Normal, _) => &t.white,
        (FrameType::Magic, _) => &t.magic,
        (FrameType::Gem, _) => &t.gem,
        (FrameType::Currency, _) => &t.currency,
        (FrameType::Quest, _) => &t.quest,
    }
}

pub(crate) fn separator_art(skin: &Skin, frame: FrameType) -> &egui::TextureHandle {
    let i = match frame {
        FrameType::Normal => 0,
        FrameType::Magic => 1,
        FrameType::Rare => 2,
        FrameType::Unique => 3,
        FrameType::Gem => 4,
        FrameType::Currency => 5,
        FrameType::Quest => 6,
    };
    &skin.tooltip.separators[i]
}

/// The header plate: the caps at their aspect, the middle tiled (the last tile clipped).
fn paint_header(painter: &egui::Painter, art: &ThreeSlice, rect: Rect) {
    let h = rect.height();
    let w_of = |t: &egui::TextureHandle| t.size()[0] as f32 * h / t.size()[1].max(1) as f32;
    let (lw, rw, mw) = (w_of(&art.left), w_of(&art.right), w_of(&art.middle));
    let ppp = painter.pixels_per_point();
    let snap = |r: Rect| slice::snap_rect(r, ppp);
    let left = Rect::from_min_size(rect.min, vec2(lw, h));
    let right = Rect::from_min_size(pos2(rect.max.x - rw, rect.min.y), vec2(rw, h));
    let uv = slice::full_uv(art.middle.size());
    let mut x = left.max.x;
    while x < right.min.x - 0.5 && mw > 0.0 {
        let w = (right.min.x - x).min(mw);
        let t = w / mw;
        let tile_uv =
            Rect::from_min_max(uv.min, pos2(uv.min.x + (uv.max.x - uv.min.x) * t, uv.max.y));
        painter.image(
            art.middle.id(),
            snap(Rect::from_min_size(pos2(x, rect.min.y), vec2(w, h))),
            tile_uv,
            Color32::WHITE,
        );
        x += w;
    }
    painter.image(
        art.left.id(),
        snap(left),
        slice::full_uv(art.left.size()),
        Color32::WHITE,
    );
    painter.image(
        art.right.id(),
        snap(right),
        slice::full_uv(art.right.size()),
        Color32::WHITE,
    );
}

/// Text centred in `rect`, cut with … past `width`; the full text on hover when cut.
pub(crate) fn centred_text(
    ui: &Ui,
    rect: Rect,
    text: &str,
    font: FontId,
    colour: Color32,
    width: f32,
) {
    let galley = ui.painter().layout_job(one_line(text, font, colour, width));
    let elided = galley.elided;
    let pos = rect.center() - galley.size() / 2.0;
    let r = Rect::from_min_size(pos, galley.size());
    ui.painter().galley(pos, galley, colour);
    if elided {
        ui.interact(r, ui.id().with(("picker-cut", text)), Sense::hover())
            .on_hover_text(text);
    }
}

/// The hover band of a one-line rect.
fn line_band(rect: Rect) -> Rect {
    Rect::from_center_size(rect.center(), vec2(TOOLTIP_W - 2.0 * PAD, LINE_H))
}

/// The hover band and the click / right-click of a clickable rect. The band follows the
/// pointer's position this frame, not last frame's hover, so it never lags a frame behind.
pub(crate) fn clickable(ui: &Ui, rect: Rect, id: Id, tip: &str) -> egui::Response {
    let resp = ui.interact(rect, id, Sense::click());
    let over = resp.hovered()
        || ui
            .ctx()
            .pointer_hover_pos()
            .is_some_and(|p| rect.contains(p) && ui.is_rect_visible(rect))
            && !egui::Popup::is_any_open(ui.ctx());
    if over {
        ui.painter().rect_filled(rect, 3.0, HOVER_BAND);
        ui.painter().rect_stroke(
            rect,
            3.0,
            egui::Stroke::new(1.0, HOVER_EDGE),
            egui::StrokeKind::Inside,
        );
    }
    resp.on_hover_text(tip)
}

/// The Base line: the value alone in the name colour, `Any` dim. Not clickable for an item
/// without a Base line (no base and no class).
#[allow(clippy::too_many_arguments)]
fn base_line(
    ui: &Ui,
    rect: Rect,
    band: Rect,
    state: &PickerState,
    colour: Color32,
    width: f32,
    out: &mut PickerOutput,
    #[allow(unused_variables)] view: &mut PickerViewState,
) {
    let Some(chip) = state.chip(EntryId::Base) else {
        return;
    };
    let resp = chip
        .clickable()
        .then(|| clickable(ui, band, ui.id().with("picker-base"), CYCLE_TIP));
    let stage = chip.stage();
    let (text, c) = if stage.is_off() {
        (ANY_LABEL, ANY)
    } else {
        (stage.label(), colour)
    };
    centred_text(ui, rect, text, small_caps(20.0), c, width);
    #[cfg(test)]
    view.probe.lines.push((EntryId::Base, band));
    if let Some(r) = resp {
        if r.clicked() {
            out.advance = Some(EntryId::Base);
        } else if r.secondary_clicked() {
            out.retreat = Some(EntryId::Base);
        }
    }
}

/// `Label: value`, centred; returns the value's rect.
pub(crate) fn paint_label_value(
    ui: &Ui,
    rect: Rect,
    label: &str,
    parts: &[(&str, Color32)],
) -> Vec<Rect> {
    let painter = ui.painter();
    let font = line_font();
    let lab = painter.layout_no_wrap(format!("{label}: "), font.clone(), LABEL);
    let galleys: Vec<_> = parts
        .iter()
        .map(|(t, c)| painter.layout_no_wrap((*t).to_string(), font.clone(), *c))
        .collect();
    let gap = 6.0;
    let total = lab.size().x
        + galleys.iter().map(|g| g.size().x).sum::<f32>()
        + gap * galleys.len().saturating_sub(1) as f32;
    let mut x = rect.center().x - total / 2.0;
    let y = rect.center().y - lab.size().y / 2.0;
    let lw = lab.size().x;
    painter.galley(pos2(x, y), lab, LABEL);
    x += lw;
    let mut rects = Vec::new();
    for (g, (_, c)) in galleys.into_iter().zip(parts) {
        let size = g.size();
        rects.push(Rect::from_min_size(
            pos2(x, rect.min.y),
            vec2(size.x, rect.height()),
        ));
        painter.galley(pos2(x, y), g, *c);
        x += size.x + gap;
    }
    rects
}

fn chip_line(
    ui: &Ui,
    rect: Rect,
    chip: &Chip,
    out: &mut PickerOutput,
    #[allow(unused_variables)] view: &mut PickerViewState,
) {
    let band = rect.shrink2(vec2(PAD, 0.0));
    let resp = chip.clickable().then(|| {
        clickable(
            ui,
            band,
            ui.id().with(("picker-line", chip.id)),
            line_tip(chip),
        )
    });
    let (value, colour) = line_value(chip);
    if !corrupted_yes(chip) {
        paint_label_value(ui, rect, chip.label, &[(&value, colour)]);
    } else {
        // Corrupted, like the game: the whole line red.
        centred_text(
            ui,
            rect,
            &format!("{}: {value}", chip.label),
            line_font(),
            CORRUPTED,
            TOOLTIP_W,
        );
    }
    #[cfg(test)]
    view.probe.lines.push((chip.id, band));
    if let Some(r) = resp {
        if r.clicked() {
            out.advance = Some(chip.id);
        } else if r.secondary_clicked() {
            out.retreat = Some(chip.id);
        }
    }
}

fn rarity_line(
    ui: &Ui,
    rect: Rect,
    state: &PickerState,
    out: &mut PickerOutput,
    #[allow(unused_variables)] view: &mut PickerViewState,
) {
    let (Some(op), value) = (state.rarity_op(), state.rarity_value()) else {
        return;
    };
    let (vtext, vcolour) = match value {
        Some(r) => (r.label(), VALUE),
        None => (ANY_LABEL, ANY),
    };
    let rects = paint_label_value(
        ui,
        rect,
        "Rarity",
        &[(op_text(op), VALUE), (vtext, vcolour)],
    );
    // The zones meet halfway between operator and value; the operator zone starts at its own
    // text, never in the `Rarity:` label.
    let mid = (rects[0].max.x + rects[1].min.x) / 2.0;
    let op_zone = Rect::from_min_max(pos2(rects[0].min.x, rect.min.y), pos2(mid, rect.max.y));
    let value_zone = Rect::from_min_max(
        pos2(mid, rect.min.y),
        pos2(rects[1].max.x + 4.0, rect.max.y),
    );
    let op_r = clickable(ui, op_zone, ui.id().with("picker-rarity-op"), CYCLE_TIP);
    let value_r = clickable(
        ui,
        value_zone,
        ui.id().with("picker-rarity-value"),
        CYCLE_TIP,
    );
    #[cfg(test)]
    {
        view.probe.op = Some(op_zone);
        view.probe.value = Some(value_zone);
    }
    if op_r.clicked() {
        out.rarity_op = Some(Step::Next);
    } else if op_r.secondary_clicked() {
        out.rarity_op = Some(Step::Prev);
    }
    if value_r.clicked() {
        out.rarity_value = Some(Step::Next);
    } else if value_r.secondary_clicked() {
        out.rarity_value = Some(Step::Prev);
    }
}

fn slider_row(
    ui: &mut Ui,
    skin: &Skin,
    rect: Rect,
    chip: &Chip,
    out: &mut PickerOutput,
    #[allow(unused_variables)] view: &mut PickerViewState,
) {
    let Some(s) = chip.slider() else {
        return;
    };
    let any = f64::from(s.min - 1);
    let mut v = s.value.map_or(any, f64::from);
    let r = Rect::from_center_size(rect.center(), vec2(SLIDER_W, rect.height()));
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(r)
            .layout(Layout::left_to_right(Align::Center))
            .id_salt(("picker-slider", chip.id)),
    );
    let resp = ff_slider(
        &mut child,
        skin,
        &mut v,
        any..=f64::from(s.max),
        1.0,
        chip.label,
        |x| {
            if x <= any {
                ANY_LABEL.to_string()
            } else {
                format!("{x:.0}")
            }
        },
    );
    #[cfg(test)]
    view.probe.sliders.push((chip.id, resp.rect));
    if resp.changed() {
        let n = v.round();
        let value = (n > any).then_some(n as u32);
        if value != s.value {
            out.slider = Some((chip.id, value));
        }
    }
}

fn style_row(
    ui: &mut Ui,
    input: &PickerViewIn,
    rect: Rect,
    colour: Color32,
    out: &mut PickerOutput,
    #[allow(unused_variables)] view: &mut PickerViewState,
) {
    let names: Vec<&str> = input.style_names.iter().map(String::as_str).collect();
    let mut row = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let mut sel = names
        .iter()
        .position(|n| *n == input.state.style())
        .unwrap_or(usize::MAX);
    let r = ff_dropdown(
        &mut row,
        input.skin,
        "picker-style",
        &mut sel,
        &names,
        STYLE_W,
    );
    #[cfg(test)]
    {
        view.probe.style = Some(r.rect);
    }
    if r.changed()
        && let Some(n) = names.get(sel)
    {
        out.style = Some((*n).to_string());
    }
    // The item's name in the chosen style, like the label on the ground.
    let preview = Rect::from_min_max(pos2(r.rect.max.x + 10.0, rect.min.y), rect.max);
    if preview.width() > 20.0 {
        let mut look = input.style_look.unwrap_or(LabelLook {
            text: None,
            border: None,
            background: None,
            font_size: None,
            hidden: false,
        });
        look.text = look.text.or(Some(colour));
        let text = input.item.display_base().unwrap_or(shown_name(input.item));
        ff_item_label(ui.painter(), preview, text, look);
    }
}

fn name_row(
    ui: &mut Ui,
    input: &PickerViewIn,
    rect: Rect,
    name_id: Id,
    out: &mut PickerOutput,
    view: &mut PickerViewState,
) {
    // The draft follows the model whenever the field is not being edited, so a new pick or a
    // cleaned name shows at once.
    let focused = ui.ctx().memory(|m| m.has_focus(name_id));
    if !focused || view.name_draft.is_none() {
        view.name_draft = Some(input.state.name().to_string());
    }
    let mut row = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let draft = view.name_draft.get_or_insert_with(String::new);
    let r = ff_text_field_id(&mut row, name_id, draft, "Rule name", rect.width());
    let r = r.on_hover_text("Rule name");
    #[cfg(test)]
    {
        view.probe.name = Some(r.rect);
    }
    if r.changed() {
        out.name = Some(draft.clone());
    }
}

fn buttons_row(
    ui: &mut Ui,
    input: &PickerViewIn,
    rect: Rect,
    out: &mut PickerOutput,
    #[allow(unused_variables)] view: &mut PickerViewState,
) {
    let skin = input.skin;
    let bw = 120.0;
    let gap = 16.0;
    let left = Rect::from_min_size(
        pos2(rect.center().x - bw - gap / 2.0, rect.min.y),
        vec2(bw, rect.height()),
    );
    let right = Rect::from_min_size(
        pos2(rect.center().x + gap / 2.0, rect.min.y),
        vec2(bw, rect.height()),
    );
    let mut l = ui.new_child(
        UiBuilder::new()
            .max_rect(left)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let cancel = ff_button_ex(&mut l, skin, "Cancel", bw, true, false)
        .on_hover_text("Removes the picked rule. Everything else stays as it was.");
    let mut r = ui.new_child(
        UiBuilder::new()
            .max_rect(right)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let confirm = ff_button_ex(&mut r, skin, "Confirm", bw, input.confirm_enabled, false);
    let confirm = if input.confirm_tooltip.is_empty() {
        confirm
    } else {
        confirm.on_hover_text(input.confirm_tooltip)
    };
    #[cfg(test)]
    {
        view.probe.cancel = Some(cancel.rect);
        view.probe.confirm = Some(confirm.rect);
    }
    if cancel.clicked() {
        out.cancel = true;
    }
    if input.confirm_enabled && confirm.clicked() {
        out.confirm = true;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use egui::{Event, Modifiers, PointerButton, Pos2, RawInput};

    use super::*;
    use crate::overlay::classes::ClassCatalog;
    use crate::picker::entries::Ctx;
    use crate::picker::parse::parse_item;

    fn catalog() -> ClassCatalog {
        let dir = env!("CARGO_MANIFEST_DIR");
        let cfg = crate::loader::load_config(
            &format!("{dir}/config.json"),
            &format!("{dir}/tests/fixtures/seed-styles.json"),
        )
        .unwrap();
        ClassCatalog::from_config(&cfg)
    }

    fn item_and_state(file: &str) -> (Item, PickerState) {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/item-text")
            .join(file);
        let text = std::fs::read_to_string(p).unwrap();
        let dict =
            crate::item_icons::pick_dictionary(Arc::new(ItemIcons::from_dirs(vec![]))).unwrap();
        let item = parse_item(&text, &dict).unwrap();
        let classes = catalog();
        let state = PickerState::new(&item, &Ctx { classes: &classes });
        (item, state)
    }

    // ---- pure helpers ----

    #[test]
    fn frame_types_and_name_colours_follow_the_frame_table() {
        let cases = [
            ("normal-shield.txt", FrameType::Normal, (200, 200, 200)),
            ("magic-two-hand-mace.txt", FrameType::Magic, (123, 151, 255)),
            (
                "rare-body-armour-sockets.txt",
                FrameType::Rare,
                (255, 225, 87),
            ),
            ("unique-focus.txt", FrameType::Unique, (241, 107, 34)),
            ("skill-gem.txt", FrameType::Gem, (27, 162, 155)),
            (
                "currency-divine-orb.txt",
                FrameType::Currency,
                (170, 158, 130),
            ),
            ("quest-item.txt", FrameType::Quest, (74, 230, 58)),
        ];
        for (file, frame, (r, g, b)) in cases {
            let (item, _) = item_and_state(file);
            assert_eq!(frame_type(&item), frame, "{file}");
            assert_eq!(name_colour(frame), Color32::from_rgb(r, g, b), "{file}");
        }
    }

    #[test]
    fn header_kinds() {
        let (rare, _) = item_and_state("rare-body-armour-sockets.txt");
        assert_eq!(header_kind(&rare), HeaderKind::NameAndBase);
        let (unique, _) = item_and_state("unique-focus.txt");
        assert_eq!(header_kind(&unique), HeaderKind::NameAndBase);
        let (unid, _) = item_and_state("unidentified-rare-boots.txt");
        assert_eq!(header_kind(&unid), HeaderKind::BaseOnly);
        for file in [
            "normal-shield.txt",
            "magic-two-hand-mace.txt",
            "currency-divine-orb.txt",
            "skill-gem.txt",
            "quest-item.txt",
        ] {
            let (item, _) = item_and_state(file);
            let want = if item.name.is_empty() || Some(item.name.as_str()) == item.display_base() {
                HeaderKind::BaseOnly
            } else {
                HeaderKind::NameOnly
            };
            assert_eq!(header_kind(&item), want, "{file}");
        }
        let (orb, _) = item_and_state("currency-divine-orb.txt");
        assert_eq!(header_kind(&orb), HeaderKind::BaseOnly);
        let (mace, _) = item_and_state("magic-two-hand-mace.txt");
        assert_eq!(header_kind(&mace), HeaderKind::NameOnly);
        assert!(header_h(HeaderKind::NameAndBase) > header_h(HeaderKind::NameOnly));
    }

    #[test]
    fn rows_follow_the_line_order() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        assert_eq!(
            rows(&item, &state),
            [
                Row::Rarity,
                Row::Line(EntryId::Defences),
                Row::Separator,
                Row::Line(EntryId::Quality),
                Row::Slider(EntryId::Quality),
                Row::Line(EntryId::Sockets),
                Row::Slider(EntryId::Sockets),
                Row::Line(EntryId::UnidentifiedTier),
                Row::Separator,
                Row::Line(EntryId::Corrupted),
                Row::Separator,
                Row::Style,
                Row::Name,
                Row::Summary,
                Row::Buttons,
            ]
        );
        // a one-line name header puts the Base line under it
        let (mace, state) = item_and_state("magic-two-hand-mace.txt");
        assert_eq!(rows(&mace, &state)[0], Row::Base);
        // a name that is just the base makes the header the Base line; currency has no Rarity
        let (orb, state) = item_and_state("currency-divine-orb.txt");
        let r = rows(&orb, &state);
        assert!(!r.contains(&Row::Base));
        assert!(!r.contains(&Row::Rarity));
    }

    #[test]
    fn a_slider_row_shows_only_while_its_line_is_not_any() {
        let (item, mut state) = item_and_state("rare-body-armour-sockets.txt");
        let icons = ItemIcons::from_dirs(vec![]);
        let before = picker_size(&item, &state, &icons);
        state.advance(EntryId::Quality); // Any
        assert!(!rows(&item, &state).contains(&Row::Slider(EntryId::Quality)));
        let after = picker_size(&item, &state, &icons);
        assert_eq!(before.y - after.y, SLIDER_H);
        assert_eq!(after.x, TOOLTIP_W);
        state.advance(EntryId::UnidentifiedTier); // Any -> its smallest stop
        assert!(rows(&item, &state).contains(&Row::Slider(EntryId::UnidentifiedTier)));
    }

    #[test]
    fn values_read_any_dim_corrupted_red_and_not_corrupted_white() {
        let (_, mut state) = item_and_state("rare-crossbow-corrupted-enchant.txt");
        let c = state.chip(EntryId::Corrupted).unwrap();
        assert_eq!(line_value(c), ("Yes".to_string(), CORRUPTED));
        assert_eq!(line_tip(c), CYCLE_TIP);
        state.advance(EntryId::Corrupted);
        let c = state.chip(EntryId::Corrupted).unwrap();
        assert_eq!(line_value(c), ("Any".to_string(), ANY));
        state.advance(EntryId::Corrupted);
        let c = state.chip(EntryId::Corrupted).unwrap();
        assert_eq!(line_value(c), ("No".to_string(), NOT_CORRUPTED));
        let (_, state) = item_and_state("rare-body-armour-sockets.txt");
        let q = state.chip(EntryId::Quality).unwrap();
        assert_eq!(line_value(q), (">= 20".to_string(), VALUE));
        assert_eq!(line_tip(q), SLIDER_TIP);
    }

    #[test]
    fn operators_read_plainly() {
        assert_eq!(op_text(RarityOp::Eq), "=");
        for op in crate::picker::state::RARITY_OPS {
            if op != RarityOp::Eq {
                assert_eq!(op_text(op), op.symbol());
            }
        }
    }

    // ---- headless frames ----

    struct Harness {
        skin: Skin,
        ctx: egui::Context,
        icons: ItemIcons,
        cache: IconCache,
        view: PickerViewState,
    }

    #[derive(Clone, Copy)]
    struct Opts {
        keys_live: bool,
        confirm_enabled: bool,
    }

    const LIVE: Opts = Opts {
        keys_live: true,
        confirm_enabled: true,
    };
    const QUIET: Opts = Opts {
        keys_live: false,
        confirm_enabled: true,
    };

    impl Harness {
        fn new() -> Self {
            let ctx = egui::Context::default();
            let skin = crate::skin::install(&ctx);
            Self {
                skin,
                ctx,
                icons: ItemIcons::from_dirs(vec![]),
                cache: IconCache::new(),
                view: PickerViewState::default(),
            }
        }

        fn frame(
            &mut self,
            events: Vec<Event>,
            item: &Item,
            state: &PickerState,
            o: Opts,
        ) -> PickerOutput {
            let skin = self.skin.clone();
            let names: Vec<String> = ["unchanged", "S", "A", "hidden"]
                .iter()
                .map(|s| s.to_string())
                .collect();
            let size = picker_size(item, state, &self.icons);
            let raw = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events,
                ..Default::default()
            };
            let mut out = PickerOutput::default();
            let icons = &self.icons;
            let cache = &mut self.cache;
            let view = &mut self.view;
            self.ctx
                .run_ui(raw, |ui| {
                    let mut child = ui.new_child(
                        UiBuilder::new().max_rect(Rect::from_min_size(Pos2::ZERO, size)),
                    );
                    let mut input = PickerViewIn {
                        item,
                        state,
                        style_names: &names,
                        style_look: None,
                        summary: "Class == \"Body Armours\"".into(),
                        confirm_enabled: o.confirm_enabled,
                        confirm_tooltip: "tip",
                        inline: None,
                        icons,
                        icon_cache: cache,
                        skin: &skin,
                        keys_live: o.keys_live,
                    };
                    out = picker_view(&mut child, &mut input, view);
                })
                .drop_without_applying_deltas();
            out
        }

        fn settle(&mut self, item: &Item, state: &PickerState, o: Opts) {
            for _ in 0..3 {
                self.frame(vec![], item, state, o);
            }
        }

        /// Hover, press and release at `pos`; the outputs of the three frames.
        fn click(
            &mut self,
            pos: Pos2,
            button: PointerButton,
            item: &Item,
            state: &PickerState,
            o: Opts,
        ) -> Vec<PickerOutput> {
            let b = |pressed| Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: Modifiers::default(),
            };
            [
                vec![Event::PointerMoved(pos)],
                vec![b(true)],
                vec![b(false)],
            ]
            .into_iter()
            .map(|e| self.frame(e, item, state, o))
            .collect()
        }

        fn line(&self, id: EntryId) -> Rect {
            self.view
                .probe
                .lines
                .iter()
                .find(|(i, _)| *i == id)
                .map(|(_, r)| *r)
                .unwrap_or_else(|| panic!("no {id:?} line"))
        }
    }

    fn key(k: Key) -> Vec<Event> {
        vec![Event::Key {
            key: k,
            physical_key: Some(k),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::default(),
        }]
    }

    fn merged(outs: Vec<PickerOutput>) -> PickerOutput {
        let mut m = PickerOutput::default();
        for o in outs {
            m.advance = m.advance.or(o.advance);
            m.retreat = m.retreat.or(o.retreat);
            m.slider = m.slider.or(o.slider);
            m.rarity_op = m.rarity_op.or(o.rarity_op);
            m.rarity_value = m.rarity_value.or(o.rarity_value);
            m.style = m.style.or(o.style);
            m.name = m.name.or(o.name);
            m.confirm |= o.confirm;
            m.cancel |= o.cancel;
            m.hide |= o.hide;
        }
        m
    }

    #[test]
    fn idle_frames_ask_for_nothing_for_any_item() {
        for file in [
            "rare-body-armour-sockets.txt",
            "quest-item.txt",
            "relic.txt",
            "unidentified-rare-boots.txt",
            "currency-divine-orb.txt",
        ] {
            let (item, state) = item_and_state(file);
            let mut h = Harness::new();
            for _ in 0..3 {
                assert_eq!(
                    h.frame(vec![], &item, &state, QUIET),
                    PickerOutput::default(),
                    "{file}"
                );
            }
        }
    }

    #[test]
    fn the_icon_sits_under_the_tooltip_past_a_divider() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        let mut h = Harness::new();
        h.settle(&item, &state, QUIET);
        let tip = h.view.probe.tooltip.unwrap();
        let icon = h.view.probe.icon.unwrap();
        assert!((icon.min.y - tip.max.y - ICON_DIVIDER_H).abs() < 0.01);
        assert!((icon.center().x - tip.center().x).abs() < 0.01);
        let size = picker_size(&item, &state, &h.icons);
        assert!(
            (icon.max.y + ICON_GAP_BOTTOM - size.y).abs() < 0.01,
            "the icon ends the window"
        );
    }

    #[test]
    fn lines_report_click_and_right_click() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        let mut h = Harness::new();
        for id in [
            EntryId::Base,
            EntryId::Defences,
            EntryId::Quality,
            EntryId::Corrupted,
        ] {
            h.settle(&item, &state, QUIET);
            let r = h.line(id);
            let out = merged(h.click(r.center(), PointerButton::Primary, &item, &state, QUIET));
            assert_eq!((out.advance, out.retreat), (Some(id), None), "{id:?}");
            h.settle(&item, &state, QUIET);
            let r = h.line(id);
            let out = merged(h.click(r.center(), PointerButton::Secondary, &item, &state, QUIET));
            assert_eq!((out.advance, out.retreat), (None, Some(id)), "{id:?}");
        }
    }

    #[test]
    fn the_header_base_line_cycles() {
        let (item, state) = item_and_state("unidentified-rare-boots.txt");
        let mut h = Harness::new();
        h.settle(&item, &state, QUIET);
        let r = h.line(EntryId::Base);
        assert!(
            r.max.y <= h.view.probe.tooltip.unwrap().min.y + header_h(HeaderKind::BaseOnly) + 1.0
        );
        let out = merged(h.click(r.center(), PointerButton::Primary, &item, &state, QUIET));
        assert_eq!(out.advance, Some(EntryId::Base));
    }

    #[test]
    fn a_two_line_header_is_one_click_target() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        assert_eq!(header_kind(&item), HeaderKind::NameAndBase);
        let mut h = Harness::new();
        h.settle(&item, &state, QUIET);
        let tip = h.view.probe.tooltip.unwrap();
        let band = h.line(EntryId::Base);
        // The band spans both lines of the plate.
        assert!(band.height() > header_h(HeaderKind::NameAndBase) * 0.8);
        // A click on the name (the plate's top quarter) cycles the base.
        let name_y = tip.min.y + header_h(HeaderKind::NameAndBase) * 0.25;
        let out = merged(h.click(
            pos2(tip.center().x, name_y),
            PointerButton::Primary,
            &item,
            &state,
            QUIET,
        ));
        assert_eq!(out.advance, Some(EntryId::Base));
    }

    #[test]
    fn rarity_zones_step_the_operator_and_the_value() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        let mut h = Harness::new();
        h.settle(&item, &state, QUIET);
        let op = h.view.probe.op.unwrap();
        let value = h.view.probe.value.unwrap();
        assert!(op.max.x <= value.min.x + 0.5, "{op:?} {value:?}");
        // The operator zone holds the operator only (`=` plus half the gap), none of the label.
        assert!(op.width() < 16.0, "{op:?}");
        let out = merged(h.click(op.center(), PointerButton::Primary, &item, &state, QUIET));
        assert_eq!((out.rarity_op, out.rarity_value), (Some(Step::Next), None));
        h.settle(&item, &state, QUIET);
        let out = merged(h.click(op.center(), PointerButton::Secondary, &item, &state, QUIET));
        assert_eq!(out.rarity_op, Some(Step::Prev));
        h.settle(&item, &state, QUIET);
        let out = merged(h.click(value.center(), PointerButton::Primary, &item, &state, QUIET));
        assert_eq!((out.rarity_op, out.rarity_value), (None, Some(Step::Next)));
        h.settle(&item, &state, QUIET);
        let out = merged(h.click(
            value.center(),
            PointerButton::Secondary,
            &item,
            &state,
            QUIET,
        ));
        assert_eq!(out.rarity_value, Some(Step::Prev));
    }

    #[test]
    fn dragging_a_slider_to_the_left_end_is_any() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        let mut h = Harness::new();
        h.settle(&item, &state, QUIET);
        let (_, r) = *h
            .view
            .probe
            .sliders
            .iter()
            .find(|(id, _)| *id == EntryId::Quality)
            .unwrap();
        let out = merged(h.click(
            pos2(r.min.x + 1.0, r.center().y),
            PointerButton::Primary,
            &item,
            &state,
            QUIET,
        ));
        assert_eq!(out.slider, Some((EntryId::Quality, None)));
        h.settle(&item, &state, QUIET);
        let out = merged(h.click(
            pos2(r.center().x, r.center().y),
            PointerButton::Primary,
            &item,
            &state,
            QUIET,
        ));
        let (id, v) = out.slider.expect("a click on the track moves it");
        assert_eq!(id, EntryId::Quality);
        assert!(v.is_some_and(|n| (1..30).contains(&n)), "{v:?}");
    }

    #[test]
    fn escape_hides_only_when_keys_are_live_and_never_cancels() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        let mut h = Harness::new();
        h.settle(&item, &state, LIVE);
        let out = h.frame(key(Key::Escape), &item, &state, LIVE);
        assert!(out.hide && !out.cancel && !out.confirm);
        h.settle(&item, &state, QUIET);
        assert!(!h.frame(key(Key::Escape), &item, &state, QUIET).hide);
    }

    #[test]
    fn enter_confirms_only_when_live_and_enabled() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        let mut h = Harness::new();
        h.settle(&item, &state, LIVE);
        assert!(h.frame(key(Key::Enter), &item, &state, LIVE).confirm);
        let off = Opts {
            keys_live: true,
            confirm_enabled: false,
        };
        h.settle(&item, &state, off);
        assert!(!h.frame(key(Key::Enter), &item, &state, off).confirm);
        h.settle(&item, &state, QUIET);
        assert!(!h.frame(key(Key::Enter), &item, &state, QUIET).confirm);
    }

    #[test]
    fn buttons_report() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        let mut h = Harness::new();
        h.settle(&item, &state, QUIET);
        let r = h.view.probe.confirm.unwrap();
        let out = merged(h.click(r.center(), PointerButton::Primary, &item, &state, QUIET));
        assert!(out.confirm && !out.cancel);

        let off = Opts {
            keys_live: false,
            confirm_enabled: false,
        };
        h.settle(&item, &state, off);
        let r = h.view.probe.confirm.unwrap();
        let out = merged(h.click(r.center(), PointerButton::Primary, &item, &state, off));
        assert!(!out.confirm);

        h.settle(&item, &state, QUIET);
        let r = h.view.probe.cancel.unwrap();
        let out = merged(h.click(r.center(), PointerButton::Primary, &item, &state, QUIET));
        assert!(out.cancel);
        let c = h.view.probe.cancel.unwrap();
        let k = h.view.probe.confirm.unwrap();
        assert!(c.max.x < k.min.x, "Cancel left of Confirm");
    }

    #[test]
    fn typing_a_name_reports_it_and_enter_in_the_field_does_not_confirm() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        let mut h = Harness::new();
        h.settle(&item, &state, LIVE);
        let r = h.view.probe.name.unwrap();
        h.click(r.center(), PointerButton::Primary, &item, &state, LIVE);
        h.settle(&item, &state, LIVE);
        let out = h.frame(vec![Event::Text("x".into())], &item, &state, LIVE);
        let name = out.name.expect("typing reports the new text");
        assert!(name.contains('x'), "{name}");
        let out = h.frame(key(Key::Enter), &item, &state, LIVE);
        assert!(!out.confirm);
    }

    #[test]
    fn escape_in_the_name_field_hides() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        let mut h = Harness::new();
        h.settle(&item, &state, LIVE);
        let r = h.view.probe.name.unwrap();
        h.click(r.center(), PointerButton::Primary, &item, &state, LIVE);
        h.settle(&item, &state, LIVE);
        let name_id = h
            .ctx
            .memory(|m| m.focused())
            .expect("the name field has focus");
        let out = h.frame(key(Key::Escape), &item, &state, LIVE);
        assert!(
            out.hide && !out.cancel,
            "Escape in the field hides, never cancels"
        );
        assert!(!h.ctx.memory(|m| m.has_focus(name_id)), "the field is left");
    }

    /// The popup rows of the dropdown that was just opened, top to bottom.
    fn popup_rows(h: &Harness) -> Vec<Rect> {
        let mut rows: Vec<Rect> = h.ctx.viewport(|v| {
            v.prev_pass
                .widgets
                .layers()
                .filter(|(l, _)| l.order == egui::Order::Foreground)
                .flat_map(|(_, w)| w.iter())
                .filter(|w| w.sense.interactive())
                .map(|w| w.rect)
                .collect()
        });
        rows.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
        rows
    }

    #[test]
    fn the_style_dropdown_reports_a_style() {
        let (item, state) = item_and_state("rare-body-armour-sockets.txt");
        let mut h = Harness::new();
        h.settle(&item, &state, QUIET);
        let r = h.view.probe.style.unwrap();
        h.click(r.center(), PointerButton::Primary, &item, &state, QUIET);
        h.settle(&item, &state, QUIET);
        let rows = popup_rows(&h);
        assert!(rows.len() >= 3, "{rows:?}");
        // rows[0] is the popup's own area; the entries follow.
        let out = merged(h.click(
            rows[2].center(),
            PointerButton::Primary,
            &item,
            &state,
            QUIET,
        ));
        assert_eq!(out.style.as_deref(), Some("S"));
    }
}

//! The inspect view: the first thing a pick shows. The same tooltip as the picker (header plate,
//! divider, item icon), holding a **Caught by** list of the rules that catch the item (the
//! matcher's chain, drawn as compact RULES rows), the result, and **Close** / **New rule**.
//!
//! Like [`super::picker_view`], the view never mutates the model: it reads an [`InspectViewIn`]
//! and returns an [`InspectOutput`] the host applies once. [`inspect_rows`] turns a
//! [`MatchResult`] into the rows, reading each rule's RULES row so the Show / Hide, name and
//! style chip are exactly what the RULES tab shows (a preset-styled rule follows its pending
//! style).

use egui::{Align, Align2, Color32, Key, Layout, Rect, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

use crate::filter::{BlockId, BlockKeyword};
use crate::item_icons::ItemIcons;
use crate::picker::item::Item;
use crate::picker::matcher::MatchResult;
use crate::skin::Skin;
use crate::skin::fonts::{regular, small_caps};
use crate::skin::icons::{FLAG_ICON_SIZE, FlagIcon, paint_flag_icon};
use crate::skin::item_icon::IconCache;
use crate::skin::palette as pal;
use crate::skin::slice;
use crate::skin::widgets::ff_button_ex;

use super::picker_view::{
    CONTROL_H, FOOTER_GAP, GAP_BOTTOM, GAP_TOP, HeaderKind, LABEL, LINE_H, PAD, SEP_H, TIP_DELAY,
    TOOLTIP_W, VALUE, centred_text, clickable, header_h, header_kind, line_font, name_colour,
    one_line, paint_label_value, paint_shell, separator_art, shell_size, shown_name,
};
use super::rules::{RuleRow, StyleState, WorkingFilter};

/// One compact row.
const ROW_H: f32 = 30.0;
/// Rows shown before the list scrolls.
const MAX_ROWS: usize = 8;
/// The index column (right-aligned number, or the economy padlock).
const INDEX_W: f32 = 26.0;
/// The Show / Hide column.
const KEYWORD_W: f32 = 44.0;
/// Style names longer than this are cut, as on the RULES rows.
const STYLE_CHARS: usize = 10;

/// The heading over the list.
pub(crate) const CAUGHT_BY: &str = "Caught by";
/// The list when no rule catches the item.
pub(crate) const NO_RULE: &str = "No rule: game default";
/// The list when there is no filter to match against.
pub(crate) const NO_FILTER: &str = "The filter could not be loaded.";
const ROW_TIP: &str = "Open this rule on the Rules tab";
const ECONOMY_ROW_TIP: &str = "Open this economy rule on the Rules tab (read-only)";
const NEW_RULE_TIP: &str = "Write a new rule for this item";
const CLOSE_TIP: &str = "Close without changing anything";

/// One rule of the chain as the inspect view draws it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct InspectRow {
    /// The RULES row to open (for an economy rule, the row the economy section shows).
    pub(crate) id: BlockId,
    pub(crate) economy: bool,
    /// The RULES number (user rules) or the position in the economy section.
    pub(crate) index: usize,
    /// Show / Hide as the RULES row shows it.
    pub(crate) keyword: BlockKeyword,
    /// The rule's name, else its condition summary.
    pub(crate) label: String,
    pub(crate) named: bool,
    pub(crate) continues: bool,
    /// The style chip: the style's name (cut) and minimap icon (shape, colour).
    pub(crate) style: Option<String>,
    pub(crate) icon: Option<(usize, usize)>,
}

/// What the list shows.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum InspectContent {
    /// No filter is loaded.
    NoFilter,
    /// The chain (empty = the game default) and the item's final visibility.
    Chain {
        rows: Vec<InspectRow>,
        result: Option<BlockKeyword>,
    },
}

fn row_of(r: &RuleRow, economy: bool, index: usize) -> InspectRow {
    let (label, named) = match &r.name {
        Some(n) => (n.clone(), true),
        None if r.summary.is_empty() => ("No conditions".to_string(), false),
        None => (r.summary.clone(), false),
    };
    let style = match &r.style {
        StyleState::Known(tag) => Some(if tag.chars().count() > STYLE_CHARS {
            let head: String = tag.chars().take(STYLE_CHARS).collect();
            format!("{head}…")
        } else {
            tag.clone()
        }),
        _ => None,
    };
    let icon = match &r.style {
        StyleState::Known(_) | StyleState::None => r.chip_icon,
        _ => None,
    };
    InspectRow {
        id: r.id,
        economy,
        index,
        keyword: r.keyword,
        label,
        named,
        continues: r.has_continue,
        style,
        icon,
    }
}

/// The rows for a match result, read from the RULES rows. The result must come from matching
/// against [`WorkingFilter::economy_blocks`], so every economy rule of the chain is one of the
/// economy rows RULES shows (the preview's while styles or tiers are being edited or an add is
/// staged) and is found by id. A matched rule with no row (cannot happen then) is left out. The
/// result is the last row's Show / Hide (`None` = the game default).
pub(crate) fn inspect_rows(working: &WorkingFilter, m: &MatchResult) -> InspectContent {
    let econ = working.economy_rows();
    let rows: Vec<InspectRow> = m
        .chain
        .iter()
        .filter_map(|mr| {
            if mr.economy {
                econ.iter()
                    .find(|r| r.id == mr.id)
                    .map(|r| row_of(r, true, mr.index))
            } else {
                working.row(mr.id).map(|r| row_of(r, false, r.index))
            }
        })
        .collect();
    let result = rows.last().map(|r| r.keyword);
    InspectContent::Chain { rows, result }
}

/// The result line's value.
pub(crate) fn result_text(k: BlockKeyword) -> &'static str {
    match k {
        BlockKeyword::Show => "Shown",
        BlockKeyword::Hide => "Hidden",
        BlockKeyword::Minimal => "Minimal",
    }
}

fn keyword_text(k: BlockKeyword) -> &'static str {
    match k {
        BlockKeyword::Show => "Show",
        BlockKeyword::Hide => "Hide",
        BlockKeyword::Minimal => "Minimal",
    }
}

/// What a host passes in each frame.
pub(crate) struct InspectViewIn<'a> {
    pub(crate) item: &'a Item,
    pub(crate) content: &'a InspectContent,
    pub(crate) icons: &'a ItemIcons,
    pub(crate) icon_cache: &'a mut IconCache,
    pub(crate) skin: &'a Skin,
    /// Whether Escape belongs to this view this frame (the picker window's own focus).
    pub(crate) keys_live: bool,
}

/// What the user asked for this frame; the host applies it.
#[derive(Default, Debug, PartialEq)]
pub(crate) struct InspectOutput {
    /// A row was clicked: open that rule on RULES.
    pub(crate) open: Option<(BlockId, bool)>,
    pub(crate) new_rule: bool,
    /// Close or Escape: end the pick.
    pub(crate) close: bool,
}

/// Where the last frame put the controls, for tests.
#[cfg(test)]
#[derive(Default, Debug)]
pub(crate) struct InspectProbe {
    pub(crate) rows: Vec<(BlockId, Rect)>,
    pub(crate) new_rule: Option<Rect>,
    pub(crate) close: Option<Rect>,
}

/// Whether the item's base line is drawn under a one-line header (the plate holds the name).
fn base_under_plate(item: &Item) -> bool {
    header_kind(item) == HeaderKind::NameOnly && item.display_base().is_some()
}

/// The list's height: the rows (scrolling past [`MAX_ROWS`]), or one line for a message.
fn list_h(content: &InspectContent) -> f32 {
    match content {
        InspectContent::Chain { rows, .. } if !rows.is_empty() => {
            ROW_H * rows.len().min(MAX_ROWS) as f32
        }
        _ => LINE_H,
    }
}

fn has_result(content: &InspectContent) -> bool {
    matches!(content, InspectContent::Chain { rows, .. } if !rows.is_empty())
}

fn tooltip_h(item: &Item, content: &InspectContent) -> f32 {
    header_h(header_kind(item))
        + GAP_TOP
        + if base_under_plate(item) { LINE_H } else { 0.0 }
        + LINE_H
        + list_h(content)
        + if has_result(content) { LINE_H } else { 0.0 }
        + SEP_H
        + CONTROL_H
        + FOOTER_GAP
        + GAP_BOTTOM
}

/// The whole view's size (tooltip, divider, icon).
pub(crate) fn inspect_size(item: &Item, content: &InspectContent, icons: &ItemIcons) -> Vec2 {
    shell_size(item, icons, tooltip_h(item, content))
}

/// Draws the inspect view into `ui` (its `max_rect` is the whole window).
pub(crate) fn inspect_view(
    ui: &mut Ui,
    input: &mut InspectViewIn,
    #[cfg(test)] probe: &mut InspectProbe,
) -> InspectOutput {
    let mut out = InspectOutput::default();
    let item = input.item;
    #[cfg(test)]
    {
        *probe = InspectProbe::default();
    }
    if input.keys_live && ui.ctx().input(|i| i.key_pressed(Key::Escape)) {
        out.close = true;
    }
    ui.style_mut().interaction.tooltip_delay = TIP_DELAY;
    ui.style_mut().interaction.show_tooltips_only_when_still = false;

    let shell = paint_shell(
        ui,
        input.skin,
        input.icons,
        input.icon_cache,
        item,
        tooltip_h(item, input.content),
    );
    let colour = name_colour(shell.frame);
    let text_w = TOOLTIP_W - 2.0 * 44.0;
    let plate = shell.plate;
    match shell.kind {
        HeaderKind::NameAndBase => {
            let half = plate.height() / 2.0;
            let top = Rect::from_min_size(plate.min + vec2(0.0, 3.0), vec2(TOOLTIP_W, half - 2.0));
            let bottom = Rect::from_min_size(
                pos2(plate.min.x, plate.min.y + half - 1.0),
                vec2(TOOLTIP_W, half - 2.0),
            );
            centred_text(ui, top, shown_name(item), small_caps(20.0), colour, text_w);
            let base = item.display_base().unwrap_or_default();
            centred_text(ui, bottom, base, small_caps(20.0), colour, text_w);
        }
        HeaderKind::BaseOnly | HeaderKind::NameOnly => {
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

    let tip = shell.tip_rect;
    let line = |y: f32, h: f32| Rect::from_min_size(pos2(tip.min.x, y), vec2(TOOLTIP_W, h));
    let mut y = plate.max.y + GAP_TOP;
    if base_under_plate(item) {
        let base = item.display_base().unwrap_or_default();
        centred_text(ui, line(y, LINE_H), base, small_caps(20.0), colour, text_w);
        y += LINE_H;
    }
    centred_text(
        ui,
        line(y, LINE_H),
        CAUGHT_BY,
        line_font(),
        LABEL,
        TOOLTIP_W,
    );
    y += LINE_H;

    let list_rect = Rect::from_min_size(
        pos2(tip.min.x + PAD, y),
        vec2(TOOLTIP_W - 2.0 * PAD, list_h(input.content)),
    );
    match input.content {
        InspectContent::NoFilter => {
            centred_text(
                ui,
                line(y, LINE_H),
                NO_FILTER,
                line_font(),
                VALUE,
                TOOLTIP_W,
            );
        }
        InspectContent::Chain { rows, .. } if rows.is_empty() => {
            centred_text(ui, line(y, LINE_H), NO_RULE, line_font(), VALUE, TOOLTIP_W);
        }
        InspectContent::Chain { rows, .. } => {
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(list_rect)
                    .layout(Layout::top_down(Align::Min))
                    .id_salt("inspect-rows"),
            );
            child.spacing_mut().item_spacing.y = 0.0;
            let mut draw = |ui: &mut Ui| {
                for row in rows {
                    let (rect, _) =
                        ui.allocate_exact_size(vec2(list_rect.width(), ROW_H), Sense::hover());
                    if inspect_row(ui, input.skin, rect, row) {
                        out.open = Some((row.id, row.economy));
                    }
                    #[cfg(test)]
                    probe.rows.push((row.id, rect));
                }
            };
            if rows.len() > MAX_ROWS {
                egui::ScrollArea::vertical()
                    .max_height(list_rect.height())
                    .auto_shrink([false, true])
                    .show(&mut child, |ui| draw(ui));
            } else {
                draw(&mut child);
            }
        }
    }
    y += list_h(input.content);
    if let InspectContent::Chain {
        rows,
        result: Some(k),
    } = input.content
        && !rows.is_empty()
    {
        paint_label_value(ui, line(y, LINE_H), "Result", &[(result_text(*k), VALUE)]);
        y += LINE_H;
    }

    let sep = Rect::from_center_size(line(y, SEP_H).center(), vec2(TOOLTIP_W - 40.0, 6.0));
    slice::paint_image(
        ui.painter(),
        separator_art(input.skin, shell.frame),
        sep,
        Color32::WHITE,
    );
    y += SEP_H;

    // Close at the left, New rule at the right, like Cancel / Confirm.
    let bw = 120.0;
    let gap = 16.0;
    let row = Rect::from_min_size(pos2(tip.min.x, y), vec2(TOOLTIP_W, CONTROL_H));
    let left = Rect::from_min_size(
        pos2(row.center().x - bw - gap / 2.0, row.min.y),
        vec2(bw, CONTROL_H),
    );
    let right = Rect::from_min_size(
        pos2(row.center().x + gap / 2.0, row.min.y),
        vec2(bw, CONTROL_H),
    );
    let mut l = ui.new_child(
        UiBuilder::new()
            .max_rect(left)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let close = ff_button_ex(&mut l, input.skin, "Close", bw, true, false).on_hover_text(CLOSE_TIP);
    let can_new = !matches!(input.content, InspectContent::NoFilter);
    let mut r = ui.new_child(
        UiBuilder::new()
            .max_rect(right)
            .layout(Layout::left_to_right(Align::Center)),
    );
    let new_rule = ff_button_ex(&mut r, input.skin, "New rule", bw, can_new, false);
    let new_rule = if can_new {
        new_rule.on_hover_text(NEW_RULE_TIP)
    } else {
        new_rule.on_disabled_hover_text(NO_FILTER)
    };
    #[cfg(test)]
    {
        probe.close = Some(close.rect);
        probe.new_rule = Some(new_rule.rect);
    }
    if close.clicked() {
        out.close = true;
    }
    if can_new && new_rule.clicked() {
        out.new_rule = true;
    }
    out
}

/// One compact row: index (or the economy padlock), Show / Hide, name or summary, then at the
/// right the style chip and the gold `Continue` word. Returns whether it was clicked.
fn inspect_row(ui: &Ui, skin: &Skin, rect: Rect, row: &InspectRow) -> bool {
    let tip = if row.economy {
        ECONOMY_ROW_TIP
    } else {
        ROW_TIP
    };
    let resp = clickable(ui, rect, ui.id().with(("inspect-row", row.id)), tip);
    let painter = ui.painter().with_clip_rect(rect);
    let mid = rect.center().y;
    let text_colour = if row.economy {
        pal::MUTED
    } else {
        pal::HEADING
    };
    let index_right = rect.min.x + INDEX_W;
    if row.economy {
        let r = Rect::from_center_size(
            pos2(index_right - FLAG_ICON_SIZE / 2.0, mid),
            Vec2::splat(FLAG_ICON_SIZE),
        );
        paint_flag_icon(&painter, r, FlagIcon::Padlock, pal::MUTED);
    } else {
        painter.text(
            pos2(index_right, mid),
            Align2::RIGHT_CENTER,
            row.index.to_string(),
            regular(15.0),
            pal::MUTED,
        );
    }
    let kw_x = index_right + 8.0;
    painter.text(
        pos2(kw_x, mid),
        Align2::LEFT_CENTER,
        keyword_text(row.keyword),
        small_caps(17.0),
        if row.economy { pal::MUTED } else { pal::LABEL },
    );

    // Right side, right to left: Continue, then the style chip.
    let mut right = rect.max.x - 4.0;
    if row.continues {
        let g = painter.layout_no_wrap("Continue".to_string(), small_caps(17.0), pal::GOLD);
        right -= g.size().x;
        painter.galley(pos2(right, mid - g.size().y / 2.0), g, pal::GOLD);
        right -= 8.0;
    }
    if let Some(name) = &row.style {
        let g = painter.layout_no_wrap(name.clone(), regular(15.0), pal::MUTED);
        right -= g.size().x;
        painter.galley(pos2(right, mid - g.size().y / 2.0), g, pal::MUTED);
        right -= 4.0;
    }
    if let Some((shape, colour)) = row.icon {
        crate::skin::editor::paint_minimap_icon(
            &painter,
            skin,
            pos2(right - FLAG_ICON_SIZE / 2.0, mid),
            shape,
            colour,
            FLAG_ICON_SIZE,
            Color32::WHITE,
        );
        right -= FLAG_ICON_SIZE;
    }

    let label_x = kw_x + KEYWORD_W + 4.0;
    let width = (right - 8.0 - label_x).max(40.0);
    let (font, colour) = if row.named {
        (small_caps(17.0), text_colour)
    } else {
        (regular(15.0), pal::MUTED)
    };
    let g = ui
        .painter()
        .layout_job(one_line(&row.label, font, colour, width));
    let cut = g.elided;
    painter.galley(pos2(label_x, mid - g.size().y / 2.0), g, colour);
    let resp = if cut {
        resp.on_hover_text(row.label.clone())
    } else {
        resp
    };
    resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picker::matcher::{Subject, match_item_with};
    use crate::picker::parse::parse_item;
    use std::sync::Arc;

    fn item(file: &str) -> Item {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/item-text")
            .join(file);
        let text = std::fs::read_to_string(p).unwrap();
        let dict =
            crate::item_icons::pick_dictionary(Arc::new(ItemIcons::from_dirs(vec![]))).unwrap();
        parse_item(&text, &dict).unwrap()
    }

    fn working(text: &str) -> WorkingFilter {
        WorkingFilter::from_text(text)
    }

    fn content(wf: &WorkingFilter, it: &Item) -> InspectContent {
        let m = match_item_with(wf.document(), wf.economy_blocks(), Subject::new(it, None));
        inspect_rows(wf, &m)
    }

    #[test]
    fn rows_follow_the_rules_rows() {
        let wf = working(
            "# ff:name Everything\nShow\n\tContinue\n\n\
             Show\n\tClass \"Belts\"\n\n\
             Hide\n\tClass \"Body Armours\"\n\tSetFontSize 21\n\n\
             Show\n",
        );
        let it = item("rare-body-armour-sockets.txt");
        let InspectContent::Chain { rows, result } = content(&wf, &it) else {
            panic!()
        };
        assert_eq!(rows.len(), 2);
        assert_eq!(
            (rows[0].index, rows[0].label.as_str(), rows[0].named),
            (1, "Everything", true)
        );
        assert!(rows[0].continues);
        assert_eq!(rows[1].index, 3);
        assert!(!rows[1].named);
        assert!(rows[1].label.contains("Body Armours"), "{}", rows[1].label);
        assert_eq!(rows[1].keyword, BlockKeyword::Hide);
        assert_eq!(result, Some(BlockKeyword::Hide));
        assert_eq!(result_text(BlockKeyword::Hide), "Hidden");
    }

    #[test]
    fn no_rule_is_an_empty_chain() {
        let wf = working("Show\n\tClass \"Belts\"\n");
        let it = item("rare-body-armour-sockets.txt");
        assert_eq!(
            content(&wf, &it),
            InspectContent::Chain {
                rows: vec![],
                result: None
            }
        );
    }

    #[test]
    fn economy_rules_are_marked() {
        let text = format!(
            "Show\n\tClass \"Belts\"\n\n{r}\n{b}\n{r}\n{e}",
            r = crate::filter::section::RULE_LINE,
            b = crate::filter::section::BEGIN_LINE,
            e = "# ff:name S tier Currency\nShow\n\tBaseType == \"Divine Orb\"\n\tSetFontSize 40\n"
        );
        let wf = working(&text);
        let it = item("currency-divine-orb.txt");
        let InspectContent::Chain { rows, result } = content(&wf, &it) else {
            panic!()
        };
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(rows[0].economy);
        assert_eq!(rows[0].index, 1);
        assert_eq!(rows[0].id, wf.economy_rows()[0].id);
        assert_eq!(result, Some(BlockKeyword::Show));
    }

    #[test]
    fn sizes_grow_with_the_rows_and_stop_at_the_cap() {
        let it = item("rare-body-armour-sockets.txt");
        let icons = ItemIcons::from_dirs(vec![]);
        let wf = working("Show\n");
        let id = wf.rows()[0].id;
        let row = |i: u64| InspectRow {
            id,
            economy: false,
            index: i as usize,
            keyword: BlockKeyword::Show,
            label: "x".into(),
            named: false,
            continues: true,
            style: None,
            icon: None,
        };
        let empty = InspectContent::Chain {
            rows: vec![],
            result: None,
        };
        let one = InspectContent::Chain {
            rows: vec![row(1)],
            result: Some(BlockKeyword::Show),
        };
        let many = InspectContent::Chain {
            rows: (1..20).map(row).collect(),
            result: Some(BlockKeyword::Show),
        };
        let h = |c: &InspectContent| inspect_size(&it, c, &icons).y;
        assert!(h(&one) > h(&empty));
        assert_eq!(h(&many) - h(&one), ROW_H * (MAX_ROWS - 1) as f32);
        assert_eq!(h(&InspectContent::NoFilter), h(&empty));
    }
}

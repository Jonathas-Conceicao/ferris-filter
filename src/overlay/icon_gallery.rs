//! Debug-only item icon gallery for `ff --screenshot <png> --icon-gallery`: real pack icons next
//! to the self-drawn fallback, so the look can be judged from one image.

use egui::{Align2, Rect, Sense, Ui, vec2};

use crate::item_icons::ItemIcons;
use crate::skin::fonts::{regular, small_caps};
use crate::skin::item_icon::{
    FALLBACK_CELLS, IconCache, item_icon_size, paint_item_fallback, paint_item_icon,
};
use crate::skin::palette as pal;

/// Points per inventory cell in the gallery.
const CELL_PT: f32 = 32.0;

/// Bases shown as real icons (a wand, a body armour and a ring among them).
const REAL: [&str; 9] = [
    "Chaos Orb",
    "Divine Orb",
    "Exalted Orb",
    "Mirror of Kalandra",
    "Withered Wand",
    "Ornate Plate",
    "Sapphire Ring",
    "Waystone",
    "Uncut Skill Gem (Level 3)",
];

pub(crate) struct IconGallery {
    icons: ItemIcons,
    cache: IconCache,
}

impl IconGallery {
    pub(crate) fn new() -> Self {
        Self {
            icons: ItemIcons::from_env(),
            cache: IconCache::new(),
        }
    }

    fn heading(ui: &mut Ui, text: &str) {
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(text)
                .font(small_caps(15.0))
                .color(pal::HEADING),
        );
        ui.add_space(2.0);
    }

    fn caption(ui: &Ui, rect: Rect, text: &str) {
        ui.painter().text(
            rect.center_top() + vec2(0.0, 2.0),
            Align2::CENTER_TOP,
            text,
            regular(11.0),
            pal::MUTED,
        );
    }

    /// One icon with its caption below, in a fixed 84 x 120 slot.
    fn real_cell(&mut self, ui: &mut Ui, base: &str) {
        let (slot, _) = ui.allocate_exact_size(vec2(84.0, 130.0), Sense::hover());
        let cells = self.icons.lookup(base).map(|i| i.cells);
        let size = item_icon_size(cells.unwrap_or(FALLBACK_CELLS), CELL_PT);
        let r = Rect::from_min_size(slot.min, size);
        paint_item_icon(ui, r, &self.icons, &mut self.cache, base, None);
        let below =
            Rect::from_min_size(slot.min + vec2(0.0, size.y + 2.0), vec2(slot.width(), 14.0));
        let short: String = base.chars().take(14).collect();
        Self::caption(ui, below, &short);
        let foot = match cells {
            Some((w, h)) => format!("{w}x{h}"),
            None => "not in pack".into(),
        };
        Self::caption(ui, below.translate(vec2(0.0, 13.0)), &foot);
    }

    pub(crate) fn show(&mut self, ui: &mut Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            Self::heading(ui, "Real icons");
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                for base in REAL {
                    self.real_cell(ui, base);
                }
            });

            Self::heading(ui, "Fallback");
            ui.horizontal(|ui| {
                for cells in [(1u8, 1u8), (1, 2), (2, 2), (2, 3), (2, 4)] {
                    let (slot, _) = ui.allocate_exact_size(vec2(72.0, 150.0), Sense::hover());
                    let size = item_icon_size(cells, CELL_PT);
                    let r = Rect::from_min_size(slot.min, size);
                    paint_item_fallback(ui.painter(), r, cells);
                    let below = Rect::from_min_size(
                        slot.min + vec2(0.0, size.y + 2.0),
                        vec2(slot.width() - 8.0, 14.0),
                    );
                    Self::caption(ui, below, &format!("{}x{}", cells.0, cells.1));
                }
            });

            Self::heading(ui, "Side by side");
            ui.horizontal(|ui| {
                let (a, _) =
                    ui.allocate_exact_size(item_icon_size((1, 1), CELL_PT), Sense::hover());
                paint_item_fallback(ui.painter(), a, (1, 1));
                ui.add_space(8.0);
                let (b, _) =
                    ui.allocate_exact_size(item_icon_size((1, 1), CELL_PT), Sense::hover());
                paint_item_icon(ui, b, &self.icons, &mut self.cache, "Chaos Orb", None);
                ui.add_space(24.0);
                let cells = self
                    .icons
                    .lookup("Ornate Plate")
                    .map_or((2, 3), |i| i.cells);
                let (c, _) = ui.allocate_exact_size(item_icon_size(cells, CELL_PT), Sense::hover());
                paint_item_fallback(ui.painter(), c, cells);
                ui.add_space(8.0);
                let (d, _) = ui.allocate_exact_size(item_icon_size(cells, CELL_PT), Sense::hover());
                paint_item_icon(ui, d, &self.icons, &mut self.cache, "Ornate Plate", None);
            });

            ui.add_space(10.0);
            let line = match self.icons.source() {
                Ok(p) => format!("Pack: {}", p.display()),
                Err(e) => format!("No pack: {e}"),
            };
            ui.label(
                egui::RichText::new(line)
                    .font(regular(11.0))
                    .color(pal::MUTED),
            );
            if let Some(w) = self.icons.take_warning() {
                ui.label(egui::RichText::new(w).font(regular(11.0)).color(pal::WARN));
            }
        });
    }
}

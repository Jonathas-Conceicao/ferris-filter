//! Item icons: the pack's WebP art as lazily uploaded egui textures (a small LRU), and a
//! self-drawn fallback (item-slot frame + `?`, skin palette, no game art) for a missing or corrupt
//! pack or an unknown base.
//!
//! [`paint_item_icon`] is the one call a view needs; [`IconCache`] keeps the textures.

use std::collections::{HashMap, HashSet};

use egui::{
    Align2, Color32, ColorImage, Painter, Rect, Stroke, StrokeKind, TextureHandle, Vec2, pos2, vec2,
};

use super::fonts::regular;
use super::palette as pal;
use crate::item_icons::ItemIcons;

/// Textures kept at once.
pub const ICON_CACHE_CAP: usize = 64;

/// Footprint of the fallback when neither the base nor its class is known (a one-line change if
/// the author prefers 1x1).
pub const FALLBACK_CELLS: (u8, u8) = (2, 2);

/// Pure least-recently-used order, no egui.
#[derive(Debug, Clone)]
pub struct LruOrder<K: Copy + Eq + std::hash::Hash> {
    cap: usize,
    tick: u64,
    ticks: HashMap<K, u64>,
}

impl<K: Copy + Eq + std::hash::Hash> LruOrder<K> {
    pub fn new(cap: usize) -> Self {
        Self {
            cap: cap.max(1),
            tick: 0,
            ticks: HashMap::new(),
        }
    }

    /// Marks `k` as just used; returns the key evicted to stay within the cap.
    pub fn touch(&mut self, k: K) -> Option<K> {
        self.tick += 1;
        self.ticks.insert(k, self.tick);
        if self.ticks.len() > self.cap {
            let oldest = self
                .ticks
                .iter()
                .min_by_key(|(_, t)| **t)
                .map(|(k, _)| *k)?;
            self.ticks.remove(&oldest);
            return Some(oldest);
        }
        None
    }

    pub fn len(&self) -> usize {
        self.ticks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ticks.is_empty()
    }
}

/// Uploaded icon textures, keyed by pack icon id.
pub struct IconCache {
    order: LruOrder<u32>,
    textures: HashMap<u32, TextureHandle>,
    failed: HashSet<u32>,
}

impl Default for IconCache {
    fn default() -> Self {
        Self::new()
    }
}

impl IconCache {
    pub fn new() -> Self {
        Self {
            order: LruOrder::new(ICON_CACHE_CAP),
            textures: HashMap::new(),
            failed: HashSet::new(),
        }
    }

    /// The texture of pack icon `icon`, decoded and uploaded on first use. `None` when it cannot
    /// be decoded (remembered for the session, so it is not retried every frame).
    pub fn texture(
        &mut self,
        ctx: &egui::Context,
        icons: &ItemIcons,
        icon: u32,
    ) -> Option<TextureHandle> {
        if self.failed.contains(&icon) {
            return None;
        }
        if let Some(h) = self.textures.get(&icon) {
            let h = h.clone();
            self.order.touch(icon);
            return Some(h);
        }
        let Some(img) = icons.rgba(icon) else {
            self.failed.insert(icon);
            return None;
        };
        let image = ColorImage::from_rgba_unmultiplied(
            [img.width as usize, img.height as usize],
            &img.rgba,
        );
        let handle = ctx.load_texture(
            format!("item-icon/{icon}"),
            image,
            crate::skin::textures::OPTIONS,
        );
        self.textures.insert(icon, handle.clone());
        if let Some(old) = self.order.touch(icon) {
            self.textures.remove(&old);
        }
        Some(handle)
    }

    /// Textures held now.
    pub fn len(&self) -> usize {
        self.textures.len()
    }

    pub fn is_empty(&self) -> bool {
        self.textures.is_empty()
    }
}

/// Size of a `cells` footprint at `cell_pt` points per cell (cells clamped to 1..=8).
pub fn item_icon_size(cells: (u8, u8), cell_pt: f32) -> Vec2 {
    vec2(
        f32::from(cells.0.clamp(1, 8)) * cell_pt,
        f32::from(cells.1.clamp(1, 8)) * cell_pt,
    )
}

/// The footprint to draw for `base` / `class`: the base's own, else the class default, else
/// [`FALLBACK_CELLS`].
pub fn fallback_cells(icons: &ItemIcons, base: Option<&str>, class: Option<&str>) -> (u8, u8) {
    if let Some(info) = base.and_then(|b| icons.lookup(b)) {
        return info.cells;
    }
    class
        .and_then(|c| icons.class_default_cells(c))
        .unwrap_or(FALLBACK_CELLS)
}

/// Paints the fallback: a recessed item-slot frame with the footprint's cell grid and a `?`.
/// Vector only.
pub fn paint_item_fallback(painter: &Painter, rect: Rect, cells: (u8, u8)) {
    let (cw, ch) = (cells.0.clamp(1, 8), cells.1.clamp(1, 8));
    painter.rect_filled(rect, 1.0, pal::RECESS);
    let grid = Stroke::new(
        1.0,
        Color32::from_rgba_unmultiplied(
            pal::INPUT_BORDER.r(),
            pal::INPUT_BORDER.g(),
            pal::INPUT_BORDER.b(),
            120,
        ),
    );
    for i in 1..cw {
        let x = rect.left() + rect.width() * f32::from(i) / f32::from(cw);
        painter.line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], grid);
    }
    for j in 1..ch {
        let y = rect.top() + rect.height() * f32::from(j) / f32::from(ch);
        painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], grid);
    }
    painter.rect_stroke(
        rect,
        1.0,
        Stroke::new(1.0, pal::INPUT_BORDER),
        StrokeKind::Inside,
    );
    painter.rect_stroke(
        rect.shrink(2.0),
        1.0,
        Stroke::new(1.0, pal::INPUT_BORDER_HOT),
        StrokeKind::Inside,
    );
    let cell = (rect.width() / f32::from(cw)).min(rect.height() / f32::from(ch));
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "?",
        regular((cell * 0.45).max(11.0)),
        pal::MUTED,
    );
}

/// Draws the icon of `base` in `rect` (aspect-fit), or the fallback. Returns true when the real
/// icon was drawn. Never panics.
pub fn paint_item_icon(
    ui: &egui::Ui,
    rect: Rect,
    icons: &ItemIcons,
    cache: &mut IconCache,
    base: &str,
    class: Option<&str>,
) -> bool {
    paint_item_icon_of(ui, rect, icons, cache, None, base, class)
}

/// [`paint_item_icon`], drawing the unique's own art instead when `unique` names one the index
/// has; otherwise the base's icon, as before.
/// The icon drawn for an item: an identified unique's own art, else its base's unique art (one
/// per relic size), else the base art.
pub fn icon_for(icons: &ItemIcons, unique: Option<&str>, base: &str) -> Option<u32> {
    let base_info = icons.lookup(base);
    unique
        .and_then(|u| {
            icons
                .lookup_unique(u)
                .map(|u| u.icon)
                .or_else(|| base_info.and_then(|b| b.unique_icon))
        })
        .or_else(|| base_info.map(|b| b.icon))
}

pub fn paint_item_icon_of(
    ui: &egui::Ui,
    rect: Rect,
    icons: &ItemIcons,
    cache: &mut IconCache,
    unique: Option<&str>,
    base: &str,
    class: Option<&str>,
) -> bool {
    let painter = ui.painter();
    let icon = icon_for(icons, unique, base);
    if let Some(icon) = icon {
        if let Some(tex) = cache.texture(ui.ctx(), icons, icon) {
            let size = tex.size_vec2();
            if size.x > 0.0 && size.y > 0.0 {
                let scale = (rect.width() / size.x).min(rect.height() / size.y);
                let fit = Rect::from_center_size(rect.center(), size * scale);
                painter.image(
                    tex.id(),
                    fit,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
                return true;
            }
        }
    }
    paint_item_fallback(painter, rect, fallback_cells(icons, Some(base), class));
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture() -> ItemIcons {
        ItemIcons::from_dirs(vec![
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/item-icons"),
        ])
    }

    fn shapes_for(cells: (u8, u8)) -> usize {
        let ctx = egui::Context::default();
        crate::skin::fonts::install(&ctx);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let r = Rect::from_min_size(pos2(10.0, 10.0), item_icon_size(cells, 32.0));
            paint_item_fallback(ui.painter(), r, cells);
        });
        let n = out.shapes.len();
        out.textures_delta.clear();
        n
    }

    #[test]
    fn lru_evicts_the_oldest() {
        let mut l = LruOrder::new(3);
        assert_eq!(l.touch(1), None);
        assert_eq!(l.touch(2), None);
        assert_eq!(l.touch(3), None);
        assert_eq!(l.touch(4), Some(1));
        assert_eq!(l.len(), 3);
        let mut l = LruOrder::new(3);
        l.touch(1);
        l.touch(2);
        l.touch(3);
        l.touch(2);
        assert_eq!(l.touch(4), Some(1));
        assert!(l.len() <= 3);
    }

    #[test]
    fn size_scales_and_clamps() {
        assert_eq!(item_icon_size((2, 3), 32.0), vec2(64.0, 96.0));
        assert_eq!(item_icon_size((0, 20), 10.0), vec2(10.0, 80.0));
    }

    #[test]
    fn fallback_cells_prefers_base_then_class_then_default() {
        let icons = fixture();
        let name = icons.base_names().next().map(str::to_owned);
        if let Some(n) = name {
            let info = icons.lookup(&n).unwrap();
            assert_eq!(fallback_cells(&icons, Some(&n), None), info.cells);
        }
        assert_eq!(
            fallback_cells(&icons, Some("No Such Base"), None),
            FALLBACK_CELLS
        );
        let empty = ItemIcons::from_dirs(vec![]);
        assert_eq!(fallback_cells(&empty, None, Some("Rings")), FALLBACK_CELLS);
    }

    #[test]
    fn fallback_paints_every_footprint() {
        let one = shapes_for((1, 1));
        for c in [(1, 2), (2, 2), (2, 3), (2, 4)] {
            assert!(shapes_for(c) > 0);
        }
        assert!(shapes_for((2, 3)) > one);
    }

    #[test]
    fn cache_reuses_textures_and_remembers_misses() {
        let icons = fixture();
        let ctx = egui::Context::default();
        let mut cache = IconCache::new();
        let a = cache.texture(&ctx, &icons, 0).expect("icon 0");
        let b = cache.texture(&ctx, &icons, 0).expect("icon 0 again");
        assert_eq!(a.id(), b.id());
        assert_eq!(cache.len(), 1);

        let dir = std::env::temp_dir().join("ff-item-icon-empty-test");
        let _ = std::fs::create_dir_all(&dir);
        let none = ItemIcons::from_dirs(vec![dir]);
        let mut cache = IconCache::new();
        assert!(cache.texture(&ctx, &none, 0).is_none());
        assert!(cache.failed.contains(&0));
        assert!(cache.texture(&ctx, &none, 0).is_none());
    }

    #[test]
    fn paint_item_icon_falls_back_without_panicking() {
        let icons = ItemIcons::from_dirs(vec![]);
        let mut cache = IconCache::new();
        let ctx = egui::Context::default();
        crate::skin::fonts::install(&ctx);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(64.0, 64.0));
            assert!(!paint_item_icon(
                ui,
                r,
                &icons,
                &mut cache,
                "Chaos Orb",
                None
            ));
        });
        out.textures_delta.clear();
    }

    #[test]
    fn unique_art_wins_over_the_base_and_falls_back_to_it() {
        let icons = fixture();
        let mut cache = IconCache::new();
        let ctx = egui::Context::default();
        crate::skin::fonts::install(&ctx);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(64.0, 64.0));
            // The unique's own art draws even over a base the index does not know.
            assert!(paint_item_icon_of(
                ui,
                r,
                &icons,
                &mut cache,
                Some("Test Unique"),
                "Nope",
                None
            ));
            // An unknown unique name draws its base.
            assert!(paint_item_icon_of(
                ui,
                r,
                &icons,
                &mut cache,
                Some("Nope"),
                "Test Orb",
                None
            ));
            assert!(!paint_item_icon_of(
                ui,
                r,
                &icons,
                &mut cache,
                Some("Nope"),
                "Nope",
                None
            ));
        });
        assert!(cache.failed.is_empty());
        out.textures_delta.clear();
    }

    #[test]
    fn icon_choice_prefers_own_art_then_base_unique_art() {
        let icons = fixture();
        assert_eq!(icon_for(&icons, Some("Test Unique"), "Test Relic"), Some(2));
        assert_eq!(icon_for(&icons, Some("Some Relic"), "Test Relic"), Some(1));
        assert_eq!(
            icon_for(&icons, None, "Test Relic"),
            Some(0),
            "not identified: base"
        );
        assert_eq!(icon_for(&icons, Some("Some Unique"), "Test Orb"), Some(0));
        assert_eq!(icon_for(&icons, Some("Some Unique"), "Nope"), None);
    }
}

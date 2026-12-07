//! The "FerrisFilter is running" toast: a small plate shown over the game when `ff` starts with
//! the game running, or when the game starts while `ff` runs (the overlay itself starts hidden in
//! the tray).
//!
//! Everything here is pure and testable off Windows: the fade curve, the content lines, the
//! layout and the CPU composition into a premultiplied RGBA image. The window that shows it is a
//! raw Win32 layered window in `win.rs` (`win::Toast`), not an egui viewport: eframe draws with
//! wgpu, whose flip-model swapchain cannot be alpha-blended per window, and an egui viewport may
//! not be created while the root window is hidden. The layered window gets this image once
//! through `UpdateLayeredWindow`; the fade only changes its constant alpha.
//!
//! Text is rasterized from the embedded Fontin fonts with `skrifa` outlines filled by
//! `vello_cpu`, the same pair epaint uses for its own glyphs (no shaping or kerning: the lines
//! are short Latin text). The frame is the game's popup box (`box_9slice.png`) and the logo the
//! orange Ferris of the About tab, both scaled with the `image` crate.

use std::sync::OnceLock;
use std::time::Duration;

use image::RgbaImage;
use image::imageops::FilterType;
use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, GlyphId, MetadataProvider as _};
use vello_cpu::{color, kurbo};

use crate::skin::palette as pal;

/// Fade in from nothing.
pub const FADE_IN: Duration = Duration::from_millis(150);
/// Fully shown.
pub const HOLD: Duration = Duration::from_secs(4);
/// The fade out at the end of the hold.
pub const FADE_OUT: Duration = Duration::from_millis(800);
/// The fast fade out after a right-click.
pub const DISMISS_FADE: Duration = Duration::from_millis(150);
/// How often the toast window's own timer steps the fade (about 60 Hz).
pub const TICK: Duration = Duration::from_millis(16);

/// The toast's title.
pub const TITLE: &str = "FerrisFilter is running";
/// The line when the show / hide chord is not registered.
pub const NO_CHORD_LINE: &str = "Open it from the tray icon";

/// The opacity of the plate `elapsed` after it was shown, `dismissed_at` the time of a
/// right-click (measured the same way), or `None` once it has faded out completely and should be
/// destroyed.
///
/// Fade in over [`FADE_IN`], hold for [`HOLD`], fade out over [`FADE_OUT`]. A right-click fades
/// from whatever the opacity was at the click to nothing over [`DISMISS_FADE`]; it never makes
/// the plate brighter than the normal curve would.
pub fn alpha(elapsed: Duration, dismissed_at: Option<Duration>) -> Option<u8> {
    let natural = natural_alpha(elapsed)?;
    let a = match dismissed_at {
        Some(d) if d <= elapsed => {
            let k = (elapsed - d).as_secs_f32() / DISMISS_FADE.as_secs_f32();
            if k >= 1.0 {
                return None;
            }
            let from = natural_alpha(d).unwrap_or(0.0);
            (from * (1.0 - k)).min(natural)
        }
        _ => natural,
    };
    Some((a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// The undismissed curve, 0.0..=1.0, `None` after the fade out.
fn natural_alpha(t: Duration) -> Option<f32> {
    if t < FADE_IN {
        return Some(t.as_secs_f32() / FADE_IN.as_secs_f32());
    }
    let held = FADE_IN + HOLD;
    if t < held {
        return Some(1.0);
    }
    if t < held + FADE_OUT {
        return Some(1.0 - (t - held).as_secs_f32() / FADE_OUT.as_secs_f32());
    }
    None
}

/// What the plate says: the title, then one line of runs, each `(text, highlighted)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastText {
    pub title: String,
    pub line: Vec<(String, bool)>,
}

/// The content for the live show / hide chord (`Ctrl+Shift+Z`), or `None` when it failed to
/// register.
pub fn content(chord: Option<&str>) -> ToastText {
    let line = match chord {
        Some(c) => vec![
            ("Press ".to_string(), false),
            (c.to_string(), true),
            (" to edit your filter".to_string(), false),
        ],
        None => vec![(NO_CHORD_LINE.to_string(), false)],
    };
    ToastText {
        title: TITLE.to_string(),
        line,
    }
}

/// Sizes in points; multiplied by the monitor's scale.
const PAD_X: f32 = 20.0;
const PAD_Y: f32 = 16.0;
/// The logo's width; its height follows the image's aspect.
const LOGO_W: f32 = 64.0;
const LOGO_GAP: f32 = 16.0;
const TITLE_SIZE: f32 = 21.0;
const LINE_SIZE: f32 = 16.0;
const LINE_GAP: f32 = 5.0;
/// The box art's corner margin, as the popups draw it (`Margins::new(8.0, ...)`).
const FRAME_MARGIN: f32 = 8.0;

/// A rectangle in whole pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PxRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Where everything goes, in pixels, for one scale.
#[derive(Debug, Clone, PartialEq)]
pub struct ToastLayout {
    pub width: u32,
    pub height: u32,
    /// The box art's corner size.
    pub corner: u32,
    pub logo: PxRect,
    /// The title's left edge and baseline.
    pub title: (f32, f32),
    /// The line's left edge and baseline.
    pub line: (f32, f32),
    pub title_px: f32,
    pub line_px: f32,
}

fn sanitize(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

/// The plate's layout for `text` at `scale` (monitor DPI / 96).
pub fn layout(text: &ToastText, scale: f32) -> ToastLayout {
    let s = sanitize(scale);
    let fonts = fonts();
    let title_px = TITLE_SIZE * s;
    let line_px = LINE_SIZE * s;
    let (t_asc, t_desc) = fonts.small_caps.v_metrics(title_px);
    let (l_asc, l_desc) = fonts.regular.v_metrics(line_px);
    let title_w = fonts.small_caps.width(&text.title, title_px);
    let line_w: f32 = text
        .line
        .iter()
        .map(|(t, _)| fonts.regular.width(t, line_px))
        .sum();
    let text_w = title_w.max(line_w);
    let text_h = (t_asc + t_desc) + LINE_GAP * s + (l_asc + l_desc);

    let (lw, lh) = logo_size(s);
    let pad_x = (PAD_X * s).round();
    let pad_y = (PAD_Y * s).round();
    let content_h = text_h.max(lh as f32);
    let width = (pad_x * 2.0 + lw as f32 + LOGO_GAP * s + text_w).ceil() as u32;
    let height = (pad_y * 2.0 + content_h).ceil() as u32;

    let logo = PxRect {
        x: pad_x as u32,
        y: (pad_y + (content_h - lh as f32) / 2.0).round() as u32,
        w: lw,
        h: lh,
    };
    let text_x = pad_x + lw as f32 + LOGO_GAP * s;
    let text_top = pad_y + (content_h - text_h) / 2.0;
    let title_base = (text_top + t_asc).round();
    let line_base = (text_top + t_asc + t_desc + LINE_GAP * s + l_asc).round();
    ToastLayout {
        width,
        height,
        corner: (FRAME_MARGIN * s).round().max(1.0) as u32,
        logo,
        title: (text_x.round(), title_base),
        line: (text_x.round(), line_base),
        title_px,
        line_px,
    }
}

/// The logo's pixel size: [`LOGO_W`] wide, the image's aspect.
fn logo_size(s: f32) -> (u32, u32) {
    let img = logo_image();
    let w = (LOGO_W * s).round().max(1.0);
    let h = (w * img.height() as f32 / img.width() as f32)
        .round()
        .max(1.0);
    (w as u32, h as u32)
}

/// The composed plate: premultiplied RGBA, row-major, top row first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastImage {
    pub width: u32,
    pub height: u32,
    pub premul_rgba: Vec<u8>,
}

impl ToastImage {
    /// The pixel at `(x, y)` as premultiplied RGBA.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [
            self.premul_rgba[i],
            self.premul_rgba[i + 1],
            self.premul_rgba[i + 2],
            self.premul_rgba[i + 3],
        ]
    }

    /// Premultiplied BGRA, the layout a 32-bit top-down DIB for `UpdateLayeredWindow` wants.
    pub fn premul_bgra(&self) -> Vec<u8> {
        let mut out = self.premul_rgba.clone();
        for px in out.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
        }
        out
    }

    /// Straight (unpremultiplied) RGBA, for saving as a PNG.
    pub fn to_rgba_image(&self) -> RgbaImage {
        let mut out = self.premul_rgba.clone();
        for px in out.as_chunks_mut::<4>().0 {
            let a = px[3] as u32;
            if a == 0 {
                px[0] = 0;
                px[1] = 0;
                px[2] = 0;
            } else if a < 255 {
                for c in &mut px[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        RgbaImage::from_raw(self.width, self.height, out).expect("buffer matches its size")
    }
}

/// Composes the plate for `text` at `scale`.
pub fn compose(text: &ToastText, scale: f32) -> ToastImage {
    let l = layout(text, scale);
    let mut img = ToastImage {
        width: l.width,
        height: l.height,
        premul_rgba: vec![0; (l.width * l.height * 4) as usize],
    };
    paint_frame(&mut img, l.corner);
    let logo = image::imageops::resize(logo_image(), l.logo.w, l.logo.h, FilterType::CatmullRom);
    blend_straight(&mut img, &logo, l.logo.x, l.logo.y);
    paint_text(&mut img, text, &l);
    img
}

fn box_image() -> &'static RgbaImage {
    static IMG: OnceLock<RgbaImage> = OnceLock::new();
    IMG.get_or_init(|| decode(include_bytes!("../../assets/poe2/options/box_9slice.png")))
}

fn logo_image() -> &'static RgbaImage {
    static IMG: OnceLock<RgbaImage> = OnceLock::new();
    IMG.get_or_init(|| decode(include_bytes!("../../assets/ui/ferris-about.png")))
}

/// Decodes an embedded PNG. Panics on a corrupt embedded asset, a build-time mistake.
fn decode(bytes: &[u8]) -> RgbaImage {
    image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .expect("embedded toast art is a valid PNG")
        .to_rgba8()
}

/// The box art stretched nine-slice over the whole image, corners `corner` px square.
fn paint_frame(img: &mut ToastImage, corner: u32) {
    let src = box_image();
    let (sw, sh) = (src.width(), src.height());
    let m = FRAME_MARGIN as u32;
    let c = corner.min(img.width / 2).min(img.height / 2).max(1);
    // Source and destination spans along one axis: start, length.
    let spans = |src_len: u32, dst_len: u32| {
        [
            ((0, m), (0, c)),
            ((m, src_len - 2 * m), (c, dst_len - 2 * c)),
            ((src_len - m, m), (dst_len - c, c)),
        ]
    };
    for ((sy, sh_), (dy, dh)) in spans(sh, img.height) {
        for ((sx, sw_), (dx, dw)) in spans(sw, img.width) {
            if dw == 0 || dh == 0 {
                continue;
            }
            let piece = image::imageops::crop_imm(src, sx, sy, sw_, sh_).to_image();
            let scaled = image::imageops::resize(&piece, dw, dh, FilterType::Triangle);
            blend_straight(img, &scaled, dx, dy);
        }
    }
}

/// Source-over of a straight-alpha image onto the premultiplied buffer at `(x, y)`.
fn blend_straight(img: &mut ToastImage, src: &RgbaImage, x: u32, y: u32) {
    for (sx, sy, p) in src.enumerate_pixels() {
        let (dx, dy) = (x + sx, y + sy);
        if dx >= img.width || dy >= img.height {
            continue;
        }
        let a = p[3] as u32;
        let premul = [
            (p[0] as u32 * a + 127) / 255,
            (p[1] as u32 * a + 127) / 255,
            (p[2] as u32 * a + 127) / 255,
            a,
        ];
        over(img, dx, dy, premul);
    }
}

/// Source-over of one premultiplied pixel.
fn over(img: &mut ToastImage, x: u32, y: u32, src: [u32; 4]) {
    let i = ((y * img.width + x) * 4) as usize;
    let inv = 255 - src[3];
    for (k, s) in src.iter().enumerate() {
        let d = img.premul_rgba[i + k] as u32;
        img.premul_rgba[i + k] = (s + (d * inv + 127) / 255).min(255) as u8;
    }
}

/// The title and the line, filled with `vello_cpu` into a layer the size of the plate, then
/// laid over it.
fn paint_text(img: &mut ToastImage, text: &ToastText, l: &ToastLayout) {
    let (Ok(w), Ok(h)) = (u16::try_from(img.width), u16::try_from(img.height)) else {
        return;
    };
    let fonts = fonts();
    let mut ctx = vello_cpu::RenderContext::new(w, h);
    let mut runs: Vec<(&Face, &str, f32, f32, f32, egui::Color32)> = vec![(
        &fonts.small_caps,
        &text.title,
        l.title_px,
        l.title.0,
        l.title.1,
        pal::HEADING,
    )];
    let mut x = l.line.0;
    for (t, hot) in &text.line {
        let colour = if *hot { pal::VALUE } else { pal::MUTED };
        runs.push((&fonts.regular, t, l.line_px, x, l.line.1, colour));
        x += fonts.regular.width(t, l.line_px);
    }
    for (face, t, px, x, baseline, colour) in runs {
        let path = face.outline(t, px);
        ctx.set_transform(kurbo::Affine::translate((x as f64, baseline as f64)));
        ctx.set_paint(color::OpaqueColor::<color::Srgb>::from_rgb8(
            colour.r(),
            colour.g(),
            colour.b(),
        ));
        ctx.fill_path(&path);
    }
    let mut layer = vello_cpu::Pixmap::new(w, h);
    let mut resources = vello_cpu::Resources::new();
    ctx.render(&mut layer, &mut resources);
    let data = layer.data_as_u8_slice();
    for y in 0..img.height {
        for x in 0..img.width {
            let i = ((y * img.width + x) * 4) as usize;
            let a = data[i + 3];
            if a == 0 {
                continue;
            }
            over(
                img,
                x,
                y,
                [
                    data[i] as u32,
                    data[i + 1] as u32,
                    data[i + 2] as u32,
                    a as u32,
                ],
            );
        }
    }
}

/// One embedded font face.
struct Face {
    font: FontRef<'static>,
}

struct Fonts {
    small_caps: Face,
    regular: Face,
}

fn fonts() -> &'static Fonts {
    static FONTS: OnceLock<Fonts> = OnceLock::new();
    FONTS.get_or_init(|| Fonts {
        small_caps: Face::new(crate::skin::fonts::SMALL_CAPS_TTF),
        regular: Face::new(crate::skin::fonts::REGULAR_TTF),
    })
}

impl Face {
    /// Panics on a corrupt embedded font, a build-time mistake.
    fn new(bytes: &'static [u8]) -> Face {
        Face {
            font: FontRef::new(bytes).expect("embedded Fontin font parses"),
        }
    }

    fn glyph(&self, ch: char) -> GlyphId {
        self.font.charmap().map(ch).unwrap_or(GlyphId::NOTDEF)
    }

    /// Ascent and descent (both positive) at `px`.
    fn v_metrics(&self, px: f32) -> (f32, f32) {
        let m = self.font.metrics(Size::new(px), LocationRef::default());
        (m.ascent, -m.descent)
    }

    /// The advance width of `text` at `px`.
    fn width(&self, text: &str, px: f32) -> f32 {
        let gm = self
            .font
            .glyph_metrics(Size::new(px), LocationRef::default());
        text.chars()
            .map(|c| gm.advance_width(self.glyph(c)).unwrap_or(0.0))
            .sum()
    }

    /// The outline of `text` at `px`, origin at the left end of its baseline, y down.
    fn outline(&self, text: &str, px: f32) -> kurbo::BezPath {
        let gm = self
            .font
            .glyph_metrics(Size::new(px), LocationRef::default());
        let outlines = self.font.outline_glyphs();
        let mut path = kurbo::BezPath::new();
        let mut x = 0.0f32;
        for c in text.chars() {
            let gid = self.glyph(c);
            if gid != GlyphId::NOTDEF
                && let Some(glyph) = outlines.get(gid)
            {
                let mut pen = Pen {
                    path: &mut path,
                    x: x as f64,
                };
                let settings =
                    skrifa::outline::DrawSettings::unhinted(Size::new(px), LocationRef::default());
                let _ = glyph.draw(settings, &mut pen);
            }
            x += gm.advance_width(gid).unwrap_or(0.0);
        }
        path
    }
}

/// Collects a glyph outline into a path, flipping y (font units point up).
struct Pen<'a> {
    path: &'a mut kurbo::BezPath,
    x: f64,
}

impl skrifa::outline::OutlinePen for Pen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to((x as f64 + self.x, -y as f64));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to((x as f64 + self.x, -y as f64));
    }
    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.path.quad_to(
            (cx0 as f64 + self.x, -cy0 as f64),
            (x as f64 + self.x, -y as f64),
        );
    }
    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.path.curve_to(
            (cx0 as f64 + self.x, -cy0 as f64),
            (cx1 as f64 + self.x, -cy1 as f64),
            (x as f64 + self.x, -y as f64),
        );
    }
    fn close(&mut self) {
        self.path.close_path();
    }
}

/// Where the plate goes on a monitor whose work area is `work_px` (physical pixels): centred
/// horizontally, its top edge at [`TOP_FRACTION`] of the work area's height (higher when the
/// plate would not fit below that, never above the work area).
pub fn placement_px(work_px: egui::Rect, width: u32, height: u32) -> (i32, i32) {
    let x = work_px.min.x + (work_px.width() - width as f32) / 2.0;
    let y = (work_px.min.y + work_px.height() * TOP_FRACTION)
        .min(work_px.max.y - height as f32)
        .max(work_px.min.y);
    (x.round() as i32, y.round() as i32)
}

/// How far down the work area the plate's top edge sits.
pub const TOP_FRACTION: f32 = 0.12;

/// The game watch: whether this observation of "is the game running" should show a toast. The
/// first observation shows one when the game is already up; after that, only a not-running to
/// running edge does.
pub fn should_show(previous: Option<bool>, running: bool) -> bool {
    running && previous != Some(true)
}

/// How often the game watch looks for the game window.
pub const WATCH_INTERVAL: Duration = Duration::from_millis(1500);

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn alpha_fades_in_holds_and_fades_out() {
        assert_eq!(alpha(ms(0), None), Some(0));
        assert_eq!(alpha(ms(75), None), Some(128));
        assert_eq!(alpha(FADE_IN, None), Some(255));
        assert_eq!(alpha(ms(2000), None), Some(255));
        assert_eq!(alpha(FADE_IN + HOLD, None), Some(255));
        assert_eq!(alpha(FADE_IN + HOLD + ms(400), None), Some(128));
        assert_eq!(alpha(FADE_IN + HOLD + FADE_OUT, None), None);
        assert_eq!(alpha(ms(60_000), None), None);
    }

    #[test]
    fn right_click_fades_fast_from_the_current_opacity() {
        let d = Some(ms(1000));
        assert_eq!(
            alpha(ms(999), d),
            Some(255),
            "before the click nothing changes"
        );
        assert_eq!(alpha(ms(1000), d), Some(255));
        assert_eq!(alpha(ms(1075), d), Some(128));
        assert_eq!(alpha(ms(1000) + DISMISS_FADE, d), None);
        // A click during the fade in starts from that opacity.
        let early = Some(ms(75));
        assert_eq!(alpha(ms(75), early), Some(128));
        assert!(alpha(ms(100), early).unwrap() < 128);
        assert_eq!(alpha(ms(75) + DISMISS_FADE, early), None);
        // A click during the fade out never brightens it.
        let late = FADE_IN + HOLD + ms(700);
        let a = alpha(late + ms(10), Some(late)).unwrap();
        assert!(a <= alpha(late, None).unwrap());
    }

    #[test]
    fn content_names_the_chord_or_the_tray() {
        let c = content(Some("Ctrl+Shift+Z"));
        assert_eq!(c.title, "FerrisFilter is running");
        assert_eq!(
            c.line,
            vec![
                ("Press ".to_string(), false),
                ("Ctrl+Shift+Z".to_string(), true),
                (" to edit your filter".to_string(), false),
            ]
        );
        let n = content(None);
        assert_eq!(
            n.line,
            vec![("Open it from the tray icon".to_string(), false)]
        );
    }

    #[test]
    fn layout_scales_with_the_monitor() {
        let t = content(Some("Ctrl+Shift+Z"));
        let a = layout(&t, 1.0);
        let b = layout(&t, 1.5);
        let c = layout(&t, 2.0);
        assert!((300..600).contains(&a.width), "{a:?}");
        assert!((60..110).contains(&a.height), "{a:?}");
        for (l, s) in [(&b, 1.5f32), (&c, 2.0)] {
            assert!((l.width as f32 - a.width as f32 * s).abs() <= 3.0, "{l:?}");
            assert!(
                (l.height as f32 - a.height as f32 * s).abs() <= 3.0,
                "{l:?}"
            );
            assert_eq!(l.corner, (8.0 * s).round() as u32);
        }
        assert_eq!((a.logo.w, a.logo.h), (64, 34));
        assert_eq!((c.logo.w, c.logo.h), (128, 67));
        // Logo inside the pads, text right of it, everything inside the plate.
        for l in [&a, &b, &c] {
            assert!(l.logo.x + l.logo.w < l.title.0 as u32);
            assert!(l.logo.y + l.logo.h <= l.height);
            assert!(l.title.1 < l.line.1);
            assert!(l.line.1 < l.height as f32);
        }
        // A bad scale counts as 1.0.
        assert_eq!(layout(&t, 0.0), a);
        assert_eq!(layout(&t, f32::NAN), a);
        // The tray line is shorter than the chord line, so its plate is not wider.
        assert!(layout(&content(None), 1.0).width <= a.width);
    }

    #[test]
    fn compose_has_an_opaque_frame_and_transparent_corners() {
        for scale in [1.0, 1.5, 2.0] {
            let t = content(Some("Ctrl+Shift+Z"));
            let l = layout(&t, scale);
            let img = compose(&t, scale);
            assert_eq!((img.width, img.height), (l.width, l.height));
            assert_eq!(img.premul_rgba.len(), (img.width * img.height * 4) as usize);
            // The outermost corner pixel is the box art's transparent corner.
            for (x, y) in [
                (0, 0),
                (img.width - 1, 0),
                (0, img.height - 1),
                (img.width - 1, img.height - 1),
            ] {
                assert!(
                    img.pixel(x, y)[3] < 64,
                    "corner {x},{y} at {scale}: {:?}",
                    img.pixel(x, y)
                );
            }
            // The plate's body is opaque.
            assert_eq!(img.pixel(img.width / 2, img.height - l.corner - 2)[3], 255);
            assert_eq!(img.pixel(l.corner + 2, img.height / 2)[3], 255);
            // Premultiplied: no channel exceeds alpha.
            assert!(
                img.premul_rgba
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3])
            );
            // The logo's orange is there.
            let lc = img.pixel(l.logo.x + l.logo.w / 2, l.logo.y + l.logo.h / 3);
            assert!(lc[0] > 180 && lc[2] < 80, "logo pixel {lc:?}");
            // Some title text is drawn in the heading colour.
            let ty = (l.title.1 - l.title_px * 0.3) as u32;
            let lit = (l.title.0 as u32..img.width - l.corner)
                .map(|x| img.pixel(x, ty))
                .filter(|p| p[0] > 150 && p[1] > 130)
                .count();
            assert!(lit > 5, "title pixels at {scale}: {lit}");
        }
    }

    #[test]
    fn premultiplied_conversions() {
        let img = ToastImage {
            width: 2,
            height: 1,
            premul_rgba: vec![10, 20, 30, 255, 64, 32, 0, 128],
        };
        assert_eq!(img.premul_bgra(), vec![30, 20, 10, 255, 0, 32, 64, 128]);
        let rgba = img.to_rgba_image();
        assert_eq!(rgba.get_pixel(0, 0).0, [10, 20, 30, 255]);
        assert_eq!(rgba.get_pixel(1, 0).0, [128, 64, 0, 128]);
    }

    #[test]
    fn placement_centres_near_the_top() {
        let work = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1920.0, 1040.0));
        assert_eq!(placement_px(work, 400, 80), (760, 125));
        let second = egui::Rect::from_min_max(egui::pos2(-2560.0, 0.0), egui::pos2(0.0, 1400.0));
        assert_eq!(placement_px(second, 600, 120), (-1580, 168));
        let tiny = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(500.0, 100.0));
        assert_eq!(placement_px(tiny, 400, 95).1, 5);
    }

    #[test]
    fn game_watch_shows_on_first_sight_and_on_each_start() {
        assert!(should_show(None, true), "game already running at launch");
        assert!(!should_show(None, false));
        assert!(!should_show(Some(true), true), "still running");
        assert!(should_show(Some(false), true), "the game started");
        assert!(!should_show(Some(true), false));
        assert!(!should_show(Some(false), false));
    }
}

//! DPI-correct docking for a skinned window.
//!
//! Windows reports the work area (screen minus taskbar) in **physical** pixels, while egui's
//! `ViewportCommand::OuterPosition` / `InnerSize` take **logical** points. The `ff` overlay's
//! dock mixes the two (fine at 100% scaling, wrong at 125%+); this module converts with the
//! window's `native_pixels_per_point`.
//!
//! The overlay docks through `overlay::win::dock_left`, which finds the monitor the game is on
//! (the primary monitor when it is not running), reads that monitor's work area and DPI, and
//! places the window with `SetWindowPos` in physical pixels using [`dock_rect_px`] below.
//!
//! [`center_rect_px`] centres a fixed-size window on a physical rect (the picker window).

use egui::{Rect, Vec2, pos2, vec2};

/// Where a window `width` points wide should go to fill the left edge of `work_area_px`
/// (physical pixels) at full height, in logical points.
pub fn left_dock_rect(work_area_px: Rect, pixels_per_point: f32, width: f32) -> Rect {
    let ppp = if pixels_per_point > 0.0 {
        pixels_per_point
    } else {
        1.0
    };
    let min = pos2(work_area_px.min.x / ppp, work_area_px.min.y / ppp);
    let height = work_area_px.height() / ppp;
    let width = width.min(work_area_px.width() / ppp);
    Rect::from_min_size(min, vec2(width, height))
}

/// A physical-pixel window rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DockPx {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Flush-left, full-height dock for a window `width_pt` points wide at `scale` (DPI / 96) on
/// the monitor whose physical-pixel work area is `work_area_px`. A non-positive scale counts as
/// 1.0; the width never exceeds the work area.
pub fn dock_rect_px(work_area_px: Rect, scale: f32, width_pt: f32) -> DockPx {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let work_w = work_area_px.width().round() as i32;
    let w = ((width_pt * scale).round() as i32).min(work_w);
    DockPx {
        x: work_area_px.min.x.round() as i32,
        y: work_area_px.min.y.round() as i32,
        w,
        h: work_area_px.height().round() as i32,
    }
}

/// Centres a window `size_pt` points large at `scale` (DPI / 96) on `target_px`, a physical-pixel
/// rect on any monitor (negative origins allowed). The result is never larger than the target;
/// a non-positive scale counts as 1.0 and an odd leftover pixel lands on the right/bottom gap.
pub fn center_rect_px(target_px: Rect, scale: f32, size_pt: Vec2) -> DockPx {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let tw = target_px.width().round() as i32;
    let th = target_px.height().round() as i32;
    let w = ((size_pt.x * scale).round() as i32).clamp(1, tw.max(1));
    let h = ((size_pt.y * scale).round() as i32).clamp(1, th.max(1));
    DockPx {
        x: target_px.min.x.round() as i32 + (tw - w) / 2,
        y: target_px.min.y.round() as i32 + (th - h) / 2,
        w,
        h,
    }
}

/// A window of `size_pt` centred horizontally on `target_px` whose bottom edge sits `below_pt`
/// under the target's centre (clamped into the target): a window that grows or shrinks keeps
/// its bottom where it was, like the game's tooltip above the item it describes.
pub fn bottom_anchored_rect_px(
    target_px: Rect,
    scale: f32,
    size_pt: Vec2,
    below_pt: f32,
) -> DockPx {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let tw = target_px.width().round() as i32;
    let th = target_px.height().round() as i32;
    let w = ((size_pt.x * scale).round() as i32).clamp(1, tw.max(1));
    let h = ((size_pt.y * scale).round() as i32).clamp(1, th.max(1));
    let top = target_px.min.y.round() as i32;
    let bottom_max = top + th;
    let bottom =
        (target_px.center().y.round() as i32 + (below_pt * scale).round() as i32).min(bottom_max);
    DockPx {
        x: target_px.min.x.round() as i32 + (tw - w) / 2,
        y: (bottom - h).max(top),
        w,
        h,
    }
}

/// The primary monitor's work area in physical pixels, or `None` when Windows will not say (or
/// on other platforms).
#[cfg(windows)]
pub fn primary_work_area_px() -> Option<Rect> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
    };
    // SAFETY: plain value arguments; the primary default always yields a monitor.
    let m = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    if m.is_null() {
        return None;
    }
    // SAFETY: a zeroed MONITORINFO is valid plain data; `cbSize` is set as the API requires.
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    // SAFETY: `info` is a live local of the documented type; the result is checked first.
    if unsafe { GetMonitorInfoW(m, &mut info) } == 0 {
        return None;
    }
    let r = info.rcWork;
    let area = Rect::from_min_max(
        pos2(r.left as f32, r.top as f32),
        pos2(r.right as f32, r.bottom as f32),
    );
    (area.width() > 1.0 && area.height() > 1.0).then_some(area)
}

/// Non-Windows stub.
#[cfg(not(windows))]
pub fn primary_work_area_px() -> Option<Rect> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docks_left_full_height_in_logical_points() {
        // 1920x1080 at 150% with a 72px (physical) taskbar at the bottom.
        let work = Rect::from_min_max(pos2(0.0, 0.0), pos2(1920.0, 1008.0));
        let r = left_dock_rect(work, 1.5, 660.0);
        assert_eq!(r.min, pos2(0.0, 0.0));
        assert_eq!(r.width(), 660.0);
        assert_eq!(r.height(), 672.0);
    }

    #[test]
    fn respects_a_taskbar_on_the_left_and_never_exceeds_the_screen() {
        let work = Rect::from_min_max(pos2(96.0, 0.0), pos2(800.0, 600.0));
        let r = left_dock_rect(work, 2.0, 660.0);
        assert_eq!(r.min, pos2(48.0, 0.0));
        assert_eq!(r.width(), 352.0);
        assert_eq!(r.height(), 300.0);
    }

    fn wa(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect::from_min_max(pos2(x0, y0), pos2(x1, y1))
    }

    #[test]
    fn dock_px_primary_100() {
        let d = dock_rect_px(wa(0.0, 0.0, 1920.0, 1040.0), 1.0, 660.0);
        assert_eq!(
            d,
            DockPx {
                x: 0,
                y: 0,
                w: 660,
                h: 1040
            }
        );
    }

    #[test]
    fn dock_px_second_monitor_150() {
        let d = dock_rect_px(wa(1920.0, 0.0, 3840.0, 1032.0), 1.5, 660.0);
        assert_eq!(
            d,
            DockPx {
                x: 1920,
                y: 0,
                w: 990,
                h: 1032
            }
        );
    }

    #[test]
    fn dock_px_negative_origin_200() {
        let d = dock_rect_px(wa(-2560.0, 0.0, 0.0, 1400.0), 2.0, 660.0);
        assert_eq!(
            d,
            DockPx {
                x: -2560,
                y: 0,
                w: 1320,
                h: 1400
            }
        );
    }

    #[test]
    fn dock_px_clamps_to_narrow_work_area() {
        let d = dock_rect_px(wa(0.0, 0.0, 500.0, 600.0), 1.0, 660.0);
        assert_eq!(d.w, 500);
    }

    #[test]
    fn dock_px_left_taskbar() {
        let d = dock_rect_px(wa(48.0, 0.0, 1920.0, 1080.0), 1.0, 660.0);
        assert_eq!(d.x, 48);
    }

    #[test]
    fn dock_px_bad_scale_is_one() {
        let d = dock_rect_px(wa(0.0, 0.0, 1920.0, 1080.0), 0.0, 660.0);
        assert_eq!(d.w, 660);
    }

    fn c(t: Rect, scale: f32) -> DockPx {
        center_rect_px(t, scale, vec2(520.0, 420.0))
    }

    #[test]
    fn center_px_100() {
        assert_eq!(
            c(wa(0.0, 0.0, 1920.0, 1080.0), 1.0),
            DockPx {
                x: 700,
                y: 330,
                w: 520,
                h: 420
            }
        );
    }

    #[test]
    fn center_px_125() {
        assert_eq!(
            c(wa(0.0, 0.0, 1920.0, 1080.0), 1.25),
            DockPx {
                x: 635,
                y: 277,
                w: 650,
                h: 525
            }
        );
    }

    #[test]
    fn center_px_150() {
        assert_eq!(
            c(wa(0.0, 0.0, 1920.0, 1080.0), 1.5),
            DockPx {
                x: 570,
                y: 225,
                w: 780,
                h: 630
            }
        );
    }

    #[test]
    fn center_px_200() {
        assert_eq!(
            c(wa(0.0, 0.0, 1920.0, 1080.0), 2.0),
            DockPx {
                x: 440,
                y: 120,
                w: 1040,
                h: 840
            }
        );
    }

    #[test]
    fn center_px_negative_origin_200() {
        assert_eq!(
            c(wa(-2560.0, 0.0, 0.0, 1400.0), 2.0),
            DockPx {
                x: -1800,
                y: 280,
                w: 1040,
                h: 840
            }
        );
    }

    #[test]
    fn center_px_right_monitor_taskbar_150() {
        assert_eq!(
            c(wa(1920.0, 0.0, 3840.0, 1032.0), 1.5),
            DockPx {
                x: 2490,
                y: 201,
                w: 780,
                h: 630
            }
        );
    }

    #[test]
    fn center_px_clamps_to_small_target() {
        assert_eq!(
            c(wa(0.0, 0.0, 500.0, 400.0), 1.0),
            DockPx {
                x: 0,
                y: 0,
                w: 500,
                h: 400
            }
        );
    }

    #[test]
    fn center_px_bad_scale_is_one() {
        let one = c(wa(0.0, 0.0, 1920.0, 1080.0), 1.0);
        assert_eq!(c(wa(0.0, 0.0, 1920.0, 1080.0), 0.0), one);
        assert_eq!(c(wa(0.0, 0.0, 1920.0, 1080.0), -1.0), one);
    }

    #[test]
    fn center_px_always_inside_and_balanced() {
        let targets = [
            wa(0.0, 0.0, 1920.0, 1080.0),
            wa(-2560.0, 0.0, 0.0, 1400.0),
            wa(1920.0, 0.0, 3840.0, 1032.0),
            wa(0.0, -1080.0, 1920.0, 0.0),
        ];
        for t in targets {
            for s in [1.0, 1.25, 1.5, 2.0] {
                let d = c(t, s);
                let (l, r) = (d.x - t.min.x as i32, t.max.x as i32 - (d.x + d.w));
                let (tp, b) = (d.y - t.min.y as i32, t.max.y as i32 - (d.y + d.h));
                assert!(l >= 0 && r >= 0 && tp >= 0 && b >= 0, "{t:?} {s} {d:?}");
                assert!((l - r).abs() <= 1 && (tp - b).abs() <= 1, "{t:?} {s} {d:?}");
            }
        }
    }

    #[test]
    fn bottom_anchored_keeps_the_bottom_edge() {
        let work = Rect::from_min_size(pos2(0.0, 0.0), vec2(1920.0, 1040.0));
        let a = bottom_anchored_rect_px(work, 1.0, vec2(420.0, 500.0), 300.0);
        let b = bottom_anchored_rect_px(work, 1.0, vec2(420.0, 560.0), 300.0);
        assert_eq!((a.x, a.w), (750, 420));
        assert_eq!(a.y + a.h, 820);
        assert_eq!(b.y + b.h, 820);
        // too tall: pinned to the top
        let c = bottom_anchored_rect_px(work, 1.0, vec2(420.0, 1000.0), 300.0);
        assert_eq!(c.y, 0);
        // scaled
        let d = bottom_anchored_rect_px(work, 2.0, vec2(420.0, 200.0), 100.0);
        assert_eq!((d.w, d.h, d.y + d.h), (840, 400, 720));
    }
}

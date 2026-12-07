//! The overlay's home for raw Win32 (`windows_sys`) — see the threat register entry T-13-09.
//! Originally two `ShowWindow` functions; it now also holds the RELOAD-01 (Phase 23) game
//! lookup, focus, `SendInput` and clipboard wrappers. Together with `instance.rs` it is still the
//! only overlay code allowed raw Win32, and every `unsafe` block carries a `// SAFETY:` comment.
//! Note that the reload deliberately moves focus to the game, unlike the D-05 reveal, because
//! that is where the user wants to be after Apply (CONTEXT "Established Patterns").
//!
//! ## Why this exists instead of egui's own viewport-visibility command
//!
//! RESEARCH read winit 0.30.13's Windows backend directly (`window_state.rs`, `apply_diff`) and
//! found that `ViewportBuilder::with_active(false)` only buys the show-without-activating flag
//! on the **first** reveal: winit latches a `MARKER_ACTIVATE` flag the first time visibility is
//! applied, and every later visibility command issues the plain activating show call, which
//! activates the window and steals keyboard focus from the game. D-05 ("summon without stealing
//! focus") must therefore hold on the second, third and every later summon, not just the first —
//! so this module bypasses egui's viewport-visibility command entirely and drives both
//! directions with a raw call on a cached `HWND`, so there is exactly one source of truth for
//! visibility and winit's cached window flags can never drift from the real OS state.
//!
//! **Never mix this module's calls with egui's own viewport-visibility command**
//! (RESEARCH's anti-pattern) — doing so would reintroduce the drift this module exists to
//! remove.
//!
//! ## Why the show-without-activating flag does not fight D-06
//!
//! The show-without-activating flag only affects the one call that makes the window visible; it
//! does **not** set any persistent extended style. Once visible-but-unfocused, the window is
//! fully normal from Windows' input-routing perspective — a click inside it triggers the OS's
//! default mouse-activation behavior exactly as any other window, so D-06 (a click activates the
//! window normally) needs no extra code here. This is also why this module must never set the
//! Win32 "never activate this window" extended style: that would suppress activation on *every*
//! click, not just the reveal, and would break D-06 outright.

/// Lowercase title fragment that marks the game window (CONTEXT "Trigger"). "Exiled Exchange 2",
/// the trade overlay the author runs alongside, does not contain it.
pub const GAME_TITLE_NEEDLE: &str = "path of exile";

/// Lowercase image-name prefix of the game executable: covers `PathOfExile.exe`,
/// `PathOfExile_x64Steam.exe` and `PathOfExileSteam.exe`.
pub const GAME_EXE_PREFIX: &str = "pathofexile";

/// Whether a window title looks like the game's. Title alone cannot exclude a browser tab
/// ("Path of Exile 2 - Google Chrome"); the reload lookup adds [`is_game_exe`].
pub fn is_game_title(title: &str) -> bool {
    title.to_lowercase().contains(GAME_TITLE_NEEDLE)
}

/// Whether an executable path names the game: the file name (text after the last `\` or `/`),
/// not any folder, starts with [`GAME_EXE_PREFIX`].
pub fn is_game_exe(image_path: &str) -> bool {
    let name = image_path.rsplit(['\\', '/']).next().unwrap_or(image_path);
    name.to_lowercase().starts_with(GAME_EXE_PREFIX)
}

/// The reload target rule (orchestrator resolution for the browser-tab false match): title AND
/// process image name. A process that could not be queried (`None`) is not the game.
pub fn is_game_window(title: &str, image_path: Option<&str>) -> bool {
    is_game_title(title) && image_path.is_some_and(is_game_exe)
}

/// Why a clipboard write failed, and whether the user's clipboard had already been emptied by it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClipboardWriteError {
    pub message: String,
    /// `true` once `EmptyClipboard` succeeded: the previous content is gone and only a restore
    /// can bring it back (review WR-02).
    pub emptied: bool,
}

impl ClipboardWriteError {
    /// A failure before anything on the clipboard changed.
    pub fn untouched(message: impl Into<String>) -> Self {
        ClipboardWriteError {
            message: message.into(),
            emptied: false,
        }
    }

    /// A failure after the clipboard was emptied.
    pub fn emptied(message: impl Into<String>) -> Self {
        ClipboardWriteError {
            message: message.into(),
            emptied: true,
        }
    }
}

#[cfg(windows)]
mod imp {
    // Reached via eframe's own re-export (`eframe::wgpu::rwh`, wgpu's alias for
    // `raw_window_handle`) rather than a direct dependency on `raw-window-handle`, so this
    // module can never drift to a version eframe itself does not agree with (RESEARCH's stated
    // version-skew hazard).
    use eframe::wgpu::rwh::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Foundation::GlobalFree;
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MONITORINFO,
        MonitorFromPoint, MonitorFromWindow,
    };
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber,
        IsClipboardFormatAvailable, OpenClipboard, SetClipboardData,
    };
    use windows_sys::Win32::System::Memory::{
        GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcessId, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    use windows_sys::Win32::System::Time::{
        GetTimeZoneInformation, TIME_ZONE_ID_INVALID, TIME_ZONE_INFORMATION,
    };
    use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
        KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, MapVirtualKeyW, SendInput, VK_CONTROL, VK_DELETE,
        VK_INSERT, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_RCONTROL, VK_RMENU,
        VK_RSHIFT, VK_RWIN, VK_SHIFT,
    };
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, GetWindowTextW,
        GetWindowThreadProcessId, HWND_TOPMOST, IsIconic, IsWindow, IsWindowVisible,
        SPI_GETWORKAREA, SW_HIDE, SW_RESTORE, SW_SHOWNOACTIVATE, SW_SHOWNORMAL, SWP_FRAMECHANGED,
        SWP_NOACTIVATE, SWP_NOOWNERZORDER, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
        ShowWindow, SystemParametersInfoW, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    };
    use windows_sys::core::BOOL;

    /// The overlay's own window handle, cached once on the first frame it is available. Never
    /// obtained for, or applied to, any window other than our own.
    pub struct OverlayWindow(HWND);

    // SAFETY: an `HWND` is an opaque handle value (a process-local integer-like identifier), not
    // a pointer to data we access directly. Handing it across threads is not attempted by this
    // module (`app.rs` calls `reveal`/`conceal` from the same thread that owns the window, the
    // eframe/winit main thread), but marking it `Send` costs nothing extra and is the standard
    // shape for a raw handle wrapper: no bytes behind the pointer are ever dereferenced here,
    // only passed back to the same Win32 API family that issued it.
    unsafe impl Send for OverlayWindow {}

    /// Caches the overlay's `HWND` from an `eframe::Frame`, once one is available. Returns
    /// `None` before the platform window exists yet (the earliest frames) or if the raw handle
    /// is not the `Win32` variant (should not happen under `cfg(windows)`, but never assumed).
    pub fn from_frame(frame: &eframe::Frame) -> Option<OverlayWindow> {
        match frame.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(OverlayWindow(h.hwnd.get() as HWND)),
            _ => None,
        }
    }

    /// Shows the window without activating it (D-05) — safe to call on every summon, not just
    /// the first, unlike egui's own viewport-visibility command (see module docs).
    pub fn reveal(w: &OverlayWindow) {
        // SAFETY: `w.0` is our own window's HWND, obtained via `from_frame` above from our own
        // `eframe::Frame`. `ShowWindow` with `SW_SHOWNOACTIVATE` is the documented, side-effect-
        // free way to display a window without changing input focus.
        unsafe {
            ShowWindow(w.0, SW_SHOWNOACTIVATE);
        }
    }

    /// Hides the window.
    pub fn conceal(w: &OverlayWindow) {
        // SAFETY: same handle-provenance argument as `reveal` above.
        unsafe {
            ShowWindow(w.0, SW_HIDE);
        }
    }

    /// Whether the window is shown and not minimized right now: the state eframe reads to choose
    /// how it paints the window.
    pub fn is_shown(w: &OverlayWindow) -> bool {
        // SAFETY: same handle-provenance argument as `reveal` above; both calls only read flags.
        unsafe { IsWindowVisible(w.0) != 0 && IsIconic(w.0) == 0 }
    }

    /// The desktop work area — the screen minus the taskbar and any other appbars.
    ///
    /// The window used to dock against `monitor_size`, which winit reports as the full screen
    /// resolution. On a 1080p screen with a taskbar that put the bottom of the window, and the
    /// APPLY row with it, underneath the taskbar (author, screenshot poe2_print008). Taskbar
    /// height and edge are user settings, so no fixed margin can stand in for asking.
    pub fn work_area() -> Option<egui::Rect> {
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: `SystemParametersInfoW` with `SPI_GETWORKAREA` writes a `RECT` through the
        // pointer we pass. The pointer is to a live local of exactly that type, the documented
        // `uiParam`/`fWinIni` for a read are both zero, and the return value is checked before
        // the value is used.
        let ok = unsafe {
            SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut rect as *mut RECT).cast(), 0)
        };
        if ok == 0 {
            return None;
        }
        let min = egui::pos2(rect.left as f32, rect.top as f32);
        let max = egui::pos2(rect.right as f32, rect.bottom as f32);
        let area = egui::Rect::from_min_max(min, max);
        (area.width() > 1.0 && area.height() > 1.0).then_some(area)
    }

    /// A monitor handle (an opaque `HMONITOR`).
    pub struct Monitor(HMONITOR);

    // SAFETY: an `HMONITOR` is an opaque handle value; no bytes behind it are dereferenced
    // here, it is only passed back to the same Win32 API family that issued it.
    unsafe impl Send for Monitor {}

    /// The monitor the game window is on, else the primary monitor. `None` on a null handle.
    pub fn target_monitor() -> Option<Monitor> {
        let handle = match find_game_window() {
            // SAFETY: `game.0` is a window handle just returned by EnumWindows; the call only
            // reads it and accepts stale handles (it then answers the nearest monitor).
            Some(game) => unsafe { MonitorFromWindow(game.0, MONITOR_DEFAULTTONEAREST) },
            // SAFETY: plain value arguments; the primary default always yields a monitor.
            None => unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) },
        };
        (!handle.is_null()).then_some(Monitor(handle))
    }

    /// The monitor's work area (screen minus taskbar) in physical pixels.
    pub fn monitor_work_area_px(m: &Monitor) -> Option<egui::Rect> {
        // SAFETY: a zeroed MONITORINFO is a valid plain-data value; `cbSize` is set as the API
        // requires before it is passed.
        let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        // SAFETY: `info` is a live local of the documented type with `cbSize` set; the result
        // is checked before the rect is read.
        if unsafe { GetMonitorInfoW(m.0, &mut info) } == 0 {
            return None;
        }
        let r = info.rcWork;
        let area = egui::Rect::from_min_max(
            egui::pos2(r.left as f32, r.top as f32),
            egui::pos2(r.right as f32, r.bottom as f32),
        );
        (area.width() > 1.0 && area.height() > 1.0).then_some(area)
    }

    /// The monitor's effective DPI over 96 (1.0 when Windows will not say).
    pub fn monitor_scale(m: &Monitor) -> f32 {
        let (mut x, mut y) = (0u32, 0u32);
        // SAFETY: two live u32 locals for the out parameters; HRESULT 0 (S_OK) is checked
        // before they are read.
        let hr = unsafe { GetDpiForMonitor(m.0, MDT_EFFECTIVE_DPI, &mut x, &mut y) };
        if hr == 0 && x > 0 {
            x as f32 / 96.0
        } else {
            1.0
        }
    }

    /// Docks our own window to the left edge of the target monitor's work area, full height,
    /// in physical pixels. Never activates or shows it. Returns whether both placements worked.
    pub fn dock_left(w: &OverlayWindow, width_pt: f32) -> bool {
        let Some(m) = target_monitor() else {
            return false;
        };
        let Some(work) = monitor_work_area_px(&m) else {
            return false;
        };
        let d = crate::skin::window::dock_rect_px(work, monitor_scale(&m), width_pt);
        let mut ok = true;
        // Twice: moving onto a monitor with another DPI makes winit answer WM_DPICHANGED with
        // its own suggested rect during the first call; the second pins the physical rect.
        for _ in 0..2 {
            // SAFETY: `w.0` is our own window's HWND (see `from_frame`); SWP_NOACTIVATE keeps
            // focus where it is and no show/hide flag is passed.
            let r = unsafe {
                SetWindowPos(
                    w.0,
                    HWND_TOPMOST,
                    d.x,
                    d.y,
                    d.w,
                    d.h,
                    SWP_NOACTIVATE | SWP_NOOWNERZORDER,
                )
            };
            ok &= r != 0;
        }
        ok
    }

    /// Local time zone offset from UTC in minutes (0 on failure).
    pub fn utc_offset_minutes() -> i32 {
        // SAFETY: a zeroed TIME_ZONE_INFORMATION is valid plain data.
        let mut tz: TIME_ZONE_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: the pointer is to a live local of the documented type.
        let id = unsafe { GetTimeZoneInformation(&mut tz) };
        if id == TIME_ZONE_ID_INVALID {
            return 0;
        }
        if id == 2 {
            // TIME_ZONE_ID_DAYLIGHT
            -(tz.Bias + tz.DaylightBias)
        } else {
            -(tz.Bias + tz.StandardBias)
        }
    }

    /// Whether the window the user is actually working in is the game, or the window itself.
    ///
    /// Gates the global hotkey: a system-wide binding that fires in a browser or an editor is a
    /// key the user cannot use for anything else (author, 2026-09-15). The window counts as well
    /// as the game — once it has focus, the same key has to be able to dismiss it, or the only
    /// way out would be the tray.
    ///
    /// Matched on the foreground window's title rather than its process, which keeps this to one
    /// already-enabled Win32 call and works for both the Steam client (`PathOfExileSteam`) and
    /// the standalone one. "Exiled Exchange 2", a trade overlay the author runs alongside, does
    /// not contain this substring.
    pub fn foreground_is_game_or_overlay(
        overlay: Option<&OverlayWindow>,
        picker: Option<&PickerWindow>,
    ) -> bool {
        // SAFETY: `GetForegroundWindow` takes no arguments and returns a handle or null.
        let fg = unsafe { GetForegroundWindow() };
        if fg.is_null() {
            return false;
        }
        if let Some(w) = overlay {
            if fg == w.0 {
                return true;
            }
        }
        if let Some(w) = picker {
            if fg == w.0 {
                return true;
            }
        }

        let mut buf = [0u16; 256];
        // SAFETY: `GetWindowTextW` writes at most `buf.len()` UTF-16 units into the buffer we
        // pass and returns how many it wrote, excluding the terminator. The buffer is a live
        // local and the length is its true capacity.
        let len = unsafe { GetWindowTextW(fg, buf.as_mut_ptr(), buf.len() as i32) };
        if len <= 0 {
            return false;
        }
        let title = String::from_utf16_lossy(&buf[..len as usize]);
        super::is_game_title(&title)
    }

    /// The running game's window. Wraps an opaque `HWND`.
    pub struct GameWindow(HWND);

    // SAFETY: same argument as `OverlayWindow`: an opaque handle value moved to the reload worker
    // thread and only ever passed back to user32; no bytes behind it are dereferenced.
    unsafe impl Send for GameWindow {}

    struct FindCtx {
        own_pid: u32,
        found: HWND,
    }

    /// The executable path of process `pid`, or `None` when it cannot be queried.
    fn process_image_path(pid: u32) -> Option<String> {
        // SAFETY: `OpenProcess` with the limited-query right takes plain values and returns a
        // handle or null; null is handled below and a non-null handle is always closed.
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if handle.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        // SAFETY: `QueryFullProcessImageNameW` writes at most `len` units into `buf` and updates
        // `len` to the count written; both are live locals with the true capacity.
        let ok = unsafe { QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len) };
        // SAFETY: `handle` was returned non-null by `OpenProcess` above and is closed once.
        unsafe {
            CloseHandle(handle);
        }
        if ok == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(
            &buf[..(len as usize).min(buf.len())],
        ))
    }

    unsafe extern "system" fn find_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: `lparam` is the pointer to the `FindCtx` that `find_game_window` keeps alive on
        // its stack for the whole `EnumWindows` call, and nothing else aliases it.
        let ctx = unsafe { &mut *(lparam as *mut FindCtx) };
        // SAFETY: `IsWindowVisible` takes only a handle handed to us by `EnumWindows`.
        if unsafe { IsWindowVisible(hwnd) } == 0 {
            return 1;
        }
        let mut buf = [0u16; 256];
        // SAFETY: writes at most `buf.len()` units into a live local of that capacity.
        let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if len <= 0 {
            return 1;
        }
        let title = String::from_utf16_lossy(&buf[..len as usize]);
        if !super::is_game_title(&title) {
            return 1;
        }
        let mut pid = 0u32;
        // SAFETY: writes one `u32` through a pointer to a live local.
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        if pid == 0 || pid == ctx.own_pid {
            return 1;
        }
        let image = process_image_path(pid);
        if super::is_game_window(&title, image.as_deref()) {
            ctx.found = hwnd;
            return 0;
        }
        1
    }

    /// Finds the game window whether or not it is foreground: visible top-level window whose
    /// title contains "path of exile" and whose process image name starts with "pathofexile".
    /// ff's own windows are skipped and an unqueryable process is not the game.
    pub fn find_game_window() -> Option<GameWindow> {
        // SAFETY: `GetCurrentProcessId` takes no arguments.
        let own_pid = unsafe { GetCurrentProcessId() };
        let mut ctx = FindCtx {
            own_pid,
            found: std::ptr::null_mut(),
        };
        // SAFETY: the callback only dereferences `lparam` as the `FindCtx` passed here, which
        // outlives the call. `EnumWindows` returns 0 after an early stop; that is not an error.
        unsafe {
            EnumWindows(Some(find_callback), &mut ctx as *mut FindCtx as LPARAM);
        }
        (!ctx.found.is_null()).then_some(GameWindow(ctx.found))
    }

    /// The picker's own OS window, found by its exact title among this process's windows.
    /// Only ever obtained through [`find_own_window_by_title`].
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct PickerWindow(HWND);

    // SAFETY: same argument as `OverlayWindow`: an opaque handle value, only ever passed back to
    // user32; no bytes behind it are dereferenced.
    unsafe impl Send for PickerWindow {}

    struct OwnCtx {
        pid: u32,
        title: Vec<u16>,
        found: HWND,
    }

    unsafe extern "system" fn own_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: `lparam` is the pointer to the `OwnCtx` that `find_own_window_by_title` keeps
        // alive on its stack for the whole `EnumWindows` call, and nothing else aliases it.
        let ctx = unsafe { &mut *(lparam as *mut OwnCtx) };
        let mut pid = 0u32;
        // SAFETY: writes one `u32` through a pointer to a live local; `hwnd` comes from EnumWindows.
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
        }
        if pid != ctx.pid {
            return 1;
        }
        let mut buf = [0u16; 256];
        // SAFETY: writes at most `buf.len()` units into a live local of that capacity.
        let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if len > 0 && buf[..len as usize] == ctx.title[..] {
            ctx.found = hwnd;
            return 0;
        }
        1
    }

    /// Finds a top-level window of this process whose title equals `title` exactly. Visibility
    /// is not checked: the window may still be hidden mid-sequence.
    pub fn find_own_window_by_title(title: &str) -> Option<PickerWindow> {
        // SAFETY: `GetCurrentProcessId` takes no arguments.
        let pid = unsafe { GetCurrentProcessId() };
        let mut ctx = OwnCtx {
            pid,
            title: title.encode_utf16().collect(),
            found: std::ptr::null_mut(),
        };
        // SAFETY: the callback only dereferences `lparam` as the `OwnCtx` passed here, which
        // outlives the call. `EnumWindows` returns 0 after an early stop; that is not an error.
        unsafe {
            EnumWindows(Some(own_callback), &mut ctx as *mut OwnCtx as LPARAM);
        }
        (!ctx.found.is_null()).then_some(PickerWindow(ctx.found))
    }

    /// Makes the window a topmost tool window (no taskbar button), places it at `d` in physical
    /// pixels and shows it without activating. This is the ONLY way the picker is shown: an egui
    /// Visible cycle drops the tool style. Never sets the no-activate style: the picker's
    /// name field needs keyboard focus (see the module doc). True when both placements worked.
    pub fn show_tool_noactivate(w: &PickerWindow, d: crate::skin::window::DockPx) -> bool {
        // SAFETY: `w.0` was found by own pid + exact title; hiding is needed because a style
        // change on a visible window may not take effect until it is re-shown.
        unsafe {
            ShowWindow(w.0, SW_HIDE);
        }
        // SAFETY: same handle; plain read.
        let ex = unsafe { GetWindowLongPtrW(w.0, GWL_EXSTYLE) } as u32;
        let new = (ex | WS_EX_TOOLWINDOW | WS_EX_TOPMOST) & !WS_EX_APPWINDOW;
        // SAFETY: same handle; writes the extended style value computed above.
        unsafe {
            SetWindowLongPtrW(w.0, GWL_EXSTYLE, new as isize);
        }
        let mut ok = true;
        // Twice: see `dock_left` (WM_DPICHANGED answered during the first call).
        for _ in 0..2 {
            // SAFETY: same handle; SWP_NOACTIVATE keeps focus where it is.
            let r = unsafe {
                SetWindowPos(
                    w.0,
                    HWND_TOPMOST,
                    d.x,
                    d.y,
                    d.w,
                    d.h,
                    SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
                )
            };
            ok &= r != 0;
        }
        // SAFETY: same handle; shows without activating.
        unsafe {
            ShowWindow(w.0, SW_SHOWNOACTIVATE);
        }
        ok
    }

    /// Moves and resizes the picker without hiding it or taking focus (it follows its content).
    pub fn move_window(w: &PickerWindow, d: crate::skin::window::DockPx) -> bool {
        // SAFETY: `w.0` was found by own pid + exact title; SWP_NOACTIVATE keeps focus where
        // it is.
        let r = unsafe {
            SetWindowPos(
                w.0,
                HWND_TOPMOST,
                d.x,
                d.y,
                d.w,
                d.h,
                SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            )
        };
        r != 0
    }

    /// Whether the cached handle still names a live window of this process (a viewport egui
    /// recreated gets a new handle; the old one may be destroyed or reused).
    pub fn owns_window(w: &PickerWindow) -> bool {
        // SAFETY: `IsWindow` accepts any handle value and reports validity.
        if unsafe { IsWindow(w.0) } == 0 {
            return false;
        }
        let mut pid = 0u32;
        // SAFETY: writes one `u32` through a pointer to a live local; any handle value is accepted.
        unsafe {
            GetWindowThreadProcessId(w.0, &mut pid);
        }
        // SAFETY: `GetCurrentProcessId` takes no arguments.
        pid == unsafe { GetCurrentProcessId() }
    }

    /// Hides the picker window (raw `SW_HIDE`).
    pub fn hide_window(w: &PickerWindow) {
        // SAFETY: `w.0` was found by own pid + exact title; hiding only changes visibility.
        unsafe {
            ShowWindow(w.0, SW_HIDE);
        }
    }

    /// Brings the game to the front, restoring it first if minimized. Fails closed: no
    /// `AttachThreadInput` or fake-key tricks.
    pub fn focus_game(game: &GameWindow) -> Result<(), String> {
        // SAFETY: `IsWindow` accepts any handle value and reports validity.
        if unsafe { IsWindow(game.0) } == 0 {
            return Err("the game window closed".into());
        }
        // SAFETY: `IsIconic` on a handle just checked; its result is a plain flag.
        if unsafe { IsIconic(game.0) } != 0 {
            // SAFETY: restoring a window we have a handle to; the return value is the previous
            // visibility, not success, so it is ignored.
            unsafe {
                ShowWindow(game.0, SW_RESTORE);
            }
        }
        // SAFETY: `SetForegroundWindow` takes the handle only; failure is reported by 0.
        if unsafe { SetForegroundWindow(game.0) } == 0 {
            return Err("Windows refused to bring the game to the front".into());
        }
        Ok(())
    }

    /// Whether the game window is the foreground window right now.
    pub fn game_is_foreground(game: &GameWindow) -> bool {
        // SAFETY: `GetForegroundWindow` takes no arguments and returns a handle or null.
        unsafe { GetForegroundWindow() == game.0 }
    }

    /// Whether the user is holding Ctrl, Shift or Alt right now. The reload refuses to inject
    /// over a held modifier and never sends a key-up for a key the user holds (the pick may: `release_held_keys`).
    pub fn modifiers_held() -> bool {
        [VK_CONTROL, VK_SHIFT, VK_MENU].into_iter().any(|vk| {
            // SAFETY: `GetAsyncKeyState` takes a virtual-key code by value and reads global state.
            let state = unsafe { GetAsyncKeyState(vk as i32) };
            (state as u16) & 0x8000 != 0
        })
    }

    /// Whether the key `vk` is down right now (the high bit of `GetAsyncKeyState`).
    fn key_down(vk: u16) -> bool {
        // SAFETY: `GetAsyncKeyState` takes a virtual-key code by value and reads global state.
        let state = unsafe { GetAsyncKeyState(vk as i32) };
        (state as u16) & 0x8000 != 0
    }

    /// Whether any of the keys `vks` is down right now.
    pub fn keys_down(vks: &[u16]) -> bool {
        vks.iter().any(|vk| key_down(*vk))
    }

    /// The game window, only while it is the foreground window. Found by title AND the
    /// `PathOfExile*` image name, never the title-only overlay check.
    pub fn foreground_game() -> Option<GameWindow> {
        find_game_window().filter(game_is_foreground)
    }

    /// Whether either Windows key is held right now. The hotkey capture refuses a chord with it
    /// (egui does not always report the Windows key as a modifier).
    pub fn windows_key_held() -> bool {
        key_down(VK_LWIN) || key_down(VK_RWIN)
    }

    /// Whether Insert is held right now: tells Ctrl+Insert apart from Ctrl+C, which egui both
    /// turns into a Copy event.
    pub fn insert_held() -> bool {
        key_down(VK_INSERT)
    }

    /// Whether Delete is held right now: tells Ctrl+Shift+Delete apart from Ctrl+Shift+X, which
    /// egui both turns into a Cut event.
    pub fn delete_held() -> bool {
        key_down(VK_DELETE)
    }

    fn key_input(vk: u16, up: bool) -> INPUT {
        // SAFETY: `MapVirtualKeyW` takes two plain values and returns a scan code (0 if none).
        let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) } as u16;
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: scan,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    /// Sends the whole slice in one `SendInput` call so no other input interleaves. A return
    /// count lower than the number of events requested is a failure (review WR-01): the send
    /// stops there and the status shows the Refresh reminder. A send blocked by UIPI (the game
    /// running elevated, ff not) is usually *not* visible here: Microsoft documents that neither
    /// the return value nor `GetLastError` identifies UIPI blocking, so the keys can be dropped
    /// while every count matches. That is why "Reloaded in game" means "the keys were sent", and
    /// why the docs require ff and the game to run at the same privilege level.
    fn send_batch(inputs: &[INPUT]) -> Result<(), String> {
        // SAFETY: `inputs` is a live slice of `inputs.len()` fully initialised `INPUT`s and the
        // size argument is the true size of one element.
        let sent = unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            )
        };
        if (sent as usize) < inputs.len() {
            return Err(
                "Windows blocked the key press (is the game running as administrator?)".into(),
            );
        }
        Ok(())
    }

    /// One key press and release. Carries both the virtual key and its scan code.
    pub fn send_tap(vk: u16) -> Result<(), String> {
        send_batch(&[key_input(vk, false), key_input(vk, true)])
    }

    /// Pick only: a key-up for each of Ctrl, Shift, Alt (left and right) and `main` that is
    /// down right now, in one batch, so a chord the user still holds does not turn the
    /// following Ctrl+C into Ctrl+Shift+C. Returns whether anything was released.
    pub fn release_held_keys(main: Option<u16>) -> Result<bool, String> {
        let mut ups = Vec::new();
        for vk in [
            VK_LCONTROL,
            VK_RCONTROL,
            VK_LSHIFT,
            VK_RSHIFT,
            VK_LMENU,
            VK_RMENU,
        ] {
            if key_down(vk) {
                let mut input = key_input(vk, true);
                if vk == VK_RCONTROL || vk == VK_RMENU {
                    // SAFETY: writing a plain field of the keyboard variant just built.
                    unsafe { input.Anonymous.ki.dwFlags |= KEYEVENTF_EXTENDEDKEY };
                }
                ups.push(input);
            }
        }
        if let Some(vk) = main.filter(|vk| key_down(*vk)) {
            ups.push(key_input(vk, true));
        }
        if ups.is_empty() {
            return Ok(false);
        }
        send_batch(&ups).map(|()| true)
    }

    /// `modifier` down, `vk` down and up, `modifier` up, as a single atomic batch.
    pub fn send_chord(modifier: u16, vk: u16) -> Result<(), String> {
        send_batch(&[
            key_input(modifier, false),
            key_input(vk, false),
            key_input(vk, true),
            key_input(modifier, true),
        ])
    }

    // Clipboard group. Only CF_UNICODETEXT is saved and restored; non-text clipboard content (an
    // image, copied files) is replaced by the command and cannot be restored. That is the
    // accepted trade-off, documented by plan 23-04.

    /// Stable ABI value of `CF_UNICODETEXT`; defining it here avoids the `Win32_System_Ole`
    /// feature.
    const CF_UNICODETEXT: u32 = 13;

    /// The overlay's window, passed to `OpenClipboard`. Microsoft documents that `EmptyClipboard`
    /// after `OpenClipboard(NULL)` leaves the clipboard ownerless and `SetClipboardData` then
    /// fails, so there is no null fallback: without a cached overlay window no send is attempted
    /// at all (review WR-02).
    #[derive(Clone, Copy)]
    pub struct ClipboardOwner(HWND);

    // SAFETY: an opaque handle value passed back only to user32, never dereferenced; same
    // argument as `OverlayWindow`.
    unsafe impl Send for ClipboardOwner {}

    /// The clipboard owner for the overlay window.
    pub fn clipboard_owner(w: &OverlayWindow) -> ClipboardOwner {
        ClipboardOwner(w.0)
    }

    /// Closes the clipboard on drop, so every path after a successful open closes it.
    struct ClipboardGuard;

    impl Drop for ClipboardGuard {
        fn drop(&mut self) {
            // SAFETY: only constructed after a successful `OpenClipboard` on this thread.
            unsafe {
                CloseClipboard();
            }
        }
    }

    fn open_clipboard(owner: ClipboardOwner) -> Result<ClipboardGuard, String> {
        for attempt in 0..5 {
            // SAFETY: `OpenClipboard` takes a window handle (our own overlay's); failure is
            // reported by 0.
            if unsafe { OpenClipboard(owner.0) } != 0 {
                return Ok(ClipboardGuard);
            }
            if attempt < 4 {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        Err("the clipboard is busy".into())
    }

    /// The clipboard's Unicode text, or `Ok(None)` when it holds none. The text is returned to
    /// the caller only, never logged. Text that is advertised but cannot be read is an error, not
    /// "no text": `Ok(None)` makes the restore empty the clipboard, which would delete text the
    /// user had copied (review WR-05). The error aborts the send before anything is written.
    pub fn read_clipboard_text(owner: ClipboardOwner) -> Result<Option<String>, String> {
        let _guard = open_clipboard(owner)?;
        // SAFETY: plain value argument; the clipboard is open.
        if unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT) } == 0 {
            return Ok(None);
        }
        // SAFETY: the clipboard is open; the returned handle is owned by the clipboard and is
        // never freed here.
        let handle = unsafe { GetClipboardData(CF_UNICODETEXT) };
        if handle.is_null() {
            return Err("could not read the clipboard".into());
        }
        // SAFETY: `handle` is a live clipboard-owned global block.
        let ptr = unsafe { GlobalLock(handle) } as *const u16;
        if ptr.is_null() {
            return Err("could not read the clipboard".into());
        }
        // SAFETY: `handle` is locked, so `GlobalSize` is its true byte size.
        let max_units = unsafe { GlobalSize(handle) } / 2;
        // SAFETY: the locked block holds `max_units` readable UTF-16 units; the slice is bounded
        // by that and is copied out before the unlock.
        let units = unsafe { std::slice::from_raw_parts(ptr, max_units) };
        let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
        let text = String::from_utf16_lossy(&units[..end]);
        // SAFETY: balances the successful `GlobalLock` above.
        unsafe {
            GlobalUnlock(handle);
        }
        Ok(Some(text))
    }

    /// Replaces the clipboard with `text` and returns the sequence number read after closing it.
    /// A failure after `EmptyClipboard` succeeded reports `emptied: true`, so the caller knows
    /// the user's clipboard is gone and must be restored (review WR-02).
    pub fn write_clipboard_text(
        owner: ClipboardOwner,
        text: &str,
    ) -> Result<u32, super::ClipboardWriteError> {
        use super::ClipboardWriteError as E;
        let units: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        {
            let _guard = open_clipboard(owner).map_err(E::untouched)?;
            // SAFETY: the clipboard is open.
            if unsafe { EmptyClipboard() } == 0 {
                return Err(E::untouched("could not clear the clipboard"));
            }
            // From here on the user's clipboard content is gone; every error says so.
            // SAFETY: plain values; null (failure) is handled below.
            let h = unsafe { GlobalAlloc(GMEM_MOVEABLE, units.len() * 2) };
            if h.is_null() {
                return Err(E::emptied("could not allocate clipboard memory"));
            }
            // SAFETY: `h` is a fresh moveable block of `units.len() * 2` bytes.
            let dst = unsafe { GlobalLock(h) } as *mut u16;
            if dst.is_null() {
                // SAFETY: `h` was never handed to the system, so we still own and free it.
                unsafe {
                    GlobalFree(h);
                }
                return Err(E::emptied("could not lock clipboard memory"));
            }
            // SAFETY: `dst` points at `units.len()` writable units; the source is a live Vec and
            // the regions cannot overlap.
            unsafe {
                std::ptr::copy_nonoverlapping(units.as_ptr(), dst, units.len());
                GlobalUnlock(h);
            }
            // SAFETY: the clipboard is open and `h` is a valid moveable block.
            if unsafe { SetClipboardData(CF_UNICODETEXT, h) }.is_null() {
                // SAFETY: the system did not take `h`, so we still own it.
                unsafe {
                    GlobalFree(h);
                }
                return Err(E::emptied("could not set the clipboard"));
            }
            // On success the system owns `h`; it must not be freed.
        }
        Ok(clipboard_sequence())
    }

    /// Empties the clipboard.
    pub fn clear_clipboard(owner: ClipboardOwner) -> Result<(), String> {
        let _guard = open_clipboard(owner)?;
        // SAFETY: the clipboard is open.
        if unsafe { EmptyClipboard() } == 0 {
            return Err("could not clear the clipboard".into());
        }
        Ok(())
    }

    /// The clipboard's change counter.
    pub fn clipboard_sequence() -> u32 {
        // SAFETY: `GetClipboardSequenceNumber` takes no arguments.
        unsafe { GetClipboardSequenceNumber() }
    }

    /// Start `path` with the shell's `open` verb (used when a plain spawn needs elevation).
    pub fn shell_execute_open(path: &std::path::Path) -> Result<(), String> {
        use std::os::windows::ffi::OsStrExt;
        let file: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let verb: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `verb` and `file` are NUL-terminated and alive across the call; the null
        // owner window, parameters and directory are allowed by ShellExecuteW.
        let code = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        } as usize;
        if code <= 32 {
            Err(format!("ShellExecute error {code}"))
        } else {
            Ok(())
        }
    }
}

#[cfg(not(windows))]
mod imp {
    /// Non-Windows stand-in so the library still compiles off Windows (D-01 is Windows-only in
    /// scope, but the crate as a whole must not fail to build elsewhere).
    pub struct OverlayWindow;

    pub fn from_frame(_frame: &eframe::Frame) -> Option<OverlayWindow> {
        None
    }

    pub fn reveal(_w: &OverlayWindow) {}

    pub fn conceal(_w: &OverlayWindow) {}

    pub fn is_shown(_w: &OverlayWindow) -> bool {
        true
    }

    pub fn work_area() -> Option<egui::Rect> {
        None
    }

    /// Non-Windows stand-in for a monitor handle.
    pub struct Monitor;

    pub fn target_monitor() -> Option<Monitor> {
        None
    }

    pub fn monitor_work_area_px(_m: &Monitor) -> Option<egui::Rect> {
        None
    }

    pub fn monitor_scale(_m: &Monitor) -> f32 {
        1.0
    }

    pub fn dock_left(_w: &OverlayWindow, _width_pt: f32) -> bool {
        false
    }

    pub fn utc_offset_minutes() -> i32 {
        0
    }

    /// Off Windows there is no foreground-window query here, so the hotkey stays unconditional
    /// rather than silently never firing.
    pub fn foreground_is_game_or_overlay(
        _overlay: Option<&OverlayWindow>,
        _picker: Option<&PickerWindow>,
    ) -> bool {
        true
    }

    /// Non-Windows stand-in for the game's window handle.
    pub struct GameWindow;

    /// No game lookup off Windows.
    pub fn find_game_window() -> Option<GameWindow> {
        None
    }

    /// Non-Windows stand-in for an own-process window handle.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct PickerWindow;

    pub fn find_own_window_by_title(_title: &str) -> Option<PickerWindow> {
        None
    }

    pub fn show_tool_noactivate(_w: &PickerWindow, _d: crate::skin::window::DockPx) -> bool {
        false
    }

    pub fn hide_window(_w: &PickerWindow) {}

    pub fn move_window(_w: &PickerWindow, _d: crate::skin::window::DockPx) -> bool {
        false
    }

    pub fn owns_window(_w: &PickerWindow) -> bool {
        false
    }

    /// Focusing is not supported off Windows.
    pub fn focus_game(_game: &GameWindow) -> Result<(), String> {
        Err("not supported on this platform".into())
    }

    /// Never foreground off Windows.
    pub fn game_is_foreground(_game: &GameWindow) -> bool {
        false
    }

    /// Non-Windows stand-in for the clipboard owner window.
    #[derive(Clone, Copy)]
    pub struct ClipboardOwner;

    /// Off Windows there is no window to own the clipboard.
    pub fn clipboard_owner(_w: &OverlayWindow) -> ClipboardOwner {
        ClipboardOwner
    }

    /// No modifier query off Windows.
    pub fn modifiers_held() -> bool {
        false
    }

    /// No key query off Windows.
    pub fn keys_down(_vks: &[u16]) -> bool {
        false
    }

    /// No game window off Windows.
    pub fn foreground_game() -> Option<GameWindow> {
        None
    }

    /// No key query off Windows.
    pub fn windows_key_held() -> bool {
        false
    }

    /// No key query off Windows.
    pub fn insert_held() -> bool {
        false
    }

    /// No key query off Windows.
    pub fn delete_held() -> bool {
        false
    }

    /// Key injection is not supported off Windows.
    pub fn send_tap(_vk: u16) -> Result<(), String> {
        Err("not supported on this platform".into())
    }

    /// Key injection is not supported off Windows.
    pub fn release_held_keys(_main: Option<u16>) -> Result<bool, String> {
        Err("not supported on this platform".into())
    }

    /// Key injection is not supported off Windows.
    pub fn send_chord(_modifier: u16, _vk: u16) -> Result<(), String> {
        Err("not supported on this platform".into())
    }

    /// Clipboard access is not supported off Windows.
    pub fn read_clipboard_text(_owner: ClipboardOwner) -> Result<Option<String>, String> {
        Err("not supported on this platform".into())
    }

    /// Clipboard access is not supported off Windows.
    pub fn write_clipboard_text(
        _owner: ClipboardOwner,
        _text: &str,
    ) -> Result<u32, super::ClipboardWriteError> {
        Err(super::ClipboardWriteError::untouched(
            "not supported on this platform",
        ))
    }

    /// Clipboard access is not supported off Windows.
    pub fn clear_clipboard(_owner: ClipboardOwner) -> Result<(), String> {
        Err("not supported on this platform".into())
    }

    /// No clipboard sequence off Windows.
    pub fn clipboard_sequence() -> u32 {
        0
    }

    /// Not supported off Windows.
    pub fn shell_execute_open(_path: &std::path::Path) -> Result<(), String> {
        Err("not supported".into())
    }
}

pub use imp::{
    ClipboardOwner, GameWindow, Monitor, OverlayWindow, PickerWindow, clear_clipboard,
    clipboard_owner, clipboard_sequence, conceal, delete_held, dock_left, find_game_window,
    find_own_window_by_title, focus_game, foreground_game, foreground_is_game_or_overlay,
    from_frame, game_is_foreground, hide_window, insert_held, is_shown, keys_down, modifiers_held,
    monitor_scale, monitor_work_area_px, move_window, owns_window, read_clipboard_text,
    release_held_keys, reveal, send_chord, send_tap, shell_execute_open, show_tool_noactivate,
    target_monitor, utc_offset_minutes, windows_key_held, work_area, write_clipboard_text,
};

/// The start-up toast's window (see `overlay::toast`): a raw layered popup, independent of eframe,
/// so it can show and fade while the root window is hidden.
///
/// - `WS_POPUP` with `WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`: no
///   taskbar or Alt+Tab entry, and it never takes focus (a click is answered `MA_NOACTIVATE`).
/// - The composed plate goes in once through `UpdateLayeredWindow` as a premultiplied 32-bit DIB,
///   so the box art's transparent corners are real; the fade only changes `SourceConstantAlpha`.
/// - The fade is driven by a `SetTimer` on the toast's own window (about 60 Hz), not by the
///   app's frames: while the root is hidden eframe only runs a frame about every 100 ms. The
///   timer message is dispatched by winit's message loop, which serves every window of the thread.
/// - A right-click starts the fast fade out; a left click does nothing. Once faded out the
///   window hides itself and reports [`Toast::is_done`]; the app then drops it, which destroys it.
#[cfg(windows)]
mod toast_imp {
    use std::cell::Cell;
    use std::sync::OnceLock;
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
        CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC,
        HGDIOBJ, SelectObject,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetWindowLongPtrW,
        KillTimer, MA_NOACTIVATE, RegisterClassExW, SW_HIDE, SW_SHOWNOACTIVATE, SetTimer,
        SetWindowLongPtrW, ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WM_MOUSEACTIVATE,
        WM_RBUTTONUP, WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_POPUP,
    };

    use crate::overlay::toast::{self, ToastText};

    const TIMER_ID: usize = 1;

    /// What the window procedure reads; owned by [`Toast`], reached through `GWLP_USERDATA`.
    /// Only ever touched on the thread that owns the window.
    struct State {
        start: Instant,
        dismissed: Cell<Option<Duration>>,
        done: Cell<bool>,
        dc: HDC,
        bitmap: HBITMAP,
        old: HGDIOBJ,
        size: SIZE,
    }

    /// A live toast window. Dropping it destroys the window at once.
    pub struct Toast {
        hwnd: HWND,
        state: *mut State,
    }

    impl Toast {
        /// Whether it has faded out completely (it is already hidden then).
        pub fn is_done(&self) -> bool {
            // SAFETY: `state` comes from `Box::into_raw` in `show_toast` and is freed only in
            // `drop`, so it is live for as long as `self` is.
            unsafe { (*self.state).done.get() }
        }
    }

    impl Drop for Toast {
        fn drop(&mut self) {
            // SAFETY: `hwnd` is the window `show_toast` created and nothing else destroys it.
            // The window procedure ignores messages once `GWLP_USERDATA` is cleared, which
            // happens before the state is freed; the GDI objects were created in `show_toast`
            // and the original bitmap is selected back before they are deleted.
            unsafe {
                KillTimer(self.hwnd, TIMER_ID);
                SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
                DestroyWindow(self.hwnd);
                let state = Box::from_raw(self.state);
                SelectObject(state.dc, state.old);
                DeleteObject(state.bitmap as HGDIOBJ);
                DeleteDC(state.dc);
            }
        }
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Registers the window class once; `None` if Windows refused.
    fn class_name() -> Option<&'static [u16]> {
        static CLASS: OnceLock<Option<Vec<u16>>> = OnceLock::new();
        CLASS
            .get_or_init(|| {
                let name = wide("FerrisFilterToast");
                // SAFETY: a zeroed WNDCLASSEXW is valid plain data; `cbSize`, the procedure,
                // the module handle of this exe and the NUL-terminated name (kept alive in the
                // static) are set before it is passed.
                let atom = unsafe {
                    let mut wc: WNDCLASSEXW = std::mem::zeroed();
                    wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
                    wc.lpfnWndProc = Some(wndproc);
                    wc.hInstance = GetModuleHandleW(std::ptr::null());
                    wc.lpszClassName = name.as_ptr();
                    RegisterClassExW(&wc)
                };
                (atom != 0).then_some(name)
            })
            .as_deref()
    }

    /// Pushes the plate at `alpha` (the bitmap and its size stay the same).
    ///
    /// # Safety
    /// `hwnd` must be the toast's window and `state` its live state.
    unsafe fn push(hwnd: HWND, state: &State, alpha: u8) {
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let origin = POINT { x: 0, y: 0 };
        // SAFETY (caller): the DC holds the toast's DIB; every pointer is to a live local or
        // field; a null destination point keeps the window where it is.
        unsafe {
            UpdateLayeredWindow(
                hwnd,
                std::ptr::null_mut(),
                std::ptr::null(),
                &state.size,
                state.dc,
                &origin,
                0,
                &blend,
                ULW_ALPHA,
            );
        }
    }

    unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if msg == WM_MOUSEACTIVATE {
            return MA_NOACTIVATE as LRESULT;
        }
        // SAFETY: reads this window's own user data, which is either 0 or the `State` pointer
        // `show_toast` stored and `Toast::drop` clears before freeing it.
        let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const State;
        if !ptr.is_null() {
            // SAFETY: non-null means the owning `Toast` is alive (see above), on this thread.
            let state = unsafe { &*ptr };
            match msg {
                WM_RBUTTONUP => {
                    if state.dismissed.get().is_none() {
                        state.dismissed.set(Some(state.start.elapsed()));
                    }
                    return 0;
                }
                WM_TIMER if wp == TIMER_ID => {
                    match toast::alpha(state.start.elapsed(), state.dismissed.get()) {
                        // SAFETY: our own window and its live state.
                        Some(a) => unsafe { push(hwnd, state, a) },
                        None => {
                            state.done.set(true);
                            // SAFETY: our own window; hiding it and stopping its timer only.
                            unsafe {
                                KillTimer(hwnd, TIMER_ID);
                                ShowWindow(hwnd, SW_HIDE);
                            }
                        }
                    }
                    return 0;
                }
                _ => {}
            }
        }
        // SAFETY: the default procedure with the arguments Windows passed in.
        unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
    }

    /// Composes `text` for the game's monitor (the primary one without the game), places it
    /// centred near the top of that monitor's work area and starts the fade. `None` when any
    /// Win32 step fails (nothing is left behind then).
    pub fn show_toast(text: &ToastText) -> Option<Toast> {
        let class = class_name()?;
        let m = super::imp::target_monitor()?;
        let work = super::imp::monitor_work_area_px(&m)?;
        let img = toast::compose(text, super::imp::monitor_scale(&m));
        let (x, y) = toast::placement_px(work, img.width, img.height);
        let (w, h) = (img.width as i32, img.height as i32);

        // SAFETY: a zeroed BITMAPINFO is valid plain data; the header describes a top-down
        // (negative height) 32-bit BI_RGB DIB of exactly the image's size, and the copy below
        // writes `w * h * 4` bytes into the section CreateDIBSection allocated for it.
        let (dc, bitmap, old) = unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            if dc.is_null() {
                return None;
            }
            let mut bmi: BITMAPINFO = std::mem::zeroed();
            bmi.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
            let bitmap =
                CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let bgra = img.premul_bgra();
            std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits.cast::<u8>(), bgra.len());
            let old = SelectObject(dc, bitmap as HGDIOBJ);
            (dc, bitmap, old)
        };
        let state = Box::into_raw(Box::new(State {
            start: Instant::now(),
            dismissed: Cell::new(None),
            done: Cell::new(false),
            dc,
            bitmap,
            old,
            size: SIZE { cx: w, cy: h },
        }));

        // SAFETY: the class was registered above with this exe's module handle; the title is
        // NUL-terminated and alive across the call; no parent, menu or create parameter.
        let hwnd = unsafe {
            let title = wide("FerrisFilter");
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                x,
                y,
                w,
                h,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                GetModuleHandleW(std::ptr::null()),
                std::ptr::null(),
            )
        };
        if hwnd.is_null() {
            // SAFETY: the state was never published to a window; free it and its GDI objects.
            unsafe {
                let state = Box::from_raw(state);
                SelectObject(state.dc, state.old);
                DeleteObject(state.bitmap as HGDIOBJ);
                DeleteDC(state.dc);
            }
            return None;
        }
        let toast = Toast { hwnd, state };
        // SAFETY: our own new window; the state pointer stays valid until `Toast::drop`, which
        // clears it first. The first push at alpha 0 gives the layered window its bitmap before
        // it is shown, so it never shows uninitialised content.
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as isize);
            push(hwnd, &*state, 0);
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            if SetTimer(hwnd, TIMER_ID, toast::TICK.as_millis() as u32, None) == 0 {
                return None; // `toast` drops here and destroys the window.
            }
        }
        Some(toast)
    }
}

#[cfg(not(windows))]
mod toast_imp {
    /// Non-Windows stand-in: no toast is ever shown.
    pub struct Toast;

    impl Toast {
        pub fn is_done(&self) -> bool {
            true
        }
    }

    pub fn show_toast(_text: &crate::overlay::toast::ToastText) -> Option<Toast> {
        None
    }
}

pub use toast_imp::{Toast, show_toast};

#[cfg(test)]
mod predicate_tests {
    use super::*;

    const GAME: &str = r"C:\Games\Path of Exile 2\PathOfExile.exe";
    const CHROME: &str = r"C:\Program Files\Google\Chrome\Application\chrome.exe";

    #[test]
    fn titles() {
        assert!(is_game_title("Path of Exile 2"));
        assert!(is_game_title("path of exile"));
        assert!(is_game_title("PATH OF EXILE 2"));
        assert!(!is_game_title("Exiled Exchange 2"));
        assert!(!is_game_title(""));
        assert!(is_game_title("Path of Exile 2 - Google Chrome"));
    }

    #[test]
    fn exes() {
        assert!(is_game_exe(GAME));
        assert!(is_game_exe(
            r"D:\Steam\steamapps\common\Path of Exile 2\PathOfExileSteam.exe"
        ));
        assert!(is_game_exe("PathOfExile_x64Steam.exe"));
        assert!(is_game_exe("C:/x/pathofexile_x64.exe"));
        assert!(!is_game_exe(CHROME));
        assert!(!is_game_exe(
            r"C:\Users\u\AppData\Local\Programs\Exiled Exchange 2\Exiled Exchange 2.exe"
        ));
        assert!(!is_game_exe(r"C:\Path of Exile 2\notes.exe"));
        assert!(!is_game_exe(""));
    }

    #[test]
    fn windows() {
        assert!(is_game_window("Path of Exile 2", Some(GAME)));
        assert!(!is_game_window(
            "Path of Exile 2 - Google Chrome",
            Some(CHROME)
        ));
        assert!(!is_game_window("Path of Exile 2", None));
        assert!(!is_game_window("Exiled Exchange 2", Some(GAME)));
    }
}

#[cfg(all(test, windows))]
mod tests {
    /// Read-only enumeration: the result is not asserted, only that it does not panic.
    #[test]
    fn find_game_window_enumerates_without_panicking() {
        let _ = super::find_game_window();
    }

    /// No such window exists, so the lookup must come back empty.
    #[test]
    fn find_own_window_by_title_misses_unknown_title() {
        assert!(super::find_own_window_by_title("ferrisfilter-no-such-window").is_none());
    }

    /// Read-only: the sequence number is a counter, nothing is asserted about its value.
    #[test]
    fn clipboard_sequence_reads_without_panicking() {
        let _ = super::clipboard_sequence();
    }

    /// Read-only: the target monitor, when there is one, has a plausible work area and scale.
    #[test]
    fn target_monitor_has_a_plausible_work_area_and_scale() {
        let Some(m) = super::target_monitor() else {
            return;
        };
        let Some(area) = super::monitor_work_area_px(&m) else {
            return;
        };
        assert!(area.width() > 100.0 && area.height() > 100.0, "{area:?}");
        let scale = super::monitor_scale(&m);
        assert!((0.5..=5.0).contains(&scale), "scale {scale}");
    }

    /// A smoke test for the one new Win32 read: it must come back with a plausible desktop, not
    /// a zeroed rect. Everything else in this module needs a real window and cannot be tested
    /// here (PITFALLS.md section 8), but this call needs none.
    #[test]
    fn the_work_area_is_a_plausible_desktop() {
        let Some(area) = super::work_area() else {
            // A headless or unusual session may legitimately have none; the caller falls back to
            // the monitor size, so this is not a failure.
            return;
        };
        assert!(
            area.width() >= 320.0,
            "work area {area:?} is implausibly narrow"
        );
        assert!(
            area.height() >= 240.0,
            "work area {area:?} is implausibly short"
        );
        eprintln!("work area on this machine: {area:?}");
    }
}

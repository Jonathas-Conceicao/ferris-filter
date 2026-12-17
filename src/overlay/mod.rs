//! Overlay GUI entry point.
//!
//! Layer rule (per `PITFALLS.md` §8): pure logic lives in the library, egui is a
//! thin view over it. If a bug can only be found by clicking, it is in the wrong
//! layer — `app.rs` and friends should stay presentation-only, delegating to
//! `ferrisfilter::dynamic` / `ferrisfilter::compile` for anything that touches
//! the filter file or the filter compiler.

pub mod about_view;
pub mod app;
pub mod apply;
pub mod apply_all;
pub mod body;
pub mod chat;
pub mod chord;
pub mod classes;
pub mod conditions;
pub mod config_state;
pub mod config_view;
pub mod drag_reorder;
pub mod economy;
pub(crate) mod folder_dialog;
pub mod grammar;
pub mod hotkey;
#[cfg(debug_assertions)]
pub(crate) mod icon_gallery;
pub(crate) mod inspect_view;
pub mod instance;
pub mod layout;
pub(crate) mod leagues;
pub(crate) mod picker_view;
pub mod rule_list;
pub mod rules;
#[cfg(debug_assertions)]
pub(crate) mod screenshot;
pub(crate) mod shell;
pub mod sound_files;
pub mod strictness;
pub mod style_detect;
pub mod style_lines;
pub mod text_entry;
pub mod toast;
pub mod tray;
pub(crate) mod update_job;
pub mod virtual_list;
pub mod visibility;
pub mod widgets;
pub mod win;

/// Launches the overlay GUI. Called from the `ff` binary's `main`.
pub fn launch() -> eframe::Result<()> {
    // Hidden flag for the installer (it runs before copying files and on uninstall): ask the
    // running instance to quit and exit with the outcome's code. It never creates the instance
    // mutex, so it can never become the running instance. The `-ready` / `-quit` events are
    // opened through CreateEventW; if the instance vanished in between, that creates a fresh
    // event, which is detected (no ERROR_ALREADY_EXISTS) and reported as Unreachable. It
    // registers no hotkey, tray or window.
    if instance::is_quit_args(std::env::args().skip(1)) {
        std::process::exit(instance::quit_exit_code(instance::quit_running()));
    }

    // Debug builds only: `ff --screenshot <png> ...` renders the shell from a temp home and
    // exits, with no instance guard, hotkey or tray (see `screenshot`).
    #[cfg(debug_assertions)]
    match screenshot::parse(std::env::args().skip(1)) {
        Ok(Some(shot)) => return run_screenshot(shot),
        Ok(None) => {}
        Err(message) => {
            eprintln!("ff: {message}");
            return Ok(());
        }
    }

    // INST-01 / Phase 22 -- a second `ff` signals the running one to show its window (or shows
    // the not-responding message after `instance::STARTUP_TIMEOUT_MS` for a still-starting
    // instance plus `instance::ACK_TIMEOUT_MS` for the answer) and exits here, before it
    // registers a hotkey or builds a tray icon, so repeated launches never leave a second
    // window, icon or hotkey registration. If the single-instance check itself fails, it also
    // exits here (fail closed, with a message box naming the error). The guard lives in
    // `OverlayApp` until tray Quit, which drops it at once so an immediate relaunch can start.
    // Quit unregisters the hotkey and removes the tray icon first, so that relaunch can
    // register the show / hide hotkey (default Ctrl+Shift+Z) itself.
    let Some(instance_guard) = instance::acquire() else {
        return Ok(());
    };

    // Thread affinity (RESEARCH Pattern 3, the one hard constraint): both the
    // hotkey manager and the tray must be built on the thread that runs the
    // Win32 message loop. `launch()` runs on the main thread (called directly
    // from `ff`'s `main`), and `eframe::run_native` below drives that same
    // thread's message loop, so building here -- before the loop starts --
    // satisfies the constraint. Never build either on a spawned thread.
    //
    // The saved chord (`hotkey` in ff-settings.json) is registered, falling back to the default
    // Ctrl+Shift+Z with a warning. Only an unresolvable FerrisFilter folder means no saved chord;
    // a warning about another key never discards a valid one. Nothing is written. The manager is
    // kept even when registration fails, so a later Apply can still register a chord.
    // The pick chord (`pick_hotkey`, default Ctrl+Shift+F) is registered the same way, by the
    // same registrar.
    let settings = app::resolve_root()
        .ok()
        .map(|root| crate::settings::load(&root).0);
    let saved = settings.as_ref().and_then(|s| s.saved_hotkey());
    let saved_pick = settings.as_ref().and_then(|s| s.saved_pick_hotkey());
    let registrar = global_hotkey::GlobalHotKeyManager::new()
        .ok()
        .map(|m| Box::new(m) as Box<dyn hotkey::HotkeyRegistrar>);
    let (hotkey, hotkey_warning) =
        hotkey::HotkeyRuntime::startup_both(registrar, saved, saved_pick);

    // Surface a registration failure through the tray (D-10): both the
    // tooltip and a disabled menu line name the chord and the reason, so the
    // failure is visible with no console open.
    let tray = tray::build(&hotkey.tooltip(), hotkey.failure_line().as_deref())
        .expect("failed to build the system tray icon");
    let options = native_options(true);

    let pending_install =
        std::sync::Arc::new(std::sync::Mutex::new(None::<crate::update::ReadyUpdate>));
    let app_slot = pending_install.clone();
    let result = eframe::run_native(
        "ferrisfilter",
        options,
        Box::new(move |cc| {
            // Fonts, the skin's style and every texture, before the first frame paints, so
            // nothing ever renders in egui's defaults even for one frame.
            let skin = crate::skin::install(&cc.egui_ctx);

            Ok(Box::new(app::OverlayApp::new(
                tray,
                hotkey,
                hotkey_warning,
                instance_guard,
                skin,
                app_slot,
            )))
        }),
    );

    // eframe 0.36 `run_and_return` defaults to true, so `run_native` returns once the window
    // closed. By then `begin_shutdown` released the hotkey, tray and instance name, so the
    // installer's own `ff --quit` finds nothing running.
    // The installer is hashed once more right before it starts.
    let installer = pending_install.lock().ok().and_then(|mut p| p.take());
    if let Some(ready) = installer
        && let Err(err) = crate::update::launch_verified_installer(&ready.installer, &ready.sha256)
    {
        instance::notify_error(&crate::update::launch_error_text(&ready, &err));
    }
    result
}

/// The window: opaque, undecorated, always-on-top, fixed at the shell width (660pt) and docked
/// by `win::dock_left` once its handle exists.
///
/// `start_hidden` (every launch but the screenshot mode) starts the overlay in the tray. The
/// builder asks for an invisible window, but eframe creates the root hidden and shows it itself
/// once the first frame is painted, whatever the builder says. So the window is also created far
/// off-screen: that show is never seen, the app conceals it on the next frame and only then docks
/// it (`OverlayApp::start_hidden`). The show is not activating (`with_active(false)`), so the
/// game keeps focus.
///
/// Deliberately NOT configured (D-13, dodging documented egui/eframe Windows overlay defects by
/// omission -- see 13-RESEARCH.md "Anti-Patterns to Avoid"):
///   - transparency        -- egui #4451 / #4446
///   - mouse click-through -- egui #2537
///   - exclusive fullscreen -- egui #4091
fn native_options(start_hidden: bool) -> eframe::NativeOptions {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("FerrisFilter")
        .with_always_on_top()
        .with_decorations(false)
        .with_inner_size([shell::WIDTH, 1000.0])
        .with_resizable(false)
        .with_taskbar(false)
        .with_active(false);
    if start_hidden {
        viewport = viewport
            .with_visible(false)
            .with_position([OFF_SCREEN, OFF_SCREEN]);
    }
    eframe::NativeOptions {
        viewport,
        ..Default::default()
    }
}

/// Where a window that starts in the tray is created, in points: far outside any monitor.
const OFF_SCREEN: f32 = -16000.0;

/// The debug screenshot mode: refuses unless the environment is a temp copy, then runs the shell
/// with an inert tray and no instance guard or hotkey until the frame is saved.
#[cfg(debug_assertions)]
fn run_screenshot(shot: screenshot::ShotArgs) -> eframe::Result<()> {
    let prepared = screenshot::guard_env().and_then(|()| screenshot::stage_filter(&shot));
    if let Err(message) = prepared {
        eprintln!("ff: {message}");
        return Ok(());
    }
    if shot.toast {
        if let Err(message) = screenshot::save_toast(&shot) {
            eprintln!("ff: {message}");
        }
        return Ok(());
    }
    eframe::run_native(
        "ferrisfilter-screenshot",
        native_options(false),
        Box::new(move |cc| {
            let skin = crate::skin::install(&cc.egui_ctx);
            Ok(Box::new(app::OverlayApp::new_screenshot(skin, shot)))
        }),
    )
}

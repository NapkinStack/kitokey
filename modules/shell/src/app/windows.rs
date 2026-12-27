//! The full window and the small one: opened, shown, sized, moved, their state read (D35, D90).

use crate::*;

/// Opens the window the user last left — the small one the first time — or brings it forward.
/// Only ever on a gesture of the user (D35).
pub(crate) fn open_window(app: &AppHandle) {
    // A settings file that cannot be read is said in the full window, which the small one has no
    // room for: it opens there.
    match app.state::<Shell>().reread().map(|settings| settings.window) {
        Ok(settings::Window::Small) => show_small(app),
        Ok(settings::Window::Full) | Err(_) => show_full(app),
    }
}

/// The full window, in place of the small one: one window at a time (D35).
pub(crate) fn show_full(app: &AppHandle) {
    left(app, settings::Window::Full);
    if let Some(small) = app.get_webview_window("small") {
        let _ = small.close();
        bar_shown(app, true);
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        // Said to the page, which may get neither a focus nor a word that it is shown (#1955).
        let _ = window.eval("window.shownAgain?.()");
        return;
    }
    build_full(app, "");
}

/// The full window made, on one of its pages.
pub(crate) fn build_full(app: &AppHandle, page: &str) {
    // Made hidden, its ground painted the canvas of the theme in force, then shown (D166): a cold
    // start never shows a white frame before WebKit draws.
    let Ok(window) = WebviewWindowBuilder::new(app, "main", WebviewUrl::App(format!("index.html{page}").into()))
        .title("Kitokey")
        .inner_size(1100.0, 800.0)
        .min_inner_size(420.0, 400.0)
        .visible(false)
        .build()
    else {
        return;
    };
    page_watched(&window);
    let (red, green, blue) = canvas::ground(app.state::<Shell>().settings().appearance, system_dark(window.theme()));
    let _ = window.set_background_color(Some(tauri::window::Color(red, green, blue, 255)));
    let _ = window.show();
}

/// Whether the system is dark, as the window reads it (D166): light when it cannot be read.
pub(crate) fn system_dark(theme: tauri::Result<tauri::Theme>) -> bool {
    matches!(theme, Ok(tauri::Theme::Dark))
}

/// The first start (D58): the full window opens on the assistant — a first launch is the user's
/// gesture —, and it is said shown at once, so that it never opens by itself again; closed
/// midway, the defaults stay, already private. The window left is not changed: the small one
/// stays the one reopened (D35).
pub(crate) fn show_welcome(app: &AppHandle) {
    let shell = app.state::<Shell>();
    {
        let _saving = shell.saving.lock().unwrap();
        let written = shell.reread().map_err(|why| why.detail).and_then(|mut settings| {
            settings.welcomed = true;
            let file = settings::file().ok_or("this system names no folder for settings")?;
            settings::write(&file, &settings).map_err(|error| error.to_string())?;
            *shell.settings.lock().unwrap() = settings;
            Ok(())
        });
        if let Err(error) = written {
            tracing::warn!(detail = %error, "shell.welcomed_not_kept");
        }
    }
    tracing::info!("shell.welcome_shown");
    build_full(app, "#/welcome");
}

/// The recording bar's width and its row's height (D90, the decider's boards of 2026-11-08): made
/// at its row's height, the smallest it is, as tall as it holds after that. Without the system's
/// title bar (board 8): on GNOME, GTK counts its own title bar and shadows inside the size asked —
/// 440 × 44 asked left a web view of 388 × 1.
pub(crate) const BAR: (f64, f64) = (440.0, 48.0);

/// As tall as the bar may grow: what it holds beyond that scrolls.
pub(crate) const BAR_TALLEST: f64 = 720.0;

/// The room around the pill for its shadow (D230), its sides, over it and under it: `--e2` reaches 12 px beside it and
/// 22 under it; the window is clear there, as `body.small-window`'s padding (`window.css`). None on macOS, whose shadow
/// the system draws outside the window.
#[cfg(not(target_os = "macos"))]
pub(crate) const BAR_ROOM: (f64, f64, f64) = (12.0, 4.0, 24.0);

#[cfg(target_os = "macos")]
pub(crate) const BAR_ROOM: (f64, f64, f64) = (0.0, 0.0, 0.0);

/// The bar's window for a pill — or, opened, a card — so tall: the room for its shadow around it.
pub(crate) fn bar_window(height: f64) -> tauri::LogicalSize<f64> {
    let (side, over, under) = BAR_ROOM;
    tauri::LogicalSize::new(BAR.0 + 2.0 * side, height + over + under)
}

/// The recording bar, in place of the full window, which is hidden: at rest, or showing the
/// recording above the other windows (D35, D90).
pub(crate) fn show_small(app: &AppHandle) {
    left(app, settings::Window::Small);
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.hide();
    }
    if let Some(window) = app.get_webview_window("small") {
        let _ = window.show();
        let _ = window.set_focus();
        bar_shown(app, true);
        return;
    }
    let shell = app.state::<Shell>();
    let recording = shell.recording.lock().unwrap().is_some();
    // Without the system's title bar (D90, board 8): moved by its handle, hidden by its own button.
    // Where it was left: the window-state plugin places it as it is made (D231, `setup`).
    let size = bar_window(BAR.1);
    let bar = WebviewWindowBuilder::new(app, "small", WebviewUrl::App("index.html#/small".into()))
        .title("Kitokey")
        .inner_size(size.width, size.height)
        .decorations(false)
        .always_on_top(recording);
    // A pill (D230): clear around it where a web page may be drawn so, the system's own rectangle and shadow taken
    // away (Windows draws both around a window without its title bar); on macOS, `bar_rounded`.
    #[cfg(not(target_os = "macos"))]
    let bar = bar.transparent(true).shadow(false);
    if let Ok(window) = bar.build() {
        page_watched(&window);
        bar_rounded(&window);
        bar_shown(app, true);
        let app = app.clone();
        window.on_window_event(move |event| {
            // Closed by any path — the full window opened on a page, a notification —: nothing
            // left to show from the tray.
            if let tauri::WindowEvent::Destroyed = event {
                bar_shown(&app, true);
            }
        });
    }
}

/// The tray's « Afficher la barre d’enregistrement »: in its menu while the bar is hidden, after the recording's
/// entry, as board 8 sets it.
pub(crate) fn bar_shown(app: &AppHandle, shown: bool) {
    let shell = app.state::<Shell>();
    let _ = shell.menu.remove(&shell.show_bar);
    if !shown {
        let _ = shell.menu.insert(&shell.show_bar, 2);
    }
}

/// A recording begins or ends: the small window, when open, is above the others while it runs
/// only (D35).
pub(crate) fn small_recording(app: &AppHandle, recording: bool) {
    if let Some(small) = app.get_webview_window("small") {
        let _ = small.set_always_on_top(recording);
    }
}

/// Keeps the window left in the settings, for the next opening — on a thread of its own: a window
/// opens from paths that may hold the settings' locks, and never waits for them. A file that
/// cannot be read is said in the full window, and kept as it is; one that cannot be written
/// keeps what it says: the window opens all the same.
pub(crate) fn left(app: &AppHandle, window: settings::Window) {
    let app = app.clone();
    std::thread::spawn(move || {
        let shell = app.state::<Shell>();
        let _saving = shell.saving.lock().unwrap();
        let Ok(mut settings) = shell.reread() else {
            return;
        };
        if settings.window == window {
            return;
        }
        settings.window = window;
        let written = settings::file()
            .ok_or_else(|| "this system names no folder for settings".to_string())
            .and_then(|file| settings::write(&file, &settings).map_err(|error| error.to_string()));
        match written {
            Ok(()) => *shell.settings.lock().unwrap() = settings,
            Err(error) => tracing::warn!(detail = %error, "shell.window_not_kept"),
        }
    });
}

/// GNOME's text scale, the full window's start (D175): read once a window asks, through the desktop's portal.
#[tauri::command]
pub(crate) async fn text_scale() -> f64 {
    kitokey_shell::zoom::text_scale().await
}

/// From the full window to the small one, at rest or recording (D35). Asynchronous, as is
/// `full_window`: each hides or closes the window that asked, which its own call, run where the
/// windows are, would wait for.
#[tauri::command]
pub(crate) async fn small_window(app: AppHandle) {
    show_small(&app);
}

/// The bar asks to be as tall as what it shows (D90): its row alone, its options opened, a line
/// added; its width the same.
#[tauri::command]
pub(crate) fn bar_fit(window: tauri::WebviewWindow, height: f64) {
    if window.label() == "small" && height.is_finite() {
        // Its size bounded to the one asked: the user does not resize the bar, its content does.
        let size = bar_window(height.clamp(BAR.1, BAR_TALLEST));
        let _ = window.set_min_size(Some(bar_window(BAR.1)));
        let _ = window.set_max_size(Some(bar_window(BAR_TALLEST)));
        let _ = window.set_size(size);
        let _ = window.set_min_size(Some(size));
        let _ = window.set_max_size(Some(size));
        bar_rounded(&window);
    }
}

/// On macOS, the bar a pill by AppKit's public API alone (D230): a web page is drawn through a clear window only by
/// Tauri's `macOSPrivateApi`, which the App Store refuses (Review Guidelines 2.5.1). The window's view is clipped to a
/// rounded rectangle whose radius is half the row's height — the pill, or opened, the card the style draws —, the
/// window clear around it, and the system draws its shadow from that shape, again at each size. Elsewhere, nothing:
/// the window is clear and the style draws the pill.
pub(crate) fn bar_rounded(window: &tauri::WebviewWindow) {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{NSColor, NSWindow};
        let Ok(pointer) = window.ns_window() else {
            return;
        };
        // An address, not a pointer, crosses to the main thread, where AppKit is used.
        let pointer = pointer as usize;
        let _ = window.run_on_main_thread(move || {
            // SAFETY: Tauri's own NSWindow for this window, alive while the window is, used on the main thread.
            let window = unsafe { &*(pointer as *const NSWindow) };
            window.setOpaque(false);
            window.setBackgroundColor(Some(&NSColor::clearColor()));
            if let Some(view) = window.contentView() {
                view.setWantsLayer(true);
                if let Some(layer) = view.layer() {
                    layer.setCornerRadius(BAR.1 / 2.0);
                    layer.setMasksToBounds(true);
                }
            }
            window.setHasShadow(true);
            window.invalidateShadow();
        });
    }
    #[cfg(not(target_os = "macos"))]
    let _ = window;
}

/// The bar's handle, or its row, pressed (D90): the system moves the bar as the pointer goes.
#[tauri::command]
pub(crate) fn bar_drag(window: tauri::WebviewWindow) {
    if window.label() == "small" {
        let _ = window.start_dragging();
    }
}

/// « Masquer la barre » (D90): hidden, a recording going on; it comes back on the user's gesture
/// alone — the tray's « Afficher la barre d’enregistrement » or « Ouvrir Kitokey » —, never by itself.
#[tauri::command]
pub(crate) fn bar_hide(app: AppHandle, window: tauri::WebviewWindow) {
    if window.label() == "small" {
        let _ = window.hide();
        bar_shown(&app, false);
        tracing::info!("shell.bar_hidden");
    }
}

/// From the small window to the full one, on one of its pages when named: a meeting, the
/// list, the settings (D35).
#[tauri::command]
pub(crate) async fn full_window(app: AppHandle, page: Option<String>) {
    match page.filter(|page| page.starts_with("#/")) {
        Some(page) => open_window_at(&app, &page),
        None => show_full(&app),
    }
}

/// Opens the full window on one of its pages, in place of the small one (D35).
pub(crate) fn open_window_at(app: &AppHandle, page: &str) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.eval(format!("location.hash = {}", serde_json::to_string(page).unwrap_or_default()));
        return show_full(app);
    }
    left(app, settings::Window::Full);
    if let Some(small) = app.get_webview_window("small") {
        let _ = small.close();
    }
    build_full(app, page);
}

/// Whether a window of Kitokey is seen: shown and not minimized, as the toolkit says (D44).
pub(crate) fn window_seen(app: &AppHandle) -> bool {
    ["main", "small"]
        .iter()
        .filter_map(|label| app.get_webview_window(label))
        .any(|window| window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false))
}

/// Whether a window of Kitokey has the focus, as the toolkit says: the user is in Kitokey (D92).
pub(crate) fn window_focused(app: &AppHandle) -> bool {
    ["main", "small"]
        .iter()
        .filter_map(|label| app.get_webview_window(label))
        .any(|window| window.is_focused().unwrap_or(false))
}

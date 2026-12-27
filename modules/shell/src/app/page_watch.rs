//! The windows' pages, watched for a report (D268): a page whose process is lost is drawn again, and a window that no
//! longer answers is said once.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use crate::*;
use errors::{
    frozen::{ANSWERS, Quiet},
    page,
};

/// Between two questions to a window.
const ASKED: Duration = Duration::from_secs(10);
/// The windows that are asked, by their label.
const WINDOWS: [&str; 2] = ["main", "small"];
/// How many times each answered, or had nothing to: absent, or not shown.
static ANSWERED: Mutex<[u64; 2]> = Mutex::new([0; 2]);

fn answered(label: &str) {
    if let Some(at) = WINDOWS.iter().position(|window| *window == label) {
        ANSWERED.lock().unwrap_or_else(|poisoned| poisoned.into_inner())[at] += 1;
    }
}

/// A window's page, asked, answers.
#[tauri::command]
pub(crate) fn page_answers(window: tauri::Window) {
    answered(window.label());
}

/// Asks each window shown whether it answers, through the thread they all live on: one held up there answers no more
/// than one whose page is.
pub(crate) fn windows_answer(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let mut quiet: HashMap<&str, Quiet> = WINDOWS.map(|label| (label, Quiet::of(ANSWERS))).into();
        loop {
            let asked = app.clone();
            let _ = app.run_on_main_thread(move || {
                for label in WINDOWS {
                    let shown = asked
                        .get_webview_window(label)
                        .filter(|window| window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false));
                    match shown {
                        Some(window) => {
                            let _ = window.eval("window.__TAURI__?.core.invoke('page_answers').catch(() => {})");
                        }
                        None => answered(label),
                    }
                }
            });
            std::thread::sleep(ASKED);
            let said = *ANSWERED.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            for (label, said) in WINDOWS.into_iter().zip(said) {
                if quiet.get_mut(label).is_some_and(|quiet| quiet.too_long(Instant::now(), said)) {
                    page::frozen();
                }
            }
        }
    });
}

/// WKWebView says its page's process was lost, and no reason (`webViewWebContentProcessDidTerminate`).
#[cfg(target_os = "macos")]
pub(crate) fn page_kept(builder: tauri::Builder<Wry>) -> tauri::Builder<Wry> {
    builder.on_web_content_process_terminate(|page| {
        if page::lost("wkwebview", "") {
            let _ = page.reload();
        }
    })
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn page_kept(builder: tauri::Builder<Wry>) -> tauri::Builder<Wry> {
    builder
}

/// The builder hears it for every window.
#[cfg(target_os = "macos")]
pub(crate) fn page_watched(_window: &tauri::WebviewWindow) {}

#[cfg(target_os = "linux")]
pub(crate) fn page_watched(window: &tauri::WebviewWindow) {
    use webkit2gtk::{WebProcessTerminationReason as Reason, WebViewExt as _};
    let _ = window.with_webview(|page| {
        page.inner().connect_web_process_terminated(|page, reason| {
            let reason = match reason {
                Reason::Crashed => "crashed",
                Reason::ExceededMemoryLimit => "memory",
                Reason::TerminatedByApi => "terminated",
                _ => "other",
            };
            if page::lost("webkitgtk", reason) {
                page.reload();
            }
        });
    });
}

/// WebView2 says each of its processes that fails: the page's own is drawn again by a reload, and a new window takes
/// the place of one whose browser is gone, as its documentation asks. The others start again by themselves.
#[cfg(windows)]
pub(crate) fn page_watched(window: &tauri::WebviewWindow) {
    use ::windows::core::Interface as _;
    use webview2_com::{Microsoft::Web::WebView2::Win32::*, ProcessFailedEventHandler};
    let (app, label) = (window.app_handle().clone(), window.label().to_string());
    let _ = window.with_webview(move |page| {
        let failed = ProcessFailedEventHandler::create(Box::new(move |page, failure| {
            let Some(failure) = failure else { return Ok(()) };
            let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            // SAFETY: WebView2 hands these for the time of the call, on the window's own thread; `kind` is ours.
            unsafe { failure.ProcessFailedKind(&mut kind) }?;
            let browser = kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED;
            if !browser && kind != COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
                return Ok(());
            }
            let mut reason = COREWEBVIEW2_PROCESS_FAILED_REASON_UNEXPECTED;
            if let Ok(failure) = failure.cast::<ICoreWebView2ProcessFailedEventArgs2>() {
                // SAFETY: as above; `reason` is ours.
                unsafe { failure.Reason(&mut reason) }?;
            }
            let reason = match reason {
                COREWEBVIEW2_PROCESS_FAILED_REASON_CRASHED => "crashed",
                COREWEBVIEW2_PROCESS_FAILED_REASON_OUT_OF_MEMORY => "memory",
                COREWEBVIEW2_PROCESS_FAILED_REASON_TERMINATED => "terminated",
                COREWEBVIEW2_PROCESS_FAILED_REASON_LAUNCH_FAILED => "not started",
                _ => "other",
            };
            if !page::lost("webview2", reason) {
                return Ok(());
            }
            if !browser {
                // SAFETY: as above.
                return page.map_or(Ok(()), |page| unsafe { page.Reload() });
            }
            // Not from inside its own event: the window that is gone is closed first.
            let (app, label) = (app.clone(), label.clone());
            std::thread::spawn(move || {
                if let Some(window) = app.get_webview_window(&label) {
                    let _ = window.destroy();
                }
                let again = app.clone();
                let _ = app.run_on_main_thread(move || match label.as_str() {
                    "small" => show_small(&again),
                    _ => build_full(&again, ""),
                });
            });
            Ok(())
        }));
        let mut token = 0;
        // SAFETY: the page is alive, on the window's own thread; it holds the handler as long as it lives.
        let _ = unsafe {
            page.controller()
                .CoreWebView2()
                .and_then(|page| page.add_ProcessFailed(&failed, &mut token))
        };
    });
}

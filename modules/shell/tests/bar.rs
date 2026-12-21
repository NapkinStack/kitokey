//! The recording bar's sizes (D90, the decider's boards of 2026-11-08; D125, his Round 4 of 2026-11-26):
//! 440 CSS px wide, one row of 48, its controls 32, on the 4 px grid.

const STYLE: &str = include_str!("../ui/window.css");
mod shell_sources;

static SHELL: std::sync::LazyLock<String> = std::sync::LazyLock::new(shell_sources::shell);

/// Each rule of the style, its selector and its body, comments aside.
fn rules(style: &str) -> Vec<(String, String)> {
    let mut bare = String::new();
    let mut rest = style;
    while let Some(at) = rest.find("/*") {
        bare.push_str(&rest[..at]);
        rest = rest[at..].split_once("*/").map_or("", |(_, after)| after);
    }
    bare.push_str(rest);
    bare.split('}')
        .filter_map(|rule| rule.rsplit_once('{'))
        .map(|(selector, body)| (selector.trim().to_string(), body.to_string()))
        .collect()
}

fn px(body: &str, name: &str) -> Option<f64> {
    body.split(';')
        .filter_map(|one| one.split_once(':'))
        .rfind(|(key, _)| key.trim() == name)
        .and_then(|(_, value)| value.trim().strip_suffix("px")?.parse::<f64>().ok())
}

/// The bar's controls: its icon buttons; « Enregistrer » and « Arrêter », the design system's icon buttons (D230).
const CONTROLS: [&str; 2] = ["#small .bar-row .icon-button", ".button.icon"];

/// Every property that sizes a box: each one a control's rule sets must say 32 (#742).
const SIZES: [&str; 6] = ["height", "min-height", "max-height", "width", "min-width", "max-width"];

/// Whether a selector reaches one of the bar's controls: under `#small`, its last part a button,
/// an icon button, ● or ■ — the text field's own clear button aside, 24 by design.
fn reaches_a_control(selector: &str) -> bool {
    // Its state aside: `:hover`, `:disabled` size the same control.
    let last = selector.rsplit(' ').next().unwrap_or("").split(':').next().unwrap_or("");
    let mut parts = last.split('.');
    let element = parts.next().unwrap_or("");
    selector.starts_with("#small ")
        && !selector.contains(".next-context")
        && (element == "button" || parts.any(|class| ["icon-button", "record", "stop"].contains(&class)))
}

/// Each of the bar's controls not 32 px square, and its row not 48 px high.
fn off_size(style: &str) -> Vec<String> {
    let all = rules(style);
    let mut off = Vec::new();
    for control in CONTROLS {
        // `.button.icon` takes its height from `.button`.
        let height = |body: &str| {
            px(body, "min-height").or_else(|| all.iter().find(|(one, _)| one == ".button").and_then(|(_, b)| px(b, "min-height")))
        };
        match all.iter().find(|(selector, _)| selector == control) {
            Some((_, body)) if height(body) == Some(32.0) && px(body, "width") == Some(32.0) => {}
            Some((_, body)) => off.push(format!("{control}: {body}")),
            None => off.push(format!("{control}: no rule")),
        }
    }
    // Any rule reaching a control, in any order: a later one wins, and one size beside another too.
    // A rule said off above is said once.
    for (selectors, body) in &all {
        let said = format!("{selectors}: ");
        if !off.iter().any(|one| one.starts_with(&said))
            && selectors.split(',').map(str::trim).any(reaches_a_control)
            && SIZES.iter().any(|size| px(body, size).is_some_and(|set| set != 32.0))
        {
            off.push(format!("{selectors}: {body}"));
        }
    }
    let row = all.iter().find(|(selector, _)| selector == ".recording-bar .bar-row");
    if row.and_then(|(_, body)| px(body, "height")) != Some(48.0) {
        off.push(format!(".recording-bar .bar-row: {row:?}"));
    }
    // Any other control's height the bar sets, on the grid.
    off.extend(
        all.iter()
            .filter(|(selector, _)| selector.starts_with("#small"))
            .filter_map(|(selector, body)| {
                let set = px(body, "min-height")?;
                (set % 4.0 != 0.0).then(|| format!("{selector}: {set}"))
            }),
    );
    off
}

/// A function's body in the shell, its comments removed: what is compiled, not what is said.
fn body(shell: &str, name: &str) -> String {
    // Checked out with CRLF on Windows: the function's end is read on `\n` alone.
    let shell = shell.replace("\r\n", "\n");
    let after = shell.split_once(&format!("fn {name}(")).map_or("", |(_, after)| after);
    let mut text = after.split_once("\n}\n").map_or("", |(body, _)| body).to_string();
    while let Some(at) = text.find("/*") {
        let end = text[at..].find("*/").map_or(text.len(), |end| at + end + 2);
        text.replace_range(at..end, "");
    }
    text.lines()
        .map(|line| line.split_once("//").map_or(line, |(code, _)| code))
        .collect::<Vec<_>>()
        .join("\n")
}

/// What the shell does to the bar's window that is not what D90 drew.
fn shell_off(shell: &str) -> Vec<String> {
    let mut off = Vec::new();
    if !shell.contains("const BAR: (f64, f64) = (440.0, 48.0);") {
        off.push("the bar's window is not made 440 × 48".to_string());
    }
    let small = body(shell, "show_small");
    // Its size the constant's and the room of its shadow (D230), never a number beside it.
    if !small.contains("let size = bar_window(BAR.1);") || !small.contains(".inner_size(size.width, size.height)") {
        off.push("show_small: not made at BAR".to_string());
    }
    // Without the system's title bar (board 8): GNOME counts it inside the size asked.
    if !small.contains(".decorations(false)") || small.contains(".decorations(true)") {
        off.push("show_small: drawn with a title bar".to_string());
    }
    // As tall as it holds, between its row and BAR_TALLEST.
    if !body(shell, "bar_fit").contains("height.clamp(BAR.1, BAR_TALLEST)") {
        off.push("bar_fit: not bounded by its row and BAR_TALLEST".to_string());
    }
    if !body(shell, "bar_drag").contains("window.start_dragging()") {
        off.push("bar_drag: the bar is not moved by its handle".to_string());
    }
    off
}

#[test]
fn the_bar_is_440_by_48_its_controls_32() {
    assert_eq!(shell_off(&SHELL), Vec::<String>::new());
    // The title bar commented or turned on, a width beside BAR, the bar not bounded, not moved:
    // each refused (#742).
    for (old, new) in [
        (".decorations(false)", "// .decorations(false)"),
        (".decorations(false)", ".decorations(true) // was .decorations(false)"),
        (".inner_size(size.width, size.height)", ".inner_size(448.0, size.height)"),
        ("height.clamp(BAR.1, BAR_TALLEST)", "height"),
        ("height.clamp(BAR.1, BAR_TALLEST)", "height.clamp(BAR.1, BAR.1)"),
        ("let _ = window.start_dragging();", "// let _ = window.start_dragging();"),
    ] {
        let mutated = SHELL.replacen(old, new, 1);
        assert_ne!(mutated, *SHELL, "{old}");
        assert_eq!(shell_off(&mutated).len(), 1, "{new}");
    }
    let style = format!("{COMPONENTS}\n{STYLE}");
    assert_eq!(off_size(&style), Vec::<String>::new());
    // A control at 36, a row grown, a height off the grid: each refused.
    for (old, new) in [
        ("min-height: 32px; max-width: 100%;", "min-height: 36px; max-width: 100%;"),
        (".button.icon { width: 32px;", ".button.icon { width: 28px;"),
        (
            "height: 48px; padding: 0 var(--sp-2) 0 var(--sp-4);",
            "height: 52px; padding: 0 var(--sp-2) 0 var(--sp-4);",
        ),
        (
            "#small .bar-row .icon-button { width: 32px; min-height: 32px; }",
            "#small .bar-row .icon-button { width: 36px; min-height: 32px; }",
        ),
    ] {
        let mutated = style.replacen(old, new, 1);
        assert_ne!(mutated, style, "{old}");
        assert_eq!(off_size(&mutated).len(), 1, "{new}");
    }
    assert_eq!(off_size(&format!("{style}\n#small .small-said {{ min-height: 30px; }}")).len(), 1);
    // A later rule growing the bar's buttons, « Arrêter » under the pointer (#742).
    assert_eq!(
        off_size(&format!("{style}\n#small .bar-row button.icon-button {{ min-height: 36px }}")).len(),
        1
    );
    assert_eq!(off_size(&format!("{style}\n#small .stop:hover {{ height: 40px }}")).len(), 1);
}

const MANIFEST: &str = include_str!("../Cargo.toml");
const SETTINGS: &str = include_str!("../src/settings.rs");

/// D231: on Windows and macOS the bar opens where it was left, kept by Tauri's window-state plugin
/// for the small window alone and for its place alone (its size is the bar's own, its visibility
/// the user's); the shell's own keeping (D90's `bar_at`) is gone. GNOME chooses: none on Linux.
#[test]
fn the_bars_place_is_kept_by_the_window_state_plugin() {
    let manifest = MANIFEST.replace("\r\n", "\n");
    let off_linux = manifest
        .split_once("[target.'cfg(not(target_os = \"linux\"))'.dependencies]\n")
        .map_or("", |(_, after)| after.split("\n[").next().unwrap_or(""));
    assert!(off_linux.contains("\ntauri-plugin-window-state = "), "{off_linux}");
    let shell = SHELL.replace("\r\n", "\n").split_whitespace().collect::<String>();
    assert!(
        shell.contains(
            "tauri_plugin_window_state::Builder::new().with_state_flags(StateFlags::POSITION).with_filter(|label|label==\"small\")"
        ),
        "the plugin registered for the small window's place"
    );
    for gone in ["bar_at", "fn on_a_screen(", "fn bar_moved(", "bar_moved:"] {
        assert!(!SHELL.contains(gone), "{gone} left in main.rs");
    }
    assert!(!SETTINGS.contains("bar_at"), "bar_at left in settings.rs");
}

const COMPONENTS: &str = include_str!("../ui/components.css");
const SCRIPT: &str = include_str!("../ui/window.js");
const CONFIG: &str = include_str!("../tauri.conf.json");

/// What a rule of the style gives `name`: the last rule whose selector is `selector`.
fn given(style: &str, selector: &str, name: &str) -> Option<String> {
    rules(style)
        .into_iter()
        .filter(|(one, _)| one == selector)
        .filter_map(|(_, body)| {
            body.split(';')
                .filter_map(|one| one.split_once(':'))
                .rfind(|(key, _)| key.trim() == name)
                .map(|(_, value)| value.trim().to_string())
        })
        .next_back()
}

/// D230: the bar is D218's pill (board 12) — its radius half its 48 px row, an opaque surface and the soft shadow, from
/// the tokens —, a component of the design system; its two actions icon buttons, primary, filled. Its former rules
/// leave the page's style.
#[test]
fn the_bar_is_a_pill_of_the_design_system() {
    assert!(TOKENS_R_XL.contains("--r-xl: 24px"), "half the row: 24 px");
    for (name, wanted) in [
        ("border-radius", "var(--r-xl)"),
        ("background", "var(--color-raised)"),
        ("box-shadow", "var(--e2)"),
    ] {
        assert_eq!(given(COMPONENTS, ".recording-bar", name).as_deref(), Some(wanted), "{name}");
    }
    assert_eq!(given(COMPONENTS, ".recording-bar .bar-row", "height").as_deref(), Some("48px"));
    let script = SCRIPT.replace("\r\n", "\n");
    assert!(
        script.contains("page.classList.add(\"recording-bar\")"),
        "#small drawn as the component"
    );
    for action in [
        "element(\"button\", \"button primary icon record\")",
        "element(\"button\", \"button primary icon stop\")",
    ] {
        assert!(script.contains(action), "{action}");
    }
    for gone in [
        "#small .bar-row",
        "#small .bar-separator",
        "#small .record",
        "#small .stop",
        "#small .stop-square",
    ] {
        assert!(
            rules(STYLE)
                .iter()
                .all(|(selector, _)| !selector.split(',').any(|one| one.trim() == gone)),
            "{gone} left in window.css"
        );
    }
    assert_eq!(
        given(STYLE, ":root body.small-window", "background").as_deref(),
        Some("transparent")
    );
}

const TOKENS_R_XL: &str = include_str!("../ui/tokens.css");

/// D230: around the pill the window is clear where the system lets a web page be drawn so without a private API —
/// Windows, Linux —, its room the shadow's; on macOS, AppKit's public API clips its view to the pill and the system
/// draws the shadow. Tauri's `macOSPrivateApi` is never turned on: Apple's review refuses a private API (App Store
/// Review Guidelines 2.5.1), and Tauri's documentation says so of it.
#[test]
fn the_bar_is_rounded_without_a_private_api() {
    let config = CONFIG.split_whitespace().collect::<String>();
    assert!(!config.contains("macOSPrivateApi"), "tauri.conf.json turns on macOSPrivateApi");
    assert!(
        !MANIFEST.contains("macos-private-api"),
        "Cargo.toml asks for tauri's macos-private-api"
    );
    let small = body(&SHELL, "show_small");
    assert!(
        small.contains(".transparent(true)") && small.contains(".shadow(false)"),
        "clear around the pill off macOS"
    );
    assert!(small.contains("bar_rounded(&window)"), "clipped to the pill on macOS");
    let rounded = body(&SHELL, "bar_rounded");
    for call in [
        "setOpaque(false)",
        "setCornerRadius(",
        "setMasksToBounds(true)",
        "setHasShadow(true)",
        "invalidateShadow()",
    ] {
        assert!(rounded.contains(call), "bar_rounded: {call}");
    }
    assert!(
        body(&SHELL, "bar_fit").contains("bar_rounded(&window)"),
        "its shadow drawn again at each size"
    );
}

//! A cold start never flashes white (D166): the main window is made with `--color-canvas` of the
//! theme in force as its ground, and `index.html` carries that colour inline before any
//! stylesheet. Both are held to `ui/tokens.css`, resolved, so `src/canvas.rs` is never a second
//! source of the colour.

use std::collections::BTreeMap;

use kitokey_shell::{canvas, settings::Appearance};

const TOKENS: &str = include_str!("../ui/tokens.css");
const HTML: &str = include_str!("../ui/index.html");
mod shell_sources;

static SHELL: std::sync::LazyLock<String> = std::sync::LazyLock::new(shell_sources::shell);

fn without_comments(css: &str) -> String {
    let mut bare = String::new();
    let mut rest = css;
    while let Some((before, after)) = rest.split_once("/*") {
        bare.push_str(before);
        rest = after.split_once("*/").map_or("", |(_, tail)| tail);
    }
    bare.push_str(rest);
    bare
}

/// Each rule of a stylesheet, its selector (an enclosing `@media` left out) and its declarations.
fn rules(css: &str) -> Vec<(String, BTreeMap<String, String>)> {
    without_comments(css)
        .split('}')
        .filter_map(|rule| rule.rsplit_once('{'))
        .map(|(selector, body)| {
            let declarations = body
                .split(';')
                .filter_map(|one| one.split_once(':'))
                .map(|(name, value)| (name.trim().to_string(), value.trim().to_string()))
                .collect();
            let selector = selector.rsplit_once('{').map_or(selector, |(_, inner)| inner);
            (selector.trim().to_string(), declarations)
        })
        .collect()
}

/// A variable's value in the rules of `selector` (the last one wins), `var(--…)` followed through
/// `:root`'s, as `#RRGGBB`.
fn resolved(selector: &str, name: &str) -> String {
    let all = rules(TOKENS);
    let find = |selector: &str, name: &str| {
        all.iter()
            .filter(|(s, _)| s == selector)
            .filter_map(|(_, d)| d.get(name).cloned())
            .next_back()
    };
    let mut value = find(selector, name).unwrap_or_else(|| panic!("{selector} sets no {name}"));
    while let Some(inner) = value.strip_prefix("var(").and_then(|v| v.strip_suffix(')')) {
        value = find(":root", inner).unwrap_or_else(|| panic!(":root sets no {inner}"));
    }
    assert!(
        value.starts_with('#') && value.len() == 7,
        "{name} resolves to {value}, not #RRGGBB"
    );
    value.to_uppercase()
}

fn hex((r, g, b): (u8, u8, u8)) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

const DARK_BY_SYSTEM: &str = ":root:not([data-theme=\"light\"])";

#[test]
fn the_window_ground_is_the_canvas_of_tokens_css_in_both_themes() {
    let light = resolved(":root", "--color-canvas");
    let dark = resolved(":root[data-theme=\"dark\"]", "--color-canvas");
    assert_eq!(
        resolved(DARK_BY_SYSTEM, "--color-canvas"),
        dark,
        "the system's dark and Settings' dark differ"
    );
    assert_ne!(light, dark);
    assert_eq!(hex(canvas::canvas(false)), light, "light ground");
    assert_eq!(hex(canvas::canvas(true)), dark, "dark ground");
}

#[test]
fn the_theme_in_force_is_the_one_chosen_or_else_the_systems() {
    for system_dark in [false, true] {
        assert!(!canvas::dark(Appearance::Light, system_dark));
        assert!(canvas::dark(Appearance::Dark, system_dark));
        assert_eq!(canvas::dark(Appearance::System, system_dark), system_dark);
    }
}

#[test]
fn the_ground_is_the_canvas_of_the_theme_in_force() {
    let light = resolved(":root", "--color-canvas");
    let dark = resolved(":root[data-theme=\"dark\"]", "--color-canvas");
    for (appearance, system_dark, expected) in [
        (Appearance::Light, false, &light),
        (Appearance::Light, true, &light),
        (Appearance::Dark, false, &dark),
        (Appearance::Dark, true, &dark),
        (Appearance::System, false, &light),
        (Appearance::System, true, &dark),
    ] {
        assert_eq!(
            &hex(canvas::ground(appearance, system_dark)),
            expected,
            "{appearance:?}, system dark {system_dark}"
        );
    }
}

#[test]
fn the_page_carries_the_canvas_inline_before_any_stylesheet() {
    let head = HTML
        .split_once("<head>")
        .and_then(|(_, rest)| rest.split_once("</head>"))
        .expect("a <head>")
        .0;
    let first_link = head.find("<link").expect("a stylesheet");
    let style = head
        .split_once("<style>")
        .filter(|(before, _)| before.len() < first_link)
        .and_then(|(_, rest)| rest.split_once("</style>"))
        .expect("an inline <style> before the first <link>")
        .0;
    let light = resolved(":root", "--color-canvas");
    let dark = resolved(":root[data-theme=\"dark\"]", "--color-canvas");
    let ground = |selector: &str| {
        rules(style)
            .into_iter()
            .find(|(s, _)| s == selector)
            .and_then(|(_, d)| d.get("background-color").cloned())
            .map(|v| v.to_uppercase())
            .unwrap_or_else(|| panic!("the inline style gives {selector} no background-color"))
    };
    assert_eq!(ground("html"), light);
    assert_eq!(ground("html[data-theme=\"dark\"]"), dark);
    let by_system = "html:not([data-theme=\"light\"])";
    assert_eq!(ground(by_system), dark);
    let compact: String = without_comments(style).split_whitespace().collect();
    assert!(
        compact.contains(&format!("@media(prefers-color-scheme:dark){{{by_system}{{")),
        "{by_system} is not under @media (prefers-color-scheme: dark)"
    );
}

#[test]
fn the_main_window_is_shown_once_its_ground_is_painted() {
    // Checked out with CRLF on Windows: the function's end is read on `\n` alone.
    let shell = SHELL.replace("\r\n", "\n");
    let body = shell
        .split_once("fn build_full(")
        .and_then(|(_, rest)| rest.split_once("\n}\n"))
        .expect("build_full in main.rs")
        .0;
    let mut from = 0;
    for step in [
        ".visible(false)",
        ".build()",
        "canvas::ground(app.state::<Shell>().settings().appearance, system_dark(window.theme()))",
        ".set_background_color(Some(tauri::window::Color(red, green, blue, 255)))",
        ".show()",
    ] {
        let at = body[from..]
            .find(step)
            .unwrap_or_else(|| panic!("build_full: no {step} after what comes before it"));
        from += at + step.len();
    }
}

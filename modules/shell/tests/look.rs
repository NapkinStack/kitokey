//! D69: the page draws its icons, and each theme's text reads on what it is written on, from the files.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use oxc_allocator::Allocator;
use oxc_ast::ast::{AssignmentExpression, AssignmentTarget, CallExpression, Expression, StringLiteral, TemplateElement};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::SourceType;

const PAGE: &str = include_str!("../ui/window.js");
/// The style as the page loads it: the tokens, then the window's rules (D120).
const STYLE: &str = concat!(
    include_str!("../ui/tokens.css"),
    "\n",
    include_str!("../ui/window.css"),
    "\n",
    include_str!("../ui/components.css")
);
/// D120: the design system's components, which read its roles and scales alone.
const COMPONENTS: &str = include_str!("../ui/components.css");
const HTML: &str = include_str!("../ui/index.html");
/// The glyphs a font would draw as an icon (UX review §8), and the back arrow beside them; the
/// sidebar's fold arrows and a line's pencil, Lucide's since D89.
const GLYPHS: [char; 10] = ['›', '‹', '⤢', '✓', '✔', '→', '×', '⇤', '⇥', '✎'];
/// The same, written otherwise.
const ESCAPES: [&str; 12] = [
    "\\203A", "\\2039", "\\2922", "\\2713", "\\2714", "\\2192", "\\D7", "&times;", "&rarr;", "&rsaquo;", "&lsaquo;", "&#",
];

#[derive(Default)]
struct Texts(Vec<String>);

impl<'a> Visit<'a> for Texts {
    fn visit_string_literal(&mut self, literal: &StringLiteral<'a>) {
        self.0.push(literal.value.as_str().unwrap_or_default().to_string());
    }

    fn visit_template_element(&mut self, element: &TemplateElement<'a>) {
        self.0.push(element.value.raw.as_str().to_string());
    }
}

/// What the page sets as a style's value: `x.style.borderColor = …`, `x.style.cssText = …`,
/// `x.style.setProperty(name, …)` — its texts, where a word is a value and not a class (#739).
#[derive(Default)]
struct StyleValues(Vec<String>);

/// A text written in the code as it is: a string, or a template's parts joined.
fn written(expression: &Expression) -> Option<String> {
    match expression {
        Expression::StringLiteral(literal) => Some(literal.value.as_str().unwrap_or_default().to_string()),
        Expression::TemplateLiteral(template) => Some(
            template
                .quasis
                .iter()
                .map(|part| part.value.raw.as_str())
                .collect::<Vec<_>>()
                .join(" "),
        ),
        _ => None,
    }
}

/// Whether an expression is some element's `.style`.
fn a_style(expression: &Expression) -> bool {
    matches!(expression, Expression::StaticMemberExpression(member) if member.property.name == "style")
}

impl<'a> Visit<'a> for StyleValues {
    fn visit_assignment_expression(&mut self, assigned: &AssignmentExpression<'a>) {
        if let AssignmentTarget::StaticMemberExpression(member) = &assigned.left
            && a_style(&member.object)
            && let Some(text) = written(&assigned.right)
        {
            // A property set alone gives its value; `cssText` gives its declarations.
            self.0.push(if member.property.name == "cssText" {
                text
            } else {
                format!("{}: {text}", member.property.name)
            });
        }
        walk::walk_assignment_expression(self, assigned);
    }

    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        if let Expression::StaticMemberExpression(member) = &call.callee
            && member.property.name == "setProperty"
            && a_style(&member.object)
            && let Some(text) = call.arguments.get(1).and_then(|value| value.as_expression()).and_then(written)
        {
            let name = call
                .arguments
                .first()
                .and_then(|name| name.as_expression())
                .and_then(written)
                .unwrap_or_default();
            self.0.push(format!("{name}: {text}"));
        }
        walk::walk_call_expression(self, call);
    }
}

fn without_css_comments(mut css: &str) -> String {
    let mut kept = String::new();
    while let Some((before, rest)) = css.split_once("/*") {
        kept.push_str(before);
        css = rest.split_once("*/").map_or("", |(_, after)| after);
    }
    kept + css
}

fn glyphs_in_page(page: &str) -> Vec<String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, page, SourceType::mjs()).parse();
    assert!(parsed.diagnostics.is_empty(), "the page does not parse");
    let mut texts = Texts::default();
    texts.visit_program(&parsed.program);
    texts.0.into_iter().filter(|text| text.contains(GLYPHS)).collect()
}

#[test]
fn no_glyph_stands_for_an_icon_in_the_page() {
    assert_eq!(glyphs_in_page(PAGE), Vec::<String>::new());
    let style = without_css_comments(STYLE);
    assert!(!style.contains(GLYPHS), "a glyph in the style");
    assert!(!HTML.contains(GLYPHS), "a glyph in the page's frame");
    for escape in ESCAPES {
        assert!(!style.to_uppercase().contains(&escape.to_uppercase()), "{escape} in the style");
        assert!(!HTML.contains(escape), "{escape} in the page's frame");
    }
    assert_eq!(
        glyphs_in_page(r#"const a = `✓ ${b}`; const c = "→"; const d = `✓`; // ✓ in a comment"#).len(),
        3
    );
}

#[test]
fn nothing_is_fetched_for_an_icon() {
    // One `url(` alone: a face of the package's own (D120), in its `@font-face`, a file beside the page — the
    // policy, `default-src 'self'`, lets that one through; an icon fetched would be another (D69).
    for (selector, body) in rules(STYLE) {
        for fetched in body.split("url(").skip(1) {
            let file = fetched.split(')').next().unwrap_or_default().trim_matches(['"', '\'', ' ']);
            assert!(
                selector == "@font-face" && !file.contains([':', '/']) && file.ends_with(".woff2"),
                "{selector} fetches {file}"
            );
            assert!(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui").join(file).is_file(),
                "{file} is not in ui/"
            );
        }
    }
    assert!(!HTML.contains("src=\"http") && !HTML.contains("href=\"http"));
    assert!(include_str!("../ui/LUCIDE-LICENSE").contains("ISC License"));
}

/// The one rule whose opacity stays: a line's pencil, no text, faint until its line is hovered or
/// focused (D62), each state then at full strength.
const FADED_ON_PURPOSE: &str = ".lines .edit";

type Rgb = [f64; 3];

fn hex(text: &str) -> Rgb {
    let digit = |at: usize| f64::from(u8::from_str_radix(&text[at..at + 2], 16).unwrap());
    [digit(1), digit(3), digit(5)]
}

/// The tokens one rule declares, in its order.
fn tokens(block: &str) -> Vec<(String, String)> {
    block
        .split(';')
        .filter_map(|one| one.split_once(':'))
        .filter(|(name, _)| name.trim().starts_with("--"))
        .map(|(name, value)| (name.trim().to_string(), value.trim().to_string()))
        .collect()
}

/// Each theme's tokens, read from the style (D120): the light ones on `:root`, the dark ones laid over them
/// under `prefers-color-scheme: dark`; a primitive's `#RRGGBB`, a role's or an alias's `var(--…)`. A colour
/// token this test cannot read is refused, or it would say nothing of all that use it.
fn themes(style: &str) -> [BTreeMap<String, Rgb>; 2] {
    let all = rules(style);
    let light: Vec<(String, String)> = all
        .iter()
        .filter(|(selector, _)| selector == ":root")
        .flat_map(|(_, body)| tokens(body))
        .collect();
    let dark: Vec<(String, String)> = all
        .iter()
        .filter(|(selector, _)| {
            selector.contains("prefers-color-scheme: dark") && selector.ends_with(":root")
                || selector.starts_with("@media (prefers-color-scheme: dark)") && selector.ends_with(":root:not([data-theme=\"light\"])")
        })
        .flat_map(|(_, body)| tokens(body))
        .collect();
    [light.clone(), [light, dark].concat()].map(|declared| {
        let written: BTreeMap<String, String> = declared.into_iter().collect();
        let mut theme = BTreeMap::new();
        // An alias may name a token written after it: read until nothing more resolves.
        loop {
            let before = theme.len();
            for (name, text) in &written {
                if let Some(colour) = value(text, &theme) {
                    theme.insert(name.clone(), colour);
                }
            }
            if theme.len() == before {
                break;
            }
        }
        for (name, text) in &written {
            let a_colour = text.starts_with('#') || text.starts_with("var(");
            assert!(!a_colour || theme.contains_key(name), "{name}: {text} cannot be read");
        }
        theme
    })
}

/// A value of the style in a theme: `#RRGGBB`, a token, or `color-mix` of two as the style writes it.
fn value(text: &str, theme: &BTreeMap<String, Rgb>) -> Option<Rgb> {
    let text = text.trim().trim_end_matches("!important").trim();
    if text.len() == 7 && text.starts_with('#') {
        return Some(hex(text));
    }
    if let Some(name) = text.strip_prefix("var(").and_then(|rest| rest.strip_suffix(')')) {
        return theme.get(name).copied();
    }
    let mix = text.strip_prefix("color-mix(in srgb,")?.strip_suffix(')')?;
    let (first, second) = mix.split_once(',')?;
    let (first, share) = first.trim().rsplit_once(' ')?;
    let share = share.strip_suffix('%')?.parse::<f64>().ok()? / 100.0;
    let (a, b) = (value(first, theme)?, value(second, theme)?);
    Some([0, 1, 2].map(|at| a[at] * share + b[at] * (1.0 - share)))
}

fn luminance(colour: Rgb) -> f64 {
    let [r, g, b] = colour.map(|channel| {
        let c = channel / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Each rule's text on its background; a rule naming no background is read on the three the window
/// is built of. 4.5:1; 3:1 from 24 px. What it cannot read in a rule that names a text's colour is
/// reported too, never passed over. `inherit` and `currentColor` name none, `transparent` and `none`
/// no background. A background alone says nothing of the text inherited over it: a bar holds none.
fn too_faint(style: &str) -> Vec<String> {
    let style = without_css_comments(style);
    let mut faint = Vec::new();
    for (index, theme) in themes(&style).iter().enumerate() {
        for rule in style.split('}') {
            let Some((selector, body)) = rule.rsplit_once('{') else { continue };
            let selector = selector.trim();
            // The last one is what holds.
            let property = |name: &str| {
                body.split(';')
                    .filter_map(|one| one.split_once(':'))
                    .rfind(|(key, _)| key.trim() == name)
                    .map(|(_, found)| found.trim().to_string())
            };
            let colour = property("-webkit-text-fill-color").or_else(|| property("color"));
            let Some(colour) = colour else { continue };
            if ["inherit", "currentColor", "transparent"].contains(&colour.as_str()) {
                continue;
            }
            let Some(colour) = value(&colour, theme) else {
                faint.push(format!("{selector}: its colour {colour} cannot be read"));
                continue;
            };
            if selector != FADED_ON_PURPOSE
                && property("opacity").is_some_and(|opacity| opacity.parse::<f64>().is_ok_and(|opacity| opacity < 1.0))
            {
                faint.push(format!("{selector}: text with an opacity cannot be read"));
                continue;
            }
            let large = property("font-size")
                .and_then(|size| size.strip_suffix("px").and_then(|px| px.parse::<f64>().ok()))
                .is_some_and(|px| px >= 24.0);
            let need = if large { 3.0 } else { 4.5 };
            let ground = property("background-color")
                .or_else(|| property("background"))
                .filter(|text| !["transparent", "none", "inherit"].contains(&text.as_str()));
            let grounds: Vec<Rgb> = match ground {
                Some(own) => match value(own.split_whitespace().next().unwrap_or_default(), theme).or_else(|| value(&own, theme)) {
                    Some(own) => vec![own],
                    None => {
                        faint.push(format!("{selector}: its background {own} cannot be read"));
                        continue;
                    }
                },
                None => ["--ground", "--surface", "--raised"].map(|name| theme[name]).to_vec(),
            };
            for ground in grounds {
                let ratio = contrast(colour, ground);
                if ratio < need {
                    faint.push(format!("theme {index}, {selector}: {ratio:.2}"));
                }
            }
        }
    }
    faint
}

#[test]
fn each_themes_text_reaches_aa_on_what_it_is_written_on() {
    assert_eq!(too_faint(STYLE), Vec::<String>::new());
}

#[test]
fn a_pair_below_aa_is_refused() {
    let style = ":root { --ground: #FFFFFF; --surface: #FFFFFF; --raised: #FFFFFF; --ink: #000000; --pale: #BBBBBB; }\n\
                 @media (prefers-color-scheme: dark) { :root { --ground: #000000; --surface: #000000; --raised: #000000; --ink: #FFFFFF; --pale: #444444; } }\n\
                 .good { color: var(--ink); }\n.bad { color: var(--pale); }\n.big { color: var(--pale); font-size: 30px; }";
    let faint = too_faint(style);
    assert!(faint.iter().any(|line| line.contains(".bad")), "{faint:?}");
    assert!(!faint.iter().any(|line| line.contains(".good")), "{faint:?}");
    assert!((contrast([0.0; 3], [255.0; 3]) - 21.0).abs() < 0.01);
    let unread = ":root { --ground: #FFFFFF; --surface: #FFFFFF; --raised: #FFFFFF; --ink: #000000; }\n\
                  @media (prefers-color-scheme: dark) { :root { --ground: #000000; --surface: #000000; --raised: #000000; --ink: #FFFFFF; } }\n\
                  .a { color: rgb(1, 2, 3); }\n.b { color: var(--ink); background: linear-gradient(red, blue); }\n.c { color: var(--ink); opacity: 0.2; }\n\
                  .d { color: var(--ink); -webkit-text-fill-color: #888888; background-color: #888888; }\n.e { color: var(--ink); color: #FEFEFE; background: #FFFFFF; }";
    let refused = too_faint(unread);
    for selector in [".a", ".b", ".c", ".d", ".e"] {
        assert!(refused.iter().any(|line| line.contains(selector)), "{selector}: {refused:?}");
    }
}

#[test]
fn what_moves_moves_shortly_and_not_for_who_asked_it_not_to() {
    let style = without_css_comments(STYLE);
    for selector in [".small-rest, .small-live {", ".turned {"] {
        let rule = style
            .split(selector)
            .skip(1)
            .map(|part| part.split('}').next().unwrap())
            .find(|rule| rule.contains("animation"))
            .unwrap_or_else(|| panic!("{selector}"));
        let animation = rule
            .trim()
            .strip_prefix("animation:")
            .unwrap_or_else(|| panic!("{selector}: {rule}"))
            .trim()
            .trim_end_matches(';');
        // One name, one length, one ease: nothing repeating, nothing waiting. Its length a duration of the scale (D156).
        let parts: Vec<&str> = animation.split_whitespace().collect();
        assert_eq!(parts.len(), 3, "{selector}: {animation}");
        let token = parts[1]
            .strip_prefix("var(")
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or_else(|| panic!("{selector}: {animation}"));
        let ms: u32 = tokens(&style)
            .into_iter()
            .rfind(|(name, _)| name == token)
            .and_then(|(_, value)| value.strip_suffix("ms").and_then(|ms| ms.parse().ok()))
            .unwrap_or_else(|| panic!("{selector}: {token}"));
        assert!(ms <= 200, "{selector} {ms} ms");
    }
    assert!(style.contains("prefers-reduced-motion: reduce) { .small-rest, .small-live, .turned { animation: none; } }"));
}

/// D156 (design audit F6): the window's style outside its `@keyframes`, which say what moves and not for how long.
fn without_keyframes(style: &str) -> String {
    let mut kept = String::new();
    let mut rest = style;
    while let Some(at) = rest.find("@keyframes") {
        kept.push_str(&rest[..at]);
        let mut depth = 0;
        let mut end = rest.len();
        for (i, c) in rest[at..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = at + i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        rest = &rest[end..];
    }
    kept + rest
}

/// A value with each `var(…)` it reads taken out: what is left is written in the rule itself.
fn without_vars(value: &str) -> String {
    let mut bare = value.to_string();
    while let Some(at) = bare.find("var(") {
        let end = bare[at..].find(')').map_or(bare.len(), |end| at + end + 1);
        bare.replace_range(at..end, " ");
    }
    bare
}

const MOTION: [&str; 8] = [
    "transition",
    "transition-duration",
    "transition-delay",
    "transition-timing-function",
    "animation",
    "animation-duration",
    "animation-delay",
    "animation-timing-function",
];
const EASINGS: [&str; 9] = [
    "ease",
    "ease-in",
    "ease-out",
    "ease-in-out",
    "linear",
    "step-start",
    "step-end",
    "cubic-bezier",
    "steps",
];

/// D156: a duration or an easing written in a rule rather than read from the scale (`--d-*`, `--ease-*`), and a
/// radius that is not one of `--r-*` (0, no radius, is none).
fn off_the_motion_and_radius_scales(style: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (selector, body) in rules(&without_keyframes(&without_css_comments(style))) {
        for (property, value) in body.split(';').filter_map(|one| one.split_once(':')) {
            let property = property.trim();
            let bare = without_vars(&value.trim().to_lowercase());
            let words = bare
                .split(|c: char| c.is_whitespace() || ",()/".contains(c))
                .filter(|w| !w.is_empty());
            if MOTION.contains(&property) {
                for word in words {
                    let number = word.trim_end_matches("ms").trim_end_matches('s');
                    if (number != word && number.parse::<f64>().is_ok()) || EASINGS.contains(&word) {
                        found.push(format!("{selector}: {property}: {word}"));
                    }
                }
            } else if property.starts_with("border") && property.ends_with("radius") {
                for word in words.filter(|word| *word != "0") {
                    found.push(format!("{selector}: {property}: {word}"));
                }
            }
        }
    }
    found
}

/// D156: a control whose ground answers the pointer and that has no `--d-instant` transition of that ground, on its
/// own rule or on its last class's (`.step .open` moves as `.open` does).
fn hovered_at_once(style: &str) -> Vec<String> {
    let style = without_css_comments(style);
    let mut found = Vec::new();
    for (selectors, body) in rules(&style) {
        let grounds = body
            .split(';')
            .filter_map(|one| one.split_once(':'))
            .any(|(key, _)| ["background", "background-color"].contains(&key.trim()));
        if !grounds {
            continue;
        }
        for one in selectors.split(',').map(str::trim).filter(|one| one.ends_with(":hover")) {
            let base = one.trim_end_matches(":hover");
            let last = base.rsplit(' ').next().unwrap_or(base);
            let moves = [base, last]
                .iter()
                .filter_map(|selector| declared(&style, selector, "transition"))
                .any(|value| value.contains("background-color var(--d-instant)") || value.contains("background var(--d-instant)"));
            if !moves {
                found.push(base.to_string());
            }
        }
    }
    found
}

#[test]
fn motion_and_radii_come_from_the_scales() {
    let found = off_the_motion_and_radius_scales(OUTSIDE);
    assert!(found.is_empty(), "{} values off the scales: {found:#?}", found.len());
    let hovered = hovered_at_once(OUTSIDE);
    assert!(
        hovered.is_empty(),
        "grounds that answer the pointer with no --d-instant transition: {hovered:#?}"
    );
    let style = without_css_comments(OUTSIDE).split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        style.contains("@media (prefers-reduced-motion: reduce) { *, *::before, *::after { animation: none !important; transition: none !important; } }"),
        "less motion stops them all"
    );
}

#[test]
fn a_value_off_the_scales_is_found() {
    let style = ".a { transition: opacity 120ms ease, transform var(--d-fast) var(--ease-out); border-radius: 10px var(--r-sm); }\n\
                 .b { animation: beat var(--d-loop) var(--ease-in-out) infinite; border-radius: 0; border-top-left-radius: var(--r-md); }\n\
                 @keyframes beat { from { opacity: 0; transition: none 1s; } }\n\
                 .c { animation: x 1.2s; transition: background-color var(--d-instant) var(--ease-out); }\n\
                 .c:hover, .d:hover { background: red; }\n.e .c:hover { background-color: red; }";
    let found = off_the_motion_and_radius_scales(style);
    assert_eq!(
        found,
        [
            ".a: transition: 120ms",
            ".a: transition: ease",
            ".a: border-radius: 10px",
            ".c: animation: 1.2s"
        ],
        "{found:?}"
    );
    assert_eq!(hovered_at_once(style), [".d"]);
}

/// Each pair of colours the theme uses (D89's first round of drawings, *Contrast, both themes*), read
/// from the file in both themes: text 4.5:1 (WCAG 2.2, 1.4.3), a control's edge or a meter 3:1 (1.4.11).
/// `--line` is no pair: it divides, and borders no control (the test below).
const PAIRS: [(&str, &str, f64); 28] = [
    ("var(--ink)", "var(--ground)", 4.5),
    ("var(--ink)", "var(--surface)", 4.5),
    ("var(--ink)", "var(--raised)", 4.5),
    ("var(--soft)", "var(--ground)", 4.5),
    ("var(--soft)", "var(--surface)", 4.5),
    ("var(--soft)", "var(--raised)", 4.5),
    ("var(--ink)", SELECTED, 4.5),
    // A secondary hovered, pressed (#1094): its words still read.
    ("var(--ink)", "var(--hover)", 4.5),
    ("var(--ink)", "var(--pressed)", 4.5),
    ("var(--soft)", SELECTED, 4.5),
    ("var(--accent)", "var(--surface)", 4.5),
    ("var(--accent)", "var(--ground)", 4.5),
    ("var(--accent)", SELECTED, 4.5),
    // The primary's words, on the accent; Arrêter's, on the red.
    ("var(--surface)", "var(--accent)", 4.5),
    ("var(--surface)", "var(--red)", 4.5),
    ("var(--red)", "var(--surface)", 4.5),
    ("var(--ok)", "var(--surface)", 4.5),
    ("var(--accent)", "var(--raised)", 3.0),
    ("var(--ok)", "var(--raised)", 3.0),
    ("var(--edge)", "var(--surface)", 3.0),
    ("var(--edge)", "var(--ground)", 3.0),
    ("var(--edge)", "var(--raised)", 3.0),
    // The mark, in the accent, while recording its dot red.
    ("var(--accent)", "var(--surface)", 3.0),
    ("var(--red)", "var(--raised)", 3.0),
    // The word a search found (#1078): its mark seen where it is, on a row selected too (WCAG 2.2 1.4.11,
    // lina, #1093) — by its edge, the ink's underline in light under a pale yellow, the amber itself in dark —,
    // and its words read on it.
    ("var(--mark-edge)", SELECTED, 3.0),
    ("var(--mark-edge)", "var(--surface)", 3.0),
    ("var(--mark-ink)", "var(--mark)", 4.5),
    // A level's bars, each side's in its colour, on the page's ground as on the surface (#1179, 1.4.11).
    ("var(--ok)", "var(--ground)", 3.0),
];
/// The selected row's ground, as the sidebar mixes it.
const SELECTED: &str = "color-mix(in srgb, var(--accent) 13%, var(--surface))";

fn below_their_threshold(style: &str) -> Vec<String> {
    let style = without_css_comments(style);
    let mut below = Vec::new();
    for (index, theme) in themes(&style).iter().enumerate() {
        for (front, ground, need) in PAIRS {
            let (Some(a), Some(b)) = (value(front, theme), value(ground, theme)) else {
                below.push(format!("theme {index}: {front} on {ground} cannot be read"));
                continue;
            };
            let ratio = contrast(a, b);
            if ratio < need {
                below.push(format!("theme {index}: {front} on {ground} {ratio:.2} < {need}"));
            }
        }
    }
    below
}

#[test]
fn each_pair_of_the_theme_reaches_its_threshold_in_both_themes() {
    assert!(STYLE.contains(SELECTED), "the selected row is mixed otherwise: say so here");
    assert_eq!(below_their_threshold(STYLE), Vec::<String>::new());
    // An edge as faint as a divider is refused, in the dark theme as in the light one.
    let faint = STYLE.replacen("--edge: var(--gray-500)", "--edge: var(--gray-800)", 1);
    assert!(
        below_their_threshold(&faint)
            .iter()
            .any(|line| line.starts_with("theme 1: var(--edge)")),
        "a faint edge passed"
    );
}

/// A level meter (#1179, « B · Trace »): its bars rounded, each never less than a dot, drawn at each reading with no
/// transition, the newest at the right and the oldest cut at the left; the bar's trace 14 px high, the page's 24,
/// the panel's 28; each side's bars in its colour, on no tinted track. Less motion: the global rule, and the page
/// draws a held level (tests/meter.rs).
#[test]
fn a_meter_is_a_trace_of_rounded_bars_in_the_style() {
    // A Windows checkout ends its lines with CRLF (#1042): read as LF.
    let style = without_css_comments(STYLE).replace("\r\n", "\n");
    let rule = |selector: &str| {
        style
            .split(selector)
            .nth(1)
            .and_then(|part| part.split('}').next())
            .unwrap_or_else(|| panic!("no {selector}"))
            .to_string()
    };
    let trace = rule("\n.trace {");
    assert!(
        trace.contains("justify-content: flex-end") && trace.contains("overflow: hidden"),
        "{trace}"
    );
    let bar = rule("\n.trace > i {");
    assert!(
        bar.contains("min-height: 4px") && bar.contains("border-radius") && !bar.contains("transition"),
        "{bar}"
    );
    for (track, height) in [
        ("#small .meter .track {", 14),
        (".page-meter > .page-level {", 24),
        (".check-track {", 28),
    ] {
        assert!(rule(track).contains(&format!("height: {height}px")), "{track}{}", rule(track));
    }
    assert!(
        style.contains(
            "#level-others > i, .page-level.others > i, .check-source.far .check-track > i { background: var(--color-voice-others); }"
        ),
        "the meeting's bars are « Les autres »'s colour (D228): say so here"
    );
    // The soft bar is gone, with its fill, its tick and its easing.
    for gone in ["\n.peak {", "\n.falling {", ".check-fill", "color-mix(in srgb, var(--accent) 14%"] {
        assert!(!style.contains(gone), "{gone}");
    }
    assert!(style.contains(
        "prefers-reduced-motion: reduce) {\n  *, *::before, *::after { animation: none !important; transition: none !important; }"
    ));
}

#[test]
fn the_search_mark_draws_its_edge() {
    // The edge is what a selected row sees of the mark (#1093): the rule that draws the mark draws it.
    let drawn = rules(STYLE)
        .into_iter()
        .any(|(selector, body)| selector.trim() == "mark" && body.contains("var(--mark-edge)"));
    assert!(drawn, "the mark's rule does not draw var(--mark-edge)");
}

/// Each rule of the style, its selector and its body, comments aside.
fn rules(style: &str) -> Vec<(String, String)> {
    without_css_comments(style)
        .split('}')
        .filter_map(|rule| rule.rsplit_once('{'))
        .map(|(selector, body)| (selector.trim().to_string(), body.to_string()))
        .collect()
}

/// What draws a recording, the one use of the red (D89): the header's button and the name's dot while it
/// records, a row's live chip, the bar's handle's dot while it records (D90); the bar's actions are the accent's since
/// D230.
const RECORDING: [&str; 4] = [
    ".brand.live #name-dot",
    ".chip.live",
    ".act #record.live",
    "#small .handle.live .dot",
];

/// CSS Color 4's named colours, its table of 148 (https://www.w3.org/TR/css-color-4/#named-colors):
/// a colour written by its name is a value as `#RRGGBB` is, `crimson` a red as `red` is.
const NAMED_COLOURS: &str = "\
aliceblue antiquewhite aqua aquamarine azure beige bisque black blanchedalmond blue blueviolet brown burlywood \
cadetblue chartreuse chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan darkgoldenrod \
darkgray darkgreen darkgrey darkkhaki darkmagenta darkolivegreen darkorange darkorchid darkred darksalmon \
darkseagreen darkslateblue darkslategray darkslategrey darkturquoise darkviolet deeppink deepskyblue dimgray \
dimgrey dodgerblue firebrick floralwhite forestgreen fuchsia gainsboro ghostwhite gold goldenrod gray green \
greenyellow grey honeydew hotpink indianred indigo ivory khaki lavender lavenderblush lawngreen lemonchiffon \
lightblue lightcoral lightcyan lightgoldenrodyellow lightgray lightgreen lightgrey lightpink lightsalmon \
lightseagreen lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime limegreen linen \
magenta maroon mediumaquamarine mediumblue mediumorchid mediumpurple mediumseagreen mediumslateblue \
mediumspringgreen mediumturquoise mediumvioletred midnightblue mintcream mistyrose moccasin navajowhite navy \
oldlace olive olivedrab orange orangered orchid palegoldenrod palegreen paleturquoise palevioletred papayawhip \
peachpuff peru pink plum powderblue purple rebeccapurple red rosybrown royalblue saddlebrown salmon sandybrown \
seagreen seashell sienna silver skyblue slateblue slategray slategrey snow springgreen steelblue tan teal \
thistle tomato turquoise violet wheat white whitesmoke yellow yellowgreen";

/// CSS Color 4's system colours (https://www.w3.org/TR/css-color-4/#css-system-colors): the system's
/// palette, not the theme's — a value as a name is (#739).
const SYSTEM_COLOURS: [&str; 19] = [
    "accentcolor",
    "accentcolortext",
    "activetext",
    "buttonborder",
    "buttonface",
    "buttontext",
    "canvas",
    "canvastext",
    "field",
    "fieldtext",
    "graytext",
    "highlight",
    "highlighttext",
    "linktext",
    "mark",
    "marktext",
    "selecteditem",
    "selecteditemtext",
    "visitedtext",
];

/// CSS Color 4's functions that write a colour by value; `color-mix` mixes what it is given, tokens here.
const COLOUR_FUNCTIONS: [&str; 10] = [
    "rgb(", "rgba(", "hsl(", "hsla(", "hwb(", "lab(", "lch(", "oklab(", "oklch(", "color(",
];

/// CSS Color 4's deprecated system colours (§6.2), which browsers still draw: a value as the others.
/// Some are words a rule says otherwise (`background`, `menu`): read in a value alone.
const DEPRECATED_SYSTEM_COLOURS: [&str; 23] = [
    "activeborder",
    "activecaption",
    "appworkspace",
    "background",
    "buttonhighlight",
    "buttonshadow",
    "captiontext",
    "inactiveborder",
    "inactivecaption",
    "inactivecaptiontext",
    "infobackground",
    "infotext",
    "menu",
    "menutext",
    "scrollbar",
    "threeddarkshadow",
    "threedface",
    "threedhighlight",
    "threedlightshadow",
    "threedshadow",
    "window",
    "windowframe",
    "windowtext",
];

/// The properties whose value names other properties, never a colour: `transition: background 0.2s`.
const NAMING_PROPERTIES: [&str; 3] = ["transition", "transition-property", "will-change"];

/// Whether a value names one of the system's colours, current or deprecated, as a word of its own.
fn names_a_system_colour(value: &str) -> bool {
    value
        .to_lowercase()
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .any(|word| SYSTEM_COLOURS.contains(&word) || DEPRECATED_SYSTEM_COLOURS.contains(&word))
}

/// Whether a rule's declarations — or a text the page sets, `border-color: Highlight` or `Highlight`
/// alone — give a system colour as a value: never in a property's name, nor where a value names
/// properties (#739).
fn sets_a_system_colour(declarations: &str) -> bool {
    declarations.split(';').any(|one| match one.split_once(':') {
        Some((key, value)) => !NAMING_PROPERTIES.contains(&key.trim().to_lowercase().as_str()) && names_a_system_colour(value),
        None => {
            let word = one.trim().to_lowercase();
            SYSTEM_COLOURS.contains(&word.as_str()) || DEPRECATED_SYSTEM_COLOURS.contains(&word.as_str())
        }
    })
}

/// Whether a text writes a colour by one of CSS Color 4's functions: `color(` alone, never `color-mix(`.
fn writes_a_colour(text: &str) -> bool {
    let lower = text.to_lowercase();
    COLOUR_FUNCTIONS.iter().any(|f| {
        lower
            .match_indices(f)
            .any(|(at, _)| !lower[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '-'))
    })
}

/// Whether a text names a colour among its words, a word keeping its hyphens: `white-space` names none.
fn names_a_colour(text: &str) -> bool {
    static NAMED: LazyLock<BTreeSet<&str>> = LazyLock::new(|| NAMED_COLOURS.split_whitespace().collect());
    text.to_lowercase()
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .any(|word| NAMED.contains(word))
}

/// The rules that are no recording's and still draw red: by the token, by its value written out, by
/// a colour's name — any of CSS Color 4's — or function. Outside the theme's tokens, a colour is a
/// token: a value written in a rule — `#C2352D` on a border — is refused whatever it is, but a shadow's black.
fn red_outside_a_recording(style: &str) -> Vec<String> {
    rules(style)
        .into_iter()
        // The tokens' own blocks name the red; they draw nothing.
        .filter(|(selector, _)| {
            !(selector.ends_with(":root")
                || selector.ends_with(":root:not([data-theme=\"light\"])")
                || selector.ends_with(":root[data-theme=\"dark\"]"))
                && !RECORDING.contains(&selector.as_str())
        })
        .filter(|(selector, body)| {
            let body = body.to_lowercase();
            // Under forced colours the system's palette is the only one there is (CSS Color Adjust 1 §3): its colours
            // are named there, by the system and for it (D179).
            let forced = selector.starts_with("@media (forced-colors: active)");
            let literal = names_a_colour(&body)
                || !forced && sets_a_system_colour(&body)
                || body.split(|c: char| !(c.is_ascii_alphanumeric() || c == '#')).any(|word| {
                    word.starts_with('#') && [4, 5, 7, 9].contains(&word.len()) && word[1..].chars().all(|c| c.is_ascii_hexdigit())
                });
            // Each function's arguments, but a shadow's black.
            let function = writes_a_colour(&body)
                && COLOUR_FUNCTIONS.iter().any(|f| {
                    body.replace(f, "\u{0}")
                        .split('\u{0}')
                        .skip(1)
                        .any(|args| !args.trim_start().starts_with("0 0 0"))
                });
            body.contains("var(--red)") || literal || function
        })
        .map(|(selector, _)| selector)
        .collect()
}

/// A colour the page would set by value, or the red token it would name: the page draws a state by a
/// class, never by a colour (D89).
fn colours_in_page(page: &str) -> Vec<String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, page, SourceType::mjs()).parse();
    assert!(parsed.diagnostics.is_empty(), "the page does not parse");
    let mut texts = Texts::default();
    texts.visit_program(&parsed.program);
    texts
        .0
        .into_iter()
        .filter(|text| {
            let lower = text.to_lowercase();
            let hex = lower
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '#'))
                .any(|word| word.starts_with('#') && [4, 7, 9].contains(&word.len()) && word[1..].chars().all(|c| c.is_ascii_hexdigit()));
            hex || names_a_colour(&lower) || lower.contains("--red") || writes_a_colour(&lower)
        })
        .chain({
            // A system colour, where the page sets a style's value (#739).
            let mut styles = StyleValues::default();
            styles.visit_program(&parsed.program);
            styles.0.into_iter().filter(|set| sets_a_system_colour(set))
        })
        .collect()
}

/// Dark chosen in Settings whatever the system says (D98) is the system's dark itself, token for
/// token: a palette of its own would drift from the one the thresholds above are read on.
#[test]
fn the_dark_chosen_in_settings_is_the_systems_dark() {
    let forced = STYLE
        .split_once(":root[data-theme=\"dark\"] {")
        .unwrap()
        .1
        .split_once('}')
        .unwrap()
        .0;
    let system = STYLE
        .split_once(":root:not([data-theme=\"light\"]) {")
        .unwrap()
        .1
        .split_once('}')
        .unwrap()
        .0;
    assert!(!tokens(system).is_empty());
    assert_eq!(tokens(forced), tokens(system));
}

#[test]
fn red_says_a_recording_and_nothing_else() {
    assert_eq!(red_outside_a_recording(STYLE), Vec::<String>::new());
    assert_eq!(colours_in_page(PAGE), Vec::<String>::new());
    // ■ neutral (D125, the decider's Round 4): no red button; a recording's red is its live dot.
    assert_eq!(PAGE.matches("\"danger\"").count(), 0, "no red button");
    // The red written out on a failure's border, named, or by its function, is refused as the token is.
    for red in [
        "#C2352D",
        "#c2352d",
        "red",
        "crimson",
        "Tomato",
        "darkred",
        "firebrick",
        "rgb(194, 53, 45)",
        "var(--red)",
        // The system's colours and every function of CSS Color 4 (#739).
        "AccentColor",
        "ButtonHighlight",
        "Window",
        "Background",
        "oklch(0.55 0.2 27)",
        "lab(45 60 40)",
        "color(srgb 0.76 0.21 0.18)",
    ] {
        let mutated = STYLE.replacen(
            ".making-state.failed { background: transparent; border: 1px solid var(--edge); }",
            &format!(".making-state.failed {{ background: transparent; border: 1px solid {red}; }}"),
            1,
        );
        assert_ne!(mutated, STYLE);
        assert_eq!(red_outside_a_recording(&mutated), vec![".making-state.failed".to_string()], "{red}");
    }
    // A shadow's black stays a shadow.
    assert!(red_outside_a_recording(".menu { box-shadow: 0 8px 24px rgb(0 0 0 / 0.25); }").is_empty());
    // Set by the page by value, or by the token.
    for set in [
        "mark.style.fill = \"#C2352D\";",
        "row.style.borderColor = \"#f00\";",
        "row.style.color = `rgb(194 53 45)`;",
        "row.style.color = \"red\";",
        "row.style.color = \"crimson\";",
        "row.style.cssText = \"border-color: tomato\";",
        "row.style.setProperty(\"background\", `indianred`);",
        "row.style.setProperty(\"color\", \"var(--red)\");",
        "row.style.borderColor = `oklch(0.55 0.2 27)`;",
        // The system's colours set by the page, current or deprecated (#739).
        "row.style.borderColor = \"Highlight\";",
        "row.style.cssText = \"border-color: ButtonHighlight\";",
        "row.style.setProperty(\"background\", \"Window\");",
    ] {
        assert_eq!(colours_in_page(&format!("{PAGE}\n{set}")).len(), 1, "{set}");
    }
}

/// The controls of the window and Settings (D89): 32 px high; the small window's are D90's. A
/// meeting's settings row and its « Plus d’actions » menu, board 4's. Each must be found, so that
/// none leaves the scan below by a renamed rule.
const CONTROLS: [&str; 8] = [
    ".search",
    "select",
    ".picks input",
    ".field input",
    ".icon-button",
    ".folder input",
    ".setting",
    ".menu-item",
];

/// What makes a rule a control's: an element a user presses or types in, or a class or id the page
/// gives one. A rule whose selector ends on one of them and sets a height sets 32 px.
const CONTROL_PARTS: [&str; 18] = [
    "input",
    "select",
    "textarea",
    "button",
    ".button",
    ".search",
    ".icon-button",
    ".edit",
    ".correcting",
    ".rename",
    ".naming",
    ".path",
    ".line-time",
    ".disclose",
    "#free-link",
    ".choice",
    ".setting",
    ".menu-item",
];

/// The heights a control keeps under 32 px, each with its reason: a box to tick, a switch's track
/// inside its setting, a time in a line of text that is a link and no button.
const SMALLER: [(&str, f64); 11] = [
    (".choice input, .row input[type=\"checkbox\"]", 20.0),
    // A card's radio, drawn by the design system at the window's box size (#1310): the card is its target.
    (".engine-card input, .option-card input", 20.0),
    // A switch's track, inside its 32 px setting.
    (".setting input[type=\"checkbox\"]", 20.0),
    (".remember input", 20.0),
    (".freeable input", 20.0),
    (".line-time", 24.0),
    // A toast's action, a link in its sentence: 24 px, WCAG 2.5.8's minimum target.
    (".toast .button", 24.0),
    // What had left before a meeting was said confidential, a chip of 24 px (D159 4): WCAG 2.5.8's minimum target.
    ("#confidential-left", 24.0),
    // The design system's small size (D168), for a compact surface such as the bar's check panel: 28 px, above WCAG
    // 2.5.8's 24 px target, as Apple's small control size and Primer's and Fluent 2's small.
    (".button.small", 28.0),
    // The player's play, round and 36 px (D164), as v5 and the site draw it.
    ("#play", 36.0),
    // The language's list inside its 32 px setting: no minimum of its own, read since #739.
    (".setting select", 0.0),
];

/// Each property that sets a box's height: one of them at another than its control's height contradicts it.
const HEIGHTS: [&str; 6] = [
    "min-height",
    "height",
    "max-height",
    "block-size",
    "min-block-size",
    "max-block-size",
];

/// A height as the rule sets it, in px: a `rem` is 16 px; any other unit or keyword is said as it is
/// written, a control's height being a length the grid can check (#739).
fn height(body: &str, name: &str) -> Option<Result<f64, String>> {
    let (_, value) = body
        .split(';')
        .filter_map(|one| one.split_once(':'))
        .rfind(|(key, _)| key.trim() == name)?;
    let value = value.trim();
    let read = |unit: &str, scale: f64| value.strip_suffix(unit)?.parse::<f64>().ok().map(|n| n * scale);
    let zero = (value == "0").then_some(0.0);
    Some(
        zero.or_else(|| read("px", 1.0))
            .or_else(|| read("rem", 16.0))
            .ok_or_else(|| value.to_string()),
    )
}

fn px(body: &str, name: &str) -> Option<f64> {
    height(body, name)?.ok()
}

/// Whether a rule is the small window's (D90's), every selector of it in the bar: `#small` and what
/// it holds, its `.small-` parts, the page drawn as the bar — not `#small-link`, the frame's button (#739).
fn of_the_bar(selector: &str) -> bool {
    selector.split(',').all(|one| {
        let one = one.trim();
        one == "#small" || one.starts_with("#small ") || one.starts_with(".small-") || one.starts_with("body.small-window")
    })
}

/// The ids the page's frame gives to what is no control. Every other id is taken for a control's — the
/// frame's buttons and fields, and each id the script gives —, so that a control named by its id
/// (`#record`) is measured too.
fn ids_of_no_control(html: &str) -> Vec<String> {
    html.split('<')
        .filter_map(|tag| {
            let name = tag.split([' ', '>', '\n']).next()?;
            let id = tag.split('>').next()?.split(" id=\"").nth(1)?.split('"').next()?;
            (!["button", "input", "select", "textarea", "a"].contains(&name)).then(|| format!("#{id}"))
        })
        .collect()
}

/// Whether one compound of a selector (`.lines .correcting:hover`'s last) names a control's part.
fn names_a_control(selector: &str) -> bool {
    static NO_CONTROL: LazyLock<Vec<String>> = LazyLock::new(|| ids_of_no_control(HTML));
    selector.split(',').any(|one| {
        let last = one.trim().rsplit([' ', '>']).next().unwrap_or_default();
        let id = last.split_once('#').map(|(_, id)| {
            let end = id
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                .unwrap_or(id.len());
            format!("#{}", &id[..end])
        });
        if id.is_some_and(|id| !NO_CONTROL.contains(&id)) {
            return true;
        }
        CONTROL_PARTS.iter().any(|part| {
            let at = if part.starts_with(['.', '#']) {
                last.match_indices(part).map(|(at, _)| at).collect::<Vec<_>>()
            } else if last.starts_with(part) {
                vec![0]
            } else {
                vec![]
            };
            at.into_iter()
                .any(|at| !last[at + part.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        })
    })
}

/// Each rule of the window that names a control and sets its height, at another than 32 px.
fn controls_not_32(style: &str) -> Vec<String> {
    rules(style)
        .into_iter()
        .filter(|(selector, _)| !of_the_bar(selector) && names_a_control(selector))
        .filter_map(|(selector, body)| {
            let allowed = SMALLER.iter().find(|(name, _)| *name == selector).map_or(32.0, |(_, px)| *px);
            let set: Vec<String> = HEIGHTS
                .iter()
                .filter_map(|name| height(&body, name))
                .filter(|set| *set != Ok(allowed))
                .map(|set| set.map_or_else(|written| written, |px| px.to_string()))
                .collect();
            (!set.is_empty()).then(|| format!("{selector}: {}", set.join(", ")))
        })
        .collect()
}

#[test]
fn controls_are_32_px_high_on_a_4_px_grid() {
    let all = rules(STYLE);
    for control in CONTROLS {
        let found = all
            .iter()
            .find(|(selector, _)| selector.split(',').any(|one| one.trim() == control))
            .unwrap_or_else(|| panic!("{control}"));
        assert_eq!(px(&found.1, "min-height"), Some(32.0), "{control}");
    }
    // A button of the family is at least 32 px high, as the design system draws it (D155); a long label wraps
    // in it, taller, rather than run out of its card (WCAG 2.2 SC 1.4.10, #1544).
    assert_eq!(declared(STYLE, ".button", "min-height").as_deref(), Some("32px"));
    assert_eq!(declared(STYLE, ".button", "height"), None);
    for (selector, _) in SMALLER {
        assert!(
            all.iter().any(|(found, _)| found == selector),
            "{selector} is no longer in the style: take it out"
        );
    }
    assert_eq!(controls_not_32(STYLE), Vec::<String>::new());
    // A control the list above does not name is measured all the same.
    for wrong in [
        ".lines .correcting { min-height: 36px; }",
        ".foot nav #free-link { min-height: 28px; }",
        ".lines .edit { min-height: 40px; }",
        "#record { min-height: 40px; }",
        ".sidebar #find:focus { height: 28px; }",
        // The frame's button, whose id holds « small » and is no part of the bar; a height in rem (#739).
        "#small-link { min-height: 40px; }",
        ".menu-item { height: 2.5rem; }",
        ".menu-item { height: 3em; }",
    ] {
        assert_eq!(controls_not_32(&format!("{STYLE}\n{wrong}")).len(), 1, "{wrong}");
    }
    // A height that contradicts the 32 px its control keeps, in the control's own rule.
    for (property, set) in [
        ("height", "40px"),
        ("block-size", "40px"),
        ("max-height", "24px"),
        ("max-block-size", "24px"),
    ] {
        let mutated = STYLE.replacen(
            ".search { min-height: 32px;",
            &format!(".search {{ min-height: 32px; {property}: {set};"),
            1,
        );
        assert_ne!(mutated, STYLE);
        assert_eq!(
            controls_not_32(&mutated),
            vec![format!(".search: {}", set.trim_end_matches("px"))],
            "{property}"
        );
    }
    assert!(
        names_a_control(".step select")
            && names_a_control("#small .button.ghost:hover")
            && !names_a_control(".linked")
            && !names_a_control(".open-row span")
            && names_a_control("#record")
            && names_a_control(".more #more-actions:hover")
            && !names_a_control("#welcome")
            && !names_a_control("#list")
    );
    assert!(ids_of_no_control(HTML).contains(&"#groups".to_string()) && !ids_of_no_control(HTML).contains(&"#find".to_string()));
    // Every height the window sets is on the grid; the small window's are D90's.
    let off: Vec<String> = all
        .iter()
        .filter(|(selector, _)| !of_the_bar(selector))
        .filter_map(|(selector, body)| {
            px(body, "min-height")
                .filter(|px| px % 4.0 != 0.0)
                .map(|px| format!("{selector}: {px}"))
        })
        .collect();
    assert_eq!(off, Vec::<String>::new());
}

/// What a field, a list's choice or a switch is drawn with: never `--line`, which a ground hides
/// (1.36:1); `--edge` instead.
const FIELDS: [&str; 7] = ["input", "select", "textarea", ".search", ".choice", ".context-text", ".setting"];

#[test]
fn a_control_is_edged_and_a_line_only_divides() {
    for (selector, body) in rules(STYLE) {
        let bordered_by_line = body
            .split(';')
            .filter_map(|one| one.split_once(':'))
            .any(|(key, value)| key.trim().starts_with("border") && value.contains("var(--line)"));
        let a_control = selector
            .split(',')
            .any(|one| FIELDS.iter().any(|field| one.trim().split(' ').any(|part| part.starts_with(field))));
        // #1094: a field may rest on the line when its bottom edge holds the 3:1 (Fluent 2's fields).
        let edged_below = body.contains("border-bottom-color: var(--edge)");
        assert!(
            !(bordered_by_line && a_control && !edged_below),
            "{selector} borders a control with --line alone"
        );
    }
    // A field is edged: all round, or at its bottom (#1094); a secondary button is not framed at all.
    for control in [".search", "select", ".field input", ".context-text", ".setting"] {
        let edged = rules(STYLE)
            .into_iter()
            .any(|(selector, body)| selector.split(',').any(|one| one.trim() == control) && body.contains("var(--edge)"));
        assert!(edged, "{control}");
    }
}

/// The value the last rule naming `selector` alone in its list gives `name`, comments aside.
fn declared(style: &str, selector: &str, name: &str) -> Option<String> {
    rules(style)
        .into_iter()
        .filter(|(selectors, _)| selectors.split(',').any(|one| one.trim() == selector))
        .filter_map(|(_, body)| {
            body.split(';')
                .filter_map(|one| one.split_once(':'))
                .rfind(|(key, _)| key.trim() == name)
                .map(|(_, value)| value.trim().to_string())
        })
        .next_back()
}

/// #1094: the window's controls in a hierarchy, after Fluent 2's appearances and GNOME's HIG — one
/// primary filled; a secondary on the surface (the design system's `.button.secondary`, D155), on its line with its bottom edged as Windows 11's
/// controls are (a signifier at rest: ines' challenge of #1096, NN/g's weak signifiers), answering the
/// pointer and the press; an icon button bare until hovered, pressed too.
#[test]
fn a_secondary_rests_on_the_line_its_bottom_edged_and_answers_the_pointer_and_the_press() {
    let missing: Vec<String> = [
        (".button.secondary", "border-color", "var(--color-divider)"),
        (".button.secondary", "border-bottom-color", "var(--color-edge)"),
        (".button.secondary", "background", "var(--color-surface)"),
        (".button.secondary:hover", "background", "var(--color-hover)"),
        (".button.secondary:active", "background", "var(--color-pressed)"),
        (".icon-button:hover", "background", "var(--raised)"),
        (".icon-button:active", "background", "var(--pressed)"),
    ]
    .into_iter()
    .filter(|(selector, name, value)| declared(STYLE, selector, name).as_deref() != Some(*value))
    .map(|(selector, name, value)| format!("{selector} {name}: {:?}, not {value}", declared(STYLE, selector, name)))
    .collect();
    assert_eq!(missing, Vec::<String>::new());
}

/// #1094: a field rests on the divider's line, its bottom edge at 3:1 (WCAG 2.2 1.4.11) as Fluent 2's
/// fields do; hovered, it is edged all round; focused, its border is the accent's, 2 px (D162).
#[test]
fn a_field_rests_on_the_line_its_bottom_edged() {
    let mut missing = Vec::new();
    for field in ["select", ".search", ".field input", ".picks input", ".setting"] {
        for (name, value) in [("border-color", "var(--line)"), ("border-bottom-color", "var(--edge)")] {
            if declared(STYLE, field, name).as_deref() != Some(value) {
                missing.push(format!("{field} {name}: {:?}, not {value}", declared(STYLE, field, name)));
            }
        }
    }
    for state in ["select:hover", ".search:hover", ".setting:hover"] {
        if declared(STYLE, state, "border-color").as_deref() != Some("var(--edge)") {
            missing.push(format!(
                "{state} border-color: {:?}, not var(--edge)",
                declared(STYLE, state, "border-color")
            ));
        }
    }
    // Focused, its border turned 2 px accent: its 1 px and a 1 px inset shadow, nothing in it moved (D162).
    for (name, value) in [
        ("border-color", "var(--color-accent)"),
        ("box-shadow", "inset 0 0 0 1px var(--color-accent)"),
    ] {
        if declared(STYLE, "select:focus", name).as_deref() != Some(value) {
            missing.push(format!(
                "select:focus {name}: {:?}, not {value}",
                declared(STYLE, "select:focus", name)
            ));
        }
    }
    assert_eq!(missing, Vec::<String>::new());
}

/// #1094: a summary waiting for its model offers it as a quiet list on its line — no frame, no ground
/// until hovered, a chevron after it (the language's setting's, board 4) —; a version's line, a chip
/// since D160, reads in the text's face, not as a log.
#[test]
fn a_makers_line_reads_in_the_text_face_its_model_a_quiet_list() {
    let maker = declared(STYLE, ".maker", "font").unwrap_or_default();
    assert!(!maker.contains("monospace"), ".maker is set in {maker}");
    for (name, value) in [("border-color", "transparent"), ("background", "transparent")] {
        assert_eq!(
            declared(STYLE, ".make-with .page-model", name).as_deref(),
            Some(value),
            ".make-with .page-model {name}"
        );
    }
    assert_eq!(
        declared(STYLE, ".make-with .page-model:hover", "background").as_deref(),
        Some("var(--raised)")
    );
    assert!(
        PAGE.contains("lineWith") && PAGE.contains("pick.tagName === \"SELECT\""),
        "the list's chevron is not drawn"
    );
}

/// D155, D162: a button's focus ring is the design system's, 2 px of the accent (the design audit's F3;
/// WCAG 2.2 SC 2.4.7, 2.4.13): 2 px off a button with a shape of its own, 2 px in, on the tint, on one
/// without (option A, the decider's revisions, item 7). Its components read no `--ring-width`: the
/// design system's tokens make none. Every control's family is the e2e's (RINGS).
#[test]
fn a_buttons_focus_ring_is_the_design_systems() {
    for (selector, offset) in [
        (".button.primary:focus-visible", "2px"),
        (".button.secondary:focus-visible", "2px"),
        (".button.destructive:focus-visible", "2px"),
        (".button.ghost:focus-visible", "-2px"),
        (".tab:focus-visible", "-2px"),
    ] {
        assert_eq!(
            declared(STYLE, selector, "outline").as_deref(),
            Some("2px solid var(--color-accent)"),
            "{selector}"
        );
        assert_eq!(declared(STYLE, selector, "outline-offset").as_deref(), Some(offset), "{selector}");
    }
    assert_eq!(
        declared(STYLE, ".button.ghost:focus-visible", "background").as_deref(),
        Some("var(--color-tint)")
    );
}

/// D169: every field and every choice card is ringed as a button is, `--ring-width` of the accent (WCAG 2.2 SC 2.4.7,
/// 2.4.13; one ring for every control, as Apple's and libadwaita's): a check box and a card 2 px off, a field by its
/// border turned the accent, its 1 px and a 1 px inset shadow, so nothing in it moves. No rule draws a 3 px ring, a
/// checked card's halo included (cycle 14's backlog): checked is said by the card's border, not by a second ring.
#[test]
fn every_field_and_choice_card_is_ringed_as_a_button() {
    let width = declared(STYLE, ":root", "--ring-width").expect("--ring-width");
    let ring = format!("{width} solid var(--color-accent)");
    let mut missing: Vec<String> = [
        "input[type=checkbox]:focus-visible",
        ".engine-card:has(input:focus-visible)",
        ".option-card:has(input:focus-visible)",
        ".seg:has(input:focus-visible)",
        ".choice:has(input:focus-visible)",
        ".kinds .tile:has(input:focus-visible)",
        ".setting:has(select:focus-visible)",
    ]
    .into_iter()
    .filter(|selector| declared(STYLE, selector, "outline").as_deref() != Some(ring.as_str()))
    .map(|selector| format!("{selector} outline: {:?}, not {ring}", declared(STYLE, selector, "outline")))
    .collect();
    for field in ["select:focus", "textarea:focus"] {
        for (name, value) in [
            ("border-color", "var(--color-accent)"),
            ("box-shadow", "inset 0 0 0 1px var(--color-accent)"),
        ] {
            if declared(STYLE, field, name).as_deref() != Some(value) {
                missing.push(format!("{field} {name}: {:?}, not {value}", declared(STYLE, field, name)));
            }
        }
    }
    for (selectors, body) in rules(STYLE) {
        for (name, value) in body.split(';').filter_map(|one| one.split_once(':')) {
            let (name, value) = (name.trim(), value.trim());
            let thick = (name.starts_with("outline") && value.contains("3px")) || (name == "box-shadow" && value.contains("0 0 0 3px"));
            if thick {
                missing.push(format!("{selectors} {{ {name}: {value} }}: a 3 px ring"));
            }
        }
    }
    assert_eq!(missing, Vec::<String>::new());
}

/// D205 (#1314): one marker of the keyboard in the page, `data-keys` on the root, set by a key and taken away by the
/// pointer (WebKit rings a focus given by script as if a key had been pressed: the bar's ● at its opening, ■ after ●).
/// The bar's row reads it; no stylesheet or script of `ui/` names a class `keyed`, the second marker D125 added.
#[test]
fn the_bar_reads_the_one_marker_of_the_keyboard() {
    let mut faults = Vec::new();
    let row = ":root:not([data-keys]) #small .bar-row button:focus-visible";
    if declared(STYLE, row, "outline").as_deref() != Some("none") {
        faults.push(format!("{row} outline: {:?}, not none", declared(STYLE, row, "outline")));
    }
    for (name, source) in [
        ("tokens.css", include_str!("../ui/tokens.css")),
        ("window.css", include_str!("../ui/window.css")),
        ("components.css", COMPONENTS),
        ("window.js", PAGE),
        ("engines.js", include_str!("../ui/engines.js")),
        ("first-run.js", include_str!("../ui/first-run.js")),
        ("index.html", HTML),
    ] {
        for class in [".keyed", "\"keyed\"", "'keyed'", "`keyed`"] {
            if source.contains(class) {
                faults.push(format!("{name} names the class {class}"));
            }
        }
    }
    assert_eq!(faults, Vec::<String>::new());
}

/// D170 (the coordinator's reading, 2026-12-13, cycle 15's amendment): a card sits on its own surface, as libadwaita's
/// and Apple's dark cards do — a ground one step lighter than the page and its border —: `--color-surface`, on a page
/// at `--color-canvas` in the dark theme; never darker than the page, its border 1.2:1 at least against it, both themes.
#[test]
fn a_card_sits_on_its_own_surface_never_darker_than_the_page() {
    let mut faults = Vec::new();
    if declared(STYLE, ".card", "background").as_deref() != Some("var(--color-surface)") {
        faults.push(format!(".card background: {:?}", declared(STYLE, ".card", "background")));
    }
    for selector in [":root:not([data-theme=\"light\"]) body", ":root[data-theme=\"dark\"] body"] {
        let page = rules(STYLE)
            .into_iter()
            .filter(|(selectors, _)| selectors.trim_end().ends_with(selector))
            .filter_map(|(_, body)| {
                body.split(';')
                    .filter_map(|one| one.split_once(':'))
                    .find(|(key, _)| key.trim() == "background")
                    .map(|(_, value)| value.trim().to_string())
            })
            .next_back();
        if page.as_deref() != Some("var(--color-canvas)") {
            faults.push(format!("{selector} background: {page:?}"));
        }
    }
    let grounds: Vec<String> = rules(STYLE)
        .into_iter()
        .filter(|(selectors, _)| {
            selectors
                .split(',')
                .any(|one| one.split_whitespace().any(|part| part.starts_with(".card")))
        })
        .filter_map(|(_, body)| {
            body.split(';')
                .filter_map(|one| one.split_once(':'))
                .find(|(key, _)| key.trim() == "background")
                .map(|(_, value)| value.trim().to_string())
        })
        .collect();
    let border = declared(STYLE, ".card", "border").unwrap_or_default();
    let line = border.rsplit(' ').next().unwrap_or_default().to_string();
    for (theme, page) in themes(STYLE).iter().zip(["--ground", "--color-canvas"]) {
        let under = theme[page];
        for ground in &grounds {
            match value(ground, theme) {
                Some(colour) if luminance(colour) >= luminance(under) => {}
                other => faults.push(format!("a card's {ground} ({other:?}) darker than the page's {page}")),
            }
        }
        match value(&line, theme) {
            Some(colour) if contrast(colour, under) >= 1.2 => {}
            other => faults.push(format!("the card's border {line} ({other:?}) under 1.2:1 against {page}")),
        }
    }
    assert_eq!(faults, Vec::<String>::new());
}

/// D155: the classes the window's buttons wore before the design system's `.button` and its variants.
const OLD_BUTTONS: [&str; 3] = ["open", "primary", "link"];

/// Each class list the code can write: a string, a template's parts and what it puts in them, and
/// either side of a condition apart — `on ? "primary" : "button secondary"` is two lists, not one.
fn class_words(expression: &Expression) -> Vec<Vec<String>> {
    let words = |text: &str| text.split_whitespace().map(str::to_string).collect::<Vec<_>>();
    match expression {
        Expression::StringLiteral(literal) => vec![words(literal.value.as_str().unwrap_or_default())],
        Expression::TemplateLiteral(template) => {
            let mut lists = vec![
                template
                    .quasis
                    .iter()
                    .flat_map(|part| words(part.value.raw.as_str()))
                    .collect::<Vec<_>>(),
            ];
            for inner in &template.expressions {
                let sides = class_words(inner);
                if sides.is_empty() {
                    continue;
                }
                lists = lists
                    .iter()
                    .flat_map(|list| sides.iter().map(move |side| [list.clone(), side.clone()].concat()))
                    .collect();
            }
            lists
        }
        Expression::ConditionalExpression(condition) => [class_words(&condition.consequent), class_words(&condition.alternate)].concat(),
        Expression::ParenthesizedExpression(inner) => class_words(&inner.expression),
        _ => Vec::new(),
    }
}

/// What the page gives as a class list, each with where it starts: the second argument of a call by
/// name (`element("button", …)`, a helper's `(id, classes, …)`), what `classList` adds or toggles, what
/// `className` is set to, and a parameter's default (`look = …`).
#[derive(Default)]
struct ClassLists(Vec<(u32, Vec<String>)>);

impl<'a> Visit<'a> for ClassLists {
    fn visit_call_expression(&mut self, call: &CallExpression<'a>) {
        let classes = match &call.callee {
            Expression::Identifier(_) => call.arguments.get(1),
            Expression::StaticMemberExpression(member)
                if matches!(member.property.name.as_str(), "add" | "toggle")
                    && matches!(&member.object, Expression::StaticMemberExpression(owner) if owner.property.name == "classList") =>
            {
                call.arguments.first()
            }
            _ => None,
        };
        if let Some(expression) = classes.and_then(|one| one.as_expression()) {
            for mut words in class_words(expression) {
                // `classList` changes one class of a list that holds `button` already: a variant's name alone is one.
                if !matches!(&call.callee, Expression::Identifier(_)) {
                    words.retain(|word| word != OLD_BUTTONS[1]);
                }
                self.0.push((call.span.start, words));
            }
        }
        walk::walk_call_expression(self, call);
    }

    fn visit_assignment_expression(&mut self, assigned: &AssignmentExpression<'a>) {
        if let AssignmentTarget::StaticMemberExpression(member) = &assigned.left
            && member.property.name == "className"
        {
            for words in class_words(&assigned.right) {
                self.0.push((assigned.span.start, words));
            }
        }
        walk::walk_assignment_expression(self, assigned);
    }

    fn visit_formal_parameter(&mut self, parameter: &oxc_ast::ast::FormalParameter<'a>) {
        if let Some(initializer) = &parameter.initializer {
            for words in class_words(initializer) {
                self.0.push((parameter.span.start, words));
            }
        }
        walk::walk_formal_parameter(self, parameter);
    }
}

/// Whether a class list draws a button of an old family: `open` or `link`, or `primary` without `.button`.
fn of_an_old_family(words: &[String]) -> bool {
    let has = |name: &str| words.iter().any(|word| word == name);
    has(OLD_BUTTONS[0]) || has(OLD_BUTTONS[2]) || (has(OLD_BUTTONS[1]) && !has("button"))
}

/// The buttons the page or its HTML would draw in an old family, each said with its line.
fn buttons_of_an_old_family(page: &str, html: &str) -> Vec<String> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, page, SourceType::mjs()).parse();
    assert!(parsed.diagnostics.is_empty(), "the page does not parse");
    let mut lists = ClassLists::default();
    lists.visit_program(&parsed.program);
    let mut found: Vec<String> = lists
        .0
        .into_iter()
        .filter(|(_, words)| of_an_old_family(words))
        .map(|(start, words)| format!("window.js:{}: {}", page[..start as usize].lines().count().max(1), words.join(" ")))
        .collect();
    for (number, line) in html.lines().enumerate() {
        for tag in line.split('<').filter(|tag| tag.starts_with("button") || tag.starts_with("a ")) {
            let classes = tag
                .split_once("class=\"")
                .and_then(|(_, rest)| rest.split_once('"'))
                .map(|(classes, _)| classes);
            let words: Vec<String> = classes.unwrap_or_default().split_whitespace().map(str::to_string).collect();
            if of_an_old_family(&words) {
                found.push(format!("index.html:{}: {}", number + 1, words.join(" ")));
            }
        }
    }
    found
}

/// D155, criterion 1 (Primer, GNOME's HIG: one family of buttons): the page makes every button a
/// `.button` with its variant, never one of the old `.open`, `.primary` or `.link`.
#[test]
fn every_button_is_the_design_systems() {
    // The window's script, and those it loads: its first run's, its engines' cards' and its formats' (D130).
    let scripts = [
        PAGE,
        include_str!("../ui/first-run.js"),
        include_str!("../ui/engines.js"),
        include_str!("../ui/formats.js"),
    ];
    let found: Vec<String> = scripts
        .iter()
        .zip(["window.js", "first-run.js", "engines.js", "formats.js"])
        .flat_map(|(script, name)| {
            buttons_of_an_old_family(script, if name == "window.js" { HTML } else { "" })
                .into_iter()
                .map(move |one| one.replacen("window.js", name, 1))
        })
        .collect();
    assert_eq!(found, Vec::<String>::new());
    // What the check sees, so that it cannot pass by seeing nothing.
    for (page, html) in [
        ("element(\"button\", \"open\", said);", ""),
        ("element(\"button\", `link ${x}`);", ""),
        ("element(\"button\", on ? \"primary\" : \"button secondary\");", ""),
        ("button(\"welcome-skip\", \"link\", said);", ""),
        ("record.classList.toggle(\"open\", refused);", ""),
        ("function cancel(said, look = \"open\") {}", ""),
        ("record.className = refused ? \"open\" : \"button primary\";", ""),
        ("", "<div><button type=\"button\" id=\"record\" class=\"primary\"></button></div>"),
        ("", "<a href=\"#\" class=\"open\">x</a>"),
    ] {
        assert_eq!(buttons_of_an_old_family(page, html).len(), 1, "{page}{html}");
    }
    for page in [
        "element(\"button\", \"button primary\", said);",
        "element(\"button\", `button ${destructive ? \"destructive\" : \"primary\"}`);",
        "element(\"button\", \"lock-open settings-link\");",
        "details.toggleAttribute(\"open\");",
        "record.classList.toggle(\"primary\", !refused);",
    ] {
        assert_eq!(buttons_of_an_old_family(page, ""), Vec::<String>::new(), "{page}");
    }
}

/// Where a button keeps a look of its place, beside the family's (D155): each scope with its reason.
const BUTTONS_OF_THEIR_PLACE: [(&str, &str); 4] = [
    ("#small", "the bar's compact controls, 28 px and 12–13 px type (D90)"),
    (".who", "a line's speaker, words in the transcript pressed to name the voice"),
    (".at", "a line's time, words in the transcript that play from it"),
    (".live", "the recording's state, the one use of the red (D89)"),
];

/// A selector's simple parts, pseudo-classes and attributes aside: `#small .bar .link:hover` gives
/// `#small`, `.bar`, `.link`.
fn simple_selectors(selector: &str) -> Vec<String> {
    let mut parts = Vec::new();
    for compound in selector.split([' ', '>', '+', '~']).filter(|one| !one.is_empty()) {
        let compound = compound.split([':', '[']).next().unwrap_or_default();
        let mut start = 0;
        for (at, mark) in compound.char_indices().skip(1) {
            if mark == '.' || mark == '#' {
                parts.push(compound[start..at].to_string());
                start = at;
            }
        }
        if start < compound.len() {
            parts.push(compound[start..].to_string());
        }
    }
    parts
}

/// Whether a selector's last compound names a button: the element, or a class of a button family.
fn names_a_button(selector: &str) -> bool {
    let last = selector
        .split([' ', '>', '+', '~'])
        .rfind(|one| !one.is_empty())
        .unwrap_or_default();
    simple_selectors(last)
        .iter()
        .any(|one| one == "button" || one == ".button" || OLD_BUTTONS.iter().any(|old| one == &format!(".{old}")))
}

/// The window's rules that draw a button as the family does — its ground, type, corners or ring —
/// outside the places that keep their own.
fn buttons_drawn_outside_the_family(style: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (selectors, body) in rules(style) {
        let set: Vec<&str> = body
            .split(';')
            .filter_map(|one| one.split_once(':'))
            .map(|(name, _)| name.trim())
            .filter(|name| ["background", "background-color", "font", "font-size", "border-radius", "outline"].contains(name))
            .collect();
        for selector in selectors.split(',').map(str::trim) {
            let simple = simple_selectors(selector);
            let of_its_place = BUTTONS_OF_THEIR_PLACE
                .iter()
                .any(|(scope, _)| simple.iter().any(|one| one == scope));
            if !set.is_empty() && names_a_button(selector) && !of_its_place {
                found.push(format!("{selector}: {}", set.join(", ")));
            }
        }
    }
    found
}

/// D155, criterion 1: `.button` and its variants alone draw a button; the window lays it out.
#[test]
fn the_window_draws_no_button_of_its_own() {
    assert_eq!(buttons_drawn_outside_the_family(OUTSIDE), Vec::<String>::new());
    for (style, found) in [
        (".open { background: var(--raised); }", 1),
        (".x .primary:hover { font-size: 14px; }", 1),
        ("button:focus-visible { outline: none; }", 1),
        (".act .button.primary { border-radius: 0; }", 1),
        (".open { padding: 0 12px; min-height: 32px; }", 0),
        ("#small .link { font-size: 12px; }", 0),
        (".open-row span { background: red; }", 0),
        (".lock-open { background: red; }", 0),
    ] {
        assert_eq!(buttons_drawn_outside_the_family(style).len(), found, "{style}");
    }
}

/// D120: `ui/tokens.css` alone holds a value. What the rest of the style writes out — a colour, or a
/// size, a radius, a shadow or a duration not read from a `var(--…)` — is counted, each place said.
const OUTSIDE: &str = include_str!("../ui/window.css");
/// The count is a ratchet: it may only go down, to zero at cycle 12's closure (D120).
const RATCHET: &str = include_str!("look-outside-tokens.txt");
/// The properties whose value is a size, a radius, a shadow or a duration (D120).
const SIZED: [&str; 23] = [
    "font",
    "font-size",
    "border-radius",
    "border-top-left-radius",
    "border-top-right-radius",
    "border-bottom-left-radius",
    "border-bottom-right-radius",
    "box-shadow",
    "transition",
    "transition-duration",
    "transition-delay",
    "animation",
    "animation-duration",
    "animation-delay",
    "margin",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
    "padding",
    "gap",
    "row-gap",
    "column-gap",
];
/// The literals that are no choice of a design: nothing, a hairline, a focus offset, a whole, a half.
const PLAIN: [&str; 5] = ["0", "1px", "2px", "100%", "50%"];

fn outside_the_tokens(style: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (selector, body) in rules(style) {
        for (property, value) in body.split(';').filter_map(|one| one.split_once(':')) {
            let (property, value) = (property.trim(), value.trim().to_lowercase());
            if property.starts_with("--") {
                found.push(format!("{selector}: {property} is a token outside tokens.css"));
                continue;
            }
            let words: Vec<&str> = value
                .split(|c: char| c.is_whitespace() || ",()/".contains(c))
                .filter(|w| !w.is_empty())
                .collect();
            for word in &words {
                let hex = word.starts_with('#') && [4, 5, 7, 9].contains(&word.len()) && word[1..].chars().all(|c| c.is_ascii_hexdigit());
                if hex || ["rgb", "rgba", "hsl", "hsla", "color-mix"].contains(word) {
                    found.push(format!("{selector}: {property}: {word}"));
                }
            }
            if !SIZED.contains(&property) {
                continue;
            }
            // What a var() reads is a token; its fallback is not.
            let mut bare = value.clone();
            while let Some(at) = bare.find("var(") {
                let end = bare[at..].find(')').map_or(bare.len(), |end| at + end + 1);
                bare.replace_range(at..end, " ");
            }
            for word in bare
                .split(|c: char| c.is_whitespace() || ",()/".contains(c))
                .filter(|w| !w.is_empty())
            {
                let digits = word.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%');
                let (number, unit) = (digits.trim_start_matches('-'), &word[digits.len()..]);
                if number.parse::<f64>().is_err() || (unit.is_empty() && property != "font-size") {
                    continue;
                }
                if !PLAIN.contains(&word.trim_start_matches('-')) && number.parse::<f64>() != Ok(0.0) {
                    found.push(format!("{selector}: {property}: {word}"));
                }
            }
        }
    }
    found
}

#[test]
fn only_the_tokens_hold_a_value() {
    let found = outside_the_tokens(OUTSIDE);
    let ratchet: usize = RATCHET.trim().parse().expect("look-outside-tokens.txt holds a count");
    for one in &found {
        println!("outside tokens.css: {one}");
    }
    assert!(
        found.len() <= ratchet,
        "{} values outside tokens.css, the ratchet allows {ratchet}: read them with --nocapture",
        found.len()
    );
    assert!(
        found.len() >= ratchet,
        "{} values outside tokens.css: lower tests/look-outside-tokens.txt to it",
        found.len()
    );
}

#[test]
fn a_value_outside_the_tokens_is_counted() {
    let style = ".a { color: #FFF; margin: 0 4px; transition: opacity 0.2s; }\n\
                 .b { color: var(--ink); padding: var(--space-2); border-radius: 50%; border: 1px solid var(--line); }\n\
                 .c { background: color-mix(in srgb, var(--accent) 13%, var(--surface)); --x: #000000; font: 15px/1.45 system-ui; }";
    let found = outside_the_tokens(style);
    for expected in [
        ".a: color: #fff",
        ".a: margin: 4px",
        ".a: transition: 0.2s",
        ".c: background: color-mix",
        ".c: --x",
        ".c: font: 15px",
    ] {
        assert!(found.iter().any(|one| one.starts_with(expected)), "{expected}: {found:?}");
    }
    assert!(!found.iter().any(|one| one.starts_with(".b")), "{found:?}");
    assert_eq!(found.len(), 6, "{found:?}");
}

/// D148: the surfaces already migrated, `tests/look-migrated.txt`: on them the ratchet is at 0, for good. The
/// export's README names them (`scripts/design-export.py`).
const MIGRATED: &str = include_str!("look-migrated.txt");

fn migrated() -> Vec<(&'static str, Vec<&'static str>)> {
    MIGRATED
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (name, prefixes) = line.split_once('\t').expect("look-migrated.txt: a name, a tab, its prefixes");
            (name, prefixes.split(',').map(str::trim).collect())
        })
        .collect()
}

/// The classes and ids a selector names, `.x` and `#x`; not those inside a `:not(…)`, which it does not name.
fn named(selector: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut negated = 0;
    for (at, c) in selector.char_indices() {
        // A `:not(` opens one level; any other `(` inside one (`:nth-child(2)`) opens one more, closed by its `)`.
        if selector[at..].starts_with(":not(") || (c == '(' && negated > 0 && !selector[..at].ends_with(":not")) {
            negated += 1;
        } else if c == ')' && negated > 0 {
            negated -= 1;
        } else if negated == 0 && (c == '.' || c == '#') {
            let rest = &selector[at + 1..];
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                .unwrap_or(rest.len());
            if rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
                found.push(&selector[at..at + 1 + end]);
            }
        }
    }
    found
}

/// `.palette` names `.palette` and `.palette-list`, not `.paletted`; `.first-` names each `.first-…`.
fn of_surface(name: &str, prefix: &str) -> bool {
    name == prefix || (name.starts_with(prefix) && (prefix.ends_with('-') || name[prefix.len()..].starts_with('-')))
}

/// Each value outside tokens.css written on a migrated surface, with the surface it is on.
fn outside_on_migrated(style: &str, surfaces: &[(&str, Vec<&str>)]) -> Vec<String> {
    let mut found = Vec::new();
    for (selector, body) in rules(style) {
        let names = named(&selector);
        let Some((surface, _)) = surfaces
            .iter()
            .find(|(_, prefixes)| names.iter().any(|n| prefixes.iter().any(|p| of_surface(n, p))))
        else {
            continue;
        };
        for one in outside_the_tokens(&format!("{selector} {{{body}}}")) {
            found.push(format!("{surface}: {one}"));
        }
    }
    found
}

#[test]
fn a_migrated_surface_writes_no_value_outside_the_tokens() {
    let surfaces = migrated();
    assert!(!surfaces.is_empty(), "look-migrated.txt names no surface");
    let found = outside_on_migrated(OUTSIDE, &surfaces);
    assert!(
        found.is_empty(),
        "a surface already migrated writes a value outside tokens.css: read it from a token of ui/tokens.css\n{}",
        found.join("\n")
    );
}

#[test]
fn a_value_on_a_migrated_surface_is_refused() {
    let surfaces = vec![("the palette", vec![".palette"]), ("the share menu", vec!["#share-"])];
    let style = ".palette-list { padding: 13px; }\n\
                 #frame .palette { color: #fff; }\n\
                 #share-menu:hover { gap: var(--sp-2); }\n\
                 .paletted { margin: 3px; }\n\
                 .field:not(.palette-field) { padding: 5px; }\n\
                 .row:not(:nth-child(2) .palette) { padding: 6px; }\n\
                 .other { font-size: 13px; }";
    let found = outside_on_migrated(style, &surfaces);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].starts_with("the palette: .palette-list: padding: 13px"), "{found:?}");
    assert!(found[1].starts_with("the palette: #frame .palette: color: #fff"), "{found:?}");
}

/// D120 changes nothing drawn: each of the window's older names is the value it had before `tokens.css`
/// (main at 7603231), light, then dark — the system's, and Settings' as `themes()` reads the same list.
const BEFORE: [(&str, &str, &str); 15] = [
    ("--ground", "#F2F4F7", "#15171C"),
    ("--surface", "#FFFFFF", "#1E2129"),
    ("--raised", "#EEF1F5", "#282C37"),
    ("--line", "#D9DDE5", "#343946"),
    ("--ink", "#15171C", "#EEF0F4"),
    ("--soft", "#4C5464", "#AAB1BF"),
    ("--accent", "#2253CF", "#8AB0FF"),
    ("--ok", "#16794A", "#63D49C"),
    ("--red", "#C2352D", "#FF7A72"),
    ("--edge", "#808898", "#737B8C"),
    ("--hover", "#E3E7EE", "#313644"),
    ("--pressed", "#D9DDE5", "#3A4050"),
    // D177: the mark takes v5's grounds, its ink light on the dark one (the decider, 2026-12-12: the code follows v5).
    ("--mark", "#FFE58A", "#5A4A12"),
    ("--mark-ink", "#15171C", "#EEF0F4"),
    ("--mark-edge", "#15171C", "#FBBF24"),
];

#[test]
fn each_older_name_keeps_the_value_it_had() {
    let [light, dark] = themes(STYLE);
    for (name, was_light, was_dark) in BEFORE {
        assert_eq!(light.get(name), Some(&hex(was_light)), "{name} in the light theme");
        assert_eq!(dark.get(name), Some(&hex(was_dark)), "{name} in the dark theme");
    }
}

/// D120's roles (PDR-0008; the v5 mock-up the decider accepted on 2026-11-26), each in both themes.
const ROLES: [&str; 26] = [
    "--color-canvas",
    "--color-surface",
    "--color-sunken",
    "--color-raised",
    "--color-hover",
    "--color-pressed",
    "--color-tint",
    "--color-divider",
    "--color-edge",
    "--color-text",
    "--color-text-soft",
    "--color-text-faint",
    "--color-accent",
    "--color-accent-hover",
    "--color-on-accent",
    "--color-success",
    "--color-warning",
    "--color-warning-ground",
    "--color-success-ground",
    "--color-record",
    "--color-destructive",
    "--color-on-destructive",
    "--color-private",
    "--color-private-ground",
    "--color-voice-you",
    "--color-voice-others",
];

/// Each pair a component draws, and its threshold (WCAG 2.2): words 4.5:1 (1.4.3); an edge, a voice's
/// trace, a recording's dot, the focus ring 3:1 (1.4.11).
const ROLE_PAIRS: [(&str, &str, f64); 39] = [
    ("--color-text", "--color-canvas", 4.5),
    ("--color-text", "--color-surface", 4.5),
    ("--color-text", "--color-raised", 4.5),
    ("--color-text", "--color-hover", 4.5),
    ("--color-text", "--color-pressed", 4.5),
    ("--color-text", "--color-tint", 4.5),
    ("--color-text", "--color-warning-ground", 4.5),
    ("--color-text", "--color-private-ground", 4.5),
    ("--color-text-soft", "--color-canvas", 4.5),
    ("--color-text-soft", "--color-surface", 4.5),
    ("--color-text-soft", "--color-raised", 4.5),
    ("--color-text-faint", "--color-surface", 4.5),
    ("--color-text-faint", "--color-raised", 4.5),
    ("--color-text-faint", "--color-canvas", 4.5),
    ("--color-text-faint", "--color-sunken", 4.5),
    ("--color-text-faint", "--color-tint", 4.5),
    ("--color-accent", "--color-surface", 4.5),
    ("--color-accent", "--color-tint", 4.5),
    ("--color-on-accent", "--color-accent", 4.5),
    ("--color-on-accent", "--color-accent-hover", 4.5),
    ("--color-on-destructive", "--color-destructive", 4.5),
    ("--color-success", "--color-surface", 4.5),
    // A chip's words on its ground (D120 2b): success on its own, the neutral one's soft text on the sunken ground.
    ("--color-success", "--color-success-ground", 4.5),
    ("--color-text-soft", "--color-sunken", 4.5),
    ("--color-warning", "--color-warning-ground", 4.5),
    ("--color-private", "--color-private-ground", 4.5),
    ("--color-private", "--color-surface", 4.5),
    ("--color-edge", "--color-surface", 3.0),
    ("--color-edge", "--color-canvas", 3.0),
    // The chosen tab's edge on its list's sunken band (D123): its state seen by more than a shade (WCAG 1.4.11).
    ("--color-edge", "--color-sunken", 3.0),
    // A neutral chip on a chosen card, its ground the card's tint: edged so that it stands out (#1312's audit).
    ("--color-edge", "--color-tint", 3.0),
    ("--color-accent", "--color-canvas", 3.0),
    // The chosen tab's 2 px line (D154), on the surface and over its list's divider: its state seen by more than a shade
    // (WCAG 1.4.11; the accessibility review, ines, 2026-12-06).
    ("--color-accent", "--color-surface", 3.0),
    ("--color-accent", "--color-divider", 3.0),
    ("--color-record", "--color-surface", 3.0),
    ("--color-voice-you", "--color-surface", 3.0),
    ("--color-voice-others", "--color-surface", 3.0),
    ("--color-voice-you", "--color-canvas", 3.0),
    ("--color-voice-others", "--color-canvas", 3.0),
];

#[test]
fn the_roles_reach_their_contrast_in_both_themes() {
    let themes = themes(STYLE);
    let mut below = Vec::new();
    for (index, theme) in themes.iter().enumerate() {
        for role in ROLES {
            assert!(theme.contains_key(role), "theme {index}: {role} is no colour of the tokens");
        }
        for (front, ground, need) in ROLE_PAIRS {
            let ratio = contrast(theme[front], theme[ground]);
            if ratio < need {
                below.push(format!("theme {index}: {front} on {ground} {ratio:.2} < {need}"));
            }
        }
    }
    assert_eq!(below, Vec::<String>::new());
}

/// What axe-core leaves « to a person » (D179; its `incomplete` color-contrast in the e2e's full run at 646e6285): text
/// over the first run's halos, in a dialog over its backdrop, in a menu or a tooltip laid over the page, on a chosen
/// card. Each node, the roles it is drawn in, its threshold (WCAG 2.2 SC 1.4.3: small text 4.5:1), judged here.
const TO_A_PERSON: [(&str, &str, &str, f64); 13] = [
    ("#welcome-heading", "--color-text", "--color-surface", 4.5),
    ("the first run's picture, « Vous »", "--color-voice-you", "--color-surface", 4.5),
    (
        "the first run's picture, « Les autres »",
        "--color-voice-others",
        "--color-surface",
        4.5,
    ),
    ("#first-sound-heading", "--color-text", "--color-surface", 4.5),
    (
        "#first-sound > .says, .first-side > span",
        "--color-text-soft",
        "--color-surface",
        4.5,
    ),
    ("dialog > p", "--color-text", "--color-raised", 4.5),
    ("dialog > .says, #channel-address-said", "--color-text-soft", "--color-raised", 4.5),
    ("#share-confidential > span", "--color-private", "--color-surface", 4.5),
    (
        "#confidential-left-tip > .tip-says, a toast's words",
        "--color-surface",
        "--color-text",
        4.5,
    ),
    ("a chosen engine card's .name", "--color-text", "--color-tint", 4.5),
    ("a chosen engine card's .where", "--color-text-soft", "--color-tint", 4.5),
    ("an engine card's .name", "--color-text", "--color-surface", 4.5),
    ("an engine card's .where", "--color-text-soft", "--color-surface", 4.5),
];

/// Each ratio of ROLE_PAIRS and TO_A_PERSON, light and dark, as `tests/contrasts.txt` records it (D179): a token
/// changed changes the record, read in the diff by whoever reviews it.
fn contrasts_recorded() -> String {
    let [light, dark] = themes(STYLE);
    let line = |front: &str, ground: &str, need: f64| {
        format!(
            "{front} on {ground}: {:.2} light, {:.2} dark (at least {need})",
            contrast(light[front], light[ground]),
            contrast(dark[front], dark[ground])
        )
    };
    let mut said = String::from("# tests/look.rs's contrasts (D179), written by it: each pair a component draws (ROLE_PAIRS)\n");
    for (front, ground, need) in ROLE_PAIRS {
        said += &line(front, ground, need);
        said.push('\n');
    }
    said += "# what axe-core leaves to a person (TO_A_PERSON)\n";
    for (node, front, ground, need) in TO_A_PERSON {
        said += &format!("{node}: {}\n", line(front, ground, need));
    }
    said
}

#[test]
fn what_axe_leaves_to_a_person_is_judged_here_and_every_ratio_recorded() {
    let themes = themes(STYLE);
    let mut below = Vec::new();
    for (index, theme) in themes.iter().enumerate() {
        for (node, front, ground, need) in TO_A_PERSON {
            let ratio = contrast(theme[front], theme[ground]);
            if ratio < need {
                below.push(format!("theme {index}: {node}, {front} on {ground} {ratio:.2} < {need}"));
            }
        }
    }
    assert_eq!(below, Vec::<String>::new());
    let said = contrasts_recorded();
    // Checked out with CRLF on Windows (as tests/design.rs reads its files): compared with Unix line ends.
    let kept = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/contrasts.txt"))
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(kept == said, "tests/contrasts.txt is not what the tokens give: write it as\n{said}");
}

/// PDR-0008: « Vous » the accent's blue; « Les autres » teal in the light theme, golden amber in the dark
/// one; green success alone, no voice; red a recording's and a deletion's, the same red.
#[test]
fn each_colour_says_one_thing() {
    let [light, dark] = themes(STYLE);
    for (index, theme) in [&light, &dark].into_iter().enumerate() {
        assert_eq!(theme["--color-voice-you"], theme["--color-accent"], "theme {index}");
        assert_ne!(
            theme["--color-voice-others"], theme["--color-success"],
            "theme {index}: green is no voice"
        );
        assert_eq!(theme["--color-destructive"], theme["--color-record"], "theme {index}");
    }
    // Teal: green and blue over red; golden amber: red over green over blue.
    let [r, g, b] = light["--color-voice-others"];
    assert!(g > r && b > r, "light « Les autres » is no teal: {r} {g} {b}");
    let [r, g, b] = dark["--color-voice-others"];
    assert!(r > g && g > b, "dark « Les autres » is no golden amber: {r} {g} {b}");
}

/// A component reads a role or a scale, never a primitive nor one of the window's older names: the names
/// it may read, by their prefix.
const READ: [&str; 8] = ["--color-", "--sp-", "--r-", "--fs-", "--d-", "--e", "--font-", "--ease-"];

fn read_outside_the_roles(style: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (selector, body) in rules(style) {
        for read in body.split("var(").skip(1) {
            let name = read.split([')', ',']).next().unwrap_or_default().trim();
            if !READ.iter().any(|prefix| name.starts_with(prefix)) {
                found.push(format!("{selector}: {name}"));
            }
        }
    }
    found
}

#[test]
fn a_component_reads_roles_and_scales_alone() {
    for drawn in [
        ".button",
        ".banner",
        ".dialog",
        ".engine-card",
        ".chip",
        ".option-card",
        ".progress",
        ".toast",
        ".tabs",
        ".tab",
    ] {
        assert!(
            rules(COMPONENTS).iter().any(|(selector, _)| selector.starts_with(drawn)),
            "{drawn} is not drawn"
        );
    }
    assert_eq!(outside_the_tokens(COMPONENTS), Vec::<String>::new());
    assert_eq!(read_outside_the_roles(COMPONENTS), Vec::<String>::new());
    let wrong = read_outside_the_roles(".a { color: var(--ink); background: var(--gray-25); border-color: var(--color-edge); }");
    assert_eq!(wrong, [".a: --ink", ".a: --gray-25"]);
}

/// PDR-0008 §2: the components' red is a recording's or a deletion's, each by its role and its selector.
#[test]
fn a_components_red_is_a_recording_or_a_deletion() {
    let mut found = Vec::new();
    for (selector, body) in rules(COMPONENTS) {
        let record = body.contains("--color-record");
        let destructive = body.contains("--color-destructive") || body.contains("--color-on-destructive");
        if record && !selector.split(',').all(|one| one.trim().starts_with(".button.record")) {
            found.push(format!("{selector}: a recording's red"));
        }
        if destructive && !selector.split(',').all(|one| one.trim().starts_with(".button.destructive")) {
            found.push(format!("{selector}: a deletion's red"));
        }
    }
    assert_eq!(found, Vec::<String>::new());
}

/// The rules whose selector list names `one`, an `:is(…)` read as the list it holds: each body, in order. A rule
/// inside `@media` holds only when its query does: it is left out.
fn bodies_of(style: &str, one: &str) -> Vec<String> {
    rules(style)
        .into_iter()
        .filter(|(selectors, _)| {
            !selectors.contains('@')
                && selectors
                    .replace(":is(", "")
                    .replace(')', "")
                    .split(',')
                    .any(|part| part.trim() == one)
        })
        .map(|(_, body)| body)
        .collect()
}

/// What the last of those rules gives `name`.
fn given(style: &str, one: &str, name: &str) -> Option<String> {
    bodies_of(style, one)
        .iter()
        .filter_map(|body| {
            body.split(';')
                .filter_map(|part| part.split_once(':'))
                .rfind(|(key, _)| key.trim() == name)
                .map(|(_, value)| value.trim().to_string())
        })
        .next_back()
}

/// D120 2b: a chip in five tones — neutral, accent, success, private, warning —, its words on its own ground,
/// 4.5:1 in both themes (WCAG 2.2, 1.4.3): v5's success on a 14 % tint was 4.46:1 in the light theme, so its
/// ground is a primitive, the same in every place it is laid. The window's older chips (`.chip.live`, `.gone`…)
/// keep window.css's: a tone is what makes a chip the design system's.
#[test]
fn a_chip_says_its_tone_and_its_words_read_on_it() {
    let themes = themes(STYLE);
    let mut below = Vec::new();
    for tone in ["neutral", "accent", "success", "private", "warning"] {
        let chip = format!(".chip.{tone}");
        let text = given(COMPONENTS, &chip, "color").unwrap_or_else(|| panic!("{chip}: no colour"));
        let ground = given(COMPONENTS, &chip, "background").unwrap_or_else(|| panic!("{chip}: no ground"));
        for (index, theme) in themes.iter().enumerate() {
            let (Some(a), Some(b)) = (value(&text, theme), value(&ground, theme)) else {
                below.push(format!("theme {index}, {chip}: {text} on {ground} cannot be read"));
                continue;
            };
            let ratio = contrast(a, b);
            if ratio < 4.5 {
                below.push(format!("theme {index}, {chip}: {ratio:.2}"));
            }
        }
    }
    assert_eq!(below, Vec::<String>::new());
    // Each tone its own words and ground: a tone that reads well in another's colour says the wrong thing (sam's
    // mutant L5 on #1312, the warning in --color-text-faint).
    for (tone, words, ground) in [
        ("neutral", "--color-text-soft", "--color-sunken"),
        ("accent", "--color-accent", "--color-tint"),
        ("success", "--color-success", "--color-success-ground"),
        ("private", "--color-private", "--color-private-ground"),
        ("warning", "--color-warning", "--color-warning-ground"),
    ] {
        let chip = format!(".chip.{tone}");
        assert_eq!(given(COMPONENTS, &chip, "color"), Some(format!("var({words})")), "{chip}");
        assert_eq!(given(COMPONENTS, &chip, "background"), Some(format!("var({ground})")), "{chip}");
    }
    // The older chips are not the design system's: no rule of components.css names `.chip` alone.
    assert!(
        bodies_of(COMPONENTS, ".chip").is_empty(),
        "components.css restyles the window's older chips"
    );
}

/// D120 2b, after v5's `.ico`: a button's icon and a banner's drawn at a 1.75 stroke; window.css's `.glyph` stays at 2
/// until each screen comes over. A button pressed sinks by a pixel; an engine card's edge is 1.5 px.
#[test]
fn an_icon_is_drawn_at_its_stroke_a_press_sinks_a_card_is_edged() {
    assert_eq!(given(COMPONENTS, ".button svg", "stroke-width").as_deref(), Some("1.75"));
    let banner = rules(COMPONENTS)
        .into_iter()
        .filter(|(selector, _)| selector.contains(".banner.info") && selector.ends_with("> svg"))
        .find_map(|(_, body)| {
            body.split(';')
                .filter_map(|part| part.split_once(':'))
                .rfind(|(key, _)| key.trim() == "stroke-width")
                .map(|(_, value)| value.trim().to_string())
        });
    assert_eq!(banner.as_deref(), Some("1.75"));
    assert_eq!(given(COMPONENTS, ".button:active", "transform").as_deref(), Some("translateY(1px)"));
    // A disabled button does not sink: it cannot be pressed (sam's mutant L6 on #1312).
    assert_eq!(given(COMPONENTS, ".button[disabled]:active", "transform").as_deref(), Some("none"));
    assert!(
        given(COMPONENTS, ".engine-card", "border").is_some_and(|border| border.starts_with("1.5px solid")),
        "{:?}",
        given(COMPONENTS, ".engine-card", "border")
    );
}

/// D120 2b: a dialog pops in (`--d-slow`) and a toast (`--d-base`), both scaling from .98 with the ease out, and
/// neither moves for who asked the system for less motion (WCAG 2.2, 2.3.3). No spring: nothing overshoots.
#[test]
fn a_dialog_and_a_toast_pop_and_not_for_who_asked_for_less_motion() {
    let style = without_css_comments(COMPONENTS);
    assert_eq!(
        given(COMPONENTS, ".dialog", "animation").as_deref(),
        Some("pop var(--d-slow) var(--ease-out)")
    );
    assert_eq!(
        given(COMPONENTS, ".toast", "animation").as_deref(),
        Some("pop var(--d-base) var(--ease-out)")
    );
    assert!(
        style.contains("@keyframes pop { from { transform: scale(.98); opacity: 0; } }"),
        "the pop"
    );
    assert!(
        style.contains("@media (prefers-reduced-motion: reduce) { .dialog, .toast { animation: none; } }"),
        "less motion"
    );
    // D177: v5's `--ease-spring` is a token of the scale; no rule reads it, so nothing overshoots.
    let read = |css: &str| without_css_comments(css).contains("var(--ease-spring)");
    assert!(!read(STYLE) && !read(COMPONENTS) && !read(OUTSIDE), "a spring overshoots");
}

/// #1310: a card's radio is drawn by the design system, not by the platform, whose unchecked ring WebKitGTK draws at
/// 1.57:1 in light and 1.84:1 in dark. Its ring is the edge role, which ROLE_PAIRS holds at 3:1 on the surface
/// (WCAG 2.2 SC 1.4.11); checked, the accent's ring and dot.
#[test]
fn a_cards_radio_is_ringed_in_the_edge_role() {
    for one in [".engine-card input", ".option-card input"] {
        assert_eq!(given(COMPONENTS, one, "appearance").as_deref(), Some("none"), "{one}");
        assert_eq!(given(COMPONENTS, one, "-webkit-appearance").as_deref(), Some("none"), "{one}");
        let border = given(COMPONENTS, one, "border").unwrap_or_default();
        assert!(border.ends_with("solid var(--color-edge)"), "{one}: {border}");
        let checked = format!("{one}:checked");
        assert_eq!(
            given(COMPONENTS, &checked, "border-color").as_deref(),
            Some("var(--color-accent)"),
            "{checked}"
        );
        let dot = given(COMPONENTS, &checked, "background").unwrap_or_default();
        assert!(dot.contains("var(--color-accent)"), "{checked}: {dot}");
    }
    assert!(ROLE_PAIRS.contains(&("--color-edge", "--color-surface", 3.0)));
}

/// #1312's audit against mock-up v5: a component's class may share a name with one of window.css's global rules —
/// the window's own, until its screens come over — only if the component sets again each property that rule sets:
/// `.progress .label` took window.css's `.label` capitals and letter-spacing. The chip's icon at 16 px, as v5's
/// `.ico`; the toast 12 px above the content pane's foot (D161's first criterion, which replaces v5's 72 px above the
/// window's foot; the e2e holds its box clear of every control); a card's radio
/// centred on its name's line; a neutral chip on a chosen card edged in the edge role.
#[test]
fn a_component_takes_no_global_class_and_sits_as_v5_sets_it() {
    let names = |body: &str| -> Vec<String> {
        body.split(';')
            .filter_map(|part| part.split_once(':'))
            .map(|(key, _)| key.trim().to_string())
            .collect()
    };
    let component = rules(COMPONENTS);
    let mut leaks = vec![];
    for (selectors, body) in rules(OUTSIDE) {
        for one in selectors.split(',').map(str::trim) {
            if !(one.starts_with('.') && one[1..].chars().all(|c| c.is_ascii_alphanumeric() || c == '-')) {
                continue;
            }
            let wearing: Vec<&(String, String)> = component
                .iter()
                .filter(|(theirs, _)| {
                    theirs
                        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '.'))
                        .any(|part| part.split('.').skip(1).any(|class| format!(".{class}") == one))
                })
                .collect();
            if wearing.is_empty() {
                continue;
            }
            // The classes it is worn with in one compound (`.button.primary`): their rules apply to it too.
            let with: Vec<String> = wearing
                .iter()
                .flat_map(|(theirs, _)| {
                    theirs
                        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '.'))
                        .filter(|compound| compound.split('.').skip(1).any(|class| format!(".{class}") == one))
                        .flat_map(|compound| compound.split('.').skip(1).map(|class| format!(".{class}")).collect::<Vec<_>>())
                        .collect::<Vec<_>>()
                })
                .collect();
            let set: Vec<String> = component
                .iter()
                .filter(|(theirs, _)| {
                    theirs
                        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '.'))
                        .any(|compound| {
                            let classes: Vec<String> = compound.split('.').skip(1).map(|class| format!(".{class}")).collect();
                            !classes.is_empty() && classes.iter().all(|class| with.contains(class))
                        })
                })
                .flat_map(|(_, theirs)| names(theirs))
                .collect();
            let set_again = |name: &String| {
                set.contains(name)
                    || (name.starts_with("font-") && set.iter().any(|s| s == "font"))
                    || (name.starts_with("padding") && set.iter().any(|s| s == "padding"))
                    || (name.starts_with("margin") && set.iter().any(|s| s == "margin"))
                    || (name == "min-height" && set.iter().any(|s| s == "height"))
            };
            leaks.extend(
                names(&body)
                    .into_iter()
                    .filter(|name| !set_again(name))
                    .map(|name| format!("{one} {name}")),
            );
        }
    }
    assert_eq!(leaks, Vec::<String>::new());
    assert_eq!(given(COMPONENTS, ".chip.warning > svg", "width").as_deref(), Some("16px"));
    assert_eq!(given(COMPONENTS, ".chip.warning > svg", "height").as_deref(), Some("16px"));
    assert_eq!(given(COMPONENTS, ".toast", "bottom").as_deref(), Some("var(--sp-3)"));
    assert_eq!(given(COMPONENTS, ".engine-card input", "align-self").as_deref(), Some("center"));
    // Read by its selector as written: `bodies_of` unfolds `:is()`, which would cut `:has()`.
    let edged = rules(COMPONENTS)
        .into_iter()
        .find(|(selector, _)| selector == ".engine-card:has(input:checked) .chip.neutral")
        .and_then(|(_, body)| {
            body.split(';')
                .filter_map(|part| part.split_once(':'))
                .find(|(key, _)| key.trim() == "outline")
                .map(|(_, value)| value.trim().to_string())
        })
        .unwrap_or_default();
    assert!(edged.ends_with("solid var(--color-edge)"), "{edged}");
}

/// D154's one tab component, as v5 draws the meeting's tabs (the coordinator, 2026-12-06): the list a 1 px
/// `--color-divider` line and no ground, each tab its words in the soft text, no side border, the chosen one in the
/// text's colour on a 2 px `--color-accent` line — its state on a line of 3:1 at least (ROLE_PAIRS), no longer on a
/// band of 1.05:1 (WCAG 1.4.11). 32 px high as every control (D89); its focus ring the accent's, also when reached by
/// an arrow (#1313). Fluent's TabList, Primer's UnderlineNav and Otter's Summary/Transcript tabs underline.
#[test]
fn a_tab_is_underlined_the_chosen_one_in_the_accent() {
    assert_eq!(
        given(COMPONENTS, ".tabs", "border-bottom").as_deref(),
        Some("1px solid var(--color-divider)")
    );
    assert_eq!(given(COMPONENTS, ".tabs", "background"), None, "a tab list has no ground");
    assert_eq!(given(COMPONENTS, ".tab", "color").as_deref(), Some("var(--color-text-soft)"));
    assert_eq!(given(COMPONENTS, ".tab", "height").as_deref(), Some("32px"));
    assert_eq!(
        given(COMPONENTS, ".tab", "border").as_deref(),
        Some("0"),
        "no tab has a side border"
    );
    assert_eq!(given(COMPONENTS, ".tab", "border-bottom").as_deref(), Some("2px solid transparent"));
    let chosen = rules(COMPONENTS)
        .into_iter()
        .find(|(selector, _)| selector == ".tab[aria-selected=\"true\"]")
        .map(|(_, body)| body)
        .unwrap_or_default();
    for (name, value) in [("border-bottom-color", "var(--color-accent)"), ("color", "var(--color-text)")] {
        assert!(chosen.contains(&format!("{name}: {value}")), "the chosen tab: {name}: {chosen}");
    }
    for raised in ["background", "box-shadow", "border-color"] {
        assert!(
            !chosen.contains(&format!("{raised}:")),
            "the chosen tab is not raised: {raised}: {chosen}"
        );
    }
    let ring = rules(COMPONENTS)
        .into_iter()
        .find(|(selector, _)| selector.contains(".tab:focus-visible") && selector.contains("[data-keys] .tab:focus"))
        .map(|(_, body)| body)
        .unwrap_or_default();
    assert!(ring.contains("var(--color-accent)"), "a tab's focus ring: {ring}");
}

/// D153: a meeting's making is drawn by the design system's progress card (`components.css`'s `.progress`, the
/// audit's F1): the window keeps no rule of its own for the old card.
#[test]
fn a_making_is_the_design_systems_progress_card() {
    let window = without_css_comments(include_str!("../ui/window.css"));
    assert!(!window.contains(".card.making"), "a `.card.making` rule is left in window.css");
}

/// D152 (the UX audit's M2, D124's « monospace only for keys »): a date, a time, a length or a size is written in the
/// text face, its figures tabular; the window keeps `monospace` for a key alone (`.keys`).
#[test]
fn monospace_is_for_keys_alone() {
    let set: Vec<String> = rules(include_str!("../ui/window.css"))
        .into_iter()
        .filter(|(selector, body)| body.contains("monospace") && selector != ".keys")
        .map(|(selector, _)| selector)
        .collect();
    assert_eq!(
        set,
        Vec::<String>::new(),
        "rules of window.css setting monospace other than `.keys`"
    );
}

/// D159: a meeting's marks coloured by the state they say, from the existing roles alone. The map from each mark's
/// rule to its role; the e2e's `marks_coloured` measures the colours computed, their contrast on what is under them
/// and each state's shape. This only keeps the map from drifting: a rule renamed or given another colour.
const MARK_ROLES: [(&str, &str); 8] = [
    (".marks", "--color-text-soft"),
    (".marks .mark.locked", "--color-private"),
    (".chip.locked", "--color-private"),
    (".chip.live", "--color-record"),
    (".chip.cut", "--color-warning"),
    (".chip.making", "--color-accent"),
    (".chip.making.failed", "--color-warning"),
    (".chip.gone", "--color-text-soft"),
];

#[test]
fn each_mark_is_the_colour_of_its_role() {
    let rules = rules(include_str!("../ui/window.css"));
    let wrong: Vec<String> = MARK_ROLES
        .iter()
        .filter(|(selector, role)| {
            let colour = rules
                .iter()
                .filter(|(written, _)| written == selector)
                .flat_map(|(_, body)| body.split(';').filter_map(|one| one.split_once(':')))
                .rfind(|(key, _)| key.trim() == "color")
                .map(|(_, value)| value.trim().to_string());
            colour.as_deref() != Some(&format!("var({role})"))
        })
        .map(|(selector, role)| format!("{selector} is not var({role})"))
        .collect();
    assert_eq!(wrong, Vec::<String>::new());
}

/// D159 3: the ring on a row whose minutes are being made, its arc the accent and its track the edge. The e2e's
/// `ring_on_row` measures them computed and their contrast; this keeps the rules from drifting.
#[test]
fn the_rows_ring_is_the_accent_on_the_edge() {
    let rules = rules(include_str!("../ui/window.css"));
    let stroke = |selector: &str| {
        rules
            .iter()
            .filter(|(written, _)| written == selector)
            .flat_map(|(_, body)| body.split(';').filter_map(|one| one.split_once(':')))
            .rfind(|(key, _)| key.trim() == "stroke")
            .map(|(_, value)| value.trim().to_string())
    };
    assert_eq!(
        [stroke(".ring .arc"), stroke(".ring .track")],
        [Some("var(--color-accent)".to_string()), Some("var(--color-edge)".to_string())]
    );
}

/// D179: forced colours (CSS Color Adjust 1 §3, https://www.w3.org/TR/css-color-adjust-1/#forced-colors-mode): a
/// contrast theme — Windows', WebView2's — repaints every colour in the system's palette and draws no `box-shadow`, so a
/// control drawn by its ground alone, or a ring drawn by a shadow, is gone (window.css's fields ring by a shadow,
/// `outline: none`). The rules held under `@media (forced-colors: active)`, one per block as the reduced motion's are:
/// each selector of its list, with its body.
fn under_forced_colours(style: &str) -> Vec<(String, String)> {
    rules(style)
        .into_iter()
        .filter_map(|(selector, body)| {
            let list = selector.strip_prefix("@media (forced-colors: active) {")?.to_string();
            Some(selector_list(&list).into_iter().map(move |one| (one, body.clone())))
        })
        .flatten()
        .collect()
}

/// A selector list cut at its commas, never at one inside `:not(…)`, `:is(…)` or `:has(…)`.
fn selector_list(list: &str) -> Vec<String> {
    let (mut all, mut one, mut depth) = (Vec::new(), String::new(), 0);
    for c in list.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                all.push(one.trim().to_string());
                one.clear();
                continue;
            }
            _ => {}
        }
        one.push(c);
    }
    all.push(one.trim().to_string());
    all
}

/// Whether a rule held under forced colours gives `one` one of `properties` in one of `colours`, the system's.
fn forced_gives(forced: &[(String, String)], one: &str, properties: &[&str], colours: &[&str]) -> bool {
    forced.iter().filter(|(selector, _)| selector == one).any(|(_, body)| {
        body.split(';').filter_map(|part| part.split_once(':')).any(|(key, value)| {
            properties.contains(&key.trim())
                && value
                    .to_lowercase()
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .any(|word| colours.contains(&word))
        })
    })
}

/// What a person sees as a control, each given a border of the system's under forced colours (D179): the design
/// system's button, the window's icon button, a tab, a field. A word that acts — a time, a name, a session's row — keeps
/// the words a contrast theme paints, as a link does.
const BORDERED_WHEN_FORCED: [&str; 6] = [
    ".button",
    ".icon-button",
    ".tab",
    "input:not([type=checkbox], [type=radio], [type=button], [type=submit])",
    "select",
    "textarea",
];

/// D202: a voice's mark is a dot, a ring or a square in the voice's colour (D201's drawing, 3, WCAG 1.4.1). Forced colours
/// drop a background (CSS Color Adjust 1 §3.1), and the dot and the square are drawn by theirs: the mark opts out, its
/// `currentColor` then the system's text colour. WebKitGTK, the e2e's engine, keeps no `forced-color-adjust` in its CSSOM:
/// the rule is read here.
#[test]
fn under_forced_colours_a_voices_mark_keeps_its_fill() {
    let forced = under_forced_colours(STYLE);
    assert!(
        forced.iter().any(|(selector, body)| selector == ".voice-mark"
            && body
                .split(';')
                .filter_map(|part| part.split_once(':'))
                .any(|(key, value)| key.trim() == "forced-color-adjust" && value.trim() == "none")),
        ".voice-mark: no `forced-color-adjust: none` under forced colours"
    );
}

/// #1770 F3: a step of the progress card is a pill drawn by its ground, linked to the next by a line drawn by its
/// background. Forced colours drop both (CSS Color Adjust 1 §3.1): the pill keeps an edge and the link a line, each in the
/// system's text colour; the states stay said by their words and the check (WCAG 2.2 SC 1.4.1).
#[test]
fn under_forced_colours_each_step_keeps_its_pill_and_its_link() {
    let forced = under_forced_colours(STYLE);
    assert!(
        forced_gives(&forced, ".progress .stage", &["border", "border-color"], &["canvastext"]),
        ".progress .stage: no border in CanvasText under forced colours"
    );
    assert!(
        forced_gives(
            &forced,
            ".progress .stage + .stage::before",
            &["border-top", "border"],
            &["canvastext"]
        ),
        ".progress .stage + .stage::before: no line in CanvasText under forced colours"
    );
}

/// D230: the recording bar is a pill drawn by its ground and its shadow, in a clear window. Forced colours drop the shadow
/// and paint the ground Canvas (CSS Color Adjust 1 §3.1), so the pill — and the sound check the small window draws in its
/// place — keeps an edge in the system's text colour; « Stop »'s square is drawn by its background, and opts out as a
/// voice's mark does, its `currentColor` then the button's text colour. Read here: WebKitGTK keeps no
/// `forced-color-adjust` in its CSSOM.
#[test]
fn under_forced_colours_the_recording_bar_keeps_its_edge_and_stop_its_square() {
    let forced = under_forced_colours(STYLE);
    for one in [".recording-bar", "body.small-window .check-sound"] {
        assert!(
            forced_gives(&forced, one, &["border", "border-color"], &["canvastext"]),
            "{one}: no border in CanvasText under forced colours"
        );
    }
    assert!(
        forced.iter().any(|(selector, body)| selector == ".recording-bar .stop-square"
            && body
                .split(';')
                .filter_map(|part| part.split_once(':'))
                .any(|(key, value)| key.trim() == "forced-color-adjust" && value.trim() == "none")),
        ".recording-bar .stop-square: no `forced-color-adjust: none` under forced colours"
    );
}

#[test]
fn under_forced_colours_each_control_keeps_its_border_and_each_ring_its_outline() {
    let forced = under_forced_colours(STYLE);
    let mut missing = Vec::new();
    for one in BORDERED_WHEN_FORCED {
        if !forced_gives(&forced, one, &["border", "border-color"], &["buttonborder", "canvastext"]) {
            missing.push(format!("{one}: no border in ButtonBorder or CanvasText"));
        }
    }
    // Every tab now bordered alike, the chosen one says it by its line in the system's highlight.
    if !forced_gives(
        &forced,
        ".tab[aria-selected=\"true\"]",
        &["border-bottom", "border-bottom-color"],
        &["highlight"],
    ) {
        missing.push(".tab[aria-selected=\"true\"]: no line in Highlight".to_string());
    }
    // Each focus ring a shadow alone draws — its outline taken away —, outside forced colours, given an outline in
    // Highlight. A shadow beside an outline (the toast's tint) leaves that outline, which forced colours keep.
    let mut rings = 0;
    for (selector, body) in rules(STYLE).into_iter().filter(|(selector, _)| !selector.starts_with('@')) {
        let given = |name: &str| {
            body.split(';')
                .filter_map(|part| part.split_once(':'))
                .rfind(|(key, _)| key.trim() == name)
                .map(|(_, value)| value.trim().to_string())
        };
        let shadow_alone = given("box-shadow").is_some_and(|v| v != "none") && given("outline").as_deref() == Some("none");
        for one in selector_list(&selector)
            .into_iter()
            .filter(|one| shadow_alone && one.contains(":focus"))
        {
            rings += 1;
            if !forced_gives(&forced, &one, &["outline", "outline-color"], &["highlight"]) {
                missing.push(format!("{one}: its ring is a shadow alone, no outline in Highlight"));
            }
        }
    }
    assert!(rings >= 3, "{rings} rings drawn by a shadow alone: the field's three are not read");
    // D196 (#1589): a setting's select draws no outline of its own under forced colours (window.css, one ring per
    // focus): its pill's ring is the field's, so it too is drawn in Highlight, not in the colour forced on the accent.
    if !forced_gives(
        &forced,
        ".setting:has(select:focus-visible)",
        &["outline", "outline-color"],
        &["highlight"],
    ) {
        missing.push(".setting:has(select:focus-visible): its select's ring, no outline in Highlight".to_string());
    }
    assert_eq!(missing, Vec::<String>::new());
}

/// D228, criterion 1: the first run's first screen draws D218's « Direction 1 » — the empty pane's picture
/// (`emptyPicture`, D163) —, its voices' bars in `--color-voice-you` and `--color-voice-others` and no colour value of
/// its own, in both themes, since each rule of it reads the tokens alone.
#[test]
fn the_first_runs_picture_is_direction_1_in_the_voices_colours() {
    assert!(
        include_str!("../ui/first-run.js").contains("made.append(emptyPicture(), heading,"),
        "the first screen draws the empty pane's « Direction 1 »"
    );
    let drawn: Vec<_> = rules(include_str!("../ui/window.css"))
        .into_iter()
        .filter(|(selector, _)| selector.starts_with(".empty-picture"))
        .collect();
    let read = |selector: &str| {
        drawn
            .iter()
            .find(|(one, _)| one == selector)
            .map(|(_, body)| body.trim().to_string())
    };
    assert_eq!(read(".empty-picture .you").as_deref(), Some("fill: var(--color-voice-you);"));
    assert_eq!(read(".empty-picture .others").as_deref(), Some("fill: var(--color-voice-others);"));
    let own: Vec<_> = drawn
        .iter()
        .filter(|(_, body)| body.contains('#') || body.contains("rgb") || body.contains("hsl"))
        .map(|(selector, _)| selector.clone())
        .collect();
    assert_eq!(own, Vec::<String>::new(), "a colour value of its own");
}

/// D228, criterion 3: « Les autres » wears one colour in the whole window — the legend, the waveform, the meters,
/// the lines —, `--color-voice-others`, each rule named; and no rule of theirs reads another colour.
#[test]
fn les_autres_wears_one_colour_everywhere() {
    let window = rules(include_str!("../ui/window.css"));
    let named = [
        (".relief .remote", "fill"),
        (".drawn .legend .remote", "color"),
        (".wave .col i.down", "background"),
        (".who.remote", "color"),
        (".page-meter > .remote", "color"),
        (
            "#level-others > i, .page-level.others > i, .check-source.far .check-track > i",
            "background",
        ),
        (".first-row[data-side=\"far\"] .first-meter > i", "background"),
        (".empty-picture .others", "fill"),
    ];
    let mut wrong = Vec::new();
    for (selector, property) in named {
        let body = window.iter().find(|(one, _)| one == selector).map(|(_, body)| body.as_str());
        if !body.is_some_and(|body| body.contains(&format!("{property}: var(--color-voice-others)"))) {
            wrong.push(format!("{selector}: {body:?}"));
        }
    }
    // Any other rule of theirs, none in another colour (the success green, `--ok`, until D228).
    for (selector, body) in &window {
        let theirs = selector.contains(".remote") || selector.contains(".others") || selector.contains("far");
        if theirs && (body.contains("var(--ok)") || body.contains("--color-success")) {
            wrong.push(format!("{selector}: {body}"));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

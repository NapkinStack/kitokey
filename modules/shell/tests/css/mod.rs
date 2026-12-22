//! The window's style read as rules, for the tests that read it (look.rs, voice_colours.rs, bar.rs).

pub fn without_css_comments(mut css: &str) -> String {
    let mut kept = String::new();
    while let Some((before, rest)) = css.split_once("/*") {
        kept.push_str(before);
        css = rest.split_once("*/").map_or("", |(_, after)| after);
    }
    kept + css
}

/// Each rule of the style, its selector and its body, comments aside.
pub fn rules(style: &str) -> Vec<(String, String)> {
    without_css_comments(style)
        .split('}')
        .filter_map(|rule| rule.rsplit_once('{'))
        .map(|(selector, body)| (selector.trim().to_string(), body.to_string()))
        .collect()
}

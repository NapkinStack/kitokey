//! The voices' colours: « Direction 1 » and every mark of « Les autres » read the voice tokens alone (D228).

mod css;
use css::rules;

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

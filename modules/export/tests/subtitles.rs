//! D108's SRT and VTT: the transcript as subtitles, each segment a cue between its `start` and its
//! `end`; read back by a subtitle parser (aspasia).

use std::fs;

use aspasia::{Format, SubRipSubtitle, Subtitle, WebVttSubtitle, detect_format_from_str};
use kitokey_export::{Include, Labels, Meeting, srt, vtt};

const TRANSCRIPT: &str = concat!(
    r#"{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"large-v3-turbo","language":"fr"}"#,
    "\n",
    r#"{"type":"segment","speaker":"others","track":"remote","voice":null,"start":4.5,"end":6.07,"text":"a|b <i>c</i> & d --> e"}"#,
    "\n",
    r#"{"type":"segment","speaker":"me","track":"local","voice":null,"start":1.0,"end":4.02,"text":"Bonjour à tous."}"#,
    "\n",
    r#"{"type":"segment","speaker":"me","track":"local","voice":null,"start":3725.5,"end":3727.0,"text":"Après une heure."}"#,
    "\n",
    r#"{"type":"segment","speaker":"others","track":"remote","voice":null,"start":9.0,"end":8.0,"text":"Fin avant le début."}"#,
    "\n",
    r#"{"type":"segment","speaker":"me","track":"local","voice":null,"start":10.0,"end":10.0,"text":"Sans durée."}"#,
    "\n",
    r#"{"type":"complete","duration":3730.0,"made":"2026-11-20T10:05:00+01:00"}"#,
    "\n",
);

fn labels() -> Labels {
    Labels {
        transcript: "Transcription".into(),
        me: "Moi".into(),
        others: "Les <autres> & co".into(),
        time: "Temps".into(),
        speaker: "Qui".into(),
        text: "Texte".into(),
    }
}

fn meeting() -> Meeting {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("transcript.jsonl"), TRANSCRIPT).unwrap();
    Meeting::read(dir.path()).unwrap()
}

fn ms(moment: aspasia::Moment) -> i64 {
    i64::from(moment)
}

#[test]
fn srt_gives_each_segment_a_numbered_cue_between_its_start_and_its_end_in_the_meetings_order() {
    let file = srt(&meeting(), Include::all(), &labels());
    assert!(matches!(detect_format_from_str(&file), Ok(Format::SubRip)), "{file}");
    let read: SubRipSubtitle = file.parse().unwrap();
    let cues: Vec<_> = read.events().iter().map(|e| (e.line_number, ms(e.start), ms(e.end))).collect();
    assert_eq!(
        cues,
        [(1, 1_000, 4_020), (2, 4_500, 6_070), (3, 3_725_500, 3_727_000)],
        "a segment whose end is not after its start is left out: {file}"
    );
    assert!(
        file.starts_with("1\n00:00:01,000 --> 00:00:04,020\n[Moi] Bonjour à tous.\n\n2\n"),
        "{file}"
    );
    assert!(file.contains("\n01:02:05,500 --> 01:02:07,000\n"), "{file}");
}

#[test]
fn vtt_gives_each_segment_a_cue_its_speaker_a_voice_and_its_text_escaped() {
    let file = vtt(&meeting(), Include::all(), &labels(), "fr");
    assert!(file.starts_with("WEBVTT\n\n"), "{file}");
    assert!(matches!(detect_format_from_str(&file), Ok(Format::WebVtt)), "{file}");
    let read: WebVttSubtitle = file.parse().unwrap();
    let cues: Vec<_> = read.events().iter().map(|c| (ms(c.start), ms(c.end), c.text.as_str())).collect();
    assert_eq!(
        cues,
        [
            (1_000, 4_020, "<v Moi>Moi\u{a0}: Bonjour à tous.</v>"),
            (
                4_500,
                6_070,
                "<v Les &lt;autres&gt; &amp; co>Les &lt;autres&gt; &amp; co\u{a0}: a|b &lt;i&gt;c&lt;/i&gt; &amp; d --&gt; e</v>"
            ),
            (3_725_500, 3_727_000, "<v Moi>Moi\u{a0}: Après une heure.</v>"),
        ],
        "{file}"
    );
    // The voice is the speaker's for a machine; most players show none of it (a browser's <track>,
    // libass): the name is said in the cue too, as SDH does, and no markup of the meeting is left raw.
    assert!(
        !file.contains("<i>") && !file.contains("</i>"),
        "a transcript's markup raw in a cue: {file}"
    );
}

#[test]
fn a_vtt_cue_says_its_speaker_in_its_text_punctuated_as_its_language_writes() {
    let english = vtt(&meeting(), Include::all(), &labels(), "en");
    assert!(english.contains("\n<v Moi>Moi: Bonjour à tous.</v>\n"), "{english}");
    let quebec = vtt(&meeting(), Include::all(), &labels(), "fr-CA");
    assert!(quebec.contains("\n<v Moi>Moi\u{a0}: Bonjour à tous.</v>\n"), "{quebec}");
}

#[test]
fn without_speakers_a_cue_is_its_text_alone_and_without_the_transcript_there_is_no_cue() {
    let mut include = Include::all();
    include.speakers = false;
    let srt_file = srt(&meeting(), include, &labels());
    let vtt_file = vtt(&meeting(), include, &labels(), "fr");
    assert!(
        srt_file.starts_with("1\n00:00:01,000 --> 00:00:04,020\nBonjour à tous.\n\n"),
        "{srt_file}"
    );
    assert!(
        vtt_file.contains("\n00:00:01.000 --> 00:00:04.020\nBonjour à tous.\n\n"),
        "{vtt_file}"
    );
    assert!(!srt_file.contains("Moi") && !vtt_file.contains("<v"), "{srt_file}{vtt_file}");

    include.transcript = false;
    assert_eq!(srt(&meeting(), include, &labels()), "");
    assert_eq!(vtt(&meeting(), include, &labels(), "fr"), "WEBVTT\n");
}

/// D212 (#1029): a long segment as a player shows it — two lines a cue at most, 42 characters a line
/// at most (Netflix's English (USA) Timed Text Style Guide; its Subtitle Templates guide gives 42 for most
/// Latin alphabet languages), the speaker's name counted where the
/// cue carries it, lines broken between words —, split into cues in order, inside the segment's time,
/// each lasting in proportion to its characters.
#[test]
fn a_long_segment_becomes_cues_of_two_lines_of_42_characters_timed_in_proportion() {
    let said = "Nous avons revu le prix de lancement avec toute l'équipe commerciale ce matin, \
                et nous pensons qu'il faut garder quarante-neuf euros pour la première année, \
                puis revoir la question en septembre.";
    assert!(said.chars().count() >= 190, "{}", said.chars().count());
    let line = serde_json::json!({"type": "segment", "speaker": "me", "track": "local", "voice": null,
                                  "start": 10.0, "end": 40.0, "text": said});
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("transcript.jsonl"), format!("{line}\n")).unwrap();
    let meeting = Meeting::read(dir.path()).unwrap();
    let srt_file = srt(&meeting, Include::all(), &labels());
    let vtt_file = vtt(&meeting, Include::all(), &labels(), "fr");
    let read_srt: SubRipSubtitle = srt_file.parse().unwrap();
    let read_vtt: WebVttSubtitle = vtt_file.parse().unwrap();
    // Each cue as (start, end, its lines as a player shows them).
    let shown_srt: Vec<(i64, i64, Vec<String>)> = read_srt
        .events()
        .iter()
        .map(|e| (ms(e.start), ms(e.end), e.text.lines().map(str::to_string).collect()))
        .collect();
    let shown_vtt: Vec<(i64, i64, Vec<String>)> = read_vtt
        .events()
        .iter()
        .map(|c| {
            let text = c.text.replace("</v>", "");
            let text = match text.strip_prefix("<v ") {
                Some(rest) => rest.split_once('>').unwrap().1.to_string(),
                None => text,
            };
            (ms(c.start), ms(c.end), text.lines().map(str::to_string).collect())
        })
        .collect();
    for (format, cues, name) in [("srt", &shown_srt, "[Moi] "), ("vtt", &shown_vtt, "Moi\u{a0}: ")] {
        assert!(cues.len() >= 3, "{format}: 200 characters in {} cue(s): {cues:?}", cues.len());
        let mut words = vec![];
        let mut chars = vec![];
        for (at, (start, end, lines)) in cues.iter().enumerate() {
            assert!(
                (1..=2).contains(&lines.len()),
                "{format}: cue {at} has {} lines: {lines:?}",
                lines.len()
            );
            for line in lines {
                assert!(
                    line.chars().count() <= 42,
                    "{format}: a line of {} characters: {line:?}",
                    line.chars().count()
                );
                assert!(
                    !line.starts_with(' ') && !line.ends_with(' '),
                    "{format}: a line broken inside a space: {line:?}"
                );
            }
            assert!(
                10_000 <= *start && start < end && *end <= 40_000,
                "{format}: cue {at} outside the segment: {start}–{end}"
            );
            if at > 0 {
                assert_eq!(*start, cues[at - 1].1, "{format}: cue {at} does not follow the one before");
            }
            let text = lines.join(" ");
            let text = text.strip_prefix(name).unwrap_or(&text).to_string();
            chars.push(text.chars().count() as f64);
            words.extend(text.split(' ').map(str::to_string));
        }
        assert!(
            cues[0].2[0].starts_with(name),
            "{format}: the first cue names its speaker: {cues:?}"
        );
        assert_eq!(words.join(" "), said, "{format}: the words, in order, none cut");
        assert_eq!(
            (cues[0].0, cues.last().unwrap().1),
            (10_000, 40_000),
            "{format}: the segment's time, whole"
        );
        let total: f64 = chars.iter().sum();
        for (at, (start, end, _)) in cues.iter().enumerate() {
            let share = (end - start) as f64 / 30_000.0;
            assert!(
                (share - chars[at] / total).abs() < 0.01,
                "{format}: cue {at} lasts {share:.3} of the segment for {:.3} of its characters",
                chars[at] / total
            );
        }
    }
}

/// D212 (#1029): the limit is 42 characters, the speaker's name counted: a segment of exactly 42 is one
/// line of one cue, one of 43 two lines.
#[test]
fn a_segment_of_42_characters_with_its_speaker_is_one_line_and_of_43_two() {
    for (said, lines) in [
        ("Nous gardons le prix pour cette fois", 1),
        ("Nous gardons le prix pour cette fois.", 2),
    ] {
        let line = serde_json::json!({"type": "segment", "speaker": "me", "track": "local", "voice": null,
                                      "start": 1.0, "end": 4.0, "text": said});
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("transcript.jsonl"), format!("{line}\n")).unwrap();
        let meeting = Meeting::read(dir.path()).unwrap();
        let read_srt: SubRipSubtitle = srt(&meeting, Include::all(), &labels()).parse().unwrap();
        let read_vtt: WebVttSubtitle = vtt(&meeting, Include::all(), &labels(), "fr").parse().unwrap();
        let shown: Vec<(&str, usize, Vec<String>)> = read_srt
            .events()
            .iter()
            .map(|e| ("srt", read_srt.events().len(), e.text.lines().map(str::to_string).collect()))
            .chain(read_vtt.events().iter().map(|c| {
                let text = c.text.replace("</v>", "");
                let text = text
                    .strip_prefix("<v ")
                    .map_or(text.clone(), |rest| rest.split_once('>').unwrap().1.to_string());
                ("vtt", read_vtt.events().len(), text.lines().map(str::to_string).collect())
            }))
            .collect();
        assert_eq!(shown.len(), 2, "one cue each: {shown:?}");
        for (format, cues, shown) in &shown {
            assert_eq!(*cues, 1, "{format}: {said:?} in {cues} cues");
            assert_eq!(
                shown.len(),
                lines,
                "{format}: {} characters with the name: {shown:?}",
                6 + said.chars().count()
            );
            assert!(shown.iter().all(|line| line.chars().count() <= 42), "{format}: {shown:?}");
        }
    }
}

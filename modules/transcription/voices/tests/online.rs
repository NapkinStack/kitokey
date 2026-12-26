//! The voices told by a service (D240), tried against one played here on this machine: what leaves, what is made of
//! each documented shape of answer, and what each failure says. No meeting, no service of anyone's.

mod common;

use std::{
    fs,
    io::{BufRead, BufReader, Cursor, Read, Write},
    net::TcpListener,
    path::Path,
    process::{Command, Output, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use common::{MADE, meeting, voices};
use kitokey_transcription::online::Refused;
use kitokey_voices::{
    Diarizer,
    online::{Asks, Online, asks},
    tell,
};
use serde_json::{Value, json};
use symphonia::{
    core::{
        codecs::audio::{AudioDecoder, AudioDecoderOptions},
        formats::{FormatOptions, FormatReader, TrackType},
        io::MediaSourceStream,
    },
    default::{codecs::FlacDecoder, formats::FlacReader},
};

const KEY: &str = "a-key-of-the-test";
const MODEL: &str = "a-model";

/// Words the service writes of the call: searched for in the folder, the log and the output.
const HEARD: &str = "zirconium-perroquet";

#[derive(Clone, Debug)]
struct Asked {
    line: String,
    head: String,
    body: Vec<u8>,
}

/// One part of the form: its name, its file name, its content.
#[derive(Debug, PartialEq)]
struct Part {
    name: String,
    file: Option<String>,
    content: Vec<u8>,
}

fn quoted(head: &str, field: &str) -> Option<String> {
    let after = head.split_once(&format!("{field}=\""))?.1;
    Some(after.split_once('"')?.0.to_string())
}

fn find(bytes: &[u8], what: &[u8]) -> Option<usize> {
    bytes.windows(what.len()).position(|window| window == what)
}

impl Asked {
    /// The form as it came, in its order. Panics when it is no form: a test then fails.
    fn parts(&self) -> Vec<Part> {
        let boundary = self.head.split_once("boundary=").unwrap().1.lines().next().unwrap().trim();
        let (open, next) = (format!("--{boundary}\r\n"), format!("\r\n--{boundary}"));
        let mut rest = self.body.strip_prefix(open.as_bytes()).expect("the form opens on its boundary");
        let mut parts = Vec::new();
        loop {
            let blank = find(rest, b"\r\n\r\n").expect("a part has a head");
            let head = String::from_utf8(rest[..blank].to_vec()).unwrap();
            let end = blank + 4 + find(&rest[blank + 4..], next.as_bytes()).expect("a part ends on the boundary");
            parts.push(Part {
                name: quoted(&head, " name").unwrap(),
                file: quoted(&head, "filename"),
                content: rest[blank + 4..end].to_vec(),
            });
            rest = &rest[end + next.len()..];
            if rest == b"--\r\n" {
                return parts;
            }
            rest = rest.strip_prefix(b"\r\n").expect("a part follows the boundary");
        }
    }
}

struct Played {
    address: String,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl Played {
    fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }
}

/// No answer for a second.
const SILENT: u16 = 0;
/// The head of an answer and half of it, then nothing for a second.
const STALLED: u16 = 1;
/// The head of an answer and half of it, then the connection closed.
const CUT: u16 = 2;

/// Answers each request with `answer(nth)`: a status, headers of its own, a body.
fn played(answer: impl Fn(usize) -> (u16, &'static str, String) + Send + Sync + 'static) -> Played {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/v1", listener.local_addr().unwrap());
    let asked = Arc::new(Mutex::new(Vec::new()));
    let (kept, answer) = (asked.clone(), Arc::new(answer));
    thread::spawn(move || {
        for stream in listener.incoming() {
            let (asked, answer) = (kept.clone(), answer.clone());
            thread::spawn(move || {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let (mut head, mut length) = (String::new(), 0);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
                        break;
                    }
                    if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        length = value.trim().parse().unwrap();
                    }
                    head.push_str(&line);
                }
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                let nth = {
                    let mut asked = asked.lock().unwrap();
                    let line = head.lines().next().unwrap_or_default().trim_end_matches(" HTTP/1.1").to_string();
                    asked.push(Asked { line, head, body });
                    asked.len() - 1
                };
                let (status, headers, answered) = answer(nth);
                if status == SILENT {
                    thread::sleep(Duration::from_secs(1));
                    return;
                }
                let (said, sent) = match status {
                    STALLED | CUT => (200, &answered[..answered.len() / 2]),
                    _ => (status, &answered[..]),
                };
                let _ = stream.write_all(
                    format!(
                        "HTTP/1.1 {said} Status\r\nContent-Type: application/json\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{sent}",
                        answered.len()
                    )
                    .as_bytes(),
                );
                if status == STALLED {
                    thread::sleep(Duration::from_secs(1));
                }
            });
        }
    });
    Played { address, asked }
}

/// `common::meeting`'s two voices, as each documented service says them.
#[derive(Clone, Copy, Debug)]
enum Shape {
    /// OpenRouter, Deepgram behind it: `words[]` alone, `speaker` a number.
    Words,
    /// OpenRouter, Azure behind it: both, the phrase's voice on its words.
    Both,
    /// Mistral: `segments[]`, `speaker_id` a text, cut shorter than a turn.
    Mistral,
    /// LocalAI: `segments[]`, `speaker` a text.
    Segments,
    /// Together: `speaker_segments[]`, `speaker_id` a text, and segments that name nobody.
    Together,
}

const SHAPES: [Shape; 5] = [Shape::Words, Shape::Both, Shape::Mistral, Shape::Segments, Shape::Together];

/// The true turns: the first voice, the second, the first again.
const TURNS: [(f64, f64, u32); 3] = [(1.0, 4.0, 1), (5.0, 9.0, 0), (10.0, 12.0, 1)];

fn said(shape: Shape) -> String {
    // Cut in pieces of half a second, a tenth of a second of silence between two.
    let cut = |field: &str, speaker: fn(u32) -> Value, text: &str| -> Vec<Value> {
        let mut pieces = Vec::new();
        for (start, end, voice) in TURNS {
            let mut at: f64 = start;
            while at < end - 0.05 {
                pieces.push(json!({ text: HEARD, "start": at, "end": (at + 0.5).min(end), field: speaker(voice) }));
                at += 0.6;
            }
        }
        pieces
    };
    let whole = |field: &str, speaker: fn(u32) -> Value| -> Vec<Value> {
        TURNS
            .iter()
            .map(|&(start, end, voice)| json!({ "text": HEARD, "start": start, "end": end, field: speaker(voice) }))
            .collect()
    };
    let number = |voice: u32| json!(voice);
    let text = |voice: u32| json!(format!("SPEAKER_{voice:02}"));
    let mut answer = json!({ "text": HEARD, "language": "fr", "duration": 20.0 });
    match shape {
        Shape::Words => answer["words"] = cut("speaker", number, "word").into(),
        Shape::Both => {
            answer["words"] = cut("speaker", number, "word").into();
            answer["segments"] = whole("speaker", number).into();
        }
        Shape::Mistral => answer["segments"] = cut("speaker_id", text, "text").into(),
        Shape::Segments => answer["segments"] = whole("speaker", text).into(),
        Shape::Together => {
            answer["segments"] = json!([{ "text": HEARD, "start": 1.0, "end": 12.0 }]);
            answer["speaker_segments"] = whole("speaker_id", text).into();
        }
    }
    answer.to_string()
}

/// A service that answers every request so.
fn answers(status: u16, answer: impl Into<String>) -> Played {
    let answer = answer.into();
    played(move |_| (status, "", answer.clone()))
}

impl Played {
    fn engine(&self) -> Online {
        Online::new(&self.address, MODEL, Some(KEY))
            .unwrap()
            .patient(Duration::from_secs(20))
    }

    /// The engine as it asks the service of that host.
    fn as_at(&self, host: &str) -> Online {
        let mut engine = self.engine();
        engine.asks = asks(host);
        engine
    }

    /// The form of the one request it received.
    fn form(&self) -> Vec<Part> {
        let asked = self.asked();
        assert_eq!(asked.len(), 1, "one request");
        asked[0].parts()
    }
}

/// The step fails: its cause and its sentence, one line, with neither the key nor a word the service wrote.
fn refused(folder: &Path, mut engine: Online) -> (Option<&'static str>, String) {
    let error = tell(folder, &mut engine).unwrap_err();
    let refused = error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<Refused>())
        .expect("a refusal");
    let why = refused.why.clone();
    assert!(!why.contains('\n') && !why.contains(KEY) && !why.contains(HEARD), "{why}");
    (refused.code, why)
}

/// The program run with these arguments before the service's, its log in `logs`. Its environment names a proxy that
/// nobody answers for: the call's sound never goes through one.
fn program(before: &Path, address: &str, logs: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kitokey-voices"))
        .arg(before)
        .args(["--provider", address, "--model", MODEL])
        .env("KITOKEY_PROVIDER_KEY", KEY)
        .env("KITOKEY_LOG_DIR", logs)
        .env("KITOKEY_LOG", "trace")
        .env("ALL_PROXY", "http://127.0.0.1:1")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .output()
        .unwrap()
}

/// Every file under a folder, its path and its bytes.
fn files(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let (mut found, mut left) = (Vec::new(), vec![folder.to_path_buf()]);
    while let Some(path) = left.pop() {
        if path.is_dir() {
            left.extend(fs::read_dir(path).unwrap().map(|entry| entry.unwrap().path()));
        } else {
            found.push((path.display().to_string(), fs::read(&path).unwrap()));
        }
    }
    found.sort();
    found
}

fn logged(logs: &Path) -> String {
    files(logs)
        .into_iter()
        .map(|(_, bytes)| String::from_utf8(bytes).unwrap())
        .collect()
}

/// The output's lines, each JSON.
fn lines(out: &Output) -> Vec<Value> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The 16-bit samples of a WAV of the program's or of the tests' own, whose head is 44 bytes.
fn samples(wav: &[u8]) -> Vec<i16> {
    wav[44..].as_chunks::<2>().0.iter().map(|pair| i16::from_le_bytes(*pair)).collect()
}

/// What a FLAC holds, read by another library than the one that wrote it: its form, then its samples.
fn decoded(flac: &[u8]) -> ((u32, usize, u32, u64), Vec<i16>) {
    let source = MediaSourceStream::new(Box::new(Cursor::new(flac.to_vec())), Default::default());
    let mut reader = FlacReader::try_new(source, FormatOptions::default()).unwrap();
    let track = reader.default_track(TrackType::Audio).unwrap();
    let said = track.codec_params.as_ref().unwrap().audio().unwrap().clone();
    let form = (
        said.sample_rate.unwrap(),
        said.channels.as_ref().unwrap().count(),
        said.bits_per_sample.unwrap(),
        track.num_frames.unwrap(),
    );
    let mut options = AudioDecoderOptions::default();
    options.verify = true;
    let mut decoder = FlacDecoder::try_new(&said, &options).unwrap();
    let (mut all, mut some) = (Vec::new(), Vec::<i32>::new());
    while let Some(packet) = reader.next_packet().unwrap() {
        decoder.decode(&packet).unwrap().copy_to_vec_interleaved(&mut some);
        // Symphonia gives 16 bits at the full scale of 32.
        all.extend(some.iter().map(|sample| (sample >> 16) as i16));
    }
    assert_eq!(decoder.finalize().verify_ok, Some(true), "the sum of its samples, as written");
    (form, all)
}

/// A meeting whose remote lines are these, instead of `common::meeting`'s.
fn meeting_of(lines: &[(f64, f64)]) -> tempfile::TempDir {
    let folder = meeting(Some(2));
    let mut text = format!(
        "{}\n",
        json!({"type": "header", "contract": "transcript/v1", "engine": "played", "model": "a-model", "language": "fr", "context": null})
    );
    for (start, end) in lines {
        text += &format!(
            "{}\n",
            json!({"type": "segment", "speaker": "others", "track": "remote", "voice": null, "start": start, "end": end, "text": "…"})
        );
    }
    text += &format!("{}\n", json!({"type": "complete", "duration": 20.0, "made": MADE}));
    fs::write(folder.path().join("transcript.jsonl"), text).unwrap();
    folder
}

/// The turns kept, as (start, end, label).
fn turns(folder: &Path) -> Vec<(f64, f64, u64)> {
    let kept: Value = serde_json::from_slice(&fs::read(folder.join("derived/turns.json")).unwrap()).unwrap();
    let turns = kept["turns"].as_array().unwrap();
    turns
        .iter()
        .map(|turn| {
            (
                turn["start"].as_f64().unwrap(),
                turn["end"].as_f64().unwrap(),
                turn["label"].as_u64().unwrap(),
            )
        })
        .collect()
}

/// Words of voices, one after the other: (start, end, voice).
fn words(said: &[(f64, f64, u32)]) -> String {
    let words: Vec<Value> = said
        .iter()
        .map(|(start, end, voice)| json!({"word": HEARD, "start": start, "end": end, "speaker": voice}))
        .collect();
    json!({"text": HEARD, "words": words}).to_string()
}

#[test]
fn each_shape_of_answer_becomes_the_meeting_s_voices_with_one_request() {
    for shape in SHAPES {
        let service = answers(200, said(shape));
        let folder = meeting(Some(2));
        let before = fs::read(folder.path().join("transcript.jsonl")).unwrap();
        tell(folder.path(), &mut service.engine()).unwrap_or_else(|error| panic!("{shape:?}: {error}"));

        let asked = service.asked();
        assert_eq!(asked.len(), 1, "{shape:?}");
        assert_eq!(asked[0].line, "POST /v1/audio/transcriptions", "{shape:?}");
        let mut file = voices(folder.path());
        let made = file.as_object_mut().unwrap().remove("made").unwrap();
        let made_in = file.as_object_mut().unwrap().remove("made_in").unwrap();
        assert!(made.is_string() && made_in.as_f64().unwrap() >= 0.0, "{made} {made_in}");
        // The voices/v1 fields and no other; where a service runs is not known, so not said.
        assert_eq!(
            file,
            json!({
                "contract": "voices/v1", "hint": 2, "aligned_on": MADE,
                "engine": service.address.trim_start_matches("http://").trim_end_matches("/v1"), "model": MODEL,
                "told": [
                    {"track": "remote", "start": 1.2, "voice": "1"},
                    {"track": "remote", "start": 5.6, "voice": "2"},
                    {"track": "remote", "start": 10.1, "voice": "1"},
                ]
            }),
            "{shape:?}"
        );
        assert_eq!(turns(folder.path()).len(), 3, "{shape:?}: its pieces are the three turns");
        assert_eq!(fs::read(folder.path().join("transcript.jsonl")).unwrap(), before, "{shape:?}");
    }
}

/// One voice speaks in short words, the other says one long word: the line is the first's.
#[test]
fn a_line_takes_the_voice_that_covers_it_most_not_that_of_its_longest_word() {
    let said = [
        (1.0, 1.6, 0),
        (1.7, 2.3, 0),
        (2.4, 3.0, 0),
        (3.1, 3.7, 0),
        (3.9, 5.4, 1),
        (6.0, 7.0, 1),
    ];
    let other = |field: &str| words(&said).replace("\"words\"", &format!("\"{field}\""));
    for field in ["words", "segments", "speaker_segments"] {
        let folder = meeting_of(&[(1.0, 5.4), (6.0, 7.0)]);
        tell(folder.path(), &mut answers(200, other(field)).engine()).unwrap();
        assert_eq!(turns(folder.path()), [(1.0, 3.7, 0), (3.9, 7.0, 1)], "{field}");
        let file = voices(folder.path());
        let told: Vec<&Value> = file["told"].as_array().unwrap().iter().map(|line| &line["voice"]).collect();
        assert_eq!(told, ["1", "2"], "{field}");
    }
}

#[test]
fn pieces_of_one_voice_are_one_turn_up_to_eight_tenths_of_a_second_apart() {
    for (said, expected) in [
        // Eight tenths are one turn, nine are two.
        (vec![(1.0, 1.3, 0), (2.1, 3.0, 0)], vec![(1.0, 3.0, 0)]),
        (vec![(1.0, 1.3, 0), (2.2, 3.0, 0)], vec![(1.0, 1.3, 0), (2.2, 3.0, 0)]),
        // Another voice between them keeps them apart.
        (
            vec![(1.0, 1.3, 0), (1.4, 1.5, 1), (1.6, 3.0, 0)],
            vec![(1.0, 1.3, 0), (1.4, 1.5, 1), (1.6, 3.0, 0)],
        ),
        // A piece inside another does not cut it shorter, and the order of the answer is not the meeting's.
        (vec![(2.0, 2.5, 0), (1.0, 3.0, 0)], vec![(1.0, 3.0, 0)]),
    ] {
        let folder = meeting_of(&[(1.0, 3.0)]);
        tell(folder.path(), &mut answers(200, words(&said)).engine()).unwrap();
        assert_eq!(turns(folder.path()), expected, "{said:?}");
    }
}

/// OpenRouter tags laughter among the words, and a service may leave a word without a voice.
#[test]
fn what_is_no_word_of_a_voice_is_left_out() {
    let answer = json!({"text": HEARD, "words": [
        {"word": HEARD, "start": 1.0, "end": 2.0, "speaker": 0},
        {"word": "(laughter)", "type": "audio_event", "start": 2.0, "end": 9.0, "speaker": 1},
        {"word": HEARD, "start": 5.0, "end": 6.0},
        {"word": HEARD, "start": 6.0, "end": 7.0, "speaker": null, "speaker_id": ""},
        {"word": HEARD, "type": "word", "start": 8.0, "end": 9.0, "speaker": 2},
    ]});
    let folder = meeting_of(&[(1.0, 9.0)]);
    tell(folder.path(), &mut answers(200, answer.to_string()).engine()).unwrap();
    assert_eq!(turns(folder.path()), [(1.0, 2.0, 0), (8.0, 9.0, 1)]);
}

#[test]
fn each_service_is_asked_as_its_own_pages_say() {
    let mega = 1 << 20;
    let verbose: &[(&str, &str)] = &[("response_format", "verbose_json"), ("diarize", "true")];
    let any = Asks {
        fields: verbose,
        flac: true,
        largest: None,
        number: false,
    };
    for (address, expected) in [
        (
            "https://openrouter.ai/api/v1",
            Asks {
                largest: Some(25 * mega),
                ..any
            },
        ),
        (
            "https://OpenRouter.ai:443/api/v1",
            Asks {
                largest: Some(25 * mega),
                ..any
            },
        ),
        (
            "https://api.together.ai/v1",
            Asks {
                largest: Some(80 * mega),
                number: true,
                ..any
            },
        ),
        (
            "https://api.mistral.ai/v1",
            Asks {
                fields: &[("diarize", "true"), ("timestamp_granularities", "segment")],
                flac: false,
                largest: Some(2048 * mega),
                number: false,
            },
        ),
        ("https://api.mistral.ai.example.com/v1", any),
        ("https://voices.example.com/v1", any),
        ("http://localhost:8080/v1", any),
    ] {
        assert_eq!(Online::new(address, MODEL, None).unwrap().asks, expected, "{address}");
    }
}

#[test]
fn the_call_s_track_the_model_and_the_fields_that_ask_for_voices_leave_and_nothing_else() {
    for (host, fields) in [
        (
            "voices.example.com",
            vec![("model", MODEL), ("response_format", "verbose_json"), ("diarize", "true")],
        ),
        (
            "openrouter.ai",
            vec![("model", MODEL), ("response_format", "verbose_json"), ("diarize", "true")],
        ),
        (
            "api.mistral.ai",
            vec![("model", MODEL), ("diarize", "true"), ("timestamp_granularities", "segment")],
        ),
        (
            "api.together.ai",
            vec![
                ("model", MODEL),
                ("response_format", "verbose_json"),
                ("diarize", "true"),
                ("min_speakers", "2"),
                ("max_speakers", "2"),
            ],
        ),
    ] {
        let service = answers(200, said(Shape::Words));
        let folder = meeting(Some(2));
        fs::write(folder.path().join("context.txt"), "a-name-of-the-context").unwrap();
        tell(folder.path(), &mut service.as_at(host)).unwrap();

        let mut parts = service.form();
        let sound = parts.pop().unwrap();
        let said: Vec<_> = parts
            .iter()
            .map(|part| (part.name.as_str(), std::str::from_utf8(&part.content).unwrap()))
            .collect();
        assert_eq!(said, fields, "{host}");
        assert!(parts.iter().all(|part| part.file.is_none()), "{host}");

        let kept = samples(&fs::read(folder.path().join("others.wav")).unwrap());
        assert_eq!(sound.name, "file", "{host}");
        if host == "api.mistral.ai" {
            assert_eq!((sound.file.as_deref(), &sound.content[..4]), (Some("call.wav"), &b"RIFF"[..]));
            assert!(samples(&sound.content) == kept, "the call's track, sample for sample");
            // The two sizes a WAV's head says: a service stops where they end.
            let size = |at: usize| u32::from_le_bytes(sound.content[at..at + 4].try_into().unwrap()) as usize;
            assert_eq!((8 + size(4), 44 + size(40)), (sound.content.len(), sound.content.len()));
        } else {
            assert_eq!(sound.file.as_deref(), Some("call.flac"), "{host}");
            let (form, sent) = decoded(&sound.content);
            assert_eq!(form, (16_000, 1, 16, kept.len() as u64), "{host}");
            assert!(sent == kept, "{host}: the call's track, sample for sample");
        }

        // The head: the key in its one header, and nothing that names the meeting.
        let asked = &service.asked()[0];
        let head = asked.head.to_ascii_lowercase();
        assert_eq!(head.matches(KEY).count(), 1, "{head}");
        assert!(head.contains(&format!("authorization: bearer {KEY}\r\n")), "{head}");
        let named: Vec<&str> = head.lines().skip(1).filter_map(|line| line.split(':').next()).collect();
        for name in named {
            assert!(
                [
                    "host",
                    "authorization",
                    "content-type",
                    "content-length",
                    "user-agent",
                    "accept",
                    "accept-encoding"
                ]
                .contains(&name),
                "{name}"
            );
        }
        let folder_name = folder.path().file_name().unwrap().to_str().unwrap().to_ascii_lowercase();
        assert!(!head.contains(&folder_name), "{head}");
    }
}

/// Loud, quiet and at both ends: a sample is sent as it was recorded.
#[test]
fn every_16_bit_sample_is_sent_as_it_was() {
    let mut wav = fs::read(meeting(Some(2)).path().join("others.wav")).unwrap();
    wav.truncate(44);
    let kept: Vec<i16> = (i16::MIN..=i16::MAX).collect();
    wav.extend(kept.iter().flat_map(|sample| sample.to_le_bytes()));
    for host in ["voices.example.com", "api.mistral.ai"] {
        let service = answers(200, said(Shape::Words));
        let folder = meeting(Some(2));
        fs::write(folder.path().join("others.wav"), &wav).unwrap();
        tell(folder.path(), &mut service.as_at(host)).unwrap();
        let sound = service.form().pop().unwrap().content;
        let sent = if host == "api.mistral.ai" {
            samples(&sound)
        } else {
            decoded(&sound).1
        };
        // The rest of the meeting's length is silence, on both sides.
        assert!(sent[..kept.len()] == kept, "{host}");
        assert!(sent[kept.len()..].iter().all(|sample| *sample == 0), "{host}");
    }
}

#[test]
fn without_a_key_no_header_holds_one_and_a_number_of_one_asks_nothing() {
    let service = answers(200, said(Shape::Words));
    tell(meeting(Some(2)).path(), &mut Online::new(&service.address, MODEL, None).unwrap()).unwrap();
    assert!(!service.asked()[0].head.to_ascii_lowercase().contains("authorization"));

    let service = answers(200, said(Shape::Words));
    tell(meeting(Some(1)).path(), &mut service.engine()).unwrap();
    assert_eq!(service.asked().len(), 0);
}

#[test]
fn without_tls_only_this_computer_is_reached() {
    for address in [
        "http://api.example.com/v1",
        "http://192.0.2.1:8080/v1",
        "http://127.example.com/v1",
        "http://localhost.example.com/v1",
    ] {
        let why = Online::new(address, MODEL, Some(KEY)).err().unwrap_or_else(|| panic!("{address}"));
        assert!(why.contains("https://"), "{why}");
    }
    for address in [
        "https://voices.example.com/v1",
        "http://localhost:8080/v1",
        "http://127.0.0.1:8080/v1",
        "http://[::1]:8080/v1",
    ] {
        assert!(Online::new(address, MODEL, Some(KEY)).is_ok(), "{address}");
    }
}

#[test]
fn a_redirect_is_not_followed() {
    let elsewhere = answers(200, said(Shape::Words));
    let to: &'static str = format!("Location: {}/audio/transcriptions\r\n", elsewhere.address).leak();
    for status in [301, 302, 303, 307, 308] {
        let service = played(move |_| (status, to, String::new()));
        let (code, _) = refused(meeting(Some(2)).path(), service.engine());
        assert_eq!(code, Some("provider.redirected"), "{status}");
        assert_eq!(service.asked().len(), 1, "{status}");
    }
    assert_eq!(elsewhere.asked().len(), 0, "nothing of the call went there");
}

#[test]
fn a_sound_over_the_size_known_is_refused_before_anything_is_sent() {
    let service = answers(200, said(Shape::Words));
    let folder = meeting(Some(2));
    tell(folder.path(), &mut service.engine()).unwrap();
    let size = service.form().pop().unwrap().content.len();

    for (largest, sent) in [(size, 1), (size - 1, 0)] {
        let service = answers(200, said(Shape::Words));
        let folder = meeting(Some(2));
        let mut engine = service.engine();
        engine.asks.largest = Some(largest);
        if sent == 1 {
            tell(folder.path(), &mut engine).unwrap();
        } else {
            let (code, _) = refused(folder.path(), engine);
            assert_eq!(code, Some("provider.too_long"));
        }
        assert_eq!(service.asked().len(), sent, "{largest}");
    }
}

#[test]
fn each_failure_has_its_reason_is_asked_once_keeps_the_number_and_run_again_tells() {
    let mistral = |at_top: bool| {
        let error = json!({"object": "error", "message": "too many tokens", "type": "invalid_request_prompt_too_long"});
        if at_top {
            error.to_string()
        } else {
            json!({ "error": error }).to_string()
        }
    };
    let untimed = |word: Value| json!({"text": HEARD, "words": [word]}).to_string();
    let failures: Vec<(&str, u16, String, &str)> = vec![
        (
            "no voice told",
            200,
            json!({"text": HEARD, "segments": [{"text": HEARD, "start": 1.0, "end": 2.0}]}).to_string(),
            "provider.no_voices",
        ),
        ("a text alone", 200, json!({"text": HEARD}).to_string(), "provider.no_voices"),
        (
            "nothing heard",
            200,
            json!({"text": "", "words": [], "segments": []}).to_string(),
            "provider.no_voices",
        ),
        ("too large", 413, "<html>".into(), "provider.too_long"),
        ("too many tokens", 400, mistral(true), "provider.too_long"),
        ("too many tokens, inside", 400, mistral(false), "provider.too_long"),
        // The type is Mistral's, at HTTP 400 alone (README).
        ("that type elsewhere", 422, mistral(true), "provider.refused_request"),
        (
            "another type",
            400,
            json!({"type": "invalid_request_error", "message": "no"}).to_string(),
            "provider.refused_request",
        ),
        ("refused, without a word", 400, String::new(), "provider.refused_request"),
        (
            "not understood",
            422,
            json!({"detail": [{"msg": "no such field"}]}).to_string(),
            "provider.refused_request",
        ),
        ("the key refused", 401, "{}".into(), "provider.refused_key"),
        ("the key refused", 403, "{}".into(), "provider.refused_key"),
        ("no credit", 402, "{}".into(), "provider.no_credit"),
        ("no such model", 404, "{}".into(), "provider.unknown_model"),
        ("too many requests", 429, "{}".into(), "provider.too_many"),
        ("timed out", 408, "{}".into(), "provider.too_slow"),
        ("timed out", 504, "{}".into(), "provider.too_slow"),
        ("timed out", 524, "{}".into(), "provider.too_slow"),
        ("down", 500, "{}".into(), "provider.down"),
        ("down", 503, mistral(true), "provider.down"),
        ("overloaded", 529, "{}".into(), "provider.down"),
        ("silent", SILENT, String::new(), "provider.too_slow"),
        ("silent midway", STALLED, said(Shape::Words), "provider.too_slow"),
        ("cut midway", CUT, said(Shape::Words), "provider.failed"),
        ("another refusal", 409, "{}".into(), "provider.refused_request"),
        ("not JSON", 200, format!("<html>{HEARD}"), "provider.failed"),
        ("no answer of the route's", 200, format!("\"{HEARD}\""), "provider.failed"),
        (
            "a voice without its start",
            200,
            untimed(json!({"speaker": 0, "end": 2.0})),
            "provider.failed",
        ),
        (
            "a voice without its end",
            200,
            untimed(json!({"speaker": 0, "start": 2.0, "end": null})),
            "provider.failed",
        ),
        (
            "a voice timed in text",
            200,
            untimed(json!({"speaker": 0, "start": "1", "end": 2.0})),
            "provider.failed",
        ),
        (
            "a voice that ends first",
            200,
            untimed(json!({"speaker": 0, "start": 2.0, "end": 1.0})),
            "provider.failed",
        ),
    ];
    for (what, status, answer, code) in failures {
        let service = answers(status, answer);
        let folder = meeting(Some(2));
        let before = files(folder.path());
        let patience = if status < 100 {
            Duration::from_millis(400)
        } else {
            Duration::from_secs(20)
        };
        let (cause, why) = refused(folder.path(), service.engine().patient(patience));
        assert_eq!(cause, Some(code), "{what} ({status}): {why}");
        assert_eq!(service.asked().len(), 1, "{what} ({status}): nothing is sent again");
        // The number, the transcript, the tracks: as they were, and nothing beside.
        assert!(files(folder.path()) == before, "{what} ({status})");

        tell(folder.path(), &mut answers(200, said(Shape::Words)).engine()).unwrap();
        assert_eq!(voices(folder.path())["told"].as_array().unwrap().len(), 3, "{what}");
    }

    let gone = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/v1", gone.local_addr().unwrap());
    drop(gone);
    let (code, _) = refused(meeting(Some(2)).path(), Online::new(&address, MODEL, None).unwrap());
    assert_eq!(code, Some("provider.unreachable"));
}

/// Some proxies and services refuse on the request's head, and close without reading the sound.
#[test]
fn a_large_sound_refused_on_its_head_has_the_same_reason_and_is_not_sent() {
    for (status, code) in [(413, "provider.too_long"), (401, "provider.refused_key")] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/v1", listener.local_addr().unwrap());
        let service = thread::spawn(move || {
            let mut stream = listener.accept().unwrap().0;
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            while reader.read_line(&mut line).unwrap() > 2 {
                line.clear();
            }
            let answer = format!("HTTP/1.1 {status} Status\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}");
            stream.write_all(answer.as_bytes()).unwrap();
            reader.buffer().len()
        });
        let mut engine = Online::new(&address, MODEL, Some(KEY)).unwrap();
        // As WAV, ten minutes are 19 MB: more than the connection holds by itself.
        engine.asks = asks("api.mistral.ai");
        let error = engine.voices(&vec![0.1; 600 * 16_000], None).unwrap_err();
        let refused = error.get_ref().and_then(|inner| inner.downcast_ref::<Refused>()).unwrap();
        assert_eq!(refused.code, Some(code), "{status}: {}", refused.why);
        assert_eq!(service.join().unwrap(), 0, "{status}: some of the sound left");
    }
}

/// A service that reads all before it answers, and never says it may be sent the sound, is sent it all the same.
#[test]
fn a_large_sound_is_sent_whole_to_a_service_that_never_says_to_go_on() {
    let service = answers(200, said(Shape::Words));
    let mut engine = service.as_at("api.mistral.ai");
    engine.voices(&vec![0.1; 600 * 16_000], None).unwrap();
    let form = service.form();
    let sound = form.iter().find(|part| part.file.is_some()).unwrap();
    assert_eq!(sound.content.len(), 44 + 2 * 600 * 16_000);

    // A small one waits for nothing.
    let service = answers(200, said(Shape::Words));
    service.engine().voices(&vec![0.1; 16_000], None).unwrap();
    assert!(!service.asked()[0].head.to_ascii_lowercase().contains("expect:"));
}

#[test]
fn a_service_has_a_minute_beyond_twice_the_track_to_answer() {
    let engine = Online::new("http://localhost/v1", MODEL, None).unwrap();
    assert_eq!(engine.waits(600 * 16_000), Duration::from_secs(60 + 2 * 600));
    assert_eq!(engine.patient(Duration::from_secs(5)).waits(600 * 16_000), Duration::from_secs(5));
}

/// The text the service wrote of the call is looked for everywhere the program leaves something.
#[test]
fn no_word_the_service_wrote_of_the_call_is_kept_or_said_nor_is_the_key() {
    for (what, status, answer, succeeds) in [
        ("told", 200, said(Shape::Both), true),
        (
            "no voice",
            200,
            json!({"text": HEARD, "segments": [{"text": HEARD, "start": 1.0, "end": 2.0}]}).to_string(),
            false,
        ),
        (
            "a voice without times",
            200,
            json!({"text": HEARD, "words": [{"word": HEARD, "speaker": HEARD}]}).to_string(),
            false,
        ),
        ("not JSON", 200, format!("{{\"text\": \"{HEARD}"), false),
        ("cut", CUT, said(Shape::Both), false),
        ("down", 500, json!({"error": {"message": HEARD}}).to_string(), false),
        ("the key refused", 401, json!({"error": {"message": KEY}}).to_string(), false),
        // Wherever a refusal's words are read from for the log.
        (
            "the key said again",
            400,
            json!({"error": {"message": format!("no {KEY}")}}).to_string(),
            false,
        ),
        (
            "the key said again, beside",
            400,
            json!({"message": format!("no {KEY}")}).to_string(),
            false,
        ),
        (
            "the key said again, in detail",
            400,
            json!({"detail": format!("no {KEY}")}).to_string(),
            false,
        ),
        (
            "the key said again, in a list",
            422,
            json!({"detail": [{"msg": format!("no {KEY}")}]}).to_string(),
            false,
        ),
    ] {
        let service = answers(status, answer);
        let (folder, logs) = (meeting(Some(2)), tempfile::tempdir().unwrap());
        let out = program(folder.path(), &service.address, logs.path());
        assert_eq!(out.status.success(), succeeds, "{what}: {}", String::from_utf8_lossy(&out.stderr));
        let mut left = files(folder.path());
        left.extend(files(logs.path()));
        assert!(left.len() > 5, "{what}: the folder and the log are read");
        left.push(("the output".into(), out.stdout));
        left.push(("the error stream".into(), out.stderr));
        for (path, bytes) in left {
            let text = String::from_utf8_lossy(&bytes);
            assert!(!text.contains(HEARD) && !text.contains(KEY), "{what}: {path}");
        }
    }
}

/// A refusal of no known cause: what the service says of it is in the log, in one plain line, and nowhere else.
#[test]
fn a_refusal_without_a_known_cause_has_the_service_s_words_in_the_log_alone() {
    let words = "this model tells no voices";
    for answer in [
        json!({"error": {"message": words}}),
        json!({"error": words}),
        json!({"object": "error", "message": "this model\ntells\u{202e} no voices"}),
        json!({"detail": words}),
        json!({"detail": [{"msg": words}]}),
    ] {
        let service = answers(400, answer.to_string());
        let (folder, logs) = (meeting(Some(2)), tempfile::tempdir().unwrap());
        let out = program(folder.path(), &service.address, logs.path());
        assert_eq!(
            lines(&out).last(),
            Some(&json!({"event": "failed", "code": "provider.refused_request"}))
        );
        assert!(logged(logs.path()).contains(words), "{answer}");
        let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(!said.contains("tells no voices"), "{said}");
    }
}

#[test]
fn another_number_of_voices_than_the_one_given_is_told_and_said() {
    for (number, answer) in [
        (1, words(&[(1.0, 12.0, 4)])),
        (3, words(&[(1.0, 4.0, 0), (5.0, 9.0, 1), (10.0, 12.0, 2)])),
    ] {
        let service = answers(200, answer);
        let (folder, logs) = (meeting(Some(2)), tempfile::tempdir().unwrap());
        let out = program(folder.path(), &service.address, logs.path());
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let last = &lines(&out)[2];
        assert_eq!(
            (&last["event"], &last["voices"], &last["told"]),
            (&json!("written"), &json!(number), &json!(3))
        );
        assert_eq!(voices(folder.path())["hint"], 2);
    }
}

#[test]
fn the_program_says_the_service_the_voices_and_a_failure_s_cause_on_its_last_line() {
    let service = answers(200, said(Shape::Words));
    let (folder, logs) = (meeting(Some(2)), tempfile::tempdir().unwrap());
    let said_of = lines(&program(folder.path(), &service.address, logs.path()));
    assert_eq!((&said_of[0]["event"], &said_of[0]["model"]), (&json!("hearing"), &json!(MODEL)));
    let host = service.address.trim_start_matches("http://").trim_end_matches("/v1");
    assert_eq!(said_of[0]["engine"], host);
    assert_eq!(said_of[1], json!({"event": "sending", "engine": host}));
    assert_eq!((&said_of[2]["event"], &said_of[2]["voices"]), (&json!("written"), &json!(2)));
    assert_eq!(said_of.len(), 3);

    let service = answers(401, "{}");
    for (address, code) in [
        (service.address.as_str(), "provider.refused_key"),
        ("http://api.example.com", "settings.invalid"),
    ] {
        for before in [folder.path(), Path::new("--test")] {
            // Told already: asked again only with another number.
            fs::write(
                folder.path().join("voices.json"),
                json!({"contract": "voices/v1", "hint": 3}).to_string(),
            )
            .unwrap();
            let out = program(before, address, logs.path());
            assert_eq!(out.status.code(), Some(1));
            assert_eq!(lines(&out).last(), Some(&json!({"event": "failed", "code": code})), "{before:?}");
            assert_eq!(String::from_utf8_lossy(&out.stderr).lines().count(), 1);
        }
    }
}

/// `sending` is said just before the request that holds the sound: never when none is made.
#[test]
fn sending_is_said_before_the_request_and_never_without_one() {
    let said_leaving = |engine: Online, folder: &Path| {
        let said = Arc::new(Mutex::new(0));
        let count = said.clone();
        let _ = tell(folder, &mut engine.telling(move |_| *count.lock().unwrap() += 1));
        *said.lock().unwrap()
    };
    let service = answers(200, said(Shape::Words));
    assert_eq!(said_leaving(service.engine(), meeting(Some(2)).path()), 1);
    assert_eq!(said_leaving(service.engine(), meeting(Some(1)).path()), 0, "one voice");
    let mut small = service.engine();
    small.asks.largest = Some(10);
    assert_eq!(said_leaving(small, meeting(Some(2)).path()), 0, "too large");
    assert_eq!(service.asked().len(), 1);
}

/// Stopped while the service hears, as when a meeting is said confidential: it ends at once, the folder as it was.
#[cfg(unix)]
#[test]
fn a_step_stopped_while_its_sound_is_out_ends_at_once_and_changes_nothing() {
    let service = answers(SILENT, "");
    let (folder, logs) = (meeting(Some(2)), tempfile::tempdir().unwrap());
    let before = files(folder.path());
    let mut step = Command::new(env!("CARGO_BIN_EXE_kitokey-voices"))
        .arg(folder.path())
        .args(["--provider", &service.address, "--model", MODEL])
        .env("KITOKEY_LOG_DIR", logs.path())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut said = BufReader::new(step.stdout.take().unwrap()).lines();
    assert!(said.any(|line| line.unwrap().contains("sending")), "it says that the sound leaves");
    assert!(
        Command::new("kill")
            .args(["-TERM", &step.id().to_string()])
            .status()
            .unwrap()
            .success()
    );
    let asked = Instant::now();
    assert!(!step.wait().unwrap().success());
    assert!(asked.elapsed() < Duration::from_millis(500), "{:?}", asked.elapsed());
    assert_eq!(said.count(), 0, "nothing more is said");
    assert!(files(folder.path()) == before);
}

/// `--test`: a few seconds of the program's own speech, asked for as the step asks, and no file written.
#[test]
fn a_test_sends_the_program_s_own_speech_and_passes_only_if_a_voice_is_told() {
    for (status, answer, code) in [
        (200, words(&[(0.2, 5.0, 0)]), None),
        (200, json!({"text": HEARD}).to_string(), Some("provider.no_voices")),
        (400, "{}".into(), Some("provider.refused_request")),
        (404, "{}".into(), Some("provider.unknown_model")),
    ] {
        let service = answers(status, answer);
        let (here, logs) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let out = Command::new(env!("CARGO_BIN_EXE_kitokey-voices"))
            .args(["--test", "--provider", &service.address, "--model", MODEL])
            .env("KITOKEY_PROVIDER_KEY", KEY)
            .env("KITOKEY_LOG_DIR", logs.path())
            .current_dir(here.path())
            .output()
            .unwrap();
        assert_eq!(out.status.success(), code.is_none(), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(
            lines(&out).last(),
            code.map(|code| json!({"event": "failed", "code": code})).as_ref()
        );
        assert_eq!(files(here.path()), [], "no file");
        let log = logged(logs.path());
        assert!(!log.contains(HEARD) && !log.contains(KEY), "{log}");

        let mut parts = service.form();
        let sound = parts.pop().unwrap();
        let fields: Vec<_> = parts.iter().map(|part| part.name.as_str()).collect();
        assert_eq!(fields, ["model", "response_format", "diarize"]);
        let (form, sent) = decoded(&sound.content);
        assert!((3 * 16_000..10 * 16_000).contains(&form.3), "a few seconds: {} samples", form.3);
        assert!(sent == samples(include_bytes!("../sound/speech.wav")), "the program's own speech");
    }
}

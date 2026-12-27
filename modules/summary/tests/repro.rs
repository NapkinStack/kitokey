//! #1221's reproducer counts as summary judges: an answer cut (`done_reason: length`) and asked again is
//! `answer.cut_retried`, not `answer.not_minutes`; the replay fails only on a refused answer or a run
//! without minutes (`scripts/repro_minutes.py --recount`, on its own log).

mod common;

use std::process::Command;

/// S5's log at a432f653, its answers' content left out: runs 2 and 3 were cut once, then wrote minutes.
const S5: &str = "transcript: 148 turns, 29464 characters
run 1: rc=0 answers=1 took 244.9 s
run 2: rc=0 answers=2 took 608.9 s
run 3: rc=0 answers=2 took 619.8 s
run 4: rc=0 answers=1 took 132.2 s
answers refused: 2 of 6; runs without minutes: 0 of 4; median time 244.9 s
--- answer 1: done_reason=stop eval_count=1331 prompt_eval_count=12234 content=2325 chars thinking=2743 chars
--- answer 2: done_reason=length eval_count=4096 prompt_eval_count=12234 content=10461 chars thinking=2296 chars
--- answer 3: done_reason=stop eval_count=1421 prompt_eval_count=12234 content=2400 chars thinking=4071 chars
--- answer 4: done_reason=length eval_count=4096 prompt_eval_count=12234 content=10283 chars thinking=2627 chars
--- answer 5: done_reason=stop eval_count=1657 prompt_eval_count=12234 content=2900 chars thinking=4770 chars
--- answer 6: done_reason=stop eval_count=1287 prompt_eval_count=12234 content=2100 chars thinking=3420 chars
answer.not_minutes: 2 of 6 answers; runs without minutes: 0 of 4
";

/// The reproducer's recount of `log`: its exit code and what it printed; `None` where python3 is not
/// there, outside CI.
fn recounted(log: &str) -> Option<(i32, String)> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("repro.log");
    std::fs::write(&path, log).unwrap();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/repro_minutes.py");
    let Ok(output) = Command::new("python3").arg("-I").arg(script).arg("--recount").arg(&path).output() else {
        assert!(std::env::var_os("CI").is_none(), "python3 is not there on this CI runner");
        eprintln!("NOT RUN: python3 is not there");
        return None;
    };
    let said = String::from_utf8_lossy(&output.stdout).to_string() + &String::from_utf8_lossy(&output.stderr);
    Some((output.status.code().unwrap_or(-1), said))
}

#[test]
fn a_cut_asked_again_is_not_refused() {
    let Some((code, said)) = recounted(S5) else { return };
    assert!(
        said.contains("answer.not_minutes: 0 of 6 answers; runs without minutes: 0 of 4"),
        "{said}"
    );
    assert!(said.contains("answer.cut_retried: 2"), "{said}");
    assert_eq!(code, 0, "{said}");
}

#[test]
fn an_answer_refused_still_fails_the_replay() {
    let log = S5.replace("answer 2: done_reason=length", "answer 2: done_reason=stop");
    let Some((code, said)) = recounted(&log) else { return };
    assert!(said.contains("answer.not_minutes: 1 of 6 answers"), "{said}");
    assert!(said.contains("answer.cut_retried: 1"), "{said}");
    assert_eq!(code, 1, "{said}");
}

#[test]
fn a_run_without_minutes_fails_the_replay() {
    let log = S5.replace("run 4: rc=0", "run 4: rc=1");
    let Some((code, said)) = recounted(&log) else { return };
    assert!(
        said.contains("answer.not_minutes: 1 of 6 answers; runs without minutes: 1 of 4"),
        "{said}"
    );
    assert_eq!(code, 1, "{said}");
}

/// A meeting of a hundred seconds: a sentence every ten, each assigning a task but the sixth, a figure.
fn meeting(folder: &std::path::Path) {
    let said = [
        "Je pense que Camille prépare la version 2.4 avant jeudi.",
        "Est-ce que Hugo peut regarder le devis du projet Lumen demain matin ?",
        "D'accord, on garde la version 2.4 pour demain matin, et Léa s'en occupe.",
        "Il faudrait que Samir relit la page de tarifs, sinon on décale dès que possible.",
        "Parfait, je note : le client valide l'export en PDF d'ici vendredi.",
        "On a eu 12 tickets sur la connexion SSO depuis lundi, c'est moins que prévu.",
        "Parfait, je note : la direction chiffre le budget du trimestre avant jeudi.",
        "Je pense que l'équipe produit envoie les notes de version avant jeudi.",
        "Est-ce que le support peut regarder les tests de charge demain matin ?",
        "Je pense que Camille corrige la connexion SSO avant jeudi.",
    ];
    let mut text = String::from("{\"type\":\"header\",\"contract\":\"transcript/v1\",\"language\":\"fr\"}\n");
    for (n, said) in said.iter().enumerate() {
        let start = n as f64 * 10.0;
        text += &serde_json::json!({ "type": "segment", "speaker": "me", "start": start, "end": start + 9.9, "text": said }).to_string();
        text.push('\n');
    }
    std::fs::write(folder.join("transcript.jsonl"), text).unwrap();
}

/// Every task of [`meeting`], its two of the version 2.4 together.
const EVERY: [&str; 9] = [
    "- Préparer la version 2.4 — Camille — avant jeudi [00:00]",
    "- Garder la version 2.4 — Léa — demain matin [00:20]",
    "- Regarder le devis du projet Lumen — Hugo — demain matin [00:10]",
    "- Relire la page de tarifs — Samir [00:30]",
    "- Valider l’export en PDF — Le client — d’ici vendredi [00:40]",
    "- Chiffrer le budget du trimestre — la direction — avant jeudi [01:00]",
    "- Envoyer les notes de version — l'équipe produit — avant jeudi [01:10]",
    "- Regarder les tests de charge — le support — demain matin [01:20]",
    "- Corriger la connexion SSO — Camille — avant jeudi [01:30]",
];

/// What the reproducer says of these actions as [`meeting`]'s; `None` where python3 is not there, outside CI.
fn tenths(actions: &[&str]) -> Option<(i32, String)> {
    let dir = tempfile::tempdir().unwrap();
    meeting(dir.path());
    let minutes = format!(
        "---\ncontract: minutes/v4\n---\n\n## Résumé\n\nLa version.\n\n## Actions\n\n{}\n\n## Points clés\n\n\
         - La connexion SSO, Camille [01:30]\n",
        actions.join("\n")
    );
    std::fs::write(dir.path().join("minutes.md"), minutes).unwrap();
    replayed(&["--tenths".as_ref(), dir.path().as_os_str()])
}

fn replayed(arguments: &[&std::ffi::OsStr]) -> Option<(i32, String)> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/repro_minutes.py");
    let program = env!("CARGO_BIN_EXE_kitokey-summary");
    let logs = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("logs");
    let mut command = Command::new("python3");
    command
        .arg("-I")
        .arg(script)
        .args(arguments)
        .env("KITOKEY_SUMMARY", program)
        .env("KITOKEY_LOG_DIR", logs);
    let Ok(output) = command.env_remove("KITOKEY_PROVIDER_KEY").env_remove("RUNS").output() else {
        assert!(std::env::var_os("CI").is_none(), "python3 is not there on this CI runner");
        eprintln!("NOT RUN: python3 is not there");
        return None;
    };
    let said = String::from_utf8_lossy(&output.stdout).to_string() + &String::from_utf8_lossy(&output.stderr);
    Some((output.status.code().unwrap_or(-1), said))
}

/// D276: each tenth of the meeting that assigns a task has one in the minutes; the sixth assigns none.
#[test]
fn minutes_with_a_task_of_every_tenth_grouped_by_subject_pass() {
    let Some((code, said)) = tenths(&EVERY) else { return };
    assert!(said.contains("tenths with a task kept: 9 of 9; missing: none"), "{said}");
    assert!(
        said.contains("actions: 9, true at their time: 9; subjects: 8, written in 8 groups"),
        "{said}"
    );
    assert_eq!(code, 0, "{said}");
}

/// A time in round brackets is that time: Qwen3-4B wrote 28 of 74 so (2026-12-26).
#[test]
fn a_task_whose_time_is_in_round_brackets_is_at_its_time() {
    let round = EVERY.map(|action| action.replace('[', "(").replace(']', ")"));
    let Some((code, said)) = tenths(&round.each_ref().map(String::as_str)) else {
        return;
    };
    assert!(said.contains("actions: 9, true at their time: 9"), "{said}");
    assert_eq!(code, 0, "{said}");
}

/// Named, never refused: what one model keeps is an example, no threshold (D276).
#[test]
fn a_tenth_without_its_task_is_named_whatever_the_points_say() {
    let Some((code, said)) = tenths(&EVERY[..7]) else { return };
    assert!(said.contains("tenths with a task kept: 7 of 9; missing: 9, 10"), "{said}");
    assert_eq!(code, 0, "{said}");
}

#[test]
fn a_task_at_a_time_that_is_not_its_own_or_given_to_another_keeps_no_tenth() {
    for last in [
        "- Corriger la connexion SSO — Camille — avant jeudi [00:30]",
        "- Corriger la connexion SSO — Hugo — avant jeudi [01:30]",
        "- Corriger la page de tarifs — Camille — avant jeudi [01:30]",
        "- Corriger la connexion SSO — Camille — avant jeudi",
        "- Corriger la connexion SSO — Camille — avant jeudi [01:36]",
    ] {
        let mut actions = EVERY;
        actions[8] = last;
        let Some((code, said)) = tenths(&actions) else { return };
        assert!(said.contains("tenths with a task kept: 8 of 9; missing: 10"), "{last}: {said}");
        assert_eq!(code, 0, "{last}: {said}");
    }
}

#[test]
fn a_subject_come_back_to_after_another_is_not_grouped() {
    let mut actions = EVERY;
    actions.swap(1, 2);
    let Some((code, said)) = tenths(&actions) else { return };
    assert!(
        said.contains("missing: none") && said.contains("subjects: 8, written in 9 groups"),
        "{said}"
    );
    assert_eq!(code, 0, "{said}");
}

/// The replay itself, against an engine played here: what `answer` makes of each request, its pieces' text and why it ended.
fn replay(mut answer: impl FnMut(&str) -> (String, &'static str) + Send + 'static) -> Option<(i32, String)> {
    let pieces = |(text, reason): (String, &str)| {
        let (one, two) = text.split_at(text.len() / 2);
        let piece = |delta: serde_json::Value, reason: serde_json::Value| {
            format!(
                "data: {}\n\n",
                serde_json::json!({ "choices": [{ "delta": delta, "finish_reason": reason }] })
            )
        };
        let end = piece(serde_json::json!({}), reason.into());
        let said = |text: &str| piece(serde_json::json!({ "content": text }), serde_json::Value::Null);
        ("200 OK", said(one) + &said(two) + &end + "data: [DONE]\n\n")
    };
    let (address, _received) = common::reading(move |asked| pieces(answer(asked)));
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("replay");
    // Half the reproducer's turns: under 30 minutes, asked at once.
    replayed(&[
        folder.as_os_str(),
        address.trim_end_matches("/v1").as_ref(),
        "74".as_ref(),
        "a-model".as_ref(),
    ])
}

const NOTHING_KEPT: &str = r##"{"title":"T","summary":{"title":"S","content":"x"},"actions":{"title":"A","content":"- Rien."},"key_points":{"title":"P","content":"- y"}}"##;

/// The engine Kitokey ships answers in OpenAI's pieces, and says 404 to Ollama's questions.
#[test]
fn a_replay_reads_the_answer_of_an_engine_in_pieces_and_judges_the_minutes_it_wrote() {
    let Some((code, said)) = replay(|_| (NOTHING_KEPT.into(), "stop")) else {
        return;
    };
    assert!(said.contains("run 1: rc=0 answers=1"), "{said}");
    assert!(said.contains("--- answer 1: done_reason=stop"), "{said}");
    assert!(said.contains("tenths with a task kept: 0 of 10"), "{said}");
    assert_eq!(code, 0, "{said}");
}

/// D276: the meeting whose answer was cut is asked in parts, then joined: no request is the same again, the cut is counted.
#[test]
fn a_replay_counts_an_answer_cut_by_the_length() {
    let mut turn = 0;
    let Some((_, said)) = replay(move |asked| {
        turn += 1;
        match asked.contains("Transcript:") {
            _ if turn == 1 => ("{".into(), "length"),
            // Each part says its own, or two joinings would be one request.
            true => (NOTHING_KEPT.replace(r#""x""#, &format!(r#""x{turn}""#)), "stop"),
            false => (r#"{"title":"T","summary":"x"}"#.into(), "stop"),
        }
    }) else {
        return;
    };
    assert!(said.contains("run 1: rc=0") && !said.contains("asked_again=True"), "{said}");
    assert!(said.contains("answer.not_minutes: 0 of "), "{said}");
    assert!(said.lines().any(|line| line == "answer.cut_retried: 1"), "{said}");
}

/// Since #1864 a long meeting is several requests: only one asked again was refused.
#[test]
fn the_requests_of_a_meeting_s_parts_are_no_refused_answers() {
    let log = "run 1: rc=0 answers=4 took 9.0 s\n\
               --- answer 1: done_reason=stop asked_again=False\n--- answer 2: done_reason=stop asked_again=False\n\
               --- answer 3: done_reason=stop asked_again=True\n--- answer 4: done_reason=stop asked_again=False\n";
    let Some((code, said)) = recounted(log) else { return };
    assert!(
        said.contains("answer.not_minutes: 1 of 4 answers; runs without minutes: 0 of 1"),
        "{said}"
    );
    assert_eq!(code, 1, "{said}");
    let Some((code, said)) = recounted(&log.replace("True", "False")) else {
        return;
    };
    assert!(said.contains("answer.not_minutes: 0 of 4 answers"), "{said}");
    assert_eq!(code, 0, "{said}");
}

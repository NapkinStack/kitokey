//! The engine of this computer asked for more voices than a short sound can hold (#2039): sherpa-onnx then answers
//! one voice for everyone, which is no answer. No model here: the engine's answers are played, and models that do not
//! exist tell whether it was asked.

mod common;

use std::fs;

use common::{meeting, voices};
use kitokey_voices::{
    Turn,
    sherpa::{Sherpa, asked},
    tell,
};
use serde_json::json;

fn turns(labels: &[u32]) -> Vec<Turn> {
    let turn = |(at, &label): (usize, &u32)| Turn {
        start: at as f64,
        end: at as f64 + 1.0,
        label,
    };
    labels.iter().enumerate().map(turn).collect()
}

/// What the engine was asked, in order, and the labels told in the end; `first` is its answer to the number given.
fn told(hint: Option<u32>, first: &[u32], without: &[u32]) -> (Vec<Option<u32>>, Vec<u32>) {
    let mut numbers = Vec::new();
    let told = asked(hint, |number| {
        numbers.push(number);
        Ok(turns(if numbers.len() == 1 { first } else { without }))
    })
    .unwrap();
    (numbers, told.iter().map(|turn| turn.label).collect())
}

#[test]
fn one_voice_for_everyone_is_asked_again_without_the_number() {
    assert_eq!(told(Some(5), &[0, 0, 0], &[1, 0, 1]), (vec![Some(5), None], vec![1, 0, 1]));
    // One person alone was heard: said so, and asked no third time.
    assert_eq!(told(Some(2), &[0, 0], &[0, 0]), (vec![Some(2), None], vec![0, 0]));
}

#[test]
fn any_other_answer_is_kept_as_it_is() {
    assert_eq!(told(Some(5), &[0, 1, 0], &[7]), (vec![Some(5)], vec![0, 1, 0]));
    assert_eq!(told(Some(5), &[], &[7]), (vec![Some(5)], vec![]));
    assert_eq!(told(None, &[0, 0], &[7]), (vec![None], vec![0, 0]));
}

/// A meeting of five people whose turns were kept with these labels, told again by an engine without its models.
fn told_again(labels: [u32; 2]) -> (std::io::Result<kitokey_voices::Outcome>, serde_json::Value) {
    let folder = meeting(Some(5));
    let mut engine = Sherpa {
        segmentation: "no/segmentation.onnx".into(),
        embedding: "no/embedding.onnx".into(),
        threshold: 0.5,
    };
    let kept = json!({ "engine": "sherpa-onnx", "model": "segmentation + embedding", "hint": 5, "length": 20.0, "made_in": 1.0,
        "turns": [{ "start": 0.0, "end": 2.0, "label": labels[0] }, { "start": 2.0, "end": 9.0, "label": labels[1] }] });
    fs::create_dir_all(folder.path().join("derived")).unwrap();
    fs::write(folder.path().join("derived/turns.json"), kept.to_string()).unwrap();
    (tell(folder.path(), &mut engine), voices(folder.path()))
}

#[test]
fn one_voice_for_everyone_kept_from_a_run_before_is_not_read_back() {
    let (outcome, file) = told_again([0, 0]);
    let error = outcome.expect_err("the engine is asked again");
    assert_eq!(error.to_string(), "the models were refused: segmentation + embedding");
    assert!(file.get("told").is_none(), "{file}");
}

#[test]
fn voices_told_apart_by_a_run_before_are_read_back() {
    let (outcome, file) = told_again([0, 1]);
    outcome.expect("no engine is asked");
    assert_eq!(file["hint"], 5);
}

//! The first engine behind [`Diarizer`]: sherpa-onnx's offline diarization on this computer's
//! processor — a segmentation model, an embedding model and a clustering (ADR-0023). The models are
//! loaded only when a track is to be told: a number of one asks no engine. The embeddings stay in
//! sherpa-onnx's memory: nothing here reads or keeps one (#1230).

use std::{io, path::Path};

use sherpa_onnx::{OfflineSpeakerDiarization, OfflineSpeakerDiarizationConfig};

use crate::{Diarizer, Told, Turn};

pub struct Sherpa {
    pub segmentation: String,
    pub embedding: String,
    pub threshold: f32,
}

/// A model as `voices.json` names it: its file's name without `.onnx`.
fn stem(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .map_or_else(|| path.to_string(), |stem| stem.to_string_lossy().into_owned())
}

/// Asked for more voices than it holds embeddings, which a short sound gives few of, sherpa-onnx puts everyone in one
/// voice (k2-fsa/sherpa-onnx#4625, read at 2.0.4): one voice where several were asked is not taken for an answer (#2039).
fn one_for_all(turns: &[Turn], hint: Option<u32>) -> bool {
    hint.is_some_and(|n| n > 1) && !turns.is_empty() && turns.iter().all(|turn| turn.label == turns[0].label)
}

/// The turns the engine tells for the number given; everyone in one voice, it is asked again without it.
pub fn asked(hint: Option<u32>, mut engine: impl FnMut(Option<u32>) -> io::Result<Vec<Turn>>) -> io::Result<Vec<Turn>> {
    let turns = engine(hint)?;
    if one_for_all(&turns, hint) { engine(None) } else { Ok(turns) }
}

impl Diarizer for Sherpa {
    fn name(&self) -> (String, String) {
        (
            "sherpa-onnx".into(),
            format!("{} + {}", stem(&self.segmentation), stem(&self.embedding)),
        )
    }

    /// A version before #2039 kept such turns; one person alone heard is told again too, to the same end.
    fn reads_back(&self, kept: &[Turn], hint: u32) -> bool {
        !one_for_all(kept, Some(hint))
    }

    fn voices(&mut self, track: &[f32], hint: Option<u32>) -> io::Result<Told> {
        let mut config = OfflineSpeakerDiarizationConfig::default();
        config.segmentation.pyannote.model = Some(self.segmentation.clone());
        config.embedding.model = Some(self.embedding.clone());
        config.clustering.threshold = self.threshold;
        let (_, models) = self.name();
        let engine = OfflineSpeakerDiarization::create(&config)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, format!("the models were refused: {models}")))?;
        if engine.sample_rate() != kitokey_transcription::step::RATE as i32 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the segmentation model does not hear at 16000 Hz",
            ));
        }
        let turns = asked(hint, |number| {
            // The number given is the clusters' number; none, the threshold decides.
            config.clustering.num_clusters = number.map_or(-1, |n| n as i32);
            engine.set_config(&config);
            let result = engine.process(track).ok_or_else(|| {
                let seconds = track.len() / kitokey_transcription::step::RATE;
                let asked = number.map_or("no number of voices".into(), |n| format!("{n} voices"));
                io::Error::other(format!("the engine told no turns: {models}, {seconds} s, {asked} asked"))
            })?;
            let turns = result.sort_by_start_time().into_iter().map(|turn| Turn {
                start: f64::from(turn.start),
                end: f64::from(turn.end),
                label: turn.speaker.max(0) as u32,
            });
            Ok(turns.collect())
        })?;
        Ok(Told {
            turns,
            ran_on: Some("processor".into()),
        })
    }
}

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

impl Diarizer for Sherpa {
    fn name(&self) -> (String, String) {
        (
            "sherpa-onnx".into(),
            format!("{} + {}", stem(&self.segmentation), stem(&self.embedding)),
        )
    }

    fn voices(&mut self, track: &[f32], hint: Option<u32>) -> io::Result<Told> {
        let mut config = OfflineSpeakerDiarizationConfig::default();
        config.segmentation.pyannote.model = Some(self.segmentation.clone());
        config.embedding.model = Some(self.embedding.clone());
        config.clustering.threshold = self.threshold;
        // The number given is the clusters' number; none, the threshold decides.
        config.clustering.num_clusters = hint.map_or(-1, |n| n as i32);
        let engine = OfflineSpeakerDiarization::create(&config)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the models were refused"))?;
        if engine.sample_rate() != kitokey_transcription::step::RATE as i32 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the segmentation model does not hear at 16000 Hz",
            ));
        }
        let result = engine.process(track).ok_or_else(|| io::Error::other("the engine told no turns"))?;
        let turns = result
            .sort_by_start_time()
            .into_iter()
            .map(|turn| Turn {
                start: f64::from(turn.start),
                end: f64::from(turn.end),
                label: turn.speaker.max(0) as u32,
            })
            .collect();
        Ok(Told {
            turns,
            ran_on: Some("processor".into()),
        })
    }
}

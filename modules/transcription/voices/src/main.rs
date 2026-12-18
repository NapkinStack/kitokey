//! The voices step (ADR-0023, D199). For now, the binding alone: given a segmentation model and an
//! embedding model, it says the rate the engine hears at, or that the models were refused.

use sherpa_onnx::{OfflineSpeakerDiarization, OfflineSpeakerDiarizationConfig};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [segmentation, embedding] = args.as_slice() else {
        eprintln!("usage: kitokey-voices <segmentation.onnx> <embedding.onnx>");
        std::process::exit(2);
    };
    let mut config = OfflineSpeakerDiarizationConfig::default();
    config.segmentation.pyannote.model = Some(segmentation.clone());
    config.embedding.model = Some(embedding.clone());
    match OfflineSpeakerDiarization::create(&config) {
        Some(engine) => println!("{}", engine.sample_rate()),
        None => {
            eprintln!("the models were refused");
            std::process::exit(1);
        }
    }
}

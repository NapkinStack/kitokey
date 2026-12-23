//! D241: a minutes model or the voices' files that left the signed list serve until what the list recommends is whole
//! on disk, with the settings their entry gave; nothing waits. The lists are a test's, signed with a test's key: alone
//! in its program, since one list rules a run.

use std::{fs, path::Path};

use kitokey_shell::{
    confidential, engines, llm,
    model::{self, Published},
    registry, telling,
};
use serde_json::{Value, json};

/// The list shipped, its minutes models named `name-0` to `name-2`, the two first recommended, for 1 and 2 bytes of memory.
fn list(name: &str) -> Value {
    let mut list: Value = serde_json::from_str(registry::SHIPPED).unwrap();
    let models = list["llm"].as_array_mut().unwrap();
    models.resize(3, models[0].clone());
    for (at, model) in models.iter_mut().enumerate() {
        for own in ["context", "reasoning", "sampling", "engine", "good"] {
            model.as_object_mut().unwrap().remove(own);
        }
        model["address"] = format!("https://huggingface.co/other/minutes/resolve/main/{name}-{at}.gguf").into();
        model["memory"] = (at as u64 + 1).into();
        if at < 2 {
            model["good"] = "recommended".into();
        }
    }
    list
}

/// `list` with the voices' files `name-seg.onnx` and `name-emb.onnx`.
fn voices(mut list: Value, name: &str, threshold: f64) -> Value {
    for (part, file) in [("segmentation", "seg"), ("embedding", "emb")] {
        list["voices"][0][part]["address"] = format!("https://huggingface.co/other/voices/resolve/main/{name}-{file}.onnx").into();
    }
    list["voices"][0]["threshold"] = threshold.into();
    list
}

struct Signer(minisign::KeyPair);

impl Signer {
    /// `list` kept in `file` as one taken `after` seconds after the one shipped.
    fn kept(&self, file: &Path, list: &Value, after: u64) {
        let list = list.to_string();
        let comment = format!("timestamp:{}\tfile:models.json\thashed", registry::shipped().signed_at + after);
        let signature = minisign::sign(None, &self.0.sk, list.as_bytes(), Some(&comment), None)
            .unwrap()
            .to_string();
        fs::write(file, format!("{}\n{list}", signature.trim_end())).unwrap();
    }

    fn key(&self) -> String {
        self.0.pk.to_base64()
    }
}

#[test]
fn what_left_the_list_serves_until_its_replacement_is_whole() {
    let signer = Signer(minisign::KeyPair::generate_unencrypted_keypair().unwrap());
    let folder = tempfile::tempdir().unwrap();
    let (file, models) = (folder.path().join("models.list"), folder.path().join("models"));
    fs::create_dir(&models).unwrap();
    let on_disk = |name: &str| fs::write(models.join(name), b"GGUF").unwrap();

    // An earlier list, ruling a Kitokey that then quits.
    let mut before = voices(list("before"), "before", 0.7);
    before["llm"][1]["context"] = 32_768.into();
    before["llm"][1]["reasoning"] = false.into();
    before["llm"][1]["sampling"] = json!({ "temperature": 0.7 });
    // And one more, the largest it recommended, that needs a later engine: this Kitokey never writes with it.
    let mut later = before["llm"][1].clone();
    later["address"] = "https://huggingface.co/other/minutes/resolve/main/before-3.gguf".into();
    later["memory"] = 4.into();
    later["engine"] = (llm::BUILD + 1).into();
    before["llm"].as_array_mut().unwrap().push(later);
    signer.kept(&file, &before, 1);
    assert!(
        registry::Held::kept(&file, Some(&signer.key())).list().left.minutes.is_empty(),
        "nothing left it yet"
    );

    // Then one whose models are all others: it rules the rest of this program.
    signer.kept(&file, &voices(list("now"), "now", 0.5), 2);
    registry::begin(&file, Some(&signer.key()));
    let now = llm::model();
    assert_eq!(now, "now-1.gguf");
    let own = |model: &str| (llm::MARKER.to_string(), model.to_string());
    let named = |model: &str| llm::written_by(own(model), &models).1;

    // Nothing on disk: the minutes wait for the recommended one, as before.
    assert_eq!(llm::serving(&models), None);
    assert_eq!(engines::writer(None, &engines::writing(llm::serving(&models))), None);
    assert_eq!(confidential::writer(None, llm::serving(&models)), None);
    assert_eq!(named("before-1.gguf"), now);

    // One an earlier list said to need a later engine, alone on disk: as if nothing were (D246).
    on_disk("before-3.gguf");
    assert_eq!(llm::serving(&models), None);
    assert_eq!(engines::writer(None, &engines::writing(llm::serving(&models))), None);
    assert_eq!(confidential::writer(None, llm::serving(&models)), None);
    assert_eq!(named("before-3.gguf"), now);

    // One of this list's that it does not recommend, on disk by a choice: not taken for the recommended one.
    on_disk("now-2.gguf");
    assert_eq!(llm::serving(&models), None);

    // Those of the earlier list: the one it recommended for this computer serves, as this list's own is chosen.
    for at in 0..4 {
        on_disk(&format!("before-{at}.gguf"));
    }
    assert_eq!(llm::serving(&models).as_deref(), Some("before-1.gguf"));
    let writes = Some(own("before-1.gguf"));
    assert_eq!(engines::writer(None, &engines::writing(llm::serving(&models))), writes);
    assert_eq!(confidential::writer(None, llm::serving(&models)), writes);
    // The one the person had chosen among them stays theirs; one of no list, not on disk, does not.
    assert_eq!(named("before-2.gguf"), "before-2.gguf");
    assert_eq!(named("never.gguf"), "before-1.gguf");
    assert_eq!(named("before-3.gguf"), "before-1.gguf", "chosen once, it needs a later engine");
    assert_eq!(named("../models/before-2.gguf"), "before-1.gguf", "a file of the folder alone");
    // Its settings are kept with it.
    assert_eq!(llm::whole("before-1.gguf"), 32_768);
    let kept = registry::list();
    assert_eq!(
        kept.known("before-1.gguf").unwrap().options,
        ["--reasoning", "off", "--temp", "0.7"]
    );
    assert_eq!(llm::whole("before-0.gguf"), llm::WHOLE_CONTEXT);
    let unlisted = ["before-0.gguf", "before-1.gguf", "before-2.gguf", "before-3.gguf"];
    assert_eq!(llm::unlisted(&models), unlisted);

    // The newer one is offered beside each that left, never beside a choice of this list, nor beside itself.
    let newer = |named: Option<&str>, writes: &str| llm::newer(named.map(|model| (llm::MARKER, model)), writes);
    assert_eq!(newer(None, "before-1.gguf"), Some(now));
    assert_eq!(newer(Some("before-2.gguf"), "before-2.gguf"), Some(now));
    assert_eq!(newer(Some("now-2.gguf"), "now-2.gguf"), None);
    assert_eq!(newer(None, now), None);
    assert_eq!(
        llm::newer(Some(("https://elsewhere/v1", "now-2.gguf")), "now-2.gguf"),
        Some(now),
        "a service's model of that name"
    );

    // A part of the new one is not it; whole, the next minutes are written with it, whichever was named before.
    fs::write(models.join(format!("{now}.part")), b"GG").unwrap();
    assert_eq!(llm::serving(&models).as_deref(), Some("before-1.gguf"));
    on_disk(now);
    assert_eq!(llm::serving(&models).as_deref(), Some(now));
    assert_eq!(named("before-2.gguf"), now);
    assert_eq!(named("now-2.gguf"), "now-2.gguf", "a choice of this list stays the person's");

    // The voices: the earlier entry's two files, with its threshold, until this one's are both here.
    let left = |models: &Path| telling::serving(&kept.voices, &kept.left.voices, models);
    assert_eq!(left(&models), None);
    on_disk("before-seg.onnx");
    assert_eq!(left(&models), None, "half of it");
    on_disk("before-emb.onnx");
    assert_eq!(left(&models).unwrap().threshold, 0.7);
    on_disk("now-seg.onnx");
    assert_eq!(left(&models).unwrap().embedding, models.join("before-emb.onnx"));
    on_disk("now-emb.onnx");
    let model = left(&models).unwrap();
    assert_eq!((model.threshold, model.segmentation), (0.5, models.join("now-seg.onnx")));
}

fn published(name: &str) -> Published {
    Published {
        address: Box::leak(format!("https://huggingface.co/{name}").into_boxed_str()),
        host: "huggingface.co",
        bytes: 1,
        sha256: "",
    }
}

#[test]
fn a_file_two_entries_share_is_not_one_that_left() {
    let entry = |segmentation: &str, embedding: &str| registry::Voices {
        segmentation: published(segmentation),
        embedding: published(embedding),
        threshold: 0.5,
        hint: registry::Hint::Exact,
    };
    let now = entry("shared.onnx", "now.onnx");
    let folder = tempfile::tempdir().unwrap();
    for file in ["shared.onnx", "before.onnx"] {
        fs::write(folder.path().join(file), b"G").unwrap();
    }
    let left = [entry("shared.onnx", "before.onnx"), entry("gone.onnx", "absent.onnx")];
    assert_eq!(telling::gone(&now, &left, folder.path()), [vec!["before.onnx".to_string()]]);
    assert_eq!(model::file(&now.segmentation), "shared.onnx");
}

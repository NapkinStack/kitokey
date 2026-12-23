#!/usr/bin/env python3
"""Makes voices/THIRD-PARTY-NOTICES.html, what the voices program owes (D244): the crates it links, by cargo-about
from ../about.toml and ../about.hbs, then the C and C++ libraries inside sherpa-onnx's archive, which cargo-about does
not see. Run by hand, from voices/, when Cargo.lock or the archive changes; tests/notices.rs is red until then:

    cargo install --locked cargo-about --version 0.9.3 --features cli
    python3 scripts/notices.py

A new sherpa-onnx: the versions it builds with are in its cmake/*.cmake, at its tag; each text in notices/ is the file
published at that version, copied from the address below.
"""

import html
import pathlib
import re
import subprocess
import tempfile

HERE = pathlib.Path(__file__).resolve().parent.parent
RAW = "https://raw.githubusercontent.com/"
SHERPA = "2.0.4"
APACHE = "Apache License 2.0"
SHERPAS = ["core", "c-api", "cxx-api"]
FST = ["sherpa-onnx-fst", "sherpa-onnx-fstfar", "sherpa-onnx-fstlookahead", "sherpa-onnx-fstngram"]

# Name, version, licence, the libraries of the archive that are its own (none: headers compiled into others), and each
# text with its address.
LIBRARIES = [
    ("sherpa-onnx", SHERPA, APACHE, [f"sherpa-onnx-{part}" for part in SHERPAS],
     {"apache-2.0.txt": f"{RAW}k2-fsa/sherpa-onnx/v{SHERPA}/LICENSE"}),
    ("ONNX Runtime", "1.28.2", "MIT License", ["onnxruntime"],
     {"onnxruntime.txt": f"{RAW}microsoft/onnxruntime/v1.28.2/LICENSE",
      "onnxruntime-third-parties.txt": f"{RAW}microsoft/onnxruntime/v1.28.2/ThirdPartyNotices.txt"}),
    ("kaldi-decoder", "0.6.5", APACHE, ["kaldi-decoder-core"],
     {"apache-2.0.txt": f"{RAW}k2-fsa/kaldi-decoder/v0.6.5/LICENSE"}),
    ("kaldi-native-fbank", "1.23.3", APACHE, ["kaldi-native-fbank-core"],
     {"apache-2.0.txt": f"{RAW}csukuangfj/kaldi-native-fbank/v1.23.3/LICENSE"}),
    ("kaldi-native-io", "1.23.2", APACHE, ["kaldi-native-io-core"],
     {"kaldi.txt": f"{RAW}csukuangfj/kaldi_native_io/v1.23.2/LICENSE"}),
    ("kaldi-hmm-gmm", "1.4.0", APACHE, ["kaldi-hmm-gmm-core"],
     {"kaldi.txt": f"{RAW}csukuangfj/kaldi-hmm-gmm/v1.4.0/LICENSE"}),
    ("kaldifst", "1.9.2", APACHE, ["sherpa-onnx-kaldifst-core"],
     {"kaldi.txt": f"{RAW}k2-fsa/kaldifst/v1.9.2/LICENSE"}),
    ("OpenFst", "1.8.5-2026-11-21", APACHE, FST,
     {"openfst.txt": f"{RAW}csukuangfj/openfst/v1.8.5-2026-11-21/COPYING"}),
    ("simple-sentencepiece", "0.7", APACHE, ["ssentencepiece_core"],
     {"simple-sentencepiece.txt": f"{RAW}pkufool/simple-sentencepiece/v0.7/LICENSE"}),
    ("KISS FFT", "febd4cae", "BSD 3-Clause License", ["kissfft-float"],
     {"kissfft.txt": f"{RAW}mborgerding/kissfft/febd4caeed32e33ad8b2e0bb5ea77542c40f18ec/COPYING",
      "kissfft-bsd-3-clause.txt":
      f"{RAW}mborgerding/kissfft/febd4caeed32e33ad8b2e0bb5ea77542c40f18ec/LICENSES/BSD-3-Clause"}),
    ("PortAudio", "19.7.0", "MIT License", ["sherpa-onnx-portaudio_static"],
     {"portaudio.txt": f"{RAW}PortAudio/portaudio/v19.7.0/LICENSE.txt"}),
    ("utf8proc", "2.12.0", "MIT License, and Unicode's for its data", ["utf8proc"],
     {"utf8proc.txt": f"{RAW}JuliaStrings/utf8proc/v2.12.0/LICENSE.md"}),
    ("Eigen", "5.0.1", "Mozilla Public License 2.0, parts under BSD and MINPACK's", [],
     {"eigen.txt": "https://gitlab.com/libeigen/eigen/-/raw/5.0.1/COPYING.MPL2",
      "eigen-bsd.txt": "https://gitlab.com/libeigen/eigen/-/raw/5.0.1/COPYING.BSD",
      "eigen-minpack.txt": "https://gitlab.com/libeigen/eigen/-/raw/5.0.1/COPYING.MINPACK"}),
    ("hclust-cpp", "2026-02-25", "BSD 2-Clause License", [],
     {"hclust-cpp.txt": f"{RAW}csukuangfj/hclust-cpp/2026-02-25/LICENSE"}),
    ("JSON for Modern C++", "3.12.0", "MIT License", [],
     {"json.txt": f"{RAW}nlohmann/json/v3.12.0/LICENSE.MIT"}),
]


def crates() -> str:
    """The page cargo-about writes, under this program's name."""
    with tempfile.TemporaryDirectory() as folder:
        page = pathlib.Path(folder) / "crates.html"
        subprocess.run(["cargo", "about", "generate", "--locked", "--fail", "--config", "../about.toml",
                        "../about.hbs", "--output-file", page], cwd=HERE, check=True)
        return page.read_text(encoding="utf-8").replace("kitokey-transcription", "kitokey-voices")


def libraries() -> str:
    """The archive's libraries: each text once, under every library that comes under it."""
    said = [f'<h2 data-archive="sherpa-onnx@{SHERPA}">C and C++ libraries</h2>',
            f"<p>Built into sherpa-onnx {SHERPA}'s archive, which kitokey-voices links.</p>"]
    for text in dict.fromkeys(text for library in LIBRARIES for text in library[4]):
        under = [library for library in LIBRARIES if text in library[4]]
        said += [f"<h3>{html.escape(under[0][2])}</h3>", "<ul>"]
        for name, version, _, holds, texts in under:
            held = "".join(f' <span data-library="{one}"></span>' for one in holds)
            said.append(f'<li>{html.escape(name)} {version} — <a href="{texts[text]}">{texts[text]}</a>{held}</li>')
        body = (HERE / "notices" / text).read_text(encoding="utf-8-sig")
        said += ["</ul>", f'<pre class="licence-text">{html.escape(body, quote=False)}</pre>']
    return "\n".join(said) + "\n"


page = crates()
assert re.search(rf'name = "sherpa-onnx-sys"\nversion = "{re.escape(SHERPA)}"', (HERE / "Cargo.lock").read_text()), (
    f"Cargo.lock holds another sherpa-onnx than {SHERPA}: read its cmake/*.cmake, then LIBRARIES")
assert page.count("</body>") == 1
(HERE / "THIRD-PARTY-NOTICES.html").write_text(page.replace("</body>", libraries() + "</body>"), encoding="utf-8")

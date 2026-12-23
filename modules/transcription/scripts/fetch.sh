#!/usr/bin/env bash
# What this module's build takes from the network beyond its crates, each file checked against the sum the
# repository records: run once with the network, `release.sh` then needs none (D244). A source package runs it
# before it is packed. Today, sherpa-onnx's archive for this system alone; whisper.cpp comes in its crate.
set -euo pipefail
exec bash "$(dirname "$0")/../voices/scripts/fetch-sherpa-onnx.sh"

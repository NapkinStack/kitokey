#!/usr/bin/env bash
# kitokey-voices, as a package lays it, started on a meeting and models that do not exist: sherpa-onnx itself refuses
# them, in its own words, so the program runs and what it links is all there (D245), as transcription's
# voices/tests/binding.rs holds it on the program its release leaves. Usage: voices-tried.sh <the program>
set -euo pipefail
program=${1:?usage: voices-tried.sh <the program>}
meeting=$(mktemp -d)
trap 'rm -rf "$meeting"' EXIT
echo '{"contract":"session-audio/v2","started":"2026-12-15T10:30:00+01:00","stopped":"2026-12-15T10:31:00+01:00","tracks":{"local":{"device":"Mic"},"remote":{"device":"Speakers"}}}' \
  > "$meeting/session.json"
# A WAV of no sound: 48 kHz, 24 bits, two channels, its sizes left open; and a clock with no reading.
printf 'RIFF\377\377\377\377WAVEfmt \020\0\0\0\001\0\002\0\200\273\0\0\0\145\004\0\006\0\030\0data\377\377\377\377\0\0\0\0\0\0' > "$meeting/local.wav"
cp "$meeting/local.wav" "$meeting/remote.wav"
: > "$meeting/clock.jsonl"
echo '{"type":"complete","duration":0.0,"made":"2026-12-15T10:42:07+01:00"}' > "$meeting/transcript.jsonl"
echo '{"contract":"voices/v1","hint":2}' > "$meeting/voices.json"
code=0
said=$(KITOKEY_LOG=off "$program" "$meeting" --segmentation no-such-segmentation.onnx --embedding no-such-embedding.onnx \
  --threshold 0.5 2>&1) || code=$?
echo "$said"
[ "$code" = 1 ] && grep -q 'does not exist' <<<"$said" && grep -q 'the models were refused' <<<"$said" ||
  { echo "voices: not sherpa-onnx's refusal, exit $code" >&2; exit 1; }

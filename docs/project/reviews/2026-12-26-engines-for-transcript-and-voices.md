# Which engine hears the meeting, and which tells its voices apart (D249, 2026-12-26)

```mermaid
flowchart LR
    M["The meeting's sound"]:::fact --> T{"Transcript:<br/>whisper.cpp or<br/>transcribe.cpp?"}:::ask
    M --> V{"Voices:<br/>sherpa-onnx or<br/>another?"}:::ask
    M --> B{"Both in<br/>one model?"}:::ask
    T --> K["Keep whisper large-v3-turbo<br/>as the recommended model"]:::keep
    T --> F["Change « faster »:<br/>whisper small errs too much in French"]:::change
    V --> S["Keep segmentation 3.0<br/>and CAM++"]:::keep
    B --> N["No: none gives French text,<br/>voices and times together"]:::keep
```

**Legend** — grey: the input · dark blue: what is asked · green: keep · orange: change proposed.

Published figures only, each with its source; nothing was measured on a machine of the team. Pages were read on 2026-12-26.
WER: words wrong in a hundred. DER: time given to the wrong voice, missed or made up, in a hundred. Lower is better.

## Conclusion

| Step | Conclusion | Why |
|---|---|---|
| Transcript, recommended | **Keep** whisper large-v3-turbo on whisper.cpp, **for want of a French meeting figure**, not because it is ahead | Nano and Cohere Transcribe 2.0 are lower than turbo in both languages: on read sentences, and in English meetings, 7.70 and 6.52 against 13.88 [3, 8]. But no French **meeting** figure exists for either; turbo holds 6.30 to 9.86 on spontaneous French [2]; and both lose three things Kitokey uses: the meeting's context, the language it detected, and 86 of 100 languages |
| Transcript, « faster » | **Change proposed**: Cohere Transcribe 2.0 nano, for its 14 languages, whisper small staying for the others | The words « Faster, less accurate: for older computers » hold: small is 3.9 times as fast as turbo on a Ryzen 4750U. What they do not say is how much less accurate in French: 13.30 against 5.51, and 28 to 37 on spontaneous French, about one word in three: too many, in our judgement, to write minutes from. Nano: 4.86, and faster than small on that same machine, the only one where both are published; on a Mac, no speed of nano is |
| Voices | **Keep** segmentation 3.0 and CAM++ on sherpa-onnx | No figure is published for our pair, so no lower one can be shown; the best candidate takes no number of voices and is uneven in French |
| One model for both | **No** | See [Both at once](#both-at-once) |

The change is a proposal: it needs a deliverable, whose criteria hold at least these two: a French meeting transcribed by small,
nano **and turbo**, which also answers for the recommended model; and nano at least as fast as whisper small on a Mac, where
small is published at 39.8 × real time on an M4 and 88.2 × on an M4 Max, by Metal [1].

## Transcript

Threshold (cycle 21): lower errors in French **and** in English, no system lost, times kept.
WER on FLEURS, sentences read aloud, 8-bit files, 95 % interval in brackets [1]. Speed: the computing alone, on the
catalogue's 35 s sample, « dots »; its 11 s one gives others (turbo on the processor: 1.1 ×).

| Model | French | English | File | Speed, Ryzen 4750U: processor / Vulkan [1] | Licence | Threshold |
|---|---|---|---|---|---|---|
| whisper large-v3-turbo (shipped) | 5.51 (5.01–6.06) | 4.38 (3.95–4.84) | 0.89 GB | 1.7 × / 3.7 × real time | MIT | — |
| whisper small (shipped, « faster ») | 13.30 (12.47–14.19) | 6.51 (5.88–7.22) | 0.27 GB | 6.7 × / 12.6 × | Apache-2.0 | — |
| Parakeet TDT 0.6B v3 | 5.30 (4.77–5.78) | **4.83** (4.39–5.30) | 0.74 GB | 12.2 × / 25.8 × | CC-BY-4.0 | Fails: higher in English |
| Cohere Transcribe 2.0 nano | 4.86 (4.40–5.34) | 4.05 (3.62–4.53) | 0.53 GB | 17.0 × / 30.2 × | Apache-2.0 | Lower in both, within the intervals of turbo |
| Cohere Transcribe 2.0 | 3.68 (3.20–4.21) | 3.27 (2.88–3.67) | 2.35 GB | 4.6 × / 9.2 × | Apache-2.0 | Lower in both, outside them |

The change proposed for « faster » is nano against **small**, read by the same threshold: 4.86 against 13.30 in French, 4.05 against
6.51 in English, the intervals apart in both; no system lost; times by word.

How far these figures go:

- The rows are not one measure: whisper's are marked « legacy-published », Cohere's « asr-publication-v2 » [1]. All were made
  without times, on transcribe.cpp, not on whisper.cpp.
- **No French meeting figure was found for any of the five.** The nearest is spontaneous French, Quebec's public inquiries:
  turbo 6.30 to 9.86, small 28.22 to 36.83 over four sets; neither Cohere nor Parakeet is in it. Its authors say that FLEURS
  does not predict what they observe [2].
- Elsewhere, the turbo Kitokey ships is behind both Cohere models. Its figures are the Open ASR Leaderboard's of 2026-12-09, the
  column « Original » of TheStage AI's card [8]; the others are on Cohere's card [3], its French runs its own: near, not one measure.

| | whisper large-v3-turbo, the original [8] | Cohere nano [3] | Cohere 2.0 [3] | Parakeet v3 [3] | whisper large-v3 [3] |
|---|---|---|---|---|---|
| AMI, meetings in English | 13.88 | 7.70 | 6.52 | 9.01 | 13.63 |
| FLEURS, French | 4.92 | 4.31 | 2.73 | 4.81 | 5.01 |

- The file Kitokey ships is an 8-bit one of that turbo. TheStage AI's own version of it, with 7.01 on AMI, is another model: its
  figures say nothing of ours. The leaderboard itself could not be opened: it is read through these two cards.

| | whisper.cpp | transcribe.cpp 0.6.0 (2026-12-07) [4] |
|---|---|---|
| Version | 1.8.3 inside `whisper-rs-sys` 0.15.0, shipped; 1.9.6 is the last (2026-11-23) [5] | The last; « pre-1.0 », its binary interface may break between minor versions |
| Models | Whisper | Whisper, Parakeet, Cohere and others |
| Times | Segment | Whisper: segment. Parakeet and Cohere: word. Cohere's segment is a whole piece of up to 35 s, so ours would be to build |
| Context of the meeting | Yes, `context.txt` is given | Whisper: yes. Parakeet: a vocabulary alone. Cohere 2.0: not in the list of models that take either |
| Language | Detected and written | Cohere 2.0: 14 languages; detected, but not said which |
| Systems, prebuilt | Built with Kitokey: processor, Metal, Vulkan | Linux and Windows x86_64 (processor, Vulkan, CUDA), Linux arm64 (processor, Vulkan), Mac arm64 (Metal) and x86_64 (processor) |
| Licence | MIT | MIT |
| Who keeps it | ggml-org | One person in effect: 579 contributions, the next 2 |
| Open defects that matter | [1724](https://github.com/ggml-org/whisper.cpp/issues/1724), [4258](https://github.com/ggml-org/whisper.cpp/issues/4258): text invented on silence; [3729](https://github.com/ggml-org/whisper.cpp/issues/3729): sentences dropped or repeated on long recordings. [4243](https://github.com/ggml-org/whisper.cpp/issues/4243), [4211](https://github.com/ggml-org/whisper.cpp/issues/4211), [4046](https://github.com/ggml-org/whisper.cpp/issues/4046) are its voice detection's, which Kitokey does not use | [71](https://github.com/handy-computer/transcribe.cpp/issues/71): Parakeet v3 drops some 15 s in silence; [331](https://github.com/handy-computer/transcribe.cpp/issues/331): its Windows libraries, unsigned, are blocked by Smart App Control; [320](https://github.com/handy-computer/transcribe.cpp/issues/320): Cohere 2.0 stops on CUDA 13.3 |

**What a change costs in Kitokey** (estimated from the code, 2026-12-26): one more engine behind the `Engine` interface of
`modules/transcription/src/step.rs` (ADR-0003); a third native library to build and sign on three systems, in a program of its
own as D199 did for sherpa-onnx, since both hold a copy of ggml; the segments built from words; a list of models that says which
languages each hears; and the loss of `context.txt` for that model, said to the person.

## Voices

| | sherpa-onnx 2.0.4 (2026-12-09), shipped | Nemotron 3 Diarization (2026-09-23) |
|---|---|---|
| Models | Segmentation 3.0 with 3D-Speaker CAM++ | One model, 8 voices at most |
| Times | Yes | Yes |
| Number of voices | Given by the person | Always found by itself [7] |
| French | No published figure for this pair. Ours: median 15.3 on 61 calls (Simsamu), the number given (ADR-0023) | See below; its card names no French figure [6] |
| English | No published figure for this pair | AMI, headsets mixed: 9.25; DIHARD III: 12.73 [6] |
| Where it runs | Processor on the three systems | transcribe.cpp 0.6.0, on its systems; in sherpa-onnx since [2026-12-21](https://github.com/k2-fsa/sherpa-onnx/pull/4561), in no version yet |
| Licence | Apache-2.0; the models' in ADR-0023 | OpenMDW-1.1; whether the GPL accepts it was **not assessed** |
| Open defects | [4315](https://github.com/k2-fsa/sherpa-onnx/issues/4315): two voices merged by AVX2; [1466](https://github.com/k2-fsa/sherpa-onnx/issues/1466): worse without the number; [4269](https://github.com/k2-fsa/sherpa-onnx/issues/4269): cannot be stopped midway | — |

The one French comparison found is LINAGORA's [7]. This is an **extract**: three of its seven systems, its four French sets, DER
with the number of voices unknown, then given. Its page says neither the
margin allowed around a change of voice (the collar) nor how voices that overlap are counted:

| System | ETAPE (3 files) | LINAGORA's meetings (10) | SUMM-RE (34) | Simsamu (23) |
|---|---|---|---|---|
| pyannote 3.1 | 12.47 / 12.49 | 32.03 / 33.66 | 32.52 / 34.08 | 17.78 / 18.35 |
| pyannote community-1 | 12.80 / 28.76 | 29.49 / 42.50 | 28.88 / 29.41 | 19.25 / 18.38 |
| Nemotron 3 | 23.34 | 36.08 | **19.08** | **17.29** |

Among these three, Nemotron 3 is the best on two sets of four and the worst on the two others. Among the seven, it is the best on
SUMM-RE alone: pyannote 2.1 is ahead on Simsamu (16.75, then 15.84), and LINAGORA's own linto-simple on ETAPE (7.50) and on
LINAGORA's meetings (23.02), the number unknown. On those meetings its gap with community-1 is mostly speech missed (25.7 against
14.6), where the references count pauses as speech; it confuses the voices less (6.0 against 9.4). Two files of ETAPE and three of
LINAGORA's hold more than its 8 voices.
Our pair is in no row, and our 15.3 is a median over other files: it cannot be set beside them.
A change here would cost a new model and its licence, and the number the person gives would no longer be used.

## Both at once

Of transcribe.cpp 0.6.0's models that write text and tell voices apart, Granite Speech 4.1 2B plus alone knows French: 8.82 on
FLEURS, above turbo's 5.51 [1], and its voices and its times cannot be asked together [4]. MOSS is in English and Chinese,
Multitalker in English.

## What would change this conclusion

- A French meeting figure for nano or Cohere 2.0, published or from the deliverable proposed: lower than turbo's, it reopens the
  recommended model.
- A sherpa-onnx version with Nemotron 3 **and** its licence assessed: read the voices again.

## Sources

1. transcribe.cpp 0.6.0, `catalog.db` of 2026-12-07: <https://github.com/handy-computer/transcribe.cpp/releases/download/v0.6.0/catalog.db>
2. *CommissionsQc*, 2025-08: <https://arxiv.org/abs/2508.21193>
3. Cohere Transcribe 2.0 nano's card, the leaderboard of 2026-12-04 as its publisher copies it: <https://huggingface.co/CohereLabs/cohere-transcribe-2.0-nano>
4. transcribe.cpp 0.6.0's documents: <https://github.com/handy-computer/transcribe.cpp/tree/v0.6.0/docs>
5. whisper.cpp's releases: <https://github.com/ggml-org/whisper.cpp/releases>
6. Nemotron 3 Diarization's card, collar 0 but for CALLHOME: <https://huggingface.co/nvidia/Nemotron-3-Diarization>
7. LINAGORA's benchmark: <https://github.com/linagora-labs/speaker-diarization-benchmark>
8. TheStage AI's card, whose column « Original » is openai/whisper-large-v3-turbo on the leaderboard: <https://huggingface.co/TheStageAI/thewhisper-large-v3-turbo>

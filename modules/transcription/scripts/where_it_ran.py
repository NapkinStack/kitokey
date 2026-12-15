"""Where the built program heard: it transcribes tests/sound/speech.wav, as a session's microphone,
and says what its transcript and its log say of where Whisper ran (D182, D183).

    python where_it_ran.py <kitokey-transcription> <model> --want processor|card [--container <image>]

Prints whisper.cpp's own line (`using <device> backend` or `no GPU found`) and the transcript's
`ran_on` (D185). Fails when the program fails, when the transcript says not where it ran, when its
output's `ran_on` event does not say the same place before `written` (D203), or with
--want processor when it ran elsewhere. With --want card, a run on the processor passes with a
warning: a runner with no graphics device proves the build and the processor, never the card.
With --container, the program runs in that Windows container, its folder, the model's and the
session's mounted: a Windows without Vulkan's loader where the runner has one (D183).
"""

import argparse
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

SOUND = pathlib.Path(__file__).resolve().parent.parent / "tests" / "sound" / "speech.wav"


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("program")
    parser.add_argument("model")
    parser.add_argument("--want", choices=("processor", "card"), required=True)
    parser.add_argument("--container")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as folder:
        session, logs = pathlib.Path(folder, "session"), pathlib.Path(folder, "logs")
        session.mkdir()
        logs.mkdir()
        shutil.copyfile(SOUND, session / "me.wav")
        # The other side silent, as long: the same header, its samples zeros.
        sound = SOUND.read_bytes()
        (session / "others.wav").write_bytes(sound[:44] + bytes(len(sound) - 44))
        (session / "session.json").write_text(
            json.dumps(
                {
                    "contract": "session-audio/v1",
                    "started": "2026-12-14T10:00:00+01:00",
                    "stopped": "2026-12-14T10:00:07+01:00",
                }
            )
        )
        program, model = pathlib.Path(args.program).resolve(), pathlib.Path(args.model).resolve()
        if args.container:
            command = ["docker", "run", "--rm", "-v", f"{program.parent}:C:\\k", "-v", f"{model.parent}:C:\\m"]
            command += ["-v", f"{folder}:C:\\w", "-e", "KITOKEY_LOG_DIR=C:\\w\\logs", args.container]
            command += [f"C:\\k\\{program.name}", "C:\\w\\session", "--model", f"C:\\m\\{model.name}"]
        else:
            command = [str(program), str(session), "--model", str(model)]
        environment = dict(os.environ, KITOKEY_LOG_DIR=str(logs))
        run = subprocess.run(command + ["--language", "fr"], env=environment, capture_output=True, text=True)
        print(run.stdout, end="")
        print(run.stderr, end="", file=sys.stderr)
        if run.returncode != 0:
            print(f"the program failed ({run.returncode})", file=sys.stderr)
            return 1
        lines = [json.loads(line) for line in (session / "transcript.jsonl").read_text("utf-8").splitlines()]
        for line in lines:
            print(json.dumps(line, ensure_ascii=False))
        said = [
            json.loads(line)
            for log in logs.glob("*.jsonl")
            for line in log.read_text("utf-8").splitlines()
            if '"transcription.ran_on"' in line
        ]
        for line in said:
            print(f"whisper.cpp said: {line.get('whisper_cpp')}")
        complete = lines[-1] if lines and lines[-1].get("type") == "complete" else {}
        ran_on = complete.get("ran_on")
        if not ran_on or not said:
            print("the transcript or the log says not where Whisper ran", file=sys.stderr)
            return 1
        print(f"ran_on: {ran_on}")
        events = [json.loads(line) for line in run.stdout.splitlines() if line.strip()]
        names = [event.get("event") for event in events]
        told = [event.get("place") for event in events if event.get("event") == "ran_on"]
        if told != [ran_on] or "written" not in names or names.index("ran_on") > names.index("written"):
            print(f"the output told {told} before written, the transcript says {ran_on}", file=sys.stderr)
            return 1
        if ran_on == "processor" and args.want == "card":
            print("::warning::Whisper ran on the processor: this runner offered no graphics device, the card is a person's run")
        if ran_on != "processor" and args.want == "processor":
            print(f"Whisper ran on {ran_on}, not on the processor", file=sys.stderr)
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

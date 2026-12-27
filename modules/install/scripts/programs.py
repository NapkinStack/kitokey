"""No package misses a program the shell starts (D245). The shell's built program holds the name of each one it
starts, `kitokey-<name>`; each package's own making asks this of what it laid, and stops before the package is
made on a name that is neither beside the shell nor listed here with its reason.

The compiler lays texts one against the next, with nothing between: `kitokey-llmlistening` is kitokey-llm, then
another text. A name is therefore known by its start, unless a `-` alone follows: `kitokey-llm-tool` is another one, but
`kitokey-summary--language` is kitokey-summary, then an option (#1992): no program's name holds `--`.
A new program named as another followed by letters alone, `kitokey-llms`, would be taken for it.

Usage: programs.py <linux|macos|windows> <the folder holding the shell and its programs>
"""
import os
import re
import sys

# What the shell's program names that is no program.
NO_PROGRAM = {
    "kitokey-shell": "the shell's own crate",
    "kitokey-llm-said": "the thread that reads what kitokey-llm says",
    "kitokey-signer": "the worker that signs downloads, its address, which main's builds alone hold (KITOKEY_SIGNER_URL)",
    "kitokey-peaks": "the thread that draws a meeting's waveform, a name the Mac's shell holds",
    "kitokey-trial": "the trial's file, .kitokey-trial",
    "kitokey-trial-meetings": "the trial's other file, .kitokey-trial-meetings",
    "kitokey-writable-": "the file that tries whether a folder can be written, .kitokey-writable-<n>",
}
# A program's name cut by the compiler, which compares 16 bytes at once, and what follows it in the whole name: the
# start alone is no program, the whole name is one.
CUT = {
    "kitokey-transcri": "ption",
}
# The programs one system alone has, and why.
ONLY_ON = {
    "kitokey-speech": ("macos", "Apple's SpeechAnalyzer, which macOS alone has (D42)"),
}


def missing(system, shell, held):
    """The names in the shell's program that are neither <held> nor listed above; it must name one at least."""
    known = set(held) | set(NO_PROGRAM) | {name for name, (only, _) in ONLY_ON.items() if only != system}
    # A name between two slashes, of either kind, is a folder: of an address, or of the machine that built it, whose
    # name may hold anything a file's does: Launchpad draws its own at random, kitokey-kUG904 (#1880).
    named = {name.decode() for name in re.findall(rb"(?!(?<=[/\\])kitokey-[\w.-]+[/\\])kitokey-[a-z][a-z-]*", shell)}
    if not named:
        return ["(none named: this is not the shell's built program)"]
    explained = re.compile("|".join([re.escape(name) + ("" if name.endswith("-") else "(?!-(?!-))") for name in sorted(known)]
                                    + [f"{start}(?!{rest})" for start, rest in CUT.items()]))
    return sorted(name for name in named if not explained.match(name))


def refuse(system, shell, held):
    """Ends the making of a package that holds <held>, when the shell at <shell> names a program it does not."""
    with open(shell, "rb") as file:
        absent = missing(system, file.read(), [name.removesuffix(".exe") for name in held])
    if absent:
        sys.exit(f"programs: the shell names {', '.join(absent)}, which this package does not hold: add the program to "
                 "it, or, if it is none, to modules/install/scripts/programs.py with its reason")


if __name__ == "__main__":
    system, folder = sys.argv[1:3]
    refuse(system, os.path.join(folder, "kitokey.exe" if system == "windows" else "kitokey"), os.listdir(folder))

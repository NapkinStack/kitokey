#!/usr/bin/env bash
# The three systems' programs and symbols scripts/symbols-test.py reads, made on Linux with clang, dsymutil and Rust's own
# linker. Run by hand when fault.c changes.
set -euo pipefail
cd "$(dirname "$0")"
out=$PWD work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp fault.c "$work" && cd "$work"
# Called by a relative path: a .pdb keeps the linker's, which would name a person's folder.
ln -s "$(find "$(rustc --print sysroot)" -name rust-lld -print -quit)" linker
quiet=(-g -O1 -c -ffile-prefix-map="$work"=. -fdebug-compilation-dir=. -fno-ident)
clang --target=x86_64-unknown-linux-gnu "${quiet[@]}" -fPIE fault.c -o linux.o
./linker -flavor gnu -pie --build-id -e start --no-dynamic-linker linux.o -o kitokey-linux
objcopy --only-keep-debug kitokey-linux kitokey-linux.debug
strip kitokey-linux
clang --target=x86_64-pc-windows-msvc "${quiet[@]}" -gcodeview -gno-codeview-command-line fault.c -o windows.obj
./linker -flavor link /debug /entry:start /subsystem:console /nodefaultlib /pdbaltpath:%_PDB% /pdbsourcepath:. \
  /out:kitokey-windows.exe /pdb:kitokey_windows.pdb windows.obj
clang --target=arm64-apple-macos12 "${quiet[@]}" fault.c -o mac.o
./linker -flavor darwin -arch arm64 -platform_version macos 12 12 -e _start -undefined dynamic_lookup -oso_prefix "$work/" \
  -o kitokey-mac mac.o
dsymutil --oso-prepend-path "$work" kitokey-mac -o mac.dSYM
cp mac.dSYM/Contents/Resources/DWARF/kitokey-mac kitokey-mac.dwarf
cp kitokey-mac kitokey-mac.unstripped
llvm-strip -S -x kitokey-mac
cp kitokey-linux kitokey-linux.debug kitokey-windows.exe kitokey_windows.pdb kitokey-mac kitokey-mac.dwarf kitokey-mac.unstripped "$out"

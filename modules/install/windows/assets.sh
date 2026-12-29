#!/usr/bin/env bash
# The images of Windows' package, drawn from the shell's mark, the SVG given: run by hand when the mark changes, with
# ImageMagick 7 and librsvg (README.md). Their sizes are Microsoft's, held by scripts/test.sh; msix.py adds the
# copies that ask for no plate.
# Usage: assets.sh <mark.svg>
set -euo pipefail
mark=$(realpath "$1")
cd "$(dirname "$0")/Assets"
draw() { magick -background none -density 384 "$mark" -resize "$2x$2" -define png:exclude-chunks=date,time "PNG32:$1.png"; }
for scale in 100:50 125:63 150:75 200:100 400:200; do draw "StoreLogo.scale-${scale%:*}" "${scale#*:}"; done
for scale in 100:150 200:300 400:600; do draw "Square150x150Logo.scale-${scale%:*}" "${scale#*:}"; done
draw Square44x44Logo.scale-100 44
for side in 16 20 24 30 32 36 40 48 60 64 72 80 96 256; do draw "Square44x44Logo.targetsize-$side" "$side"; done

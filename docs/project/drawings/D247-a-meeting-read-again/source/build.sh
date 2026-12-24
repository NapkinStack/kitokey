#!/usr/bin/env bash
# The boards, live: build.sh <an empty folder>, then open <folder>/board.html in a browser.
# The interface is taken from the commit the drawing was made on, so what the shell became since changes nothing here.
set -euo pipefail
readonly COMMIT=84bbd1c7779159a232bd801c424d0d06f0fc5935
out=${1:?"usage: build.sh <an empty folder>"}
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"
[ -z "$(ls -A "$out")" ] || { echo "build.sh: $out is not empty" >&2; exit 1; }
out=$(cd "$out" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
git -C "$root" archive "$COMMIT" modules/shell/ui modules/shell/src/words/window | tar -x -C "$out"
mv "$out/modules/shell/ui" "$out/app"
GIT_CEILING_DIRECTORIES=$out git -C "$out/app" apply --whitespace=nowarn "$here/interface.patch"
mv "$out/app/index.html" "$out/app/page.html"
python3 "$here/words.py" "$out/modules/shell/src/words/window" "$out/app/words.js"
cp "$here"/*.js "$here"/*.css "$here"/*.html "$out/app/"
sed 's/<html lang="en">/<html lang="en" data-live>/; s|\.\./\.\./\.\./\.\./modules/shell/ui/|app/|g' "$here/../board.html" > "$out/board.html"
rm -r "$out/modules"
echo "open $out/board.html"

#!/usr/bin/env bash
# mac-store.sh: mac/Store.swift against StoreKit's test configuration, on a Mac with Xcode (D139, criterion 1).
# A run that plays no test, or fewer than the file holds, fails.
set -euo pipefail
here="$(cd "$(dirname "$0")/../mac/tests" && pwd)"
minimum="$(<"$here/../../../install/mac/minimum")"
made="$(mktemp -d)"
# StoreKit leaves a receipt in the test's application that this user may not delete: its folder left behind fails nothing.
trap 'rm -rf "$made" 2>/dev/null || true' EXIT
command -v xcodegen >/dev/null || brew install --quiet xcodegen
# Made in a copy: XcodeGen writes the project beside its sources, and finds none from another folder.
cp -R "$here/.." "$made/mac"
xcodegen generate --quiet --spec "$made/mac/tests/project.yml"
xcodebuild test -project "$made/mac/tests/Store.xcodeproj" -scheme Store -destination 'platform=macOS' \
  -derivedDataPath "$made/derived" MACOSX_DEPLOYMENT_TARGET="$minimum" >"$made/log" 2>&1 && ended=0 || ended=$?
grep -E "error:|Test Case .*(passed|failed)|Executed" "$made/log" || tail -40 "$made/log"
written=$(grep -c '^    func test' "$here/StoreTests.swift")
played=$(grep -cE "Test Case .* passed" "$made/log" || true)
[ "$ended" = 0 ] && [ "$played" = "$written" ] ||
  { echo "::error::the store's tests: $played of $written passed, xcodebuild ended with $ended"; exit 1; }

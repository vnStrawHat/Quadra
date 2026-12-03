#!/usr/bin/env bash
# tools/doomfire.sh: the terminal's throughput (specs/14, "Terminal throughput"). Builds the
# fire demo in the dist profile and prints the engine's ceiling (doomfire-feed, no console, no
# window) and the console host's (doomfire-conpty). The number of a real OneTerm window is
# taken in the app's repository (specs/00, "Where OneTerm lives").
set -euo pipefail
cd "$(dirname "$0")/.."
tools/cargo.sh build --profile dist -p quadra-bench-doomfire 2>&1 | grep -E "^(error|warning)" -A12 || true
# Microsoft's newer console host beside the binaries, by OneTerm's script where
# tools/oneterm.sh has fetched the app.
if [ -f .tmp/oneterm-check/scripts/conpty.sh ]; then
	CARGO="$PWD/tools/cargo.sh" bash .tmp/oneterm-check/scripts/conpty.sh > /dev/null
else
	echo "doomfire: OneTerm is not fetched (tools/oneterm.sh check): the system's console host is measured"
fi
target/dist/doomfire-feed.exe --seconds 5 --size 200x50
target/dist/doomfire-conpty.exe --seconds 8 --size 147x40

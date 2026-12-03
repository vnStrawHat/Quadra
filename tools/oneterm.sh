#!/usr/bin/env bash
# tools/oneterm.sh [cargo command and arguments]: OneTerm, the app built on Quadra that lives
# in its own repository (specs/00, "Where OneTerm lives"), built and tested against this
# checkout of Quadra, to see what a change here does to the app. It fetches the head of the
# app's repository into .tmp/oneterm-check (ONETERM_REF names another branch or tag) and
# names Quadra's crates there by their paths here in place of the commit the app pins.
# Without arguments it runs the app's tests; `tools/oneterm.sh check --workspace
# --all-targets` only compiles, `tools/oneterm.sh run -p oneterm-shots -- <folder>` draws
# its screens. Not in the gate: it needs the network, and the app's tree is large.
set -euo pipefail
cd "$(dirname "$0")/.."
url=https://github.com/vnStrawHat/OneTerm
copy=.tmp/oneterm-check
[ -d "$copy/.git" ] || { rm -rf "$copy" && git init -q "$copy"; }
# The copy is scratch: what a run before wrote in it (the manifest below, the lock file) goes.
if git -C "$copy" fetch -q --depth 1 "$url" "${ONETERM_REF:-main}"; then
	git -C "$copy" reset -q --hard FETCH_HEAD
elif git -C "$copy" rev-parse -q --verify HEAD > /dev/null; then
	echo "oneterm: could not fetch $url: trying what was fetched before" >&2
	git -C "$copy" reset -q --hard HEAD
else
	echo "oneterm: could not fetch $url" >&2
	exit 1
fi
here=$(cygpath -m "$PWD" 2>/dev/null || pwd)
sed -i -E "s|^(quadra[a-z-]*) = \{ git = \"https://github.com/vnStrawHat/Quadra\", rev = \"[0-9a-f]+\"|\1 = { path = \"$here/crates/\1\"|" "$copy/Cargo.toml"
! grep -q 'vnStrawHat/Quadra' "$copy/Cargo.toml" ||
	{ echo "oneterm: $copy/Cargo.toml still names Quadra by git: its shape changed, this script must follow" >&2; exit 1; }
echo "oneterm: $(git -C "$copy" log -1 --format='%h %s') against Quadra $(git log -1 --format=%h)$(git diff --quiet HEAD -- crates || echo ' and what is not committed')"
[ $# -gt 0 ] || set -- test --workspace
command="$1"
shift
exec tools/cargo.sh "$command" --manifest-path "$copy/Cargo.toml" "$@"

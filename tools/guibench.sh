#!/usr/bin/env bash
# tools/guibench.sh [--pointer] [--quick] [app ..]: the apps of gui-bench measured from
# outside on Windows, Quadra's among them (specs/14, "The benchmark's apps on Windows").
#
# Fetches gui-bench into .cache/gui-bench if it is not there, copies its apps to
# .tmp/gui-bench (the clone is not changed), builds egui, freya, gpui-kit, gpui-kit-fast and
# zgui as its repository has them (the toolchain and the lock files it pins; cargo's
# registry and output under .cache), builds bench/dashboard, then runs tools/guibench.py over
# the apps named (all six without names) into .tmp/bench/guibench.jsonl and prints the
# tables. --pointer lets the run put the real pointer over the windows, for the hover probes.
set -uo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
flags=() names=()
for arg in "$@"; do case "$arg" in --*) flags+=("$arg") ;; *) names+=("$arg") ;; esac; done
[ ${#names[@]} -gt 0 ] || names=(quadra egui freya gpui-kit gpui-kit-fast zgui)

clone=.cache/gui-bench copy=.tmp/gui-bench
[ -d "$clone/.git" ] || git clone -q https://github.com/zortax/gui-bench "$clone" || exit 1
toolchain=$(sed -n 's/^channel = "\(.*\)"/\1/p' "$clone/rust-toolchain.toml")
bin="$(rustup run "$toolchain" rustc --print sysroot | tr '\' '/')/bin"
if [ ! -d "$copy" ]; then
	mkdir -p "$copy" && cp -r "$clone/apps" "$copy/"
	# A link in the repository is a file here: gpui-kit-fast builds gpui-kit's sources.
	rm -rf "$copy/apps/gpui-kit-fast/src" && cp -r "$copy/apps/gpui-kit/src" "$copy/apps/gpui-kit-fast/src"
fi
export CARGO_HOME="$(cygpath -w "$root/.cache/cargo-home")"
export CARGO_TARGET_DIR="$(cygpath -w "$root/.cache/gui-bench-target")"
export RUSTC="$(cygpath -w "$bin/rustc.exe")" TMP="$(cygpath -w "$root/.tmp")"
export TEMP="$TMP" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}"
apps=()
for name in "${names[@]}"; do
	if [ "$name" = quadra ]; then
		(unset CARGO_HOME CARGO_TARGET_DIR RUSTC; tools/cargo.sh build --profile dist -p quadra-bench-dashboard) || exit 1
		apps+=("quadra=target/dist/dashboard.exe")
		continue
	fi
	(cd "$copy/apps/$name" && PATH="$bin:$PATH" "$bin/cargo.exe" build --release --locked) || { echo "guibench: $name does not build" >&2; continue; }
	exe=$(sed -n 's/^name = "\(.*\)"/\1/p' "$copy/apps/$name/Cargo.toml" | head -1)
	apps+=("$name=.cache/gui-bench-target/release/$exe.exe")
done
mkdir -p .tmp/bench
out=.tmp/bench/guibench.jsonl
: > "$out"
python tools/guibench.py "$out" "${apps[@]}" "${flags[@]}" && python tools/guibench_report.py "$out"

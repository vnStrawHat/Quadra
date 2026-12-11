#!/usr/bin/env bash
# tools/guibench.sh [--pointer] [--quick] [--build] [app ..]: the apps of gui-bench measured
# from outside on Windows, Quadra's among them (specs/14, "The benchmark's apps on Windows").
#
# Fetches the benchmark (github.com/huacnlee/gui-bench at the commit below: the original and
# the apps added to it) into .cache/gui-bench-hl if it is not there, copies its apps to
# .tmp/gui-bench-hl (the clone is not changed), builds the apps named as its justfile builds
# them (the toolchains and the lock files it pins; registries, caches and output under
# .cache), each into .cache/gui-bench-bin, builds bench/dashboard, then runs
# tools/guibench.py over them (all without names) into .tmp/bench/guibench.jsonl and prints
# the tables. --build stops after the builds; --pointer lets the run put the real pointer
# over the windows, for the hover probes.
set -uo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
flags=() names=() measure=1
for arg in "$@"; do case "$arg" in --build) measure= ;; --*) flags+=("$arg") ;; *) names+=("$arg") ;; esac; done
# Without names: the apps of the comparison. dioxus, dioxus-skia, egui, floem, freya, iced,
# iced-tuned, slint, tauri and vizia are built and measured by name only (the user's decision,
# specs/14).
[ ${#names[@]} -gt 0 ] || names=(quadra zgui gpui-kit gpui-kit-tuned gpui-kit-fast nsh nsh-rs mygo rune)

clone=.cache/gui-bench-hl copy=.tmp/gui-bench-hl bins=.cache/gui-bench-bin
commit=5be1e050e71f2b498723e01ef48ee48c0e526ef9
if [ ! -d "$clone/.git" ]; then
	git clone -q https://github.com/huacnlee/gui-bench "$clone" && git -C "$clone" checkout -q "$commit" || exit 1
fi
if [ ! -d "$copy" ]; then
	mkdir -p "$copy" && cp -r "$clone/apps" "$copy/"
	# A link in the repository is a file here: gpui-kit-fast builds gpui-kit's sources.
	rm -rf "$copy/apps/gpui-kit-fast/src" && cp -r "$copy/apps/gpui-kit/src" "$copy/apps/gpui-kit-fast/src"
fi
mkdir -p "$bins" .tmp/bench
here() { cygpath -w "$root/$1"; }
export TMP="$(here .tmp)" CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}"
export TEMP="$TMP"

# cargo_app name folder [cargo's flags]: an app of cargo, by the toolchain its folder pins or
# the repository's (installed when it is not: a toolchain lives outside the project).
cargo_app() {
	local name=$1 dir="$copy/apps/$2" pin toolchain bin exe
	shift 2
	pin="$dir/rust-toolchain.toml"
	[ -f "$pin" ] || pin="$clone/rust-toolchain.toml"
	toolchain=$(sed -n 's/^channel = "\(.*\)"/\1/p' "$pin")
	rustup toolchain list | grep -q "^$toolchain-" ||
		rustup toolchain install "$toolchain" --profile minimal $(grep -q rust-src "$pin" && echo --component rust-src) || return 1
	bin="$(rustup run "$toolchain" rustc --print sysroot | tr '\\' '/')/bin"
	exe=$(sed -n 's/^name = "\(.*\)"/\1/p' "$dir/Cargo.toml" | head -1)
	(cd "$dir" && CARGO_HOME="$(here .cache/cargo-home)" CARGO_TARGET_DIR="$(here .cache/gui-bench-target)" \
		RUSTC="$(cygpath -w "$bin/rustc.exe")" PATH="$bin:$PATH" "$bin/cargo.exe" build --release "$@") &&
		cp ".cache/gui-bench-target/release/$exe.exe" "$bins/$name.exe"
}

# The NSH Rust app names its platform crate for Linux and macOS: the copy gains Windows' at
# the same commit, with the features of the Linux line, and the line that uses it. Its lock
# file gains what that asks, so this app alone is not built --locked. And the empty workspace
# table the other apps have: the copy is inside this repository's folder.
nsh_rs() {
	local dir="$copy/apps/nsh-rs" rev
	grep -q nsh-platform-windows "$dir/Cargo.toml" && return
	rev=$(sed -n 's/^nsh-core = .*rev = "\(.*\)".*/\1/p' "$dir/Cargo.toml")
	printf '\n[target.%scfg(windows)%s.dependencies]\nnsh-platform-windows = { git = "https://github.com/longbridge/nsh", rev = "%s" }\n\n[workspace]\n' \
		"'" "'" "$rev" >> "$dir/Cargo.toml"
	sed -i 's/^use nsh_platform_macos as platform;/&\n#[cfg(windows)]\nuse nsh_platform_windows as platform;/' "$dir/src/main.rs"
}

# The NSH TSX app is packaged by the `nsh` CLI, built here from NSH's source at the commit the
# Rust app's lock file names (what the benchmark measured) by the stable toolchain NSH's own
# file names; the toolchain is given by name, so that file's targets of other systems are not
# fetched. The CLI builds the app's runner by the same cargo. The package is a folder: the
# executable and what it reads beside it.
nsh_tsx() {
	local nsh=.cache/nsh rev bin
	rev=$(sed -n 's/.*longbridge\/nsh?rev=[0-9a-f]*#\([0-9a-f]*\)".*/\1/p' "$clone/apps/nsh-rs/Cargo.lock" | head -1)
	[ -d "$nsh/.git" ] || { git init -q "$nsh" && git -C "$nsh" remote add origin https://github.com/longbridge/nsh; }
	[ "$(git -C "$nsh" rev-parse -q --verify HEAD)" = "$rev" ] ||
		{ git -C "$nsh" fetch -q --depth 1 origin "$rev" && git -C "$nsh" checkout -q FETCH_HEAD; } || return 1
	rustup toolchain list | grep -q "^stable-" || rustup toolchain install stable --profile minimal || return 1
	bin="$(rustup run stable rustc --print sysroot | tr '\\' '/')/bin"
	export CARGO="$(cygpath -w "$bin/cargo.exe")" CARGO_HOME="$(here .cache/cargo-home)" RUSTC="$(cygpath -w "$bin/rustc.exe")"
	(cd "$nsh" && PATH="$bin:$PATH" "$bin/cargo.exe" build --release --locked -p nsh-cli) &&
		(cd "$copy/apps/nsh" && PATH="$bin:$PATH" "$root/$nsh/target/release/nsh.exe" package --target windows) &&
		rm -rf "$bins/nsh" && cp -r "$copy/apps/nsh/.nsh/out/gui-bench-nsh" "$bins/nsh"
}

# build name: builds one app and leaves the path of its executable in `exe`.
build() {
	exe="$bins/$1.exe"
	case "$1" in
	quadra)
		exe=target/dist/dashboard.exe
		tools/cargo.sh build --profile dist -p quadra-bench-dashboard
		;;
	gpui-kit-tuned) cargo_app "$1" gpui-kit --locked --features tuned ;;
	iced-tuned) cargo_app "$1" iced --locked --features tuned ;;
	dioxus-skia) cargo_app "$1" dioxus --locked --no-default-features --features skia ;;
	tauri)
		# The page first: the binary embeds it. And the app's icon in the form a build for
		# Windows asks for: the app has its picture only, which the file then holds as it is.
		(cd "$copy/apps/tauri" && python -c "import struct, sys
png = open('icons/icon.png', 'rb').read()
open('icons/icon.ico', 'wb').write(struct.pack('<HHHBBBBHHII', 0, 1, 1, 128, 128, 0, 0, 1, 32, len(png), 22) + png)" &&
			cd ui && npm_config_cache="$(here .cache/npm)" npm ci && npm run build) &&
			cargo_app "$1" tauri --locked
		;;
	nsh-rs) nsh_rs && cargo_app "$1" nsh-rs ;;
	nsh)
		exe="$bins/nsh/gui-bench-nsh.exe"
		(nsh_tsx)
		;;
	mygo)
		# The flags of the app's build.sh, for Windows; Go's caches inside the project.
		(cd "$copy/apps/mygo" && GOPATH="$(here .cache/go)" GOCACHE="$(here .cache/go-build)" GOFLAGS=-modcacherw \
			GOTOOLCHAIN=auto GOOS=windows GOARCH=amd64 CGO_ENABLED=0 go build -trimpath \
			-ldflags "-X github.com/egoist/mygo.production=1" -tags mygo_nodownload,mygo_noinspector \
			-o "$(here "$bins/mygo.exe")" .)
		;;
	lorelei | flutter | qt)
		echo "guibench: $1 is not ported (specs/14)" >&2
		return 1
		;;
	*) cargo_app "$1" "$1" --locked ;;
	esac
}

apps=()
for name in "${names[@]}"; do
	if build "$name"; then apps+=("$name=$exe"); else echo "guibench: $name does not build" >&2; fi
done
[ -n "$measure" ] || exit 0
# A run keeps its own file; the last one is also guibench.jsonl.
out=".tmp/bench/guibench-$(date +%Y%m%d-%H%M).jsonl"
python tools/guibench.py "$out" "${apps[@]}" "${flags[@]}" && cp "$out" .tmp/bench/guibench.jsonl &&
	python tools/guibench_report.py "$out"

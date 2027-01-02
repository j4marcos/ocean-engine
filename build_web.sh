#!/usr/bin/env bash
# Browser build: single-threaded WebAssembly + WebGL 2, plain static files (works on GitHub Pages).
# Browsers get the scenery of the phone build: most of them run on a small graphics chip.
# Needs in tools/: godot, templates/web_dlink_nothreads_release.zip, emsdk, rustup (nightly + rust-src).
set -euo pipefail
cd "$(dirname "$0")"
ROOT=$PWD
source tools/emsdk/emsdk_env.sh >/dev/null 2>&1

# godot-core 0.5.6 does not compile for 32-bit targets: it asserts 8-byte alignment on a type it declares
# with 4. Field offsets are the same, so a patched copy uses unaligned access instead.
VER=0.5.6
SRC=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/godot-core-$VER | head -1)
PATCHED=$ROOT/tools/patched/godot-core
rm -rf "$PATCHED"; mkdir -p "$(dirname "$PATCHED")"; cp -r "$SRC" "$PATCHED"
F=$PATCHED/src/builtin/variant/rust_variant.rs
sed -i -e 's/^#\[repr(C, align(8))\]$/#[repr(C, align(4))]/' \
	-e 's/align_of::<RustVariant>() == 8/align_of::<RustVariant>() == 4/' \
	-e 's/self.data_ptr::<T>().read()/self.data_ptr::<T>().read_unaligned()/' \
	-e 's/rv.data_ptr_mut::<T>().write(value)/rv.data_ptr_mut::<T>().write_unaligned(value)/' "$F"
[ "$(grep -cE 'align\(4\)|\(\) == 4\)|read_unaligned|write_unaligned' "$F")" = 4 ] || { echo "godot-core patch did not apply"; exit 1; }

export RUSTUP_HOME=$ROOT/tools/rustup GODOT4_BIN=$ROOT/tools/godot/godot
export CARGO_TARGET_WASM32_UNKNOWN_EMSCRIPTEN_RUSTFLAGS="-C panic=abort -C link-args=-sSIDE_MODULE=2 -C llvm-args=-enable-emscripten-cxx-exceptions=0 -Z default-visibility=hidden -Z link-native-libraries=no"
cp rust/Cargo.lock tools/patched/Cargo.lock.orig
trap 'cp "$ROOT/tools/patched/Cargo.lock.orig" "$ROOT/rust/Cargo.lock"' EXIT
(cd rust && cargo build --release --lib --no-default-features --features nothreads,phone \
	-Zbuild-std=std,panic_abort --target wasm32-unknown-emscripten \
	--config "patch.crates-io.godot-core.path='$PATCHED'")

mkdir -p game/bin game/web tools/xdg/godot/export_templates
install -m644 rust/target/wasm32-unknown-emscripten/release/ocean_engine.wasm game/bin/
ln -sfn "$ROOT/tools/templates" tools/xdg/godot/export_templates/4.8.stable
rm -rf build/web && mkdir -p build/web
touch build/web/.nojekyll
XDG_DATA_HOME="$ROOT/tools/xdg" tools/godot/godot --headless --path game --export-release Web "$ROOT/build/web/index.html"
ls -la build/web

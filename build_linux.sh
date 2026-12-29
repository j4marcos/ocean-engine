#!/usr/bin/env bash
# Release build for 64-bit Linux in build/linux, plus a .tar.gz to hand out.
# Needs the official Godot 4.8 export templates in tools/templates.
set -euo pipefail
cd "$(dirname "$0")"
root="$PWD"
(cd rust && cargo build --release -q)
mkdir -p game/bin build/linux tools/xdg/godot/export_templates
install -m755 rust/target/release/libocean_engine.so game/bin/
ln -sfn "$root/tools/templates" tools/xdg/godot/export_templates/4.8.stable
rm -rf build/linux && mkdir -p build/linux
XDG_DATA_HOME="$root/tools/xdg" tools/godot/godot --headless --path game --export-release Linux "$root/build/linux/ocean-engine.x86_64"
strip --strip-debug build/linux/libocean_engine.so
tar -C build -czf build/ocean-engine-linux-x86_64.tar.gz --transform 's/^linux/ocean-engine/' linux
ls -la build/linux build/*.tar.gz

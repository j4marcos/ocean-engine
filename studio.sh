#!/usr/bin/env bash
# Build and render single models without the world. Usage: studio.sh SHEET.json DIR   (format: game/studio.gd)
cd "$(dirname "$0")"
OUT=$(cd rust && ${BUILD_LOCK:-} cargo build --release 2>&1) || { echo "$OUT" | grep -E "^error" -A9 | head -60; exit 1; }
install -m755 rust/target/release/libocean_engine.so game/bin/
RUN="${GPU_LOCK:-}"
$RUN timeout 90 tools/godot/godot --path game --disable-vsync --resolution 1600x900 res://studio.tscn -- sheet="$(realpath "$1")" out="$(realpath -m "$2")" 2>&1 | grep -E "model\]|ERROR|rror|panic|SCRIPT" | head -60

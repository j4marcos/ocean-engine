#!/usr/bin/env bash
# Build and render free studies. Usage: spots.sh FILE.json DIR   (format: see _spots in game/main.gd)
cd "$(dirname "$0")"
OUT=$(cd rust && cargo build --release 2>&1) || { echo "$OUT" | grep -E "^error" -A9 | head -40; exit 1; }
echo "$OUT" | grep -E "^warning" -A7 | head -20
install -m755 rust/target/release/libocean_engine.so game/bin/
timeout 100 tools/godot/godot --path game --disable-vsync -- spots="$(realpath "$1")" shots="$(realpath -m "$2")" $3 2>&1 | grep -E "shot\]|ERROR|error|panic|SCRIPT" | head -40

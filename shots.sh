#!/usr/bin/env bash
# Build, render the reference viewpoints to DIR. Usage: shots.sh DIR [view,view]
cd "$(dirname "$0")"
(cd rust && cargo build --release 2>&1 | grep -E "^(error|warning)" -A7 | head -40)
install -m755 rust/target/release/libocean_engine.so game/bin/
# compute shaders are imported assets: refresh them when the source is newer
if [ -z "$(find game/.godot/imported -name 'paint_post*.res' -newer game/shaders/paint_post.glsl 2>/dev/null)" ]; then tools/godot/godot --headless --path game --import >/dev/null 2>&1; fi
timeout 90 tools/godot/godot --path game --disable-vsync -- shots="$1" ${2:+only=$2} 2>&1 | grep -E "shot|ERROR|error|SHADER|engine|panic" | head -${3:-40}

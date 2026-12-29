#!/usr/bin/env bash
# Builds the Rust engine and opens the game. Extra args go to the game, e.g. ./run.sh tour
set -e
cd "$(dirname "$0")"
GODOT="${GODOT:-tools/godot/godot}"
(cd rust && cargo build --release -q)
install -m755 rust/target/release/libocean_engine.so game/bin/
# first run, or a compute shader newer than its imported copy
[ -n "$(find game/.godot/imported -name 'paint_post*.res' -newer game/shaders/paint_post.glsl 2>/dev/null)" ] || "$GODOT" --headless --path game --import >/dev/null 2>&1 || true
exec "$GODOT" --path game ${GODOT_ARGS:-} -- "$@"

#!/usr/bin/env bash
# Builds the Rust engine and opens the game. Extra args go to the game, e.g. ./run.sh tour
set -e
cd "$(dirname "$0")"
GODOT="${GODOT:-tools/godot/godot}"
(cd rust && cargo build --release -q)
install -m755 rust/target/release/libocean_engine.so game/bin/
[ -d game/.godot/imported ] || "$GODOT" --headless --path game --import >/dev/null 2>&1 || true
exec "$GODOT" --path game ${GODOT_ARGS:-} -- "$@"

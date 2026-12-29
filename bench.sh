#!/usr/bin/env bash
# Real-time benchmark, vsync off. Usage: bench.sh OUT.json SECONDS game-args...   e.g. bench.sh r.json 30 tour=0
cd "$(dirname "$0")"
out="$(realpath -m "$1")"; secs="$2"; shift 2; mkdir -p "$(dirname "$out")"
tools/godot/godot --path game --disable-vsync --resolution 1920x1080 -- nohud bench="$secs" out="$out" "$@" 2>&1 | grep -iE "error|panic" | head
python3 - "$out" <<'P'
import json,sys
r=json.load(open(sys.argv[1])); r["slow_frames"]=r["slow_frames"][:12]
print({k:(round(v,2) if isinstance(v,float) else v) for k,v in r.items()})
P

#!/usr/bin/env bash
# GPU milliseconds of each part of the picture. Usage: profile.sh VIEW,VIEW [part,part]
cd "$(dirname "$0")"
timeout 90 tools/godot/godot --path game --disable-vsync --resolution 1920x1080 -- profile="$1" ${2:+parts=$2} 2>&1 | grep -E "profile\]|ERROR|SCRIPT|panic"

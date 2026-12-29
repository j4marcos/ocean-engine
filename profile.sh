#!/usr/bin/env bash
# Share of the GPU frame that each part costs. Usage: profile.sh VIEW,VIEW [part,part]   (t28+6 = tour stage 28, six seconds in; X = more options)
cd "$(dirname "$0")"
timeout ${T:-110} tools/godot/godot --path game --disable-vsync --resolution 1920x1080 -- profile="$1" ${2:+parts=$2} $X 2>&1 | grep --line-buffered -E "profile\]|ERROR|SCRIPT|panic"

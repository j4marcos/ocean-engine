#!/usr/bin/env bash
# Records a clip to videos/NAME.mp4 (1080p60). Usage: record.sh NAME SECONDS game-args...
#   record.sh passeio 40 tour=0      record.sh castelo 8 view=cidade_ponte
# Movie mode renders every frame at a fixed 60 fps step, so clips are smooth by construction.
# They show the look and the animation, NOT performance. Performance comes from bench.sh.
set -e
cd "$(dirname "$0")"
name="$1"; secs="$2"; shift 2
tmp="$(mktemp -d "${TMPDIR:-/tmp}/rec.XXXX")"
trap 'rm -rf "$tmp"' EXIT
tools/godot/godot --path game --disable-vsync --write-movie "$tmp/o.avi" --fixed-fps 60 --resolution 1920x1080 -- nohud quit_after="$secs" "$@" 2>&1 | grep -iE "error|panic" | head || true
gst-launch-1.0 -q filesrc location="$tmp/o.avi" ! avidemux ! jpegdec ! videoconvert ! video/x-raw,format=I420 ! x264enc speed-preset=veryfast bitrate=20000 vbv-buf-capacity=2000 key-int-max=120 ! "video/x-h264,stream-format=avc,alignment=au" ! mp4mux faststart=true ! filesink location="videos/$name.mp4"
ls -la "videos/$name.mp4"

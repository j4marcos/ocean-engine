#!/usr/bin/env bash
# Per-pass GPU time (ms, median of the last samples). Usage: gpu.sh VIEW [VIEW...]   VIEW may also be a stop of the tour: t28+6
cd "$(dirname "$0")"
for v in "$@"; do
timeout 60 tools/godot/godot --path game --disable-vsync --resolution 1920x1080 --gpu-profile -- nohud scale=1 $(case $v in t[0-9]*) echo stop=$v;; *) echo view=$v;; esac) quit_after=13 $X 2>&1 | V=$v python3 -c "
import sys,re,os,statistics as st
d={}
for l in sys.stdin:
    m=re.match(r'GPU PROFILE \(total ([\d.]+)',l)
    if m: d.setdefault('TOTAL',[]).append(float(m[1]))
    m=re.match(r'\t-(.*): ([\d.]+)ms',l)
    if m: d.setdefault(m[1],[]).append(float(m[2]))
print(os.environ['V'],' '.join('%s %.2f;'%(k.replace('Render ',''),st.median(x[-4:])) for k,x in d.items() if st.median(x[-4:])>.05))"
done

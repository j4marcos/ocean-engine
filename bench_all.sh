#!/usr/bin/env bash
# The standard set, one line each. Usage: bench_all.sh OUTDIR SECONDS case...   e.g. bench_all.sh /tmp/a 12 tour=0 walk=vila
# GPU=script puts every run behind a lock; extra game options go in X.
cd "$(dirname "$0")"
out="$1"; secs="$2"; shift 2; mkdir -p "$out"
for c in "${@:-tour=0 tour=3 tour=9 tour=20 tour=24 tour=28 walk=cidade walk=vila walk=antiga}"; do for c in $c; do
	$GPU ./bench.sh "$out/$c.json" "$secs" "$c" $X >/dev/null
	python3 - "$out/$c.json" "$c" <<'P'
import json,sys
r=json.load(open(sys.argv[1]))
print("%-12s fps %5.0f  1%% %5.0f  0.1%% %5.0f  gpu %5.2f p99 %5.2f  escala %.2f (min %.2f)  cpu %.2f p99 %.2f  jogo %.2f p99 %.2f max %.1f  draws %d  tris %.2fM max %.2fM%s"%(sys.argv[2],r["fps_avg"],r["fps_1pct_low"],r["fps_0.1pct_low"],r["gpu_ms_median"],r["gpu_ms_p99"],r["scale_avg"],r["scale_min"],r["cpu_render_ms"],r["cpu_render_p99"],r["stage_ms"],r["stage_p99"],r["stage_max"],r["draw_calls_median"],r["prims_median"]/1e6,r["prims_max"]/1e6,"" if r["valid"] else "  INVALIDO"))
P
done; done

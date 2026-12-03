#!/usr/bin/env bash
# tools/dashboard.sh: the dashboard of gui-bench in Quadra (specs/14, "A dashboard that
# grows"). Builds bench/dashboard in the dist profile, runs its probes without a window at the
# benchmark's sizes (the app with 30, 300, 1,000 and 3,000 orders, the list with 10,000 and
# 1,000,000), each to the end of the GPU's work and again for the CPU alone, into
# .tmp/bench/dashboard.jsonl, and prints the tables (tools/dashboard.py).
#
# Measure on a machine that does nothing else.
set -euo pipefail
cd "$(dirname "$0")/.."

tools/cargo.sh build --profile dist -p quadra-bench-dashboard
mkdir -p .tmp/bench
out=.tmp/bench/dashboard.jsonl
: > "$out"
for gpu in 1 0; do
	for rows in 30 300 1000 3000; do
		DASHBOARD_GPU=$gpu target/dist/dashboard.exe --measure --scenario app --rows "$rows" >> "$out"
	done
	for rows in 10000 1000000; do
		DASHBOARD_GPU=$gpu target/dist/dashboard.exe --measure --scenario list --rows "$rows" >> "$out"
	done
done
python tools/dashboard.py "$out"

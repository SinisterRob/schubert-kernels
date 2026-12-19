#!/usr/bin/env bash
# From the repository root, with LRCalc headers and library installed.
set -euo pipefail
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cargo build --release --locked --lib
target=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
rustc --edition=2024 -C target-cpu=native -O scripts/compare/kernel.rs \
    -L dependency="$target/release/deps" \
    --extern schubert_kernels="$target/release/libschubert_kernels.rlib" -o "$work/rust"
cc -O3 scripts/compare/baseline.c -llrcalc -o "$work/c"
for k in 5 6 7 8 9 10 11 12 13 14 15; do
    order=(c rust)
    if (( k % 2 == 0 )); then order=(rust c); fi
    if (( k > 10 )); then order=(rust); fi
    for impl in "${order[@]}"; do
        "$work/$impl" "$k"
    done
done | tee "$work/times"
python3 - "$work/times" <<'PY'
import statistics
import sys
from collections import defaultdict

samples = defaultdict(list)
values = {}
with open(sys.argv[1]) as f:
    for row in f:
        method, k, value, calls, seconds, ns = row.split()
        if values.setdefault(k, value) != value:
            sys.exit(f"Coefficient mismatch for {k}")
        samples[k, method].append(float(ns))
print("rows coefficient C_ns Rust_ns C/Rust")
for k, value in values.items():
    if (k, "C") not in samples:
        print(k, value, "-", statistics.median(samples[k, "Rust"]), "-")
        continue
    c, rust = [statistics.median(samples[k, method]) for method in ("C", "Rust")]
    print(k, value, c, rust, f"{c/rust:.2f}")
PY

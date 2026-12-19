"""Optional external reference check. Run after cargo build --release."""
from random import Random
from subprocess import check_output
import sys

import lrcalc

exe = sys.argv[1] if len(sys.argv) > 1 else "target/release/schubert-kernels"
rng = Random(171218)
for scale, cases in [(1, 2000), (2, 250), (3, 250)]:
    zeros = 0
    for _ in range(cases):
        n = rng.randrange(3, 9 if scale == 1 else 7)
        staircase = tuple(scale * i for i in reversed(range(n)))
        bound = n + (2 if scale == 1 else 3)
        lam = sorted([rng.randrange(bound) for _ in range(n)], reverse=True)
        nu = lam.copy()
        for _ in range(sum(staircase)):
            nu[rng.choice([j for j in range(n) if not j or nu[j] < nu[j-1]])] += 1
        expected = lrcalc.lrcoef(tuple(nu), tuple(lam), staircase)
        shapes = [",".join(map(str, s)) for s in (lam, nu)]
        actual = int(check_output([exe, "--staircase", str(scale), *shapes]))
        if actual != expected:
            raise ValueError((lam, nu, scale, actual, expected))
        zeros += actual == 0
    print(f"scale {scale} passed {cases} comparisons including {zeros} zeros")

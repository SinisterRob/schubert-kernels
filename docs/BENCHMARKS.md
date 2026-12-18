# Benchmark protocol

Run `cargo bench --locked --bench coefficients`. The driver checks each answer
before timing. It doubles the batch count until calibration takes at least
12 ms and reports the median per batch across nine samples. Each timed call
includes validation, the calculation and the destruction of query-local
storage. Parsing fixture files, building inputs and compilation occur outside
the timer. No per-query cache is shared between calls.

The README numbers were collected on Linux x86-64, Intel Core i9-14900K,
Rust 1.97.0, optimized bench profile with native CPU code generation.
Timings vary by compiler, host load and CPU frequency.

| Input | Auto ns | Recurrence ns | Placement ns |
| --- | ---: | ---: | ---: |
| 132564 squared at 243561 | 85 | 729 | 3,087 |
| 132547896 squared at 243657891 | 99 | 3,389 | 9,261 |
| 2154376 times 1354276 at 3465172 | 4,176 | 4,195 | 173,585 |
| All 352 rows in [degree-ten.txt](../tests/data/degree-ten.txt) | 1,234,743 | 1,245,752 | 33,110,732 |

The benchmark also constructs a connected family member of size 3,003
with 1,000 independent choices. Automatic mode took 15,156 ns to return
the exact integer 2^1000. This measures a recognized family. General
inputs of that size are outside the recurrence and placement limits.

See the [benchmark driver](../benches/coefficients.rs) for the definitions.

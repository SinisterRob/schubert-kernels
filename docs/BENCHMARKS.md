# Schubert kernel benchmarks

Measurements from 2026-12-18 on Linux x86-64, Intel Core i9-14900K,
Rust 1.97.0, optimized builds with native CPU code generation. All runs
use one thread. Timers cover the Rust API, including validation and
temporary storage. They exclude compilation, parsing and construction of
inputs. Results vary with compiler settings, machine load and CPU frequency.

## Balanced staircase squares in v0.1.8

![Time per coefficient for 5 to 15 rows](../assets/tournaments.svg)

For each height $k$, square the staircase $(k-1,\ldots,0)$. Add
$\lfloor(k-1)/2\rfloor$ to each part to get the target. For even $k$
add another box in each of the first $k/2$ rows.

| Rows | Coefficient | Signed groups | Cached states | Rust Auto | LRCalc C | C / Rust |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 16 | — | — | 194.0 ns | 233.3 ns | 1.20× |
| 6 | 76 | — | — | 550.4 ns | 852.5 ns | 1.55× |
| 7 | 640 | — | — | 5.060 µs | 9.615 µs | 1.90× |
| 8 | 8,072 | 19 | 69 | 19.810 µs | 128.348 µs | 6.48× |
| 9 | 143,488 | 17 | 93 | 32.539 µs | 6.632 ms | 203.82× |
| 10 | 5,002,696 | 185 | 466 | 221.278 µs | 275.643 ms | 1,245.69× |
| 11 | 187,165,184 | 53 | 511 | 230.691 µs | — | — |
| 12 | 18,383,920,256 | 1,135 | 3,656 | 2.451 ms | — | — |
| 13 | 1,445,702,418,432 | 282 | 3,284 | 2.298 ms | — | — |
| 14 | 404,444,750,328,192 | 14,492 | 36,068 | 37.118 ms | — | — |
| 15 | 66,795,497,149,005,824 | 1,050 | 24,380 | 20.718 ms | — | — |

Rust times include permutation validation and dispatch via `coefficient`.
Rows 5–7 use tableau enumeration. Rows 8–15 use tournament counting.
The [diagnostic example](../examples/tournament.rs) collects group and
state counts separately. Groups measure the final determinant layer
after pruning and merging. States count cached score subproblems.
The 15-row target has a constant offset from the staircase. The 14-row
target uses two offsets and leaves many more distinct score multisets.

The compiled LRCalc 2.1 client takes prepared partitions through ten
rows. Both programs repeat each call for seven windows of at least
one second, checking each result against an untimed call. Each table
entry is the median of the seven window means. Ratios use the
[recorded samples](tournaments.tsv) before display rounding. Input
preparation and compilation are outside the timer. The two methods
alternate order at each shared height. There is no C timing above ten
rows. The selected family informed automatic dispatch, so its ratios
do not predict speedups on unrelated shapes.

For 11–13 rows, a separate tableau run with increased degree, layer
and work limits gave the same answers. At 14 and 15 rows we used an
[independent modular calculation](TOURNAMENTS.md#independent-check-of-the-14--and-15-row-results).
The target degree at 15 rows is 210. The default Rust work budget
sufficed for every entry.

Run from the repository root on Linux with LRCalc headers and library,
a C compiler, Python 3 and Rust installed. The chart script reads the
checked-in samples. The timing script prints fresh samples to stdout.

```sh
RUSTFLAGS="-C target-cpu=native" bash scripts/compare/run.sh
cargo run --release --locked --example tournament
python3 scripts/chart.py
```

## Direct C comparison in v0.1.7

![One coefficient at each staircase size](../assets/staircases.svg)

The [comparison script](../scripts/compare/run.sh) builds two independent
programs. One calls the installed LRCalc 2.1 C library (package 2.1-8)
through `schur_lrcoef`. The other calls `schubert_kernels::coefficient` in
Rust. C receives prepared partitions and returns a signed 64-bit integer.
Rust receives prepared permutations and includes validation, automatic
method selection and arbitrary-precision output. Both programs check
the result of each call against an untimed first result. The driver also
checks agreement between programs. Neither uses Python inside the timer.

| Rows | Coefficient | LRCalc C | Rust v0.1.7 | C time / Rust time | Auto method |
| ---: | ---: | ---: | ---: | ---: | --- |
| 5 | 16 | 230.7 ns | 184.2 ns | 1.25× | Enumeration |
| 6 | 76 | 846.0 ns | 527.1 ns | 1.61× | Enumeration |
| 7 | 640 | 9.416 µs | 5.174 µs | 1.82× | Enumeration |
| 8 | 8,072 | 125.279 µs | 60.672 µs | 2.06× | Enumeration |
| 9 | 143,488 | 6.539 ms | 0.486 ms | 13.45× | Compressed |
| 10 | 5,002,696 | 271.177 ms | 2.448 ms | 110.76× | Compressed |

For each height $k$, square the staircase $(k-1,k-2,\ldots,0)$.
Add $\lfloor(k-1)/2\rfloor$ to each part to get the target. For even
$k$ add another box in each of the first $k/2$ rows. These are six
related examples. Runtime depends on shape and on how many prefixes
can share a state. These inputs informed the switch threshold, so the
ratios describe this family and do not predict performance on arbitrary
partitions. In particular, the eight-row shape uses 12,883 visits. A
different skew shape with the same 28 boxes exhausts the 16,384-visit
probe and restarts with compressed states. See the
[fallback test](../tests/tableaux.rs).

The [v0.1.6 results](https://github.com/SinisterRob/schubert-kernels/blob/v0.1.6/docs/BENCHMARKS.md)
use the same protocol and machine in an earlier run. For five rows the
Rust time fell from 1.434 µs to 184.2 ns. For ten rows it fell from
2.908 ms to 2.448 ms. These changes include faster shape extraction
and tighter row bounds as well as the new dispatch.

Each entry is the median of seven mean latencies. Each window runs for
at least one second and finishes its last call. Clock reads and equality
checks occur inside each loop. The execution order alternates with height.
[Raw samples](staircases.tsv) include elapsed seconds and completed calls.
The ten-row C case has four completed calls per window.

For this historical table, run `bash scripts/compare/run.sh` from the v0.1.7 checkout with
the LRCalc headers and library, a C compiler, Python 3 and Rust installed.
The recorded Rust library build used `-C target-cpu=native`. To regenerate
both SVGs from their checked-in measurements run `python3 scripts/chart.py`.

## Historical v0.1.5 measurements

Use the v0.1.5 tag for the remaining results. The tableau implementation
changed in v0.1.6.

### One degree-72 coefficient in $S_{21}$

The [staircase example](../examples/staircase.rs) squares the class for
$\lambda=(8,7,6,5,4,3,2,1,0)$ and asks for the coefficient of
$\nu=(12,11,10,9,8,7,6,5,4)$. The permutations have one descent at 9.
Both methods return **143,488**. Each row measures three independent calls
to `Kernel::solve` in **v0.1.5**.

| Method | Three calls, sorted | Median | Work units per call |
| --- | --- | ---: | ---: |
| Auto, Littlewood–Richardson tableaux | 1.336, 1.337, 1.629 ms | 1.337 ms | 58,813 |
| Forced recurrence | 6.180542, 6.198305, 6.240850 s | 6.198305 s | 138,043,576 |

The ratio of medians is **4,636×** for this triple. The tableau method
merges prefixes with the same letter counts and preceding row. This
comparison depends on the shared descent and measures two algorithms
within the same release. The example sets a 200,000,000-unit allowance
so the recurrence can finish. Auto also succeeds under the default budget.
Work units count different operations in each algorithm.

A separate sustained Auto run finished 5,262 solves in 7.000551 seconds,
or **751.66 solves/s**. Each solve counts the tableaux for the same
triple from scratch. There is no cache across calls.

```sh
cargo run --release --locked --example staircase -- --compare --sustained
```

Omit `--compare` to skip the three slow calls. Omit `--sustained` to
skip the seven-second window.

### Seven-second throughput on 352 inputs

The [sustained driver](../examples/sustained.rs) checks the 352 expected
answers in [degree-ten.txt](../tests/data/degree-ten.txt) before each timed
window. It then repeats the complete sequence of individual `solve` calls
until at least seven seconds have elapsed, finishing the last batch.
Each row is one window. Throughput includes repeated queries with fresh
storage. The batch API's duplicate reuse is disabled by construction.

| Version | Method | Seconds | Batches | Queries | Queries/s |
| --- | --- | ---: | ---: | ---: | ---: |
| v0.1.0 | Auto | 7.000183 | 5,645 | 1,987,040 | 283,855 |
| v0.1.5 | Auto | 7.000585 | 7,872 | 2,770,944 | 395,816 |
| v0.1.0 | Recurrence | 7.000474 | 5,629 | 1,981,408 | 283,039 |
| v0.1.5 | Recurrence | 7.000173 | 7,898 | 2,780,096 | 397,147 |
| v0.1.0 | Placement | 7.021635 | 211 | 74,272 | 10,578 |
| v0.1.5 | Placement | 7.013780 | 498 | 175,296 | 24,993 |

```sh
cargo run --release --locked --example sustained
```

For the v0.1.0 baseline, copy only `examples/sustained.rs` from v0.1.5
into a clean checkout of that tag and run the same command.

### Steady-state latency

![Median times in v0.1.5 and v0.1.0](../assets/benchmarks.svg)

The [benchmark driver](../benches/coefficients.rs) checks answers before
timing and doubles the batch count until calibration takes at least 12 ms.
Each measurement is the median of nine per-batch times, rounded down
to whole nanoseconds before taking the median. The same driver runs on
both tags. Each pair of bars has its own linear scale.

| Input in v0.1.5 | Auto ns | Recurrence ns | Placement ns |
| --- | ---: | ---: | ---: |
| 132564 squared at 243561 | 61 | 549 | 1,747 |
| 132547896 squared at 243657891 | 66 | 2,401 | 4,307 |
| 2154376 times 1354276 at 3465172 | 2,200 | 2,190 | 64,111 |
| All 352 degree-ten queries | 874,164 | 865,500 | 14,024,640 |

Automatic mode recognizes a closed formula on the first two rows and on
the final chart entry. That entry has 3,003 letters and 1,000 independent
choices. Computing $2^{1000}$ takes 11,498 ns. General connected inputs of
that size exceed the recurrence and placement limits.

Run the benchmark on each tag to collect new measurements. The Python
script renders the checked-in [median times in ns](timings.tsv) using
only the standard library. Update the table to record new results.

```sh
cargo bench --locked --bench coefficients
python3 scripts/chart.py
```

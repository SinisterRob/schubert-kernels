<p align="center">
  <img src="assets/banner.svg" alt="schubert-kernels — Exact Schubert coefficients in Rust" width="100%" />
</p>

# schubert-kernels — Schubert Calculus in Rust

## Purpose

`schubert-kernels` computes ordinary type A Schubert coefficients individually or in batches.
Give it three permutations $u,v,w$ in one-line notation. It returns the exact
integer $c_{u,v}^{w}$ multiplying $\mathfrak S_w$ in $\mathfrak S_u\mathfrak S_v$.

For example, the square of the polynomial indexed by **132564** contains the
polynomial indexed by **243561** with coefficient **2**.

```sh
schubert-kernels 132564 132564 243561
# 2
```

The library uses safe Rust and one direct dependency, `num-bigint`.
It requires no numerical runtime or external databases. Use the default
method for a single coefficient, or check the result independently using
binary placement rank.

The [Lean 4 package](docs/VERIFICATION.md) verifies the placement rank
identity, compressed rank certificates, tableau pruning bounds and signed
tournament cancellations. The Rust API works without Lean.

## Installation

Requires Rust 1.97 or later. Install the CLI from a checkout.

```sh
git clone https://github.com/SinisterRob/schubert-kernels.git
cd schubert-kernels
cargo install --path . --locked
```

To use the library in another Rust project, add the tagged Git dependency.

```toml
[dependencies]
schubert-kernels = { git = "https://github.com/SinisterRob/schubert-kernels.git", tag = "v0.1.8" }
```

## Getting Started

The entries must be the integers from 1 through $n$, each used once.
All three permutations must have the same size.

```rust
use schubert_kernels::prelude::*;

fn main() -> Result<(), Error> {
    let u = [1, 3, 2, 5, 4, 7, 8, 9, 6];
    let w = [2, 4, 3, 6, 5, 7, 8, 9, 1];
    let value = coefficient(&u, &u, &w)?;
    assert_eq!(value, 4u32.into());

    let rank = Kernel::new().method(Method::Placement).solve(&u, &u, &w)?;
    assert_eq!(value, rank.value);
    println!("Coefficient {value} from {} intermediate diagrams", rank.diagrams);
    Ok(())
}
```

Run [the example](examples/quickstart.rs) with `cargo run --release --example quickstart`.

```text
Coefficient 4 from 4 intermediate diagrams
```

## Staircase Products

Compute a Littlewood–Richardson coefficient directly from partitions.
For $n$ rows, the second factor is a positive integer multiple of
$\delta=(n-1,\ldots,0)$. Include trailing zeros to specify $n$.

```rust
use schubert_kernels::prelude::*;

fn main() -> Result<(), Error> {
    let report = Kernel::new().staircase(&[4,3,2,1,0], &[6,5,4,3,2], 1)?;
    assert_eq!(report.value, 16u32.into());
    assert_eq!(report.groups, 2);
    Ok(())
}
```

The solver combines signed terms with the same possible continuations
before counting games. Read the [derivation and cancellation example](docs/TOURNAMENTS.md)
or run `cargo run --release --locked --example tournament`.

## Choosing a Method

| API | Use it for |
| --- | --- |
| `coefficient(&u, &v, &w)` | One exact `BigUint` result with automatic method selection |
| `Kernel::new().solve(&u, &v, &w)` | The result plus work, block reuse and shortcut counters |
| `Kernel::new().batch(&queries)` | Ordered results with reuse for duplicate triples and exchanged factors |
| `Kernel::new().staircase(&lambda, &target, scale)` | Exact partition query with score groups, cached states and work counters |
| `Method::Recurrence` | Divided differences and lower Bruhat covers, bypassing automatic shortcuts |
| `Method::Placement` | Independent calculation over the binary field, including polynomial dependency elimination |

Automatic mode recognizes the binary supplier family and selects
tournament counting for eligible staircases. The tableau solver tries
bounded depth-first search for up to 28 boxes and merges states on larger
or highly branching shapes.
See [Algorithms](docs/ALGORITHMS.md) for the selection rules.

Each distinct query in a batch gets its own work budget. A batch returns
the first error encountered. Temporary storage is local to each call. Settings are reusable across threads.
A coefficient of zero is a valid answer. Invalid permutations, insufficient
work budgets and unsupported sizes return an `Error`.

## Command Line

Use commas when a permutation contains multi-digit entries.
The CLI writes the integer to stdout and optional diagnostics to stderr.

```sh
schubert-kernels --staircase 1 --stats 4,3,2,1,0 6,5,4,3,2
# 16
schubert-kernels --placement --stats 2154376 1354276 3465172
# 3
schubert-kernels --limit 100000 2,1,3,4,5,6,7,8,9,10 1,2,3,4,5,6,7,8,9,10 2,1,3,4,5,6,7,8,9,10
# 1
```

## Benchmarks

On the ten-row staircase square, **v0.1.8 took 0.221 ms** to return
**5,002,696**. LRCalc 2.1 took **275.64 ms** through its C API.
The 15-row case produced **66,795,497,149,005,824** in **20.72 ms**.

<p align="center">
  <img src="assets/tournaments.svg" alt="Single-thread Rust latencies from 194 ns to 37.1 ms for five through fifteen rows, with compiled C comparisons through ten rows." width="100%" />
</p>

Each point is the median of seven timed windows on one i9-14900K thread.
These ratios describe the selected shapes. The C comparison ends at ten rows.

[Protocol and comparison](docs/BENCHMARKS.md) ·
[Raw samples](docs/tournaments.tsv) · [Run the comparison](scripts/compare/run.sh)

<details>
<summary>Earlier releases and benchmark commands</summary>

On the ten-row input, v0.1.7 used compressed tableaux and took 2.448 ms.

On the same CPU, v0.1.5 computed 395,816 coefficients per second over
seven seconds of repeated degree-ten queries in automatic mode.

<p align="center">
  <img src="assets/benchmarks.svg" alt="Median latency for v0.1.5 and v0.1.0. The 352-query batch improved by 1.43× in automatic mode and 2.37× in placement mode." width="100%" />
</p>

For a degree-72 example in $S_{21}$, both methods return **143,488**.
The Littlewood–Richardson calculation took **1.337 ms** and the general
recurrence took **6.198 s** (medians of three calls in v0.1.5).
The 4,636× speedup is specific to this common-descent example.

Run from the v0.1.5 checkout to reproduce the historical timings.

```sh
cargo bench --locked --bench coefficients
cargo run --release --locked --example sustained
cargo run --release --locked --example staircase -- --compare --sustained
```

The last command checks the same coefficient three times per method and
times seven seconds of fresh tableau counts. It raises the work limit to
allow the recurrence to finish.

</details>

## Formal Verification

Run `cargo run --release --locked --example four_lines` to compute the
number of lines meeting four general lines in projective three-space.
The example produces a six-by-six transition table and a final count of
**2**. CI compares every entry with a Lean computation using the Pieri rule.

[Proofs, hypotheses and local instructions](docs/VERIFICATION.md) cover
the eight modules, the axiom audit and the boundary between verified
mathematics and tested Rust code. End-to-end Rust correctness remains open.

## Tests and Limits

All three modes are tested against **66,995 reference values**, including
zeros, unequal inputs, and coefficients 2, 3 and 4. [Sources and fixture
conventions](docs/SOURCES.md) describe the independent calculations.
A separate [tableau test](tests/tableaux.rs) compares 4,657 graded
triples in $S_8$ against the recurrence. The [tournament tests](tests/tournament.rs)
include staircase squares through 15 rows. A separate finite-grid program
checks the two largest fixtures. The partition API supports up to 16 rows
with `scale * (rows - 1) <= 255`, subject to work and storage limits.

The default budget is 2,000,000 work units per call. Change it with
`Kernel::new().work_limit(n)` or `--limit N`. The recurrence handles general
components of up to 128 letters and reduced target degree 96. The placement
method allows degree 32 with additional storage caps. Repeated blocks
and recognized families can cover much larger permutations.
See [limits and error behavior](docs/ALGORITHMS.md#limits).

## Running the Tests

```sh
cargo test --release --locked
cargo bench --locked --bench coefficients
cargo doc --no-deps --open
```

## API Stability

Version 0.1.8 adds `Kernel::staircase`, `TournamentReport` and
`Error::InvalidPartition`. Existing permutation calls retain their signatures.
Automatic selection and work counts can change between versions.
See the [changelog](CHANGELOG.md) for versioned changes.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

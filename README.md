<p align="center">
  <img src="assets/banner.svg" alt="schubert-kernels — Exact Schubert coefficients in Rust" width="100%" />
</p>

# schubert-kernels — Schubert Calculus in Rust

## Purpose

`schubert-kernels` computes one ordinary type A Schubert coefficient at a time.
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
schubert-kernels = { git = "https://github.com/SinisterRob/schubert-kernels.git", tag = "v0.1.0" }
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

## Choosing a Method

| API | Use it for |
| --- | --- |
| `coefficient(&u, &v, &w)` | One exact `BigUint` result with automatic method selection |
| `Kernel::new().solve(&u, &v, &w)` | The result plus work, block reuse and shortcut counters |
| `Method::Recurrence` | Divided differences and lower Bruhat covers, bypassing the family shortcut |
| `Method::Placement` | Independent calculation over the binary field, including polynomial dependency elimination |

Each query owns its temporary storage. Settings are reusable across threads.
A coefficient of zero is a valid answer. Invalid permutations, insufficient
work budgets and unsupported sizes return an `Error`.

## Command Line

Use commas when a permutation contains multi-digit entries.
The CLI writes the integer to stdout and optional diagnostics to stderr.

```sh
schubert-kernels --placement --stats 2154376 1354276 3465172
# 3
schubert-kernels --limit 100000 2,1,3,4,5,6,7,8,9,10 1,2,3,4,5,6,7,8,9,10 2,1,3,4,5,6,7,8,9,10
# 1
```

## Benchmarks

Median wall time for the compiled Rust API on an Intel Core i9-14900K.
Each timing includes input validation and temporary storage. The last row
times the entire batch. [Methodology and inputs](docs/BENCHMARKS.md).

| Workload | Auto | Recurrence | Placement |
| --- | ---: | ---: | ---: |
| Coefficient 2 in $S_6$ | **85 ns** | 729 ns | 3.09 µs |
| Coefficient 4 in $S_9$ | **99 ns** | 3.39 µs | 9.26 µs |
| Coefficient 3 in $S_7$ | **4.18 µs** | 4.20 µs | 174 µs |
| 352 degree-ten queries | **1.23 ms** | 1.25 ms | 33.1 ms |

The first two rows use a closed formula in automatic mode. Runtime on
other inputs depends on the descent pattern and the number of intermediate
diagrams. For the formula, proof and a boundary case where the rank halves,
see [Algorithms](docs/ALGORITHMS.md).

## Verification and Limits

All three modes are tested against **66,995 reference values**, including
zeros, unequal inputs, and coefficients 2, 3 and 4. [Sources and fixture
conventions](docs/SOURCES.md) describe the independent calculations.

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

Version 0.1.0 is the initial release. The library exposes the function,
solver settings, methods, report and errors through `schubert_kernels::prelude`.
See the [changelog](CHANGELOG.md) for versioned changes.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

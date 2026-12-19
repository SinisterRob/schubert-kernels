# What Lean verifies

The [standalone Lean package](../lean) checks mathematical lemmas behind the
algorithms. The Rust implementation is tested separately. The connection
between them includes a finite comparison on $\mathrm{Gr}(2,4)$.

## Proofs and hypotheses

| Module | Result | Scope |
| --- | --- | --- |
| [Rows](../lean/Schubert/Rows.lean) | `passes` and `count` identify two passing rows | Requires an ordered pair satisfying the pattern certificate |
| [Parity](../lean/Schubert/Parity.lean) | `odd_iff`, `count_eq_rank` and `core_rank` | For finite matrices of natural numbers, the number of passing rows equals rank modulo two. Restricting to the first independent rows and columns preserves rank |
| [Intervals](../lean/Schubert/Intervals.lean) | `total`, `erase_signs`, `wrong_degree` and `core_value` | Constructs the matrix from interval placements on zero-based permutations, counts each placement once and connects the parity count to the compressed rank |
| [Cut](../lean/Schubert/Cut.lean) | `stop`, `compress`, `recover` and `binary_family` | Rank bounds and equalities given a factorization, span witnesses or an identity minor, as specified in each theorem |
| [Grassmannian](../lean/Schubert/Grassmannian.lean) | `transfer` and `grassmannian` | Transfers a supplied Schur expansion to a rectangle under the stated specialization, Giambelli and projection hypotheses |
| [Tableaux](../lean/Schubert/Tableaux.lean) | `larger_bounds`, `row_cut_iff`, `within_row`, `remaining_rows` and `total_merge` | Verifies bounds on larger letters, prefix inequalities for a descending row, their iteration over the remaining rows and the merge identity when the key determines completions |
| [Tournament](../lean/Schubert/Tournament.lean) | `pair_product`, `score`, `merge` and `four_paths` | Factors the product of pair differences, checks score arithmetic and signed merging given a common continuation, and proves the four-prefix cancellation for sorted columns and displacements |
| [FourLines](../lean/Schubert/FourLines.lean) | `eliminate`, `two_lines`, `tangent`, `no_real_line` and `top_count` | Solves the incidence equations in an affine chart and separately computes the four-step Pieri count |

The equality with ordinary Schubert structure constants uses
[Lam’s theorem](SOURCES.md) externally. The package does not derive that
theorem, the Littlewood–Richardson rule or the Pieri rule from geometry.
The [staircase derivation](TOURNAMENTS.md) also uses the Schur bialternant
formula and a counting argument outside Lean. The factorization and independence hypotheses in `Cut` still require
witnesses for concrete inputs. The Lean model does not verify Rust control
flow, packed keys, integer indexing, resource limits or the compiler.

## Four lines

For $r=-1,0,1$, take the three lines $(r,y,ry)$ on $z=xy$. Add a fourth
line $(s,s,h)$. An affine line meeting the first three can be parametrized
by $x$ since it passes through distinct planes of constant $x$. Write it
as $(x,a+bx,c+dx)$. The first three incidences give $b=c=0$ and $d=a$.
The fourth gives $a^2=h$. At $h=1$ the two lines are $(x,1,x)$ and
$(x,-1,-x)$. At zero they coincide. For negative real $h$ there is no
real solution. See also [the classical four-line problem](https://franksottile.github.io/advising/bott.pdf#page=79).

The corresponding single-box calculation has six shapes in a $2\times2$
rectangle. [Lean](../lean/Compare.lean) adds boxes. [Rust](../examples/four_lines.rs)
computes the 36 transition coefficients in all three modes and multiplies
the resulting matrix four times starting from the empty shape. CI compares
the complete tables and the final coefficient **2**. This checks a finite
case and does not establish a general equivalence of the implementations.

## Reproduce the checks

Install Elan and the Rust toolchain specified by the repository. Run these
commands from the repository root using Bash. The Mathlib cache command
fetches the dependencies used by the eight modules.

```bash
(
  set -eu
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  cd lean
  mapfile -t imports < <(awk '/^import Mathlib\./ {print $2}' Schubert/*.lean | sort -u)
  lake exe cache get "${imports[@]}"
  lake build
  lake env lean Audit.lean
  lake env lean --run Compare.lean > "$tmp/lean.txt"
  cd ..
  cargo run --release --locked --example four_lines > "$tmp/rust.txt"
  diff -u "$tmp/lean.txt" "$tmp/rust.txt"
)
```

The [audit](../lean/Audit.lean) traverses theorem dependencies in the
`Schubert` namespace. It rejects local axiom declarations and dependencies
outside `propext`, `Quot.sound` and `Classical.choice`, including `sorryAx`.
The reported declaration count includes generated auxiliary theorems.
[CI](../.github/workflows/lean.yml) runs the same audit and comparison on
pull requests and relevant main-branch changes.

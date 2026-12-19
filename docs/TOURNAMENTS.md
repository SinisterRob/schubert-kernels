# Staircase products by tournament counting

For $\delta=(n-1,\ldots,0)$ and a positive integer $r$, compute the
coefficient of $s_\nu$ in $s_\lambda s_{r\delta}$. Both partitions
include trailing zeros up to length $n$. The length changes the factor.
The other factor $\lambda$ can have any shape.

```rust
use schubert_kernels::prelude::*;

let report = Kernel::new().staircase(&[4,3,2,1,0], &[6,5,4,3,2], 1)?;
assert_eq!(report.value, 16u32.into());
assert_eq!(report.groups, 2);
```

## From a determinant to games

Let $T_r(d)$ count ways to allocate $r$ points per unordered pair of
labeled players, with player $i$ scoring $d_i$ in total. Each split
$(a,r-a)$ occurs once. When $r=1$ this counts orientations of the
complete graph with prescribed outdegrees. An impossible vector gives zero.

$$
c_{\lambda,r\delta}^{\nu} =
\sum_{\pi\in S_n}\operatorname{sgn}(\pi)
\,T_r\left((\nu_i-\lambda_{\pi(i)}+\pi(i)-i)_{i=1}^n\right).
$$

Write $A_b=\det(x_i^{b_j})$. The
[Schur bialternant formula](https://www.symmetricfunctions.com/schur.htm)
gives $A_\delta s_\lambda=A_{\lambda+\delta}$. Apply the Vandermonde
identity first to the powers $x_i^{r+1}$, then to $x_i$.

$$
s_{r\delta}=\frac{A_{(r+1)\delta}}{A_\delta}
=\prod_{i<j}\frac{x_i^{r+1}-x_j^{r+1}}{x_i-x_j}
=\prod_{i<j}\sum_{a=0}^r x_i^a x_j^{r-a}.
$$

The coefficient of $x^d$ in this product is exactly $T_r(d)$.
Multiply the Schur expansion of the original product by $A_\delta$.
Only $A_{\nu+\delta}$ contains the strictly decreasing monomial
$x^{\nu+\delta}$, with coefficient one. Subtracting the exponents
supplied by each term of $A_{\lambda+\delta}$ gives the stated scores.

This uses the alternating weight sum familiar from the
[Racah–Speiser algorithm, §11.6](https://homepage.univie.ac.at/harold.steinacker/LieVl-2023.pdf#page=94).
The weights here are [Kostka numbers](https://www.symmetricfunctions.com/kostkaFoulkes.htm)
of the stretched staircase. We make no priority claim for the formula.

## Which partial assignments cancel?

Work through the rows of the determinant. Keep a signed weight for each
pair consisting of a used-column mask and a sorted list of assigned scores.

* The mask fixes the available columns. Picking column $j$ introduces one
  inversion for each used column greater than $j$. This number depends
  only on the mask.
* The count is invariant under relabeling players. Every continuation
  produces the same score multiset for all paths in the group.
* Add the signed weights before advancing. A zero weight removes the
  entire group, including every subsequent choice of columns.

For the balanced 13-row square, $\lambda=\delta$ and $\nu_i=\delta_i+6$.
Use zero-based indices. The score in row $i$ is $6+2(\pi(i)-i)$.
Among permutations of the first five columns, these four give the
multiset $\{0,4,6,8,12\}$.

| First five columns in row order | Inversions | Sign |
| --- | ---: | ---: |
| 0, 4, 3, 2, 1 | 6 | +1 |
| 1, 4, 2, 0, 3 | 5 | −1 |
| 3, 0, 2, 4, 1 | 5 | −1 |
| 3, 2, 1, 0, 4 | 6 | +1 |

Their sum vanishes for all $8!$ suffixes. Even the identity suffix
gives feasible scores. After removing the player with 12 wins and the
one with zero wins, the remaining scores are 3, nine copies of 5 and 7.
These satisfy [Landau's inequalities](https://akc.is/papers/039-Counting-score-sequences.pdf).

More generally, the four paths have the same displacement multiset
$\{-3,-1,0,1,3\}$. The cancellation therefore persists in any five
consecutive rows and columns where the two shifted exponent sequences
are arithmetic progressions with the same step. Every score then has
the form $a+b(\pi(i)-i)$ in local coordinates. This argument cancels
these four paths even if other paths reach the same state.

The five-row example above has two surviving groups. The regular score
vector $(2,2,2,2,2)$ has weight 1 and count 24. The vector $(0,2,2,2,4)$
has weight $-4$ and count 2. The coefficient is $24-4\cdot2=16$.

## Pruning and counting

Each subset of $j$ players scores at least $r\binom j2$ points internally
and concedes as many. Test the smallest assigned scores and the largest
assigned scores for every $j$, even on partial lists. Also reject a
partial assignment if the largest unused exponent already exceeds the
next target exponent. Subsequent target exponents are smaller still.

To evaluate a surviving group, remove a player with the smallest score.
Complement every pair first if the largest score is closer to the maximum.
For $r=1$, if the player beats $w$ of $c$ identical opponents, there
are $\binom cw$ choices. Decrement the required wins for the other
$c-w$ opponents. For larger $r$, enumerate the admissible splits against
each labeled opponent and sort the resulting scores. Cache counts by
the residual multiset. The cache is local to one call.

The [implementation](../src/tournament.rs) bounds each determinant layer
and the score cache at 200,000 entries each. With at most 16 rows every
partial signed weight has magnitude at most $16!$, which fits in an
`i64`. Scores fit in bytes when $r(n-1)\le255$. Counts and the final
signed accumulation use arbitrary precision. The work budget charges
column trials, score lookups and stretched split branches. These caps
can be reached even for inputs satisfying the shape bounds.

## Independent check of the 14- and 15-row results

For the [balanced squares](BENCHMARKS.md), set $b=\nu+\delta$ and
$F=A_\delta s_\delta^2=\prod_{i<j}(x_i-x_j)(x_i+x_j)^2$.
The coefficient equals the constant term of $F(x)A_b(x^{-1})$ divided
by $n!$, since both factors alternate and each target ordering gives
the same contribution.

The [independent verifier](../scripts/verify_grid.rs) averages this
Laurent polynomial on all $M$th roots of unity modulo each of four
primes. It checks primality and root order. Choose $M=34$ for 14 rows
and $M=36$ for 15. Every exponent difference is greater than $-M$,
because $\max b_i<M$. A surviving difference must be a multiple of $M$,
hence nonnegative. The total degree is zero, so all differences vanish.

The integrand is symmetric and invariant under simultaneous scaling.
Fix the first root to 1, leave the others unordered, and divide the sum
by $nM^{n-1}$. Repeated or opposite roots give zero. At 15 rows the
second determinant is a monomial times a Vandermonde in inverse squares.
At 14 rows the verifier uses modular elimination.

The residues determine the coefficient uniquely. By Schur positivity,
$c\,s_\nu(1^n)\le s_\delta(1^n)^2$. In the
[Weyl dimension product](https://www.symmetricfunctions.com/schur.htm),
each factor $(\nu_i-\nu_j+j-i)/(j-i)$ is at least 2 for these targets
and exactly 2 for $\delta$. Thus $0\le c\le2^{\binom n2}\le2^{105}$.
Each set of four distinct primes has product greater than $2^{116}$.

```sh
rustc -O --edition=2024 scripts/verify_grid.rs -o /tmp/grid
/tmp/grid
cargo run --release --locked --example tournament
```

For an additional 2,500 seeded comparisons with LRCalc 2.1, install its
Python binding, build the release CLI and run
`python3 scripts/verify_tournaments.py`. An optional argument selects the
CLI path. [Lean](VERIFICATION.md) checks parts of the algebra separately.

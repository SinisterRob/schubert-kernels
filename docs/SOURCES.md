# Sources and verification data

## Mathematics

- Sami Assaf, Nantel Bergeron and Frank Sottile,
  [Multiplying Schubert polynomials by Schur polynomials](https://www.mathsoc.jp/meeting/msjsi12/file/Assaf.pdf#page=1).
  Grassmannian permutations, Schur polynomials and the Littlewood–Richardson rule.
- Sara Billey, William Jockusch and Richard Stanley,
  [Some Combinatorial Properties of Schubert Polynomials](https://sites.math.washington.edu/~billey/papers/bjs.pdf).
  Divided differences and permutation conventions.
- [Schubert polynomials, Chapter 2](https://people.clas.ufl.edu/zhamaker/files/SchubertClass.pdf#page=26).
  Divided differences and Monk's formula for multiplication by divisors.
- Andrew Kresch and Harry Tamvakis,
  [Double Schubert polynomials and degeneracy loci for the classical groups](https://numdam.org/item/10.5802/aif.1931.pdf#page=27).
  Symmetries of type A structure constants under Poincaré duality.
- Thomas Lam, [A combinatorial rule for Schubert multiplication](https://arxiv.org/abs/2612.22673v2),
  Definitions 1.1–1.2, Theorems 1.3 and 1.6, and Section 3.
  Interval placements, binary rank and the exterior pairing.

The Rust implementation is independent. The [Lean package](VERIFICATION.md)
contains separate proofs of selected mathematical statements. It imports
Mathlib and does not vendor an upstream formalization or proof assistant. See [Algorithms](ALGORITHMS.md)
for the derivations implemented here. The tests are computational evidence.
They do not establish a general runtime bound.

## Replaying the reference tests

[small.txt](../tests/data/small.txt) has one line per normalized target
of full support through degree six. The three fields are the length, the
one-line permutation, and one coefficient digit per ordered graded pair
in the Bruhat ideal. The test reconstructs the ideal from reduced subwords
and reads pairs in lexicographic order. The 66,643 expected values include
47,501 zeros, 19,138 ones and four twos.

[degree-ten.txt](../tests/data/degree-ten.txt) lists 342 ordered cases of
value three and ten of value four. Each line contains the expected integer
and three comma-delimited permutations in the order $u,v,w$.

The numeric fixtures come from the author's type A multiplicity experiments.
They were generated with a sparse target recurrence and checked independently
by triangular inversion of equivariant restrictions with the simple roots
specialized to one. The files contain inputs and outputs only. The three
Rust modes run against the same fixtures without reading them in production.

## Comparison software

Anders Buch’s [LRCalc 2.1](https://sites.math.rutgers.edu/~asbuch/lrcalc/)
provides the external C baseline. Its shape reductions and constraints on
the remaining content motivated our investigation of early pruning.
The Rust solver applies bounds inside its own weighted dynamic program.
The optional benchmark client links against a separately installed LRCalc.
The kernel has no LRCalc dependency.

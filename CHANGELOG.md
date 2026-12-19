# Changelog

## 0.1.8 — 2026-12-18

- Add `Kernel::staircase` and `--staircase SCALE` for exact products with
  an ordinary or stretched staircase. Expose score groups, cache size
  and work in `TournamentReport`.
- Select tournament counting automatically for eligible Grassmannian
  triples. Work counts can change. Add `Error::InvalidPartition`.
- Prove pair factorization, score arithmetic, signed merging and a
  four-prefix cancellation in Lean.
- Extend the benchmark through 15 rows and compare with compiled LRCalc
  through ten. Add independent finite-grid checks and a seeded LRCalc script.

## 0.1.7 — 2026-12-18

- Combine bounded depth-first enumeration with compressed tableau counting.
  Both paths skip the determined last row and share a single work allowance.
- Compute common-descent degrees from shape areas and extend the automatic
  tableau method to low degrees. Method selection and work counters can
  change for the same input. The Rust API is unchanged.
- Prove row prefix inequalities and remaining-row bounds in Lean.
- Refresh the six staircase comparisons with the LRCalc 2.1 C API.

## 0.1.6 — 2026-12-18

- Add a standalone Lean 4 package for parity, placement rank, coefficient
  compression, Grassmannian transfer, tableau bounds and incidence geometry.
- Audit theorem dependencies in CI and compare all 36 single-box transitions
  for the four-line example across Lean and Rust.
- Prune tableau searches using remaining letter counts and store only the
  overlapping row segment. Add a repeatable comparison with LRCalc 2.1.
- Keep the Rust API unchanged. See [verification scope](docs/VERIFICATION.md)
  for proof hypotheses and remaining gaps.

## 0.1.5 — 2026-12-18

- Count Littlewood–Richardson tableaux for eligible Grassmannian triples.
- Add ordered batches with reuse for repeated triples and exchanged factors.
- Prune impossible Bruhat prefixes, pack determinant indices into bit masks
  and reduce allocations for connected inputs.
- Add a timing chart, seven-second throughput tests and a degree-72
  comparison with the general recurrence.

## 0.1.0 — 2026-12-18

- Compute individual type A Schubert coefficients from the Rust API or CLI.
- Reduce disconnected supports, reuse equal blocks and recognize binary supplier families.
- Check coefficients independently via placement rank and recursive coefficient spaces.
- Include 66,995 reference values, an executable example and a repeatable benchmark.

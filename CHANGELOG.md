# Changelog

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

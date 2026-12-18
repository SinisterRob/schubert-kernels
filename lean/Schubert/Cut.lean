import Schubert.Intervals

/-! Rank certificates for a binary factorization of Lam's matrix.
The factorization itself and polynomial independence are hypotheses. -/
namespace Schubert.Cut
open Schubert.Parity
noncomputable section

variable {R C P Q I J : Type} [Fintype R] [Fintype C] [Fintype P]
    [Fintype Q] [Fintype I] [Fintype J]

omit [Fintype R] in
theorem upper (X : Matrix R P Bit) (H : Matrix P Q Bit) (Y : Matrix Q C Bit) :
    (X * H * Y).rank ≤ H.rank :=
  (Matrix.rank_mul_le_left _ _).trans (Matrix.rank_mul_le_right _ _)

omit [Fintype I] [Fintype R] in
/-- A queried minor meeting the upper bound ends the search. -/
theorem stop {M : Matrix R C Bit} {X : Matrix R P Bit} {H : Matrix P Q Bit}
    {Y : Matrix Q C Bit} (factor : M = X * H * Y) (r : I → R) (c : J → C)
    (hit : H.rank ≤ (M.submatrix r c).rank) : M.rank = H.rank := by
  exact le_antisymm (factor ▸ upper X H Y) (hit.trans (M.rank_submatrix_le r c))

/-- Replace both coefficient spaces by generators with the same spans.
The two sets of coordinate maps witness the two span inclusions. -/
theorem compress (X : Matrix R P Bit) (H : Matrix P Q Bit) (Y : Matrix Q C Bit)
    (U : Matrix I P Bit) (V : Matrix Q J Bit)
    (A : Matrix R I Bit) (B : Matrix I R Bit)
    (D : Matrix J C Bit) (E : Matrix C J Bit)
    (hx : X = A * U) (hu : U = B * X) (hy : Y = V * D) (hv : V = Y * E) :
    (X * H * Y).rank = (U * H * V).rank := by
  apply le_antisymm
  · rw [hx, hy]
    simpa only [Matrix.mul_assoc] using upper A (U * H * V) D
  · rw [hu, hv]
    simpa only [Matrix.mul_assoc] using upper B (X * H * Y) E

/-- Full column and row independence allow bypassing both expansions. -/
theorem recover [DecidableEq P] [DecidableEq Q]
    (X : Matrix R P Bit) (H : Matrix P Q Bit) (Y : Matrix Q C Bit)
    (L : Matrix P R Bit) (T : Matrix C Q Bit)
    (hl : L * X = 1) (ht : Y * T = 1) : (X * H * Y).rank = H.rank := by
  apply le_antisymm (upper X H Y)
  have he : L * (X * H * Y) * T = H := by
    rw [← Matrix.mul_assoc L, ← Matrix.mul_assoc L, hl, Matrix.one_mul,
        Matrix.mul_assoc, ht, Matrix.mul_one]
  have bound := upper L (X * H * Y) T
  rw [he] at bound
  exact bound

open Schubert.Intervals
omit [Fintype I] in
theorem count_of_hit {n : ℕ} (u v w : Permutation n)
    {X : Matrix (Rows u v w) P Bit} {H : Matrix P Q Bit}
    {Y : Matrix Q (Cols u v w) Bit}
    (factor : binary (matrix u v w) = X * H * Y)
    (r : I → Rows u v w) (c : J → Cols u v w)
    (hit : H.rank ≤ ((binary (matrix u v w)).submatrix r c).rank) :
    count u v w = H.rank :=
  (Schubert.Intervals.count_eq_rank u v w).trans (stop factor r c hit)

open scoped Classical
/-- If all columns are indexed by d independent binary choices and one
row isolates each column, the passing-row count is exactly 2^d. -/
theorem binary_family [LinearOrder R] (A : Matrix R C ℕ) (d : ℕ)
    (cols : (Fin d → Bool) ≃ C) (rows : (Fin d → Bool) → R)
    (witness : (binary A).submatrix rows cols = 1) :
    Fintype.card {r // Odd A r} = 2 ^ d := by
  rw [Schubert.Parity.count_eq_rank]
  have size : Fintype.card (Fin d → Bool) = 2 ^ d := by simp
  apply le_antisymm
  · exact (binary A).rank_le_card_width.trans_eq
      ((Fintype.card_congr cols.symm).trans size)
  · have bound := (binary A).rank_submatrix_le rows cols
    rw [witness, Matrix.rank_one, size] at bound
    exact bound

end
end Schubert.Cut

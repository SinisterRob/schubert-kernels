import Schubert.Rows
import Mathlib.LinearAlgebra.Matrix.Rank
import Mathlib.LinearAlgebra.Basis.VectorSpace
import Mathlib.Algebra.Field.ZMod
import Mathlib.LinearAlgebra.Pi

/-! Lam, A combinatorial rule for Schubert multiplication, v2, §1.
An independent proof by a lexicographically chosen basis of the row space.
This file has no geometric hypotheses and assumes no bound on either axis. -/
namespace Schubert.Parity
noncomputable section
open scoped Classical
open Submodule
abbrev Bit := ZMod 2

variable {R C : Type} [LinearOrder R]
def Odd (A : Matrix R C ℕ) (r : R) : Prop :=
  ∃ S : Finset C, (∑ j ∈ S, A r j) % 2 = 1 ∧
    ∀ t < r, (∑ j ∈ S, A t j) % 2 = 0

def binary (A : Matrix R C ℕ) : Matrix R C Bit := A.map Nat.cast

def earlier (A : Matrix R C ℕ) (r : R) :=
  span Bit ((binary A).row '' Set.Iio r)

def test (S : Finset C) : (C → Bit) →ₗ[Bit] Bit :=
  ∑ j ∈ S, LinearMap.proj j

omit [LinearOrder R] in
theorem test_val (A : Matrix R C ℕ) (S : Finset C) (r : R) :
    (test S ((binary A).row r)).val = (∑ j ∈ S, A r j) % 2 := by
  simp only [test,LinearMap.sum_apply,LinearMap.proj_apply,Matrix.row_apply,
    binary, Matrix.map_apply, ← Nat.cast_sum,ZMod.val_natCast]

theorem bit_cases (z : Bit) : z = 0 ∨ z = 1 := by revert z; decide

variable [Fintype C]

theorem dual_subset (f : (C → Bit) →ₗ[Bit] Bit) : ∃ S : Finset C, f = test S := by
  let z (i : C) := f fun j => if i = j then 1 else 0
  refine ⟨Finset.univ.filter (fun i => z i = 1), ?_⟩
  apply LinearMap.ext
  intro x
  rw [LinearMap.pi_apply_eq_sum_univ f x]
  simp only [test,LinearMap.sum_apply,LinearMap.proj_apply]
  rw [Finset.sum_filter]
  apply Finset.sum_congr rfl
  intro i _
  change x i * z i = if z i = 1 then x i else 0
  rcases bit_cases (z i) with h|h <;> simp [h]

theorem odd_iff (A : Matrix R C ℕ) (r : R) :
    Odd A r ↔ (binary A).row r ∉ earlier A r := by
  constructor
  · rintro ⟨S,hr,h⟩ mem
    have le : earlier A r ≤ LinearMap.ker (test S) := by
      apply span_le.mpr
      rintro _ ⟨s,hs,rfl⟩
      apply LinearMap.mem_ker.mpr
      apply ZMod.val_injective 2
      rw [test_val,h s hs,ZMod.val_zero]
    have hz := LinearMap.mem_ker.mp (le mem)
    rw [← test_val, hz, ZMod.val_zero] at hr
    contradiction
  · intro h
    obtain ⟨f,hf,hker⟩ := exists_le_ker_of_notMem h
    obtain ⟨S,rfl⟩ := dual_subset f
    refine ⟨S,?_,fun t ht => ?_⟩
    · rw [← test_val,(bit_cases _).resolve_left hf, ZMod.val_one]
    · have hz := LinearMap.mem_ker.mp (hker (subset_span ⟨t,ht,rfl⟩))
      rw [← test_val,hz,ZMod.val_zero]

variable [Fintype R]

def pivots (A : Matrix R C ℕ) (r : {r // Odd A r}) : C → Bit :=
  (binary A).row r.val

theorem independent (A : Matrix R C ℕ) : LinearIndependent Bit (pivots A) := by
  apply Fintype.linearIndependent_iff.mpr
  intro c hc i
  by_contra hi
  let supp := Finset.univ.filter (fun j => c j ≠ 0)
  have hn : supp.Nonempty := ⟨i, Finset.mem_filter.mpr ⟨Finset.mem_univ _,hi⟩⟩
  let k := supp.max' hn
  have hk : c k ≠ 0 := (Finset.mem_filter.mp (supp.max'_mem hn)).2
  obtain ⟨f,hf,hker⟩ := exists_le_ker_of_notMem ((odd_iff A k.val).mp k.property)
  have eq := congrArg f hc
  rw [map_sum,map_zero,Finset.sum_eq_single k] at eq
  · rw [map_smul,smul_eq_mul] at eq
    exact (mul_ne_zero hk hf) eq
  · intro j hj hne
    by_cases h : c j = 0
    · simp [h]
    have hlt : j < k := lt_of_le_of_ne
      (supp.le_max' j (Finset.mem_filter.mpr ⟨hj,h⟩)) hne
    have hz : f (pivots A j) = 0 :=
      LinearMap.mem_ker.mp (hker (subset_span ⟨j.val,hlt,rfl⟩))
    rw [map_smul,hz,smul_zero]
  · simp

theorem spans (A : Matrix R C ℕ) :
    span Bit (Set.range (pivots A)) = span Bit (Set.range (binary A).row) := by
  apply le_antisymm
  · apply span_le.mpr
    rintro _ ⟨i,rfl⟩
    exact subset_span ⟨i.val,rfl⟩
  · apply span_le.mpr
    rintro _ ⟨i,rfl⟩
    change (binary A).row i ∈ span Bit (Set.range (pivots A))
    induction i using WellFoundedLT.induction with
    | ind r ih =>
      by_cases h : Odd A r
      · exact subset_span ⟨⟨r,h⟩,rfl⟩
      have le : earlier A r ≤ span Bit (Set.range (pivots A)) := by
        apply span_le.mpr
        rintro _ ⟨t,ht,rfl⟩
        exact ih t ht
      exact le (Classical.byContradiction (fun hn => h ((odd_iff A r).mpr hn)))

theorem count_eq_rank (A : Matrix R C ℕ) :
    Fintype.card {r // Odd A r} = (binary A).rank := by
  rw [(binary A).rank_eq_finrank_span_row, ← spans A]
  exact linearIndependent_iff_card_eq_finrank_span.mp (independent A)

omit [Fintype C] [Fintype R] in
/-- Natural number parity agrees with evaluation over the binary field. -/
theorem pass_iff (A : Matrix R C ℕ) (x : R) :
    Odd A x ↔ Schubert.Rows.Pass (binary A).row x := by
  have h0 (a : ℕ) : (a : Bit) = 0 ↔ a % 2 = 0 := by
    rw [← (ZMod.val_injective 2).eq_iff, ZMod.val_natCast, ZMod.val_zero]
  have h1 (a : ℕ) : (a : Bit) = 1 ↔ a % 2 = 1 := by
    rw [← (ZMod.val_injective 2).eq_iff, ZMod.val_natCast, ZMod.val_one]
  simp only [Odd,Schubert.Rows.Pass,binary,Matrix.row_apply,Matrix.map_apply,
    ← Nat.cast_sum,h0,h1]

variable {A : Matrix R C ℕ} {a b : R}

omit [Fintype C] [Fintype R] in
/-- A reduction to the three nonzero binary patterns identifies the two
specific rows. This works for any number of columns. -/
theorem pair_iff (h : Schubert.Rows.Pair (binary A).row a b) (x : R) :
    Odd A x ↔ x = a ∨ x = b :=
  (pass_iff A x).trans (Schubert.Rows.passes h x)

theorem rank_two (h : Schubert.Rows.Pair (binary A).row a b) :
    (binary A).rank = 2 := by
  rw [← count_eq_rank, Fintype.card_subtype]
  have he := Finset.filter_congr (s := Finset.univ) (fun r _ => pass_iff A r)
  rw [he]
  exact Schubert.Rows.count h

/-! A common set of target words suffices for *all* parity tests. Take
the pivots of the transposed matrix in any fixed order on target words. -/
section Compression
variable [LinearOrder C]

def dictionary (A : Matrix R C ℕ) : Finset C :=
  Finset.univ.filter (Odd A.transpose)

omit [LinearOrder R] in
theorem dictionary_card (A : Matrix R C ℕ) :
    (dictionary A).card = (binary A).rank := by
  rw [dictionary, ← Fintype.card_subtype, count_eq_rank]
  exact (binary A).rank_transpose

omit [LinearOrder R] in
/-- Preserve the responses of all source words simultaneously, including
every earlier-row test, by replacing the marking with one on the dictionary. -/
theorem compress (A : Matrix R C ℕ) (S : Finset C) :
    ∃ T ⊆ dictionary A, ∀ r, (∑ j ∈ T, A r j) % 2 = (∑ j ∈ S, A r j) % 2 := by
  let P := pivots A.transpose
  let v := ∑ j ∈ S, (binary A).col j
  have hin : v ∈ span Bit (Set.range P) := by
    unfold P
    rw [spans]
    exact Submodule.sum_mem _ (fun j _ => subset_span ⟨j,rfl⟩)
  obtain ⟨c,hc⟩ := (mem_span_range_iff_exists_fun Bit).mp hin
  let I := Finset.univ.filter (fun i => c i = 1)
  let T := I.image Subtype.val
  have he : ∑ j ∈ T, (binary A).col j = v := by
    unfold T I
    rw [Finset.sum_image Subtype.val_injective.injOn,Finset.sum_filter]
    refine Eq.trans ?_ hc
    apply Finset.sum_congr rfl
    intro i _
    change (if c i = 1 then P i else 0) = c i • P i
    rcases bit_cases (c i) with h|h <;> simp [h]
  refine ⟨T,?_,fun r => ?_⟩
  · intro j hj
    obtain ⟨i,_,rfl⟩ := Finset.mem_image.mp hj
    exact Finset.mem_filter.mpr ⟨Finset.mem_univ _,i.property⟩
  · have hr := congrArg (fun x : R → Bit => (x r).val) he
    simpa only [v,Finset.sum_apply,Matrix.col_apply,binary,Matrix.map_apply,
      ← Nat.cast_sum,ZMod.val_natCast] using hr

theorem sparse (A : Matrix R C ℕ) (r : R) :
    Odd A r ↔ ∃ T ⊆ dictionary A, T.card ≤ (binary A).rank ∧
      (∑ j ∈ T, A r j) % 2 = 1 ∧ ∀ i < r, (∑ j ∈ T, A i j) % 2 = 0 := by
  constructor
  · rintro ⟨S,hr,h⟩
    obtain ⟨T,hT,eq⟩ := compress A S
    exact ⟨T,hT,(Finset.card_le_card hT).trans_eq (dictionary_card A),
      (eq r).trans hr,fun i hi => (eq i).trans (h i hi)⟩
  · rintro ⟨T,_,_,hr,h⟩
    exact ⟨T,hr,h⟩

/-- Keep the first independent rows and, independently, the first
independent columns. Their intersection is a square block of full rank. -/
def core (A : Matrix R C ℕ) :=
  (binary A).submatrix (fun r : {r // Odd A r} => r.val)
    (fun c : {c // Odd A.transpose c} => c.val)

theorem core_rank (A : Matrix R C ℕ) : (core A).rank = (binary A).rank := by
  let restrict : (R → Bit) →ₗ[Bit] ({r // Odd A r} → Bit) :=
    { toFun := fun v r => v r.val
      map_add' := by intros; rfl
      map_smul' := by intros; rfl }
  let kept := (binary A).submatrix (fun r : {r // Odd A r} => r.val) id
  have hcol : span Bit (Set.range (core A).col) = span Bit (Set.range kept.col) := by
    have he := congrArg (Submodule.map restrict) (spans A.transpose)
    rw [Submodule.map_span,Submodule.map_span, ← Set.range_comp, ← Set.range_comp] at he
    exact he
  rw [(core A).rank_eq_finrank_span_cols, hcol, ← kept.rank_eq_finrank_span_cols,
    kept.rank_eq_finrank_span_row, (binary A).rank_eq_finrank_span_row]
  exact congrArg (fun W : Submodule Bit (C → Bit) => Module.finrank Bit W) (spans A)

end Compression

end
end Schubert.Parity

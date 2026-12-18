import Schubert.Parity
import Mathlib.Data.List.Lex
import Mathlib.Data.Prod.Lex
import Mathlib.Data.Multiset.Sort
import Mathlib.Data.Fintype.EquivFin

/-! Interval placements and the parity rule from Lam, arXiv:2612.22673v2,
Definitions 1.1–1.2. We use zero-based permutations. A word
is the sorted list of all (factor, input endpoint, output endpoint)
triples. This retains the block boundaries even for equal factors. -/
namespace Schubert.Intervals
open Schubert.Parity
open scoped Classical
noncomputable section

abbrev Permutation (n : ℕ) := Equiv.Perm (Fin n)

variable {n : ℕ}

abbrev Box (p : Permutation n) :=
  {x : Fin n × Fin n // x.1 < x.2 ∧ p x.2 < p x.1}

abbrev Source (u v : Permutation n) := Box u ⊕ Box v
abbrev Letter (n : ℕ) := Bool ×ₗ Fin n ×ₗ Fin n

variable {u v w : Permutation n}

def interval (i : Source u v) : Fin n × Fin n :=
  i.elim Subtype.val Subtype.val

def Placement (u v w : Permutation n) :=
  {f : Source u v ≃ Box w //
    ∀ i, (f i).val.1 ≤ (interval i).1 ∧ (interval i).2 ≤ (f i).val.2}

instance : Fintype (Placement u v w) := by unfold Placement; infer_instance

def word (right : Bool) (p : Placement u v w) : List (Letter n) :=
  let endpoint (x : Fin n × Fin n) := if right then x.2 else x.1
  let letter (i : Source u v) : Letter n :=
    toLex (i.isRight, toLex (endpoint (interval i), endpoint (p.val i).val))
  ((Finset.univ : Finset (Source u v)).val.map letter).sort (· ≤ ·)

def support (u v w : Permutation n) (right : Bool) : Finset (List (Letter n)) :=
  Finset.univ.image (word (u := u) (v := v) (w := w) right)

abbrev Rows (u v w : Permutation n) := ↥(support u v w false)
abbrev Cols (u v w : Permutation n) := ↥(support u v w true)

def entry (p : Placement u v w) : Rows u v w × Cols u v w :=
  (⟨word false p, Finset.mem_image.mpr ⟨p,Finset.mem_univ _,rfl⟩⟩,
   ⟨word true p, Finset.mem_image.mpr ⟨p,Finset.mem_univ _,rfl⟩⟩)

def fiber (r : Rows u v w) (c : Cols u v w) : Finset (Placement u v w) :=
  Finset.univ.filter fun p => entry p = (r,c)

def matrix (u v w : Permutation n) : Matrix (Rows u v w) (Cols u v w) ℕ :=
  Matrix.of fun r c => (fiber r c).card

def count (u v w : Permutation n) : ℕ :=
  Fintype.card {r // Odd (matrix u v w) r}

theorem count_eq_rank (u v w : Permutation n) :
    count u v w = (binary (matrix u v w)).rank :=
  Schubert.Parity.count_eq_rank _

theorem core_value (u v w : Permutation n) :
    (core (matrix u v w)).rank = count u v w :=
  (core_rank _).trans (count_eq_rank u v w).symm

theorem odd_iff (r : Rows u v w) :
    Odd (matrix u v w) r ↔
    (binary (matrix u v w)).row r ∉ earlier (matrix u v w) r :=
  Schubert.Parity.odd_iff _ _

/-- Count each placement exactly once. -/
theorem total (u v w : Permutation n) :
    ∑ r, ∑ c, matrix u v w r c = Fintype.card (Placement u v w) := by
  rw [← Fintype.sum_prod_type']
  simpa [matrix,fiber] using
    (Finset.card_eq_sum_card_fiberwise (s := (Finset.univ : Finset (Placement u v w)))
      (t := Finset.univ) (f := entry) (fun _ _ => Finset.mem_univ _)).symm

/-- Any signs on the placements disappear over F₂. In particular this
applies to the sign of the tagged inversion bijection. -/
def signed (negative : Placement u v w → Bool) :
    Matrix (Rows u v w) (Cols u v w) ℤ :=
  Matrix.of fun r c => ∑ p ∈ fiber r c, if negative p then -1 else 1

theorem erase_signs (negative : Placement u v w → Bool) :
    (signed negative).map (Int.cast : ℤ → Bit) = binary (matrix u v w) := by
  have neg : (-1 : Bit) = 1 := by decide
  ext r c
  simp [signed, matrix, binary, Int.cast_sum, apply_ite Int.cast, neg]

theorem wrong_degree (h : Fintype.card (Box u) + Fintype.card (Box v) ≠ Fintype.card (Box w)) :
    count u v w = 0 := by
  have empty : IsEmpty (Placement u v w) :=
    ⟨fun p => h (by simpa [Source] using Fintype.card_congr p.val)⟩
  have noRows : IsEmpty (Rows u v w) := by
    refine ⟨fun r => ?_⟩
    obtain ⟨p,_,_⟩ := Finset.mem_image.mp r.property
    exact empty.false p
  unfold count
  exact Fintype.card_eq_zero

theorem count_two {a b : Rows u v w}
    (h : Schubert.Rows.Pair (binary (matrix u v w)).row a b) : count u v w = 2 :=
  (count_eq_rank u v w).trans (rank_two h)

end
end Schubert.Intervals

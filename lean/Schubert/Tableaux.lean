import Mathlib.Data.Finset.Card
import Mathlib.Algebra.BigOperators.Group.Finset.Basic

/-! Necessary bounds for a possible continuation, and merging weighted states. -/
namespace Schubert.Tableaux

abbrev Cell := ℕ × ℕ

/-- After filling (r,c) from right to left, the boxes below the row give
an upper bound on the remaining larger letters. Those below at or to the
right of column c give a lower bound. Column indices increase to the right. -/
theorem larger_bounds (boxes rest : Finset Cell) (value : Cell → ℕ) (r c : ℕ)
    (here : (r,c) ∈ boxes)
    (subset : rest ⊆ boxes)
    (later : ∀ p ∈ rest, r < p.1 ∨ (p.1 = r ∧ p.2 < c))
    (rows : ∀ i j k, (i,j) ∈ boxes → (i,k) ∈ boxes → j ≤ k → value (i,j) ≤ value (i,k))
    (cols : ∀ i j k, (i,k) ∈ boxes → (j,k) ∈ boxes → i < j → value (i,k) < value (j,k))
    (skew : ∀ p ∈ rest, r < p.1 → c ≤ p.2 → (p.1,c) ∈ boxes) :
    let larger := (rest.filter fun p => value (r,c) < value p).card
    (rest.filter fun p => r < p.1 ∧ c ≤ p.2).card ≤ larger ∧
    larger ≤ (rest.filter fun p => r < p.1).card := by
  constructor
  · apply Finset.card_le_card
    intro p hp
    obtain ⟨hp, h, hc⟩ := Finset.mem_filter.mp hp
    have left := skew p hp h hc
    exact Finset.mem_filter.mpr ⟨hp, (cols _ _ _ here left h).trans_le
      (rows _ _ _ left (subset hp) hc)⟩
  · apply Finset.card_le_card
    rintro ⟨i,j⟩ hp
    obtain ⟨hp, hv⟩ := Finset.mem_filter.mp hp
    refine Finset.mem_filter.mpr ⟨hp, ?_⟩
    rcases later (i,j) hp with h | ⟨hi,hj⟩
    · exact h
    change i = r at hi
    subst i
    exact (not_lt_of_ge (rows _ _ _ (subset hp) here hj.le) hv).elim

variable {Key : Type} [DecidableEq Key]

/-- A simple reference implementation of addition into a layer. -/
def add (k : Key) (n : ℕ) : List (Key × ℕ) → List (Key × ℕ)
  | [] => [(k,n)]
  | (j,m) :: xs => if k = j then (k,n+m) :: xs else (j,m) :: add k n xs

def total (ways : Key → ℕ) : List (Key × ℕ) → ℕ
  | [] => 0
  | (k,n) :: xs => n * ways k + total ways xs

/-- Whenever a key determines the number of continuations, merging equal
keys preserves the weighted number of completions. -/
theorem total_add (ways : Key → ℕ) (k : Key) (n : ℕ) (xs : List (Key × ℕ)) :
    total ways (add k n xs) = n * ways k + total ways xs := by
  induction xs with
  | nil => simp [add, total]
  | cons pair xs ih =>
    obtain ⟨j,m⟩ := pair
    by_cases h : k = j
    · subst j
      simp [add, total, Nat.add_mul, Nat.add_assoc]
    · simp [add, total, h, ih, Nat.add_left_comm]

theorem total_merge (ways : Key → ℕ) (xs : List (Key × ℕ)) :
    total ways (xs.foldr (fun p => add p.1 p.2) []) = total ways xs := by
  induction xs with
  | nil => rfl
  | cons pair xs ih =>
    obtain ⟨k,n⟩ := pair
    rw [List.foldr_cons, total_add, ih, total]

end Schubert.Tableaux

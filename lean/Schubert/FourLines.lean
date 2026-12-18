import Mathlib.Tactic.NormNum
import Mathlib.Tactic.LinearCombination
import Mathlib.Tactic.Linarith
import Mathlib.Data.Real.Basic

/-! Four lines in an affine chart and the corresponding Pieri computation. -/
namespace Schubert.FourLines

variable {K : Type} [Field K] [CharZero K]

/-- A line transverse to the planes of constant x has coordinates
(x, a + b*x, c + d*x). It meets the ruling (r, y, r*y) iff this holds. -/
def meets (a b c d r : K) : Prop := c + d*r = r * (a + b*r)

/-- Incidence with the three rulings and with (s, s, h). -/
def solution (a b c d h : K) : Prop :=
  meets a b c d (-1) ∧ meets a b c d 0 ∧ meets a b c d 1 ∧
  ∃ s : K, a + b*s = s ∧ c + d*s = h

/-- Elimination and reconstruction in the graph chart. -/
theorem eliminate (a b c d h : K) :
    solution a b c d h ↔ b = 0 ∧ c = 0 ∧ d = a ∧ a^2 = h := by
  constructor
  · rintro ⟨hm, hz, hp, s, hy, hs⟩
    unfold meets at hm hz hp
    have hc : c = 0 := by simpa using hz
    have hb : b = 0 := by
      apply (mul_eq_zero.mp (show (2 : K) * b = 0 by
        linear_combination -hm + 2 * hz - hp)).resolve_left
      norm_num
    have hd : d = a := by simpa [hc, hb] using hp
    have ha : a = s := by simpa [hb] using hy
    exact ⟨hb, hc, hd, by simpa [hc, hd, ← ha, pow_two] using hs⟩
  · rintro ⟨rfl, rfl, rfl, rfl⟩
    exact ⟨by simp [meets], by simp [meets], by simp [meets],
      d, by simp, by simp [pow_two]⟩

theorem two_lines (a b c d : K) :
    solution a b c d 1 ↔ b = 0 ∧ c = 0 ∧ d = a ∧ (a = 1 ∨ a = -1) := by
  rw [eliminate, sq_eq_one_iff]

theorem tangent (a b c d : K) :
    solution a b c d 0 ↔ b = 0 ∧ c = 0 ∧ d = a ∧ a = 0 := by
  simp [eliminate]

theorem no_real_line (a b c d h : ℝ) (negative : h < 0) :
    ¬ solution a b c d h := by
  intro sol
  exact (not_lt_of_ge (sq_nonneg a)) (((eliminate ..).mp sol).2.2.2.symm ▸ negative)

/-- Shapes in the 2-by-2 rectangle, in the order used by the Rust example. -/
def shapes : List (Nat × Nat) := [(0,0), (1,0), (2,0), (1,1), (2,1), (2,2)]

/-- Multiplication by a single box according to the Pieri rule. -/
def successors (p : Nat × Nat) : List (Nat × Nat) :=
  shapes.filter fun q => q == (p.1 + 1, p.2) || q == (p.1, p.2 + 1)

def chains : Nat → List (Nat × Nat)
  | 0 => [(0, 0)]
  | n + 1 => (chains n).flatMap successors

theorem top_count : chains 4 = [(2,2), (2,2)] := by decide

end Schubert.FourLines

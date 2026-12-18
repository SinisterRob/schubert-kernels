import Mathlib.LinearAlgebra.Matrix.Determinant.Basic

/-! Berenstein–Richmond, 1012.1714v5, Remark 1.2, first mathematical
assertion. Use Schur polynomials in k variables, indexed by weakly
decreasing k-tuples. Their multiplication coefficients define the
classical LR coefficients. The geometric inputs are the special
Schubert classes, the row bound, the Jacobi–Trudi formula in the
rectangle and Schubert coordinate projections. -/
noncomputable section
namespace Schubert.Grassmannian
open scoped Classical
variable {k : ℕ} {S H F : Type} [CommRing S] [CommRing H] [CommRing F]

abbrev Shape (k : ℕ) := {p : Fin k → ℕ // Antitone p}
def Fits (d : ℕ) (p : Shape k) := ∀ i, p.val i ≤ d

def jt (h : ℤ → S) (p : Shape k) : Matrix (Fin k) (Fin k) S :=
  Matrix.of fun i j => h ((p.val i : ℤ) - i.val + j.val)
def schur (h : ℤ → S) (p : Shape k) := (jt h p).det

variable (d : ℕ) (π : S →+* H) (h : ℤ → S)
theorem map_schur (p : Shape k) :
    π (schur h p) = schur (π ∘ h) p := by
  rw [schur,RingHom.map_det]
  rfl

/-- If the diagram exceeds the rectangle width, every entry in
the first row of its specialized determinant vanishes. -/
theorem outside (bound : ∀ n : ℤ, d < n → π (h n) = 0) (p : Shape k)
    (out : ¬ Fits d p) : π (schur h p) = 0 := by
  rw [map_schur,schur]
  unfold Fits at out
  push Not at out
  obtain ⟨i,hi⟩ := out
  let z : Fin k := ⟨0,Nat.zero_lt_of_lt i.isLt⟩
  have large : d < p.val z := hi.trans_le (p.property (show z ≤ i from Nat.zero_le _))
  apply Matrix.det_eq_zero_of_row_eq_zero z
  intro j
  change π (h ((p.val z : ℤ) - 0 + j.val)) = 0
  apply bound; omega

/-- A finite Schur expansion, indexed only by shapes with at most
k rows. The support may include zero terms. -/
def LR (a b : Shape k) (U : Finset (Shape k)) (c : Shape k → ℕ) :=
  schur h a * schur h b = ∑ p ∈ U, c p • schur h p ∧
  ∀ p ∉ U, c p = 0

theorem transfer (bound : ∀ n : ℤ, d < n → π (h n) = 0)
    (σ : Shape k → H) (giambelli : ∀ p, Fits d p → σ p = schur (π ∘ h) p)
    (a b : Shape k) (ha : Fits d a) (hb : Fits d b)
    (U : Finset (Shape k)) (c : Shape k → ℕ) (lr : LR h a b U c) :
    σ a * σ b = ∑ p ∈ U.filter (Fits d), c p • σ p := by
  rw [giambelli a ha,giambelli b hb,← map_schur,← map_schur,← map_mul,lr.1,map_sum,
    Finset.sum_filter]
  apply Finset.sum_congr rfl
  intro p _
  rw [map_nsmul]
  by_cases hp : Fits d p
  · rw [if_pos hp,giambelli p hp,map_schur]
  · rw [if_neg hp,outside d π h bound p hp,smul_zero]

theorem grassmannian (bound : ∀ n : ℤ, d < n → π (h n) = 0)
    (σ : Shape k → H) (giambelli : ∀ p, Fits d p → σ p = schur (π ∘ h) p)
    (a b : Shape k) (ha : Fits d a) (hb : Fits d b)
    (U : Finset (Shape k)) (c : Shape k → ℕ) (lr : LR h a b U c)
    (ν : Shape k) (hv : Fits d ν) (projection : H →+ F)
    (basis : ∀ p, Fits d p → projection (σ p) = if ν = p then 1 else 0) :
    projection (σ a * σ b) = c ν := by
  rw [transfer d π h bound σ giambelli a b ha hb U c lr,map_sum]
  by_cases hn : ν ∈ U
  · rw [Finset.sum_eq_single_of_mem ν (Finset.mem_filter.mpr ⟨hn,hv⟩),map_nsmul,basis ν hv]
    · simp
    · intro p hp ne
      rw [map_nsmul,basis p (Finset.mem_filter.mp hp).2,if_neg ne.symm,smul_zero]
  · rw [lr.2 ν hn,Nat.cast_zero]
    apply Finset.sum_eq_zero
    intro p hp
    obtain ⟨hu,hp⟩ := Finset.mem_filter.mp hp
    have ne : ν ≠ p := fun e => hn (e.symm ▸ hu)
    rw [map_nsmul,basis p hp,if_neg ne,smul_zero]

end Schubert.Grassmannian

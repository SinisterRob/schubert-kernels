import Mathlib.Data.ZMod.Basic

/-! Binary certificates for two passing rows in Lam's parity rule. -/
namespace Schubert.Rows
noncomputable section
open Classical

variable {R C : Type} [LinearOrder R]

def Pass (M : R → C → ZMod 2) (x : R) : Prop :=
  ∃ S : Finset C, S.sum (M x) = 1 ∧ ∀ y < x, S.sum (M y) = 0

/-- A checkable reduction to two distinct nonzero rows. The third
possible nonzero pattern is their sum in characteristic two. -/
structure Pair (M : R → C → ZMod 2) (a b : R) : Prop where
  ordered : a < b
  witnessA : ∃ i, M a i = 1
  witnessB : ∃ i, M b i = 1
  distinct : M a ≠ M b
  beforeA : ∀ x < a, M x = 0
  beforeB : ∀ x < b, M x = 0 ∨ M x = M a
  afterB : ∀ x, b < x → M x = 0 ∨ M x = M a ∨ M x = M b ∨ M x = M a + M b

variable {M : R → C → ZMod 2} {a b : R}

/-- A singleton may fail (Lam, Example 1.5). Two columns suffice to
separate any distinct row from the first nonzero row. -/
theorem separate {A B : C → ZMod 2} (hb : ∃ j, B j = 1) (hne : A ≠ B) :
    ∃ S : Finset C, S.card ≤ 2 ∧ S.sum A = 0 ∧ S.sum B = 1 := by
  have bits : ∀ z : ZMod 2, z = 0 ∨ z = 1 := by decide
  by_cases single : ∃ j, A j = 0 ∧ B j = 1
  · obtain ⟨j,hj,hk⟩ := single
    exact ⟨{j},by simp,by simp [hj],by simp [hk]⟩
  obtain ⟨j,hj⟩ := hb
  have aj := (bits (A j)).resolve_left (fun e => single ⟨j,e,hj⟩)
  have diff : ∃ i, A i = 1 ∧ B i = 0 := by
    by_contra no
    apply hne
    funext i
    rcases bits (A i) with a0|a1
    · exact a0.trans ((bits (B i)).resolve_right (fun e => single ⟨i,a0,e⟩)).symm
    · exact a1.trans ((bits (B i)).resolve_left (fun e => no ⟨i,a1,e⟩)).symm
  obtain ⟨i,ai,bi⟩ := diff
  have hij : i ≠ j := by
    rintro rfl
    exact zero_ne_one (bi.symm.trans hj)
  have two : (1:ZMod 2) + 1 = 0 := by decide
  exact ⟨{i,j},by simp [hij],by simp [hij,ai,aj,two],by simp [hij,bi,hj]⟩

theorem passes (h : Pair M a b) (x : R) : Pass M x ↔ x = a ∨ x = b := by
  constructor
  · rintro ⟨S,hx,prev⟩
    rcases lt_trichotomy x a with ha|ha|ha
    · simp [h.beforeA x ha] at hx
    · exact Or.inl ha
    have va := prev a ha
    rcases lt_trichotomy x b with hb|hb|hb
    · rcases h.beforeB x hb with hz|hz
      · simp [hz] at hx
      · rw [hz,va] at hx
        exact absurd hx zero_ne_one
    · exact Or.inr hb
    have vb := prev b hb
    rcases h.afterB x hb with hz|hz|hz|hz
    · simp [hz] at hx
    · rw [hz,va] at hx
      exact absurd hx zero_ne_one
    · rw [hz,vb] at hx
      exact absurd hx zero_ne_one
    · rw [hz] at hx
      change S.sum (fun j => M a j + M b j) = 1 at hx
      rw [Finset.sum_add_distrib,va,vb,zero_add] at hx
      exact absurd hx zero_ne_one
  · rintro (rfl|rfl)
    · obtain ⟨i,hi⟩ := h.witnessA
      refine ⟨{i},by simp [hi],fun y hy => ?_⟩
      simp [h.beforeA y hy]
    · obtain ⟨S,_,ha,hb⟩ := separate h.witnessB h.distinct
      refine ⟨S,hb,fun y hy => ?_⟩
      rcases h.beforeB y hy with hz|hz
      · simp [hz]
      · rw [hz,ha]

theorem count [Fintype R] (h : Pair M a b) :
    (Finset.univ.filter (Pass M)).card = 2 := by
  have hs : Finset.univ.filter (Pass M) = {a,b} := by
    ext x
    simp [passes h]
  rw [hs]
  simp [ne_of_lt h.ordered]

end
end Schubert.Rows

import Mathlib.Algebra.Ring.GeomSum
import Mathlib.Data.List.Sort

/-! Algebra behind the stretched staircase and signed partial-state merging. -/
namespace Schubert.Tournament
open Finset

/-- Factor the numerator of the staircase alternant across the set of pairs. -/
theorem pair_product {R E : Type*} [CommRing R] (edges : Finset E)
    (x y : E → R) (r : ℕ) :
    (∏ e ∈ edges, (∑ a ∈ range (r+1), x e ^ a * y e ^ (r-a))) *
      (∏ e ∈ edges, (x e - y e)) =
      ∏ e ∈ edges, (x e ^ (r+1) - y e ^ (r+1)) := by
  rw [← prod_mul_distrib]
  exact prod_congr rfl fun e _ => geom_sum₂_mul (x e) (y e) (r+1)

/-- The difference of the two shifted exponents is the required score. -/
theorem score (target part n i j : ℤ) :
    target + (n-1-i) - (part + (n-1-j)) = target - part + j - i := by
  omega

/-- Paths with a common continuation value can be summed with signs first.
The keys need only cover the paths in this layer. -/
theorem merge {P K : Type*} [DecidableEq K] (paths : Finset P) (keys : Finset K)
    (key : P → K) (weight : P → ℤ) (value : K → ℤ)
    (covers : ∀ p ∈ paths, key p ∈ keys) :
    ∑ p ∈ paths, weight p * value (key p) =
      ∑ k ∈ keys, (∑ p ∈ paths with key p = k, weight p) * value k := by
  simp_rw [sum_filter, sum_mul, ite_mul, zero_mul]
  rw [sum_comm (s := keys)]
  exact sum_congr rfl fun p hp => by simp [covers p hp]

/-- Sign from inversions within a five-column block. -/
def sign : List ℕ → ℤ
  | [] => 1
  | i :: tail => (-1 : ℤ) ^ (tail.filter (· < i)).length * sign tail

/-- Local displacements determine the scores for equally spaced exponents. -/
def offsets (p : List ℕ) : List ℤ :=
  (p.zipIdx.map (fun (j,i) => (j : ℤ) - i)).insertionSort (· ≤ ·)

/-- The four prefixes in the 13-row example are permutations of the same
columns with the same offsets. Their weights sum to zero for any continuation
that depends on those two sorted lists. -/
theorem four_paths (value : List ℕ → List ℤ → ℤ) :
    let paths : List (List ℕ) := [[0,4,3,2,1], [1,4,2,0,3], [3,0,2,4,1], [3,2,1,0,4]]
    (paths.map fun p => sign p * value (p.insertionSort (· ≤ ·)) (offsets p)).sum = 0 := by
  dsimp only
  simp only [List.map_cons, List.map_nil, List.sum_cons, List.sum_nil]
  change 1 * value [0,1,2,3,4] [-3,-1,0,1,3] +
    (-1 * value [0,1,2,3,4] [-3,-1,0,1,3] +
    (-1 * value [0,1,2,3,4] [-3,-1,0,1,3] +
    (1 * value [0,1,2,3,4] [-3,-1,0,1,3] + 0))) = 0
  simp

end Schubert.Tournament

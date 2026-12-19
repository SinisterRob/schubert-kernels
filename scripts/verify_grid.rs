//! Independent check of the two high-degree staircase fixtures.
//! Run with rustc -O --edition=2024 scripts/verify_grid.rs -o /tmp/grid && /tmp/grid
//! See docs/TOURNAMENTS.md for the finite grid and coefficient bound.
#![forbid(unsafe_code)]
use std::time::Instant;

fn pow<const P: u64>(mut x: u64, mut n: u64) -> u64 {
    let mut y = 1;
    while n > 0 {
        if n & 1 == 1 {
            y = y * x % P;
        }
        x = x * x % P;
        n >>= 1;
    }
    y
}

fn det<const N: usize, const P: u64>(mut a: [[u64; N]; N]) -> u64 {
    let mut value = 1;
    for j in 0..N {
        if a[j][j] == 0 {
            let Some(i) = (j + 1..N).find(|&i| a[i][j] != 0) else {
                return 0;
            };
            a.swap(i, j);
            value = P - value;
        }
        value = value * a[j][j] % P;
        if j + 1 == N {
            break;
        }
        let inv = pow::<P>(a[j][j], P - 2);
        let pivot = a[j];
        for row in &mut a[j + 1..] {
            let f = P - row[j] * inv % P;
            for k in j + 1..N {
                row[k] = (row[k] + f * pivot[k]) % P;
            }
        }
    }
    value
}

struct Grid<const N: usize, const M: usize, const P: u64> {
    pair: [[u64; M]; M],
    rows: [[u64; N]; M],
    shift: [u64; M],
    chosen: [usize; N],
}

impl<const N: usize, const M: usize, const P: u64> Grid<N, M, P> {
    // Pick at most one of each pair of opposite roots. Root 1 is already fixed.
    fn sum(&mut self, start: usize, depth: usize, product: u64) -> u64 {
        if depth == N {
            if N % 2 == 1 {
                return product;
            }
            return product * det::<N, P>(self.chosen.map(|i| self.rows[i])) % P;
        }
        let mut total = 0;
        for a in start..=M / 2 - (N - depth) {
            for i in [a, a + M / 2] {
                let mut x = product * self.shift[i] % P;
                for &j in &self.chosen[..depth] {
                    x = x * self.pair[j][i] % P;
                }
                self.chosen[depth] = i;
                total += self.sum(a + 1, depth + 1, x);
            }
        }
        total % P
    }
}

fn check<const N: usize, const M: usize, const P: u64>(root: u64, answer: u64) {
    let start = Instant::now();
    assert!((2..=P.isqrt()).all(|i| P % i != 0));
    let powers: [u64; M] = std::array::from_fn(|i| pow::<P>(root, i as u64));
    assert!(powers[1..].iter().all(|&x| x != 1) && pow::<P>(root, M as u64) == 1);
    let exponents: [usize; N] = std::array::from_fn(|j| {
        2 * (N - 1 - j) + (N - 1) / 2 + usize::from(N % 2 == 0 && j < N / 2)
    });
    assert!(exponents[0] < M);
    let rows = powers.map(|x| exponents.map(|e| pow::<P>(x, P - 1 - e as u64)));
    // For odd N the target alternant is a shifted Vandermonde in x^(-2).
    let shift = powers.map(|x| {
        if N % 2 == 1 {
            pow::<P>(x, P - 1 - (N / 2) as u64)
        } else {
            1
        }
    });
    let pair = powers.map(|x| {
        powers.map(|y| {
            let a = (x + P - y) * ((x + y) % P) % P * ((x + y) % P) % P;
            if N % 2 == 0 {
                a
            } else {
                a * (pow::<P>(x, P - 3) + P - pow::<P>(y, P - 3)) % P
            }
        })
    });
    let mut grid = Grid::<N, M, P> {
        pair,
        rows,
        shift,
        chosen: [0; N],
    };
    let norm = pow::<P>(M as u64, (N - 1) as u64) * N as u64 % P;
    let value = grid.sum(1, 1, 1) * pow::<P>(norm, P - 2) % P;
    assert_eq!(value, answer % P);
    println!(
        "rows={N} modulus={P} residue={value} elapsed={:?}",
        start.elapsed()
    );
}
fn main() {
    const A: u64 = 404444750328192;
    const B: u64 = 66795497149005824;
    check::<14, 34, 999999739>(902754678, A);
    check::<14, 34, 999999433>(465477778, A);
    check::<14, 34, 999999229>(555206925, A);
    check::<14, 34, 999999059>(423562913, A);
    check::<15, 36, 999999937>(148055954, B);
    check::<15, 36, 999999757>(324046002, B);
    check::<15, 36, 999999613>(229374557, B);
    check::<15, 36, 999999541>(425351907, B);
}

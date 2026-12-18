//! One-second mean latencies on a staircase, repeated seven times.
use schubert_kernels::coefficient;
use std::time::Instant;
fn main() {
    let k: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    assert!((5..=10).contains(&k));
    let n = 2 * k - 1 + k / 2;
    let perm = |outer: bool| {
        let mut p: Vec<_> = (0..k)
            .map(|i| {
                2 * i
                    + 1
                    + if outer {
                        (k - 1) / 2 + usize::from(k % 2 == 0 && i >= k / 2)
                    } else {
                        0
                    }
            })
            .collect();
        let rest: Vec<_> = (1..=n).filter(|x| !p.contains(x)).collect();
        p.extend(rest);
        p
    };
    let u = perm(false);
    let w = perm(true);
    let ans = coefficient(&u, &u, &w).unwrap();
    for _ in 0..7 {
        let start = Instant::now();
        let mut calls = 0;
        loop {
            assert_eq!(coefficient(&u, &u, &w).unwrap(), ans);
            calls += 1;
            let t = start.elapsed().as_secs_f64();
            if t >= 1.0 {
                println!(
                    "Rust {k} {ans} {calls} {t:.6} {:.1}",
                    1e9 * t / (calls as f64)
                );
                break;
            }
        }
    }
}

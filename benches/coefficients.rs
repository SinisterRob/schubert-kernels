//! Wall-clock medians of repeated calls, including validation and allocation.
use schubert_kernels::prelude::*;
use std::{hint::black_box, time::Instant};

struct Case(Vec<usize>, Vec<usize>, Vec<usize>, BigUint);

fn high() -> Vec<Case> {
    include_str!("../tests/data/degree-ten.txt")
        .lines()
        .map(|line| {
            let mut fields = line.split_whitespace();
            let expected = fields.next().unwrap().parse().unwrap();
            let mut perm = || {
                fields
                    .next()
                    .unwrap()
                    .split(',')
                    .map(|s| s.parse().unwrap())
                    .collect()
            };
            Case(perm(), perm(), perm(), expected)
        })
        .collect()
}

fn family(d: usize) -> Case {
    let n = 3 * d + 3;
    let mut u: Vec<_> = (1..=n).collect();
    let mut w = u.clone();
    u[n - d - 2..].rotate_left(1);
    w.rotate_left(1);
    for g in (2..=2 * d).step_by(2) {
        u.swap(g - 1, g);
        w.swap(g - 1, g);
    }
    Case(u.clone(), u, w, BigUint::from(1u32) << d)
}

fn bench(name: &str, method: Method, cases: &[Case]) {
    let kernel = Kernel::new().method(method);
    for Case(u, v, w, expected) in cases {
        assert_eq!(&kernel.solve(u, v, w).unwrap().value, expected);
    }
    let run = || {
        for Case(u, v, w, _) in black_box(cases) {
            black_box(kernel.solve(u, v, w).unwrap());
        }
    };
    let mut count = 1;
    loop {
        let start = Instant::now();
        for _ in 0..count {
            run();
        }
        if start.elapsed().as_millis() >= 12 {
            break;
        }
        count *= 2;
    }
    let mut times = [0u128; 9];
    for t in &mut times {
        let start = Instant::now();
        for _ in 0..count {
            run();
        }
        *t = start.elapsed().as_nanos() / count;
    }
    times.sort_unstable();
    println!(
        "{name:14} {method:12?}  {} queries   {} ns/batch   {} batches/sample",
        cases.len(),
        times[4],
        count
    );
}

fn main() {
    let group = high();
    for m in [Method::Auto, Method::Recurrence, Method::Placement] {
        bench("S6 double", m, &[family(1)]);
        bench("S9 four", m, &[family(2)]);
        bench("S7 three", m, &group[..1]);
        bench("degree ten", m, &group);
    }
    bench("S3003 power", Method::Auto, &[family(1000)]);
}

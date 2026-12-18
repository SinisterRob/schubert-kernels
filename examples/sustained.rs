//! Seven-second single-threaded windows over the degree-ten reference data.
use schubert_kernels::prelude::*;
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

fn main() -> Result<(), Error> {
    let data: Vec<_> = include_str!("../tests/data/degree-ten.txt")
        .lines()
        .map(|line| {
            let mut fields = line.split_whitespace();
            let value: BigUint = fields.next().unwrap().parse().unwrap();
            let mut perm = || {
                fields
                    .next()
                    .unwrap()
                    .split(',')
                    .map(|s| s.parse().unwrap())
                    .collect::<Vec<usize>>()
            };
            (perm(), perm(), perm(), value)
        })
        .collect();
    for method in [Method::Auto, Method::Recurrence, Method::Placement] {
        let kernel = Kernel::new().method(method);
        for (u, v, w, expected) in &data {
            assert_eq!(&kernel.solve(u, v, w)?.value, expected);
        }
        let mut batches = 0u64;
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(7) {
            for (u, v, w, _) in black_box(&data) {
                black_box(kernel.solve(u, v, w)?);
            }
            batches += 1;
        }
        let elapsed = start.elapsed().as_secs_f64();
        let count = batches * data.len() as u64;
        println!(
            "{} {method:?} {elapsed:.6} s {batches} batches {count} queries {:.0} queries/s",
            env!("CARGO_PKG_VERSION"),
            count as f64 / elapsed
        );
    }
    Ok(())
}

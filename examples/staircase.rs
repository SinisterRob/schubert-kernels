//! One degree-72 coefficient in S21, with an optional slow cross-check.
use schubert_kernels::prelude::*;
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

fn permutation(offset: usize) -> Vec<usize> {
    let mut entries = (0..9).map(|i| 1 + 2 * i + offset).collect::<Vec<_>>();
    let rest = (1..=21)
        .filter(|i| !entries.contains(i))
        .collect::<Vec<_>>();
    entries.extend(rest);
    entries
}

fn main() -> Result<(), Error> {
    let u = permutation(0);
    let w = permutation(4);
    let full = std::env::args().any(|s| s == "--compare");
    for method in [Method::Auto, Method::Recurrence] {
        if method == Method::Recurrence && !full {
            break;
        }
        let kernel = Kernel::new().method(method).work_limit(200_000_000);
        let mut timings = [0.0; 3];
        let mut work = 0;
        for elapsed in &mut timings {
            let start = Instant::now();
            let report = black_box(kernel.solve(&u, &u, &w)?);
            *elapsed = start.elapsed().as_secs_f64();
            assert_eq!(report.value, BigUint::from(143488u32));
            work = report.work;
        }
        timings.sort_by(f64::total_cmp);
        println!("{method:?} coefficient=143488 work={work} seconds={timings:.6?}");
        if method == Method::Auto && std::env::args().any(|s| s == "--sustained") {
            let mut count = 0u64;
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(7) {
                black_box(kernel.solve(&u, &u, &w)?);
                count += 1;
            }
            let seconds = start.elapsed().as_secs_f64();
            println!(
                "Auto {seconds:.6} s {count} queries {:.2} queries/s",
                count as f64 / seconds
            );
        }
    }
    Ok(())
}

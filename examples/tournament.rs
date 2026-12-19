//! Balanced staircase squares, with score group and memory diagnostics.
use schubert_kernels::prelude::*;
use std::{hint::black_box, time::Instant};

fn main() -> Result<(), Error> {
    for n in 5usize..=15 {
        let delta: Vec<_> = (0..n).rev().collect();
        let target: Vec<_> = delta
            .iter()
            .enumerate()
            .map(|(i, x)| x + (n - 1) / 2 + usize::from(n.is_multiple_of(2) && i < n / 2))
            .collect();
        let kernel = Kernel::new();
        let start = Instant::now();
        let r = black_box(kernel.staircase(&delta, &target, 1)?);
        println!(
            "{n} {} {} {} {} {:?}",
            r.value,
            r.groups,
            r.states,
            r.work,
            start.elapsed()
        );
    }
    Ok(())
}

//! Cross-check the Grassmannian shortcut on graded triples and stretched shapes.
use schubert_kernels::prelude::*;

fn grassmannian(n: usize, shape: &[usize]) -> Vec<usize> {
    let mut p: Vec<_> = shape
        .iter()
        .rev()
        .enumerate()
        .map(|(i, x)| x + i + 1)
        .collect();
    let rest: Vec<_> = (1..=n).filter(|x| !p.contains(x)).collect();
    p.extend(rest);
    p
}

#[test]
fn staircase_and_budget() {
    let u = grassmannian(21, &[8, 7, 6, 5, 4, 3, 2, 1, 0]);
    let w = grassmannian(21, &[12, 11, 10, 9, 8, 7, 6, 5, 4]);
    let report = Kernel::new().solve(&u, &u, &w).unwrap();
    assert_eq!(report.value, 143488u32.into());
    assert_eq!(report.shortcuts, 1);
    assert_eq!(
        Kernel::new().work_limit(0).solve(&u, &u, &w),
        Err(Error::WorkLimit)
    );
}

#[test]
fn stretched_three_rows() {
    for k in 2..=16 {
        let u = grassmannian(3 * k + 3, &[2 * k, k, 0]);
        let w = grassmannian(3 * k + 3, &[3 * k, 2 * k, k]);
        assert_eq!(coefficient(&u, &u, &w).unwrap(), BigUint::from(k + 1));
    }
}

#[test]
fn common_descent_agrees_with_recurrence() {
    let recurrence = Kernel::new().method(Method::Recurrence);
    let (mut zeros, mut positive) = (0, 0);
    for k in [3, 4] {
        let mut by_size = vec![Vec::new(); 17];
        for mask in 1u32..256 {
            if mask.count_ones() != k {
                continue;
            }
            let mut p: Vec<usize> = (1..=8).filter(|x| mask & (1 << (x - 1)) != 0).collect();
            let size = p.iter().enumerate().map(|(i, x)| x - 1 - i).sum::<usize>();
            p.extend((1..=8).filter(|x| mask & (1 << (x - 1)) == 0));
            by_size[size].push(p);
        }
        for d in 12..=16 {
            for w in &by_size[d] {
                if w[k as usize - 1] != 8 || w[k as usize] != 1 {
                    continue;
                }
                for a in 1..d {
                    for u in &by_size[a] {
                        for v in &by_size[d - a] {
                            let fast = Kernel::new().solve(u, v, w).unwrap();
                            assert_eq!(fast.shortcuts, 1);
                            assert_eq!(
                                fast.value,
                                recurrence.solve(u, v, w).unwrap().value,
                                "{u:?} {v:?} {w:?}"
                            );
                            if fast.value == BigUint::default() {
                                zeros += 1;
                            } else {
                                positive += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(zeros > 0 && positive > 0);
    println!("{zeros} zeros and {positive} positive coefficients");
}

#[test]
fn staircase_sweep() {
    // Cross-checked with LRCalc 2.1. Even heights use two row widths.
    for (k, expected) in [
        (5usize, 16u32),
        (6, 76),
        (7, 640),
        (8, 8072),
        (9, 143488),
        (10, 5002696),
    ] {
        let n = 2 * k - 1 + k / 2;
        let shape: Vec<_> = (0..k).rev().collect();
        let outer: Vec<_> = shape
            .iter()
            .enumerate()
            .map(|(i, x)| x + (k - 1) / 2 + usize::from(k.is_multiple_of(2) && i < k / 2))
            .collect();
        let u = grassmannian(n, &shape);
        let w = grassmannian(n, &outer);
        assert_eq!(coefficient(&u, &u, &w).unwrap(), expected.into());
    }
}

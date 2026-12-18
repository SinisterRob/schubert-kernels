//! Frozen independent integer fixtures. See docs/SOURCES.md.
use schubert_kernels::prelude::*;
use std::collections::BTreeMap;

fn verify(u: &[usize], v: &[usize], w: &[usize], expected: u32) -> usize {
    let mut dependencies = 0;
    for method in [Method::Auto, Method::Recurrence, Method::Placement] {
        let report = Kernel::new().method(method).solve(u, v, w).unwrap();
        assert_eq!(
            report.value,
            BigUint::from(expected),
            "{method:?} {u:?} {v:?} {w:?}"
        );
        dependencies += report.dependencies;
    }
    dependencies
}

// Enumerate the Bruhat ideal in lexicographic order using reduced subwords.
fn ideal(w: &[usize]) -> BTreeMap<Vec<usize>, usize> {
    let mut x = w.to_vec();
    let mut descents = Vec::new();
    while let Some(i) = x.windows(2).position(|a| a[0] > a[1]) {
        x.swap(i, i + 1);
        descents.push(i);
    }
    let mut table = BTreeMap::from([(x, 0)]);
    for i in descents.into_iter().rev() {
        for (mut y, d) in table.clone() {
            if y[i] < y[i + 1] {
                y.swap(i, i + 1);
                table.insert(y, d + 1);
            }
        }
    }
    table
}

#[test]
fn all_graded_pairs_through_six() {
    let mut count = 0;
    for line in include_str!("data/small.txt").lines() {
        let mut fields = line.split_whitespace();
        let length = fields.next().unwrap().parse::<usize>().unwrap();
        let w: Vec<_> = fields
            .next()
            .unwrap()
            .bytes()
            .map(|b| (b - b'0') as usize)
            .collect();
        let mut digits = fields.next().unwrap().bytes();
        assert_eq!(fields.next(), None);
        let table = ideal(&w);
        for (u, a) in &table {
            for (v, b) in &table {
                if a + b == length {
                    verify(u, v, &w, (digits.next().unwrap() - b'0').into());
                    count += 1;
                }
            }
        }
        assert_eq!(digits.next(), None);
    }
    assert_eq!(count, 66643);
}

#[test]
fn degree_ten_with_dependencies() {
    let mut histogram = [0; 5];
    let mut removed = 0;
    for line in include_str!("data/degree-ten.txt").lines() {
        let mut fields = line.split_whitespace();
        let k = fields.next().unwrap().parse::<u32>().unwrap();
        let mut perm = || {
            fields
                .next()
                .unwrap()
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect::<Vec<_>>()
        };
        removed += verify(&perm(), &perm(), &perm(), k);
        histogram[k as usize] += 1;
    }
    assert_eq!(histogram, [0, 0, 0, 342, 10]);
    assert!(removed > 0);
    println!("Dependent coordinates eliminated: {removed}");
}

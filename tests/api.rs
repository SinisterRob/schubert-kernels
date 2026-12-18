//! Public contracts and independently constructed families.
use schubert_kernels::prelude::*;

fn tails(d: usize) -> (Vec<usize>, Vec<usize>) {
    let n = 3 * d + 3;
    let mut u: Vec<_> = (1..=n).collect();
    let mut w = u.clone();
    u[n - d - 2..].rotate_left(1);
    w.rotate_left(1);
    for g in (2..=2 * d).step_by(2) {
        u.swap(g - 1, g);
        w.swap(g - 1, g);
    }
    (u, w)
}

#[test]
fn independent_powers() {
    for d in 1..=7 {
        let (u, w) = tails(d);
        for method in [Method::Auto, Method::Placement] {
            let result = Kernel::new().method(method).solve(&u, &u, &w).unwrap();
            assert_eq!(result.value, BigUint::from(1u32) << d);
        }
    }
    let (u, w) = tails(1000);
    let result = Kernel::new().solve(&u, &u, &w).unwrap();
    assert_eq!(result.value, BigUint::from(1u32) << 1000usize);
    assert_eq!(result.shortcuts, 1);
}

#[test]
fn errors_and_zero_are_distinct() {
    assert_eq!(coefficient(&[], &[], &[]), Err(Error::SizeMismatch));
    assert_eq!(coefficient(&[1, 2], &[1], &[1]), Err(Error::SizeMismatch));
    for x in [0, 1, 3] {
        assert_eq!(
            coefficient(&[1, x], &[1, 2], &[1, 2]),
            Err(Error::InvalidEntry("u", 2, x))
        );
    }
    let (u, w) = tails(1);
    for m in [Method::Placement, Method::Recurrence] {
        assert_eq!(
            Kernel::new().method(m).work_limit(0).solve(&u, &u, &w),
            Err(Error::WorkLimit)
        );
    }
    assert_eq!(coefficient(&u, &w, &w).unwrap(), 0u32.into());
    assert_eq!(coefficient(&[1], &[1], &[1]).unwrap(), 1u32.into());
}

#[test]
fn products_and_incompatible_cuts() {
    let (u, w) = tails(1);
    let repeat = |p: &[usize]| {
        (0..128)
            .flat_map(|k| p.iter().map(move |x| x + k * p.len()))
            .collect::<Vec<_>>()
    };
    let (mut a, c) = (repeat(&u), repeat(&w));
    let result = Kernel::new().solve(&a, &a, &c).unwrap();
    assert_eq!(result.value, BigUint::from(1u32) << 128usize);
    assert_eq!(result.reused, 127);
    a.swap(5, 6);
    assert_eq!(coefficient(&a, &a, &c).unwrap(), 0u32.into());
}

#[test]
fn dependency_witness() {
    let result = Kernel::new()
        .method(Method::Placement)
        .solve(
            &[2, 1, 5, 4, 3, 7, 6],
            &[1, 3, 5, 4, 2, 7, 6],
            &[3, 4, 6, 5, 1, 7, 2],
        )
        .unwrap();
    assert_eq!(result.value, 3u32.into());
    assert_eq!(result.diagrams, 18);
    assert!(result.dependencies > 0);
}

#[test]
fn cli() {
    let call = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_schubert-kernels"))
            .args(args)
            .output()
            .unwrap()
    };
    let ok = call(&["--stats", "--placement", "132564", "132564", "243561"]);
    assert!(ok.status.success());
    assert_eq!(ok.stdout, b"2\n");
    assert!(!ok.stderr.is_empty());
    assert_eq!(call(&["2,1,3", "1,2,3", "2,1,3"]).stdout, b"1\n");
    for bad in [
        &["11", "12", "21"][..],
        &["--limit", "0", "--placement", "132564", "132564", "243561"],
    ] {
        let out = call(bad);
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn boundary_collision_halves_the_rank() {
    for d in 1..=6 {
        let (mut u, mut w) = tails(d);
        for p in [&mut u, &mut w] {
            for g in (2..=2 * d).step_by(2) {
                p.swap(g - 1, g);
            }
            for g in (1..2 * d).step_by(2) {
                p.swap(g - 1, g);
            }
        }
        for method in [Method::Auto, Method::Recurrence, Method::Placement] {
            let report = Kernel::new().method(method).solve(&u, &u, &w).unwrap();
            assert_eq!(report.value, BigUint::from(1u32) << (d - 1));
            assert_eq!(report.shortcuts, usize::from(method == Method::Auto));
        }
    }
}

#[test]
fn batch_keeps_order_and_checks_invalid_rows() {
    let u = [2, 1, 5, 4, 3, 7, 6];
    let v = [1, 3, 5, 4, 2, 7, 6];
    let w = [3, 4, 6, 5, 1, 7, 2];
    let kernel = Kernel::new();
    assert_eq!(
        kernel
            .batch(&[(&u, &v, &w), (&u, &u, &u), (&v, &u, &w), (&u, &v, &w)])
            .unwrap(),
        [3u32, 0, 3, 3].map(BigUint::from)
    );
    assert!(kernel.batch(&[]).unwrap().is_empty());
    assert_eq!(
        kernel.batch(&[(&u, &v, &w), (&u, &v, &[])]),
        Err(Error::SizeMismatch)
    );
    assert_eq!(
        kernel.work_limit(0).batch(&[(&u, &v, &w)]),
        Err(Error::WorkLimit)
    );
}

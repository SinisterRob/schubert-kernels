//! Cross-check alternant extraction, automatic dispatch and resource bounds.
use schubert_kernels::prelude::*;

fn perm(shape: &[usize], size: usize) -> Vec<usize> {
    let mut p: Vec<_> = shape
        .iter()
        .rev()
        .enumerate()
        .map(|(i, x)| x + i + 1)
        .collect();
    let tail: Vec<_> = (1..=size).filter(|i| !p.contains(i)).collect();
    p.extend(tail);
    p
}

#[test]
fn balanced_squares() {
    // LRCalc through 10, an extended tableau run through 13, and
    // scripts/verify_grid.rs for the last two.
    for (n, expected, groups) in [
        (5usize, 16u64, 2),
        (6, 76, 5),
        (7, 640, 4),
        (8, 8072, 19),
        (9, 143488, 17),
        (10, 5002696, 185),
        (11, 187165184, 53),
        (12, 18383920256, 1135),
        (13, 1445702418432, 282),
        (14, 404444750328192, 14492),
        (15, 66795497149005824, 1050),
    ] {
        let delta: Vec<_> = (0..n).rev().collect();
        let nu: Vec<_> = delta
            .iter()
            .enumerate()
            .map(|(i, x)| x + (n - 1) / 2 + usize::from(n.is_multiple_of(2) && i < n / 2))
            .collect();
        let report = Kernel::new().staircase(&delta, &nu, 1).unwrap();
        assert_eq!(report.value, expected.into());
        assert_eq!(report.groups, groups);
        let u = perm(&delta, n + nu[0]);
        let w = perm(&nu, n + nu[0]);
        let auto = Kernel::new().solve(&u, &u, &w).unwrap();
        assert_eq!(auto.value, report.value);
        if n >= 8 {
            assert_eq!(auto.work, report.work);
        }
    }
}

#[test]
fn small_products_against_recurrence() {
    let recurrence = Kernel::new().method(Method::Recurrence);
    let mut cases = 0;
    for r in 1..=3 {
        let v = perm(&[2 * r, r, 0], 12);
        for a in 0..=3 {
            for b in 0..=a {
                let lam = [a, b, 0];
                let u = perm(&lam, 12);
                for x in a..=9 {
                    for y in b..=x {
                        let Some(z) = (a + b + 3 * r).checked_sub(x + y).filter(|&z| z <= y) else {
                            continue;
                        };
                        let nu = [x, y, z];
                        let w = perm(&nu, 12);
                        let expected = recurrence.solve(&u, &v, &w).unwrap().value;
                        let report = Kernel::new().staircase(&lam, &nu, r).unwrap();
                        assert_eq!(report.value, expected, "{lam:?} {nu:?} scale {r}");
                        cases += 1;
                    }
                }
            }
        }
    }
    assert!(cases > 100);
}

#[test]
fn stretched_auto_and_limits() {
    let k = Kernel::new();
    let lam = [36, 18, 0];
    let nu = [54, 36, 18];
    let answer = k.staircase(&lam, &nu, 18).unwrap();
    assert_eq!(answer.value, 19u32.into());
    let u = perm(&lam, 57);
    let w = perm(&nu, 57);
    assert_eq!(k.solve(&u, &u, &w).unwrap().work, answer.work);
    assert_eq!(
        k.work_limit(answer.work - 1).staircase(&lam, &nu, 18),
        Err(Error::WorkLimit)
    );
    assert_eq!(
        k.work_limit(answer.work).staircase(&lam, &nu, 18).unwrap(),
        answer
    );
}

#[test]
fn boundaries() {
    let k = Kernel::new();
    for (a, b, r) in [
        (&[][..], &[][..], 1),
        (&[1], &[1, 0], 1),
        (&[1], &[1], 0),
        (&[0, 1], &[2, 0], 1),
        (&[1, 0], &[0, 2], 1),
    ] {
        assert!(matches!(
            k.staircase(a, b, r),
            Err(Error::InvalidPartition(_))
        ));
    }
    assert!(matches!(
        k.staircase(&[0; 17], &[0; 17], 1),
        Err(Error::Capacity(_))
    ));
    assert!(matches!(
        k.staircase(&[0; 3], &[0; 3], usize::MAX),
        Err(Error::Capacity(_))
    ));
    let m = usize::MAX;
    assert_eq!(k.staircase(&[m], &[m], m).unwrap().value, 1u32.into());
    assert_eq!(
        k.staircase(&[m, m - 1], &[m, m], 1).unwrap().value,
        1u32.into()
    );
    assert_eq!(
        k.staircase(&[0, 0], &[255, 0], 255).unwrap().value,
        1u32.into()
    );
    assert_eq!(k.staircase(&[1, 1], &[3, 0], 1).unwrap().value, 0u32.into());
    assert_eq!(k.staircase(&[1, 1], &[1, 1], 1).unwrap().value, 0u32.into());
    assert_eq!(
        k.staircase(&[0; 16], &(0..16).rev().collect::<Vec<_>>(), 1)
            .unwrap()
            .value,
        1u32.into()
    );
}

#[test]
fn partition_cli() {
    let run = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_schubert-kernels"))
            .args(args)
            .output()
            .unwrap()
    };
    let result = run(&["--staircase", "1", "--stats", "4,3,2,1,0", "6,5,4,3,2"]);
    assert!(result.status.success());
    assert_eq!(result.stdout, b"16\n");
    assert!(result.stderr.starts_with(b"groups=2 "));
    assert_eq!(run(&["--staircase", "2", "12", "12"]).stdout, b"1\n");
    assert!(
        !run(&["--staircase", "1", "--placement", "2", "2"])
            .status
            .success()
    );
}

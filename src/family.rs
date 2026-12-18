// Move m to the last position of the identity. Permit only disjoint short
// inversions in the prefix strictly before both source tails.
fn shorts(p: &[usize], stop: usize) -> Option<Vec<usize>> {
    let n = p.len();
    let m = p[n - 1];
    let base = |k: usize| {
        if k == n {
            m
        } else if k < m {
            k
        } else {
            k + 1
        }
    };
    let mut out = Vec::new();
    let mut k = 1;
    while k <= n {
        if p[k - 1] == base(k) {
            k += 1;
        } else if k + 1 < stop && p[k - 1] == base(k + 1) && p[k] == base(k) {
            out.push(k);
            k += 2;
        } else {
            return None;
        }
    }
    Some(out)
}

fn direct(u: &[usize], v: &[usize], w: &[usize]) -> Option<usize> {
    let n = w.len();
    let (m, l) = (u[n - 1], v[n - 1]);
    if w[n - 1] != 1 || m == n || l == n {
        return None;
    }
    let stop = m.min(l);
    let mut a = shorts(u, stop)?.into_iter().peekable();
    let mut b = shorts(v, stop)?.into_iter().peekable();
    let mut d = 0;
    let mut boundary = 0;
    for g in shorts(w, stop)? {
        let x = a.next_if_eq(&g).is_some();
        let y = b.next_if_eq(&g).is_some();
        if !x && !y {
            return None;
        }
        d += usize::from(x && y);
        // The two suppliers at (1,2) give the same column vector.
        boundary += usize::from(g == 1 && x && y);
    }
    (a.next().is_none() && b.next().is_none() && (n - m) + (n - l) + d == n - 1)
        .then_some(d - boundary)
}

pub(crate) fn choices(u: &[usize], v: &[usize], w: &[usize]) -> Option<usize> {
    direct(u, v, w).or_else(|| {
        if w[0] != w.len() {
            return None;
        }
        let mirror = |p: &[usize]| p.iter().rev().map(|x| p.len() + 1 - x).collect::<Vec<_>>();
        direct(&mirror(u), &mirror(v), &mirror(w))
    })
}

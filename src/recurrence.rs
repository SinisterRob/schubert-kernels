// The divided-difference product rule evaluated for only the requested pair.
use super::{BigUint, Error, Run};
use num_bigint::BigInt;
use std::collections::HashMap;

type Key<const N: usize> = ([u8; N], [u8; N], [u8; N]);

pub(super) fn solve(
    u: &[usize],
    v: &[usize],
    w: &[usize],
    a: usize,
    b: usize,
    run: &mut Run,
) -> Result<BigUint, Error> {
    if w.len() <= 16 {
        evaluate::<16>(u, v, w, a, b, run)
    } else {
        evaluate::<128>(u, v, w, a, b, run)
    }
}

fn evaluate<const N: usize>(
    u: &[usize],
    v: &[usize],
    w: &[usize],
    a: usize,
    b: usize,
    run: &mut Run,
) -> Result<BigUint, Error> {
    let n = w.len();
    let pack = |p: &[usize], dual: bool| {
        let mut out = [0; N];
        for (d, &x) in out.iter_mut().zip(p) {
            *d = if dual { n + 1 - x } else { x } as u8
        }
        out
    };
    // The top-degree triple (u, v, w0 w) is symmetric. Put its longest
    // factor in the third position to minimize the target degree.
    let top = n * (n - 1) / 2;
    let (u, v, w, degree) = if a.max(b) > top - a - b {
        let (short, long) = if a > b { (v, u) } else { (u, v) };
        (
            pack(short, false),
            pack(w, true),
            pack(long, true),
            top - a.max(b),
        )
    } else {
        (pack(u, false), pack(v, false), pack(w, false), a + b)
    };
    if degree > 96 {
        return Err(Error::Capacity("reduced target degree exceeds 96"));
    }
    Search {
        n,
        run,
        cache: HashMap::new(),
    }
    .value(u, v, w)
}

struct Search<'a, const N: usize> {
    n: usize,
    run: &'a mut Run,
    cache: HashMap<Key<N>, BigUint>,
}

impl<const N: usize> Search<'_, N> {
    fn value(&mut self, mut u: [u8; N], mut v: [u8; N], mut w: [u8; N]) -> Result<BigUint, Error> {
        // Eliminate forced descents in place. Only branching states need memoization.
        loop {
            self.run.tick()?;
            if u[..self.n].is_sorted() {
                return Ok(u32::from(v == w).into());
            }
            if v[..self.n].is_sorted() {
                return Ok(u32::from(u == w).into());
            }
            let mut common = None;
            let mut forced = None;
            // Bruhat containment implies dominance of each sorted prefix.
            // A larger prefix sum witnesses a violation immediately.
            let (mut left, mut right, mut target) = (0u16, 0u16, 0u16);
            for i in 0..self.n - 1 {
                left += u16::from(u[i]);
                right += u16::from(v[i]);
                target += u16::from(w[i]);
                if left > target || right > target {
                    return Ok(BigUint::default());
                }
                if w[i] < w[i + 1] {
                    continue;
                }
                match (u[i] > u[i + 1], v[i] > v[i + 1]) {
                    (false, false) => return Ok(BigUint::default()),
                    (true, true) => common = Some(i),
                    (first, _) => forced = Some((i, first)),
                }
            }
            if let Some((i, first)) = forced {
                w.swap(i, i + 1);
                if first {
                    u.swap(i, i + 1)
                } else {
                    v.swap(i, i + 1)
                }
                continue;
            }
            let Some(i) = common else {
                return Ok(BigUint::default());
            };
            let key = if u <= v { (u, v, w) } else { (v, u, w) };
            if let Some(x) = self.cache.get(&key) {
                return Ok(x.clone());
            }
            w.swap(i, i + 1);
            let (mut us, mut vs) = (u, v);
            us.swap(i, i + 1);
            vs.swap(i, i + 1);
            let mut total =
                BigInt::from(self.value(us, v, w)?) + BigInt::from(self.value(u, vs, w)?);
            // Negative simple-root pairing on every lower Bruhat cover of w s_i.
            let weight = |a| {
                if a == i {
                    1i32
                } else if a == i + 1 {
                    -1
                } else {
                    0
                }
            };
            for a in 0..self.n - 1 {
                for b in a + 1..self.n {
                    let delta = weight(b) - weight(a);
                    if delta == 0
                        || w[a] < w[b]
                        || w[a + 1..b].iter().any(|&z| w[b] < z && z < w[a])
                    {
                        continue;
                    }
                    let mut y = w;
                    y.swap(a, b);
                    total += BigInt::from(self.value(us, vs, y)?) * delta;
                }
            }
            let result = total.to_biguint().ok_or(Error::NegativeResult)?;
            if self.cache.len() < 50_000 {
                self.cache.insert(key, result.clone());
            }
            return Ok(result);
        }
    }
}

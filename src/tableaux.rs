// Grassmannian triples with a common descent reduce to Littlewood–Richardson
// tableaux. Store each row in reading order (right to left).
use super::{BigUint, Error, Run};
use std::collections::HashMap;

fn descent(p: &[usize]) -> Option<usize> {
    let mut positions = p.windows(2).enumerate().filter(|(_, a)| a[0] > a[1]);
    let (i, _) = positions.next()?;
    positions.next().is_none().then_some(i + 1)
}

// Each key stores the content used so far followed by the part of this
// row directly above the next one. In the row, zero means no box above,
// and a positive byte gives the minimum allowed letter below.
type Layer<const N: usize> = HashMap<[u8; N], BigUint>;

struct Row<'a, const N: usize> {
    demand: &'a [u8],
    // Lower and upper bounds on the number of remaining larger letters.
    bounds: &'a [(u8, u8)],
    skip: usize,
    weight: &'a BigUint,
    out: &'a mut Layer<N>,
    run: &'a mut Run,
}

impl<const N: usize> Row<'_, N> {
    fn visit(
        &mut self,
        state: &mut [u8; N],
        pos: usize,
        end: usize,
        mut larger: u8,
    ) -> Result<(), Error> {
        self.run.tick()?;
        let n = self.demand.len();
        if pos == self.bounds.len() {
            let mut key = [0; N];
            key[..n].copy_from_slice(&state[..n]);
            key[n..n + pos - self.skip].copy_from_slice(&state[n + self.skip..n + pos]);
            if self.out.len() >= 50_000 && !self.out.contains_key(&key) {
                return Err(Error::Capacity("tableau layer exceeds 50000 states"));
            }
            *self.out.entry(key).or_default() += self.weight;
            return Ok(());
        }
        let above = state[n + pos];
        let (lo, hi) = self.bounds[pos];
        for x in (usize::from(above)..end).rev() {
            if larger > hi {
                break;
            }
            let free = self.demand[x] - state[x];
            if larger >= lo && free != 0 && (x == 0 || state[x] < state[x - 1]) {
                state[x] += 1;
                state[n + pos] = (x + 1) as u8;
                self.visit(state, pos + 1, x + 1, larger)?;
                state[x] -= 1;
            }
            larger += free;
        }
        state[n + pos] = above;
        Ok(())
    }
}

fn count<const N: usize>(
    inner: &[u8],
    outer: &[u8],
    demand: &[u8],
    run: &mut Run,
) -> Result<BigUint, Error> {
    let mut states = Layer::from([([0; N], BigUint::from(1u32))]);
    let mut out = Layer::new();
    let mut below = demand.iter().sum::<u8>();
    let mut bounds = Vec::new();
    for (r, &right) in outer.iter().enumerate() {
        let width = right - inner[r];
        below -= width;
        let next = &outer[r + 1..];
        let skip = usize::from(width.min(right - next.first().copied().unwrap_or(0)));
        bounds.clear();
        for col in (inner[r]..right).rev() {
            // Larger letters fit only below the row. All boxes below at
            // or to the right of this column must receive larger letters.
            let forced = next
                .iter()
                .take_while(|&&w| w > col)
                .map(|&w| w - col)
                .sum();
            bounds.push((forced, below));
        }
        for (mut state, weight) in states.drain() {
            Row {
                demand,
                bounds: &bounds,
                skip,
                weight: &weight,
                out: &mut out,
                run,
            }
            .visit(&mut state, 0, demand.len(), 0)?;
        }
        std::mem::swap(&mut states, &mut out);
    }
    // Grading and the per-letter upper bounds force the final content.
    Ok(states.into_values().sum())
}

pub(super) fn try_solve(
    u: &[usize],
    v: &[usize],
    w: &[usize],
    run: &mut Run,
) -> Result<Option<BigUint>, Error> {
    let Some(k) = descent(w) else { return Ok(None) };
    if descent(u) != Some(k) || descent(v) != Some(k) {
        return Ok(None);
    }
    let shape = |p: &[usize]| {
        (0..k)
            .rev()
            .map(|i| (p[i] - 1 - i) as u8)
            .collect::<Vec<_>>()
    };
    let (mut inner, mut demand, outer) = (shape(u), shape(v), shape(w));
    if inner
        .iter()
        .zip(&demand)
        .zip(&outer)
        .any(|((&a, &b), &c)| a.max(b) > c)
    {
        return Ok(Some(BigUint::default()));
    }
    // By commutativity, fill the smaller skew shape.
    let size = |x: &[u8]| x.iter().map(|&a| usize::from(a)).sum::<usize>();
    if size(&inner) < size(&demand) {
        std::mem::swap(&mut inner, &mut demand)
    }
    while demand.last() == Some(&0) {
        demand.pop();
    }
    if demand.is_empty() {
        return Ok(Some(BigUint::from(u32::from(inner == outer))));
    }
    // At most half the target degree (48 boxes) remains to fill.
    let width = inner
        .iter()
        .zip(&outer)
        .map(|(l, r)| r - l)
        .max()
        .unwrap_or(0);
    let value = if demand.len() + usize::from(width) <= 16 {
        count::<16>(&inner, &outer, &demand, run)?
    } else {
        count::<96>(&inner, &outer, &demand, run)?
    };
    Ok(Some(value))
}

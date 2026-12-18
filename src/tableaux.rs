// Grassmannian triples with a common descent reduce to Littlewood–Richardson
// tableaux. Store each row in reading order (right to left).
use super::{BigUint, Error, Run};
use std::collections::HashMap;

fn descent(p: &[usize]) -> Option<usize> {
    let mut positions = p.windows(2).enumerate().filter(|(_, a)| a[0] > a[1]);
    let (i, _) = positions.next()?;
    positions.next().is_none().then_some(i + 1)
}

type States = HashMap<(Vec<u8>, Vec<u8>), BigUint>;

struct Fill<'a> {
    demand: &'a [u8],
    previous: &'a [u8],
    offset: usize,
    width: usize,
    weight: &'a BigUint,
    out: &'a mut States,
    run: &'a mut Run,
}

impl Fill<'_> {
    fn visit(&mut self, used: &mut [u8], row: &mut Vec<u8>) -> Result<(), Error> {
        self.run.tick()?;
        if row.len() == self.width {
            let key = (used.to_vec(), row.clone());
            if self.out.len() >= 50_000 && !self.out.contains_key(&key) {
                return Err(Error::Capacity("tableau layer exceeds 50000 states"));
            }
            *self.out.entry(key).or_default() += self.weight;
            return Ok(());
        }
        let first = self
            .previous
            .get(self.offset + row.len())
            .map_or(0, |x| usize::from(*x) + 1);
        let last = row.last().map_or(used.len() - 1, |x| usize::from(*x));
        for x in first..=last {
            // Every reading prefix must have weakly decreasing letter counts.
            if used[x] == self.demand[x] || (x > 0 && used[x] == used[x - 1]) {
                continue;
            }
            used[x] += 1;
            row.push(x as u8);
            self.visit(used, row)?;
            row.pop();
            used[x] -= 1;
        }
        Ok(())
    }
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
    let mut states = States::from([((vec![0; demand.len()], Vec::new()), BigUint::from(1u32))]);
    for r in 0..k {
        let offset = if r == 0 {
            0
        } else {
            usize::from(outer[r - 1] - outer[r])
        };
        let width = usize::from(outer[r] - inner[r]);
        let mut out = States::new();
        let mut row = Vec::with_capacity(width);
        for ((mut used, previous), weight) in states {
            Fill {
                demand: &demand,
                previous: &previous,
                offset,
                width,
                weight: &weight,
                out: &mut out,
                run,
            }
            .visit(&mut used, &mut row)?;
        }
        states = out;
    }
    // Grading and the per-letter upper bounds force the final content.
    Ok(Some(states.into_values().sum()))
}

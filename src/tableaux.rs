// Grassmannian triples with a common descent reduce to Littlewood–Richardson
// tableaux. Store each row in reading order (right to left).
use super::{BigUint, Error, Run};
use std::collections::HashMap;

fn descent(p: &[usize]) -> Option<usize> {
    let mut positions = p.windows(2).enumerate().filter(|(_, a)| a[0] > a[1]);
    let (i, _) = positions.next()?;
    positions.next().is_none().then_some(i + 1)
}

// At most 28 letters per node and 16,384 nodes. Even the bound on
// successful leaves fits in a 32-bit usize. Larger counts use BigUint.
const SMALL: usize = 28;
const PROBE: usize = 16_384;

#[derive(Clone, Copy, Default)]
struct Cell {
    above: u8,
    start: bool,
    lower: u8,
    upper: u8,
}

struct Search<'a> {
    demand: &'a [u8],
    // Required counts just before the last row, padded with zeroes.
    floor: [u8; SMALL],
    cells: [Cell; SMALL],
    // Zero is the sentinel for a missing box. Actual letters start at one.
    letters: [u8; SMALL + 1],
    used: [u8; SMALL],
    remaining: usize,
}

impl Search<'_> {
    fn visit(&mut self, at: usize, end: usize, larger: u8, missing: usize) -> Option<usize> {
        self.remaining = self.remaining.checked_sub(1)?;
        let cell = self.cells[at];
        let first = usize::from(self.letters[usize::from(cell.above)]);
        let (end, mut larger) = if cell.start {
            (self.demand.len(), 0)
        } else {
            (end, larger)
        };
        let mut total = 0;
        for x in (first..end).rev() {
            if larger > cell.upper {
                break;
            }
            let free = self.demand[x] - self.used[x];
            if larger >= cell.lower && free != 0 && (x == 0 || self.used[x] < self.used[x - 1]) {
                let need = missing - usize::from(self.used[x] < self.floor[x]);
                // At most one deficit can be filled per remaining cell.
                if need <= at {
                    if at == 0 {
                        total += 1;
                    } else {
                        self.letters[at + 1] = (x + 1) as u8;
                        self.used[x] += 1;
                        total += self.visit(at - 1, x + 1, larger, need)?;
                        self.used[x] -= 1;
                    }
                }
            }
            larger += free;
        }
        Some(total)
    }
}

fn enumerate(
    inner: &[u8],
    outer: &[u8],
    demand: &[u8],
    boxes: usize,
    last: usize,
    run: &mut Run,
) -> Result<Option<BigUint>, Error> {
    let budget = PROBE.min(run.limit - run.report.work);
    let mut search = Search {
        demand,
        floor: [0; SMALL],
        cells: [Cell::default(); SMALL],
        letters: [0; SMALL + 1],
        used: [0; SMALL],
        remaining: budget,
    };
    search.floor[..demand.len() - 1].copy_from_slice(&demand[1..]);
    let final_width = usize::from(outer[last] - inner[last]);
    // Number the searched cells backwards. An overlapping cell in
    // the preceding row is exactly right - inner[r-1] steps earlier.
    let mut left = boxes;
    for (r, &right) in outer[..last].iter().enumerate() {
        let width = usize::from(right - inner[r]);
        let upper = (left - width) as u8;
        for col in (inner[r]..right).rev() {
            let above = if r > 0 && col >= inner[r - 1] {
                left - final_width + usize::from(right - inner[r - 1])
            } else {
                0
            };
            left -= 1;
            search.cells[left - final_width] = Cell {
                above: above as u8,
                start: col + 1 == right,
                lower: forced_larger(&outer[r + 1..], col),
                upper,
            };
        }
    }
    let missing = boxes - usize::from(demand[0]);
    let result = search.visit(boxes - final_width - 1, 0, 0, missing);
    run.report.work += budget - search.remaining;
    if result.is_none() && run.report.work == run.limit {
        return Err(Error::WorkLimit);
    }
    Ok(result.map(BigUint::from))
}

fn forced_larger(next: &[u8], col: u8) -> u8 {
    next.iter()
        .take_while(|&&w| w > col)
        .map(|&w| w - col)
        .sum()
}

// Each key stores the content used so far followed by the part of this
// row directly above the next one. In the row, zero means no box above,
// and a positive byte gives the minimum allowed letter below.
type Layer<const N: usize> = HashMap<[u8; N], BigUint>;

struct Row<'a, const N: usize> {
    demand: &'a [u8],
    // Lower and upper bounds on the number of remaining larger letters.
    bounds: &'a [(u8, u8)],
    floor: &'a [u8],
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
        missing: usize,
    ) -> Result<(), Error> {
        self.run.tick()?;
        let n = self.demand.len();
        if missing > self.bounds.len() - pos {
            return Ok(());
        }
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
            let required = state[x] < self.floor[x];
            if larger >= lo && free != 0 && (x == 0 || state[x] < state[x - 1]) {
                state[x] += 1;
                state[n + pos] = (x + 1) as u8;
                self.visit(
                    state,
                    pos + 1,
                    x + 1,
                    larger,
                    missing - usize::from(required),
                )?;
                state[x] -= 1;
            }
            // A smaller choice would rule out all further copies of x.
            if required {
                break;
            }
            larger += free;
        }
        state[n + pos] = above;
        Ok(())
    }
}

fn compressed<const N: usize>(
    inner: &[u8],
    outer: &[u8],
    demand: &[u8],
    last: usize,
    run: &mut Run,
) -> Result<BigUint, Error> {
    let mut states = Layer::from([([0; N], BigUint::from(1u32))]);
    let mut out = Layer::new();
    let mut below = demand.iter().sum::<u8>();
    let mut bounds = Vec::new();
    let mut rows = outer.iter().zip(inner).filter(|(a, b)| *a != *b).count();
    for (r, &right) in outer[..last].iter().enumerate() {
        let width = right - inner[r];
        if width != 0 {
            rows -= 1;
        }
        // Each row can shift the required counts by one letter at most.
        let mut floor = [0u8; N];
        if rows < demand.len() {
            floor[..demand.len() - rows].copy_from_slice(&demand[rows..]);
        }
        below -= width;
        let next = &outer[r + 1..];
        let skip = usize::from(width.min(right - next.first().copied().unwrap_or(0)));
        bounds.clear();
        for col in (inner[r]..right).rev() {
            // Larger letters fit only below the row. All boxes below at
            // or to the right of this column must receive larger letters.
            bounds.push((forced_larger(next, col), below));
        }
        for (mut state, weight) in states.drain() {
            let missing = state
                .iter()
                .zip(&floor)
                .map(|(&s, &f)| usize::from(f.saturating_sub(s)))
                .sum();
            Row {
                demand,
                floor: &floor,
                bounds: &bounds,
                skip,
                weight: &weight,
                out: &mut out,
                run,
            }
            .visit(&mut state, 0, demand.len(), 0, missing)?;
        }
        std::mem::swap(&mut states, &mut out);
    }
    // The remaining letters uniquely fill the last row in sorted order.
    // The floor enforces its lattice condition, and forced_larger already
    // checked each column against the preceding row.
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
    let mut shapes = [[0u8; 128]; 3];
    let [left, right, target] = &mut shapes;
    // For a single descent, the shape area equals the inversion count.
    let (mut a, mut b, mut c) = (0usize, 0usize, 0usize);
    for i in 0..k {
        let j = k - 1 - i;
        let (l, r, t) = (u[i] - i - 1, v[i] - i - 1, w[i] - i - 1);
        a += l;
        b += r;
        c += t;
        left[j] = l as u8;
        right[j] = r as u8;
        target[j] = t as u8;
    }
    if a + b != c {
        return Ok(Some(BigUint::default()));
    }
    if left[..k]
        .iter()
        .zip(&right[..k])
        .zip(&target[..k])
        .any(|((&l, &r), &t)| l.max(r) > t)
    {
        return Ok(Some(BigUint::default()));
    }
    if let Some(value) = super::tournament::try_auto(&left[..k], &right[..k], &target[..k], c, run)?
    {
        return Ok(Some(value));
    }
    if c > 96 {
        return Ok(None);
    }
    let (inner, demand) = if a < b {
        (&right[..k], &left[..k])
    } else {
        (&left[..k], &right[..k])
    };
    let outer = &target[..k];
    let demand = &demand[..=demand.iter().rposition(|&x| x != 0).unwrap()];
    let boxes = a.min(b);
    // Nonidentity inputs and grading guarantee a nonempty skew shape.
    let last = outer.iter().zip(inner).rposition(|(a, b)| a != b).unwrap();
    if usize::from(outer[last] - inner[last]) == boxes {
        run.tick()?;
        return Ok(Some(BigUint::from(u32::from(demand.len() == 1))));
    }
    // Charge the probe even if we abandon it and restart with merged states.
    if boxes <= SMALL
        && let Some(value) = enumerate(inner, outer, demand, boxes, last, run)?
    {
        return Ok(Some(value));
    }
    // At most half the target degree (48 boxes) remains to fill.
    let width = inner
        .iter()
        .zip(outer)
        .map(|(l, r)| r - l)
        .max()
        .unwrap_or(0);
    let value = if demand.len() + usize::from(width) <= 16 {
        compressed::<16>(inner, outer, demand, last, run)?
    } else {
        compressed::<96>(inner, outer, demand, last, run)?
    };
    Ok(Some(value))
}

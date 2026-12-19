// Alternant extraction for a Schur product with one (possibly stretched)
// staircase. See docs/TOURNAMENTS.md for the identities and size bounds.
use super::{BigUint, Error, Kernel, Run};
use num_bigint::BigInt;
use std::collections::HashMap;

const MAX: usize = 16;
const CAP: usize = 200_000;
type Scores = [u8; MAX];
type Layer = HashMap<(u16, Scores), i64>;

/// An exact staircase coefficient and the sizes of the compressed computation.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TournamentReport {
    /// Littlewood–Richardson coefficient.
    pub value: BigUint,
    /// Nonzero signed score groups surviving the determinant sum.
    pub groups: usize,
    /// Distinct score subproblems saved for reuse.
    pub states: usize,
    /// Search operations charged to this call.
    pub work: usize,
}

impl Kernel {
    /// Coefficient of `s_target` in `s_lambda * s_(scale * staircase)`.
    ///
    /// Give equally padded, weakly decreasing partitions. Their common length
    /// n specifies the staircase (n-1, ..., 0). Requires 1..=16 rows, a positive
    /// scale and scale * (n-1) <= 255. Uses this kernel's work limit and always
    /// selects tournament counting, independently of the permutation method.
    ///
    /// ```
    /// use schubert_kernels::prelude::*;
    /// let r = Kernel::new().staircase(&[4,3,2,1,0], &[6,5,4,3,2], 1)?;
    /// assert_eq!(r.value, 16u32.into());
    /// assert_eq!(r.groups, 2);
    /// # Ok::<(), Error>(())
    /// ```
    pub fn staircase(
        &self,
        lambda: &[usize],
        target: &[usize],
        scale: usize,
    ) -> Result<TournamentReport, Error> {
        let n = lambda.len();
        if n == 0 || n != target.len() || scale == 0 {
            return Err(Error::InvalidPartition(
                "use equally padded nonempty partitions and a positive scale",
            ));
        }
        if n > MAX || scale.saturating_mul(n - 1) > 255 {
            return Err(Error::Capacity(
                "staircase exceeds 16 rows or 255 points per player",
            ));
        }
        if !lambda.is_sorted_by(|x, y| x >= y) || !target.is_sorted_by(|x, y| x >= y) {
            return Err(Error::InvalidPartition(
                "partitions must be weakly decreasing",
            ));
        }
        if lambda.iter().zip(target).any(|(l, t)| l > t)
            || target.iter().map(|&x| x as u128).sum::<u128>()
                != lambda.iter().map(|&x| x as u128).sum::<u128>()
                    + (scale * (n - 1) * n / 2) as u128
        {
            return Ok(TournamentReport::default());
        }
        if n == 1 {
            return Ok(TournamentReport {
                value: 1u32.into(),
                groups: 1,
                ..Default::default()
            });
        }
        let mut run = Run {
            limit: self.limit,
            report: Default::default(),
        };
        evaluate(lambda, target, scale, &mut run)
    }
}

// Every j players account for exactly r * choose(j,2) internal points.
// Apply the same inequality to points conceded. It suffices to check
// the smallest scores and the largest scores of the assigned subset.
fn possible(sorted: &[u8], max: usize, r: usize) -> bool {
    let (mut low, mut high) = (0, 0);
    for (i, (&a, &b)) in sorted.iter().zip(sorted.iter().rev()).enumerate() {
        low += a as usize;
        high += max - b as usize;
        if low.min(high) < r * i * (i + 1) / 2 {
            return false;
        }
    }
    true
}

fn layers(lambda: &[usize], target: &[usize], r: usize, run: &mut Run) -> Result<Layer, Error> {
    let n = lambda.len();
    let max = r * (n - 1);
    let mut layer = Layer::from([((0, [0; MAX]), 1)]);
    let mut next = Layer::new();
    for i in 0..n {
        let mut allowed = 0u16;
        let mut points = [0; MAX];
        // Compute the score supplied by each possible determinant column.
        for (j, &l) in lambda.iter().enumerate() {
            let s = target[i] as i128 - l as i128 + j as i128 - i as i128;
            if (0..=max as i128).contains(&s) {
                allowed |= 1 << j;
                points[j] = s as u8;
            }
        }
        for ((mask, scores), weight) in layer.drain() {
            if weight == 0 {
                continue;
            }
            let mut options = allowed & !mask;
            while options != 0 {
                run.tick()?;
                let j = options.trailing_zeros() as usize;
                options &= options - 1;
                let used = mask | (1 << j);
                // Later target exponents only decrease. If the next one
                // cannot accommodate the largest unused exponent, stop.
                let k = used.trailing_ones() as usize;
                if i + 1 < n
                    && lambda[k] as u128 + (i + 1) as u128 > target[i + 1] as u128 + k as u128
                {
                    continue;
                }
                let mut key = scores;
                let pos = key[..i].partition_point(|&x| x < points[j]);
                key.copy_within(pos..i, pos + 1);
                key[pos] = points[j];
                if !possible(&key[..=i], max, r) {
                    continue;
                }
                // j was unused, hence shifting by j counts earlier columns
                // strictly greater than j. All signed partial sums fit 16!.
                let odd = (mask >> j).count_ones() & 1 != 0;
                *next.entry((used, key)).or_default() += if odd { -weight } else { weight };
                if next.len() > CAP {
                    return Err(Error::Capacity(
                        "tournament determinant layer exceeds 200000 states",
                    ));
                }
            }
        }
        std::mem::swap(&mut layer, &mut next);
        if layer.is_empty() {
            break;
        }
    }
    layer.retain(|_, v| *v != 0);
    Ok(layer)
}

fn evaluate(
    lambda: &[usize],
    target: &[usize],
    r: usize,
    run: &mut Run,
) -> Result<TournamentReport, Error> {
    let layer = layers(lambda, target, r, run)?;
    let groups = layer.len();
    let mut counter = Counter {
        memo: HashMap::new(),
        r,
        run,
    };
    let mut total = BigInt::default();
    for ((_, scores), weight) in layer {
        total += BigInt::from(counter.count(scores, lambda.len())?) * weight;
    }
    Ok(TournamentReport {
        value: total.to_biguint().ok_or(Error::NegativeResult)?,
        groups,
        states: counter.memo.len(),
        work: counter.run.report.work,
    })
}

struct Counter<'a> {
    memo: HashMap<(usize, Scores), BigUint>,
    r: usize,
    run: &'a mut Run,
}

impl Counter<'_> {
    fn count(&mut self, mut scores: Scores, n: usize) -> Result<BigUint, Error> {
        self.run.tick()?;
        if n <= 1 {
            return Ok(1u32.into());
        }
        let max = self.r * (n - 1);
        // Complementing every result preserves the number of assignments.
        // Remove whichever extreme has fewer points to distribute.
        if scores[0] as usize > max - scores[n - 1] as usize {
            scores[..n].reverse();
            for s in &mut scores[..n] {
                *s = max as u8 - *s;
            }
        }
        let key = (n, scores);
        if let Some(v) = self.memo.get(&key) {
            return Ok(v.clone());
        }
        if !possible(&scores[..n], max, self.r) {
            return Ok(BigUint::default());
        }
        let mut rest = [0; MAX];
        let value = if self.r == 1 {
            self.ordinary(&scores[..n], 1, scores[0] as usize, &mut rest)?
        } else {
            self.stretched(&scores[..n], 1, scores[0] as usize, &mut rest)?
        };
        if self.memo.len() >= CAP {
            return Err(Error::Capacity(
                "tournament score cache exceeds 200000 states",
            ));
        }
        self.memo.insert(key, value.clone());
        Ok(value)
    }

    // For a block of c identical opponents there are choose(c,w) ways
    // to beat w. Decrementing the others preserves sorted order.
    fn ordinary(
        &mut self,
        s: &[u8],
        i: usize,
        need: usize,
        rest: &mut Scores,
    ) -> Result<BigUint, Error> {
        if i == s.len() {
            return self.count(*rest, i - 1);
        }
        let v = s[i];
        let group = s[i..].iter().take_while(|&&t| t == v).count();
        let end = i + group;
        let mut total = BigUint::default();
        let mut ways = 1u32;
        for wins in 0..=need.min(group) {
            if need - wins <= s.len() - end
                && (wins == group || v > 0)
                && (wins == 0 || (v as usize) < s.len() - 1)
            {
                let split = end - 1 - wins;
                rest[i - 1..split].fill(v.saturating_sub(1));
                rest[split..end - 1].fill(v);
                total += self.ordinary(s, end, need - wins, rest)? * ways;
            }
            ways = ways * (group - wins) as u32 / (wins + 1) as u32;
        }
        Ok(total)
    }

    // In a stretched staircase each pair divides r points. Each split
    // occurs once. Sorting is needed only after all opponents are processed.
    fn stretched(
        &mut self,
        s: &[u8],
        i: usize,
        need: usize,
        rest: &mut Scores,
    ) -> Result<BigUint, Error> {
        if i == s.len() {
            let mut key = *rest;
            key[..i - 1].sort_unstable();
            return self.count(key, i - 1);
        }
        let value = s[i] as usize;
        let low = self
            .r
            .saturating_sub(value)
            .max(need.saturating_sub(self.r * (s.len() - i - 1)));
        let high = need.min(self.r).min(self.r * (s.len() - 1) - value);
        let mut total = BigUint::default();
        for take in low..=high {
            self.run.tick()?;
            rest[i - 1] = (value + take - self.r) as u8;
            total += self.stretched(s, i + 1, need - take, rest)?;
        }
        Ok(total)
    }
}

// After grading and containment checks, use the faster small tableaux
// below eight rows. Above degree 96, tableaux cannot take the query.
pub(super) fn try_auto(
    left: &[u8],
    right: &[u8],
    target: &[u8],
    degree: usize,
    run: &mut Run,
) -> Result<Option<BigUint>, Error> {
    let n = left.len();
    if !(2..=MAX).contains(&n) {
        return Ok(None);
    }
    let scale = |shape: &[u8]| {
        let r = usize::from(shape[n - 2]);
        (r > 0
            && shape
                .iter()
                .rev()
                .enumerate()
                .all(|(i, &x)| usize::from(x) == r * i))
        .then_some(r)
    };
    let (other, r) = match (scale(left), scale(right)) {
        (Some(1), Some(1)) if n >= 8 => (left, 1),
        (Some(r), _) if degree > 96 => (right, r),
        (_, Some(r)) if degree > 96 => (left, r),
        _ => return Ok(None),
    };
    let lambda: Vec<_> = other.iter().copied().map(usize::from).collect();
    let nu: Vec<_> = target.iter().copied().map(usize::from).collect();
    Ok(Some(evaluate(&lambda, &nu, r, run)?.value))
}

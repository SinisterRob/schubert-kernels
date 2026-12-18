// A factor is a minor of a triangular matrix. Rows encode 2*endpoint + tag.
// Labels are eligible when label <= endpoint. The right side uses reversed endpoints.
use super::{BigUint, Error, Run};
use std::collections::{BTreeMap, HashMap, HashSet};

// A connected component of degree <= 32 has at most 33 letters.
// Tagged endpoints therefore fit comfortably in 128 bits.
#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Factor {
    rows: u128,
    labels: u128,
}
pub(crate) type Product = Vec<Factor>;

fn bits(mut mask: u128) -> impl Iterator<Item = u16> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let x = mask.trailing_zeros() as u16;
        mask &= mask - 1;
        Some(x)
    })
}

pub(crate) fn mask(values: impl IntoIterator<Item = u16>) -> u128 {
    values.into_iter().fold(0, |s, x| s | (1u128 << x))
}

pub(crate) fn split(mut rows: u128, mut labels: u128, out: &mut Product) -> bool {
    debug_assert_eq!(rows.count_ones(), labels.count_ones());
    let mut block = Factor::default();
    while rows != 0 {
        let endpoint = rows.trailing_zeros() / 2;
        if endpoint < labels.trailing_zeros() {
            return false;
        }
        block.rows |= rows & rows.wrapping_neg();
        block.labels |= labels & labels.wrapping_neg();
        rows &= rows - 1;
        labels &= labels - 1;
        if endpoint < labels.trailing_zeros() {
            out.push(block);
            block = Factor::default();
        }
    }
    true
}

pub(crate) fn intern(
    items: &mut Vec<Product>,
    ids: &mut HashMap<Product, usize>,
    p: Product,
) -> Result<usize, Error> {
    if let Some(&id) = ids.get(&p) {
        return Ok(id);
    }
    if items.len() >= 4096 {
        return Err(Error::Capacity(
            "more than 4096 distinct determinant products",
        ));
    }
    let id = items.len();
    ids.insert(p.clone(), id);
    items.push(p);
    Ok(id)
}

pub(crate) struct Basis {
    pivots: Vec<BigUint>,
    size: usize,
}

impl Basis {
    pub(crate) fn new(width: usize) -> Self {
        Self {
            pivots: vec![BigUint::default(); width],
            size: 0,
        }
    }
    pub(crate) fn insert(&mut self, mut x: BigUint) {
        while let Some(i) = x.trailing_zeros() {
            let pivot = &mut self.pivots[i as usize];
            if pivot.bits() == 0 {
                *pivot = x;
                self.size += 1;
                return;
            }
            x ^= &*pivot;
        }
    }
    pub(crate) fn len(&self) -> usize {
        self.size
    }
    pub(crate) fn vectors(&self) -> impl Iterator<Item = &BigUint> {
        self.pivots.iter().filter(|x| x.bits() > 0)
    }
    fn complete(&self) -> bool {
        self.size == self.pivots.len()
    }
}

fn distinct_leaders(products: &[Product]) -> bool {
    let mut seen = HashSet::with_capacity(products.len());
    products.iter().all(|p| {
        let mut diagonal: Vec<_> = p
            .iter()
            .flat_map(|f| bits(f.rows).zip(bits(f.labels)))
            .collect();
        diagonal.sort_unstable();
        seen.insert(diagonal)
    })
}

// A shared nonzero polynomial is cancellable over the polynomial ring.
fn remove_common(products: &mut [Product]) {
    let first = products[0].clone();
    for f in first {
        if products.iter().all(|p| p.binary_search(&f).is_ok()) {
            for p in products.iter_mut() {
                p.remove(p.binary_search(&f).unwrap());
            }
        }
    }
}

#[derive(Default)]
struct Layer {
    remaining: Vec<Product>,
    ids: HashMap<Product, usize>,
    // One linear map per monomial in just the current variable group.
    maps: BTreeMap<Vec<u16>, Vec<(usize, usize)>>,
    edges: usize,
}

impl Layer {
    fn peel(
        &mut self,
        column: usize,
        p: &[Factor],
        row: u16,
        residue: &mut Product,
        labels: &mut Vec<u16>,
        run: &mut Run,
    ) -> Result<(), Error> {
        run.tick()?;
        let Some((f, rest)) = p.split_first() else {
            if self.edges >= 100_000 {
                return Err(Error::Capacity(
                    "polynomial transition layer exceeds 100000 edges",
                ));
            }
            self.edges += 1;
            let mut r = residue.clone();
            r.sort_unstable();
            let id = intern(&mut self.remaining, &mut self.ids, r)?;
            let mut symbol = labels.clone();
            symbol.sort_unstable();
            self.maps.entry(symbol).or_default().push((column, id));
            return Ok(());
        };
        let saved = residue.len();
        if f.rows & (1u128 << row) != 0 {
            let rows = f.rows ^ (1u128 << row);
            for a in bits(f.labels) {
                if a > row / 2 {
                    break;
                }
                if split(rows, f.labels ^ (1u128 << a), residue) {
                    labels.push(a);
                    self.peel(column, rest, row, residue, labels, run)?;
                    labels.pop();
                }
                residue.truncate(saved);
            }
        } else {
            residue.push(*f);
            self.peel(column, rest, row, residue, labels, run)?;
            residue.pop();
        }
        Ok(())
    }
}

// None denotes the entire coordinate space. Otherwise these bit vectors
// span all coefficient vectors across the supplied product coordinates.
pub(crate) fn coefficients(
    mut products: Vec<Product>,
    run: &mut Run,
) -> Result<Option<Basis>, Error> {
    let n = products.len();
    if n <= 1 || distinct_leaders(&products) {
        return Ok(None);
    }
    remove_common(&mut products);
    // Every product has the same row multiset, including after peeling.
    // Remove the least branching row first.
    let mut costs = BTreeMap::new();
    for f in &products[0] {
        for r in bits(f.rows) {
            let count = (f.labels & ((1u128 << (r / 2 + 1)) - 1)).count_ones() as usize;
            let c = costs.entry(r).or_insert(1usize);
            *c = c.saturating_mul(count);
        }
    }
    let row = *costs
        .iter()
        .min_by_key(|&(_, c)| *c)
        .expect("distinct nonconstant products")
        .0;
    let mut layer = Layer::default();
    for (j, p) in products.iter().enumerate() {
        layer.peel(j, p, row, &mut Vec::new(), &mut Vec::new(), run)?;
    }
    let Layer {
        remaining,
        maps,
        ids,
        ..
    } = layer;
    drop(ids);
    drop(products);
    let suffix = coefficients(remaining, run)?;
    let mut space = Basis::new(n);
    for map in maps.into_values() {
        if let Some(ref subspace) = suffix {
            for suffix_vector in subspace.vectors() {
                run.tick()?;
                let mut x = BigUint::default();
                for &(j, k) in &map {
                    if suffix_vector.bit(k as u64) {
                        x.set_bit(j as u64, !x.bit(j as u64));
                    }
                }
                space.insert(x);
                if space.complete() {
                    return Ok(None);
                }
            }
        } else {
            let mut columns = BTreeMap::<usize, BigUint>::new();
            for (j, k) in map {
                let v = columns.entry(k).or_default();
                v.set_bit(j as u64, !v.bit(j as u64));
            }
            for x in columns.into_values() {
                space.insert(x);
            }
            if space.complete() {
                return Ok(None);
            }
        }
    }
    Ok(Some(space))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_large_common_minor_before_reducing_a_three_term_relation() {
        // Every entry of the common 24-by-24 minor is allowed. Expanding
        // that factor alone would enumerate 24! determinant permutations.
        let common = Factor {
            rows: mask((25..49).map(|i| 2 * i)),
            labels: mask(1..=24),
        };
        let det = Factor {
            rows: mask([6, 8]),
            labels: mask([1, 2]),
        };
        let single = |row, label| Factor {
            rows: mask([row]),
            labels: mask([label]),
        };
        let products = vec![
            vec![det, common],
            vec![single(6, 1), single(8, 2), common],
            vec![single(6, 2), single(8, 1), common],
        ];
        let mut run = Run {
            limit: 100,
            report: Default::default(),
        };
        let s = coefficients(products, &mut run).unwrap().unwrap();
        assert_eq!(s.len(), 2);
        assert!(s.vectors().all(|bits| bits.count_ones() == 2));
    }
}

// Lam's binary placement pairing, factored through intermediate diagrams.
use super::{
    BigUint, Error, Run,
    span::{self, Basis, Product},
};
use std::collections::{BTreeMap, HashMap};

type Group = (u16, Vec<u16>);
struct Diagram {
    groups: Vec<Group>,  // tagged source column, sorted first endpoints
    targets: Vec<Group>, // target row, sorted second endpoints
    n: u16,
}

fn boxes(p: &[usize]) -> impl Iterator<Item = (u16, u16)> + '_ {
    p.iter().enumerate().flat_map(move |(i, x)| {
        (i + 1..p.len())
            .filter(move |&j| p[j] < *x)
            .map(move |j| (i as u16 + 1, j as u16 + 1))
    })
}
impl Diagram {
    fn new(u: &[usize], v: &[usize], w: &[usize]) -> Self {
        let mut src = BTreeMap::<u16, Vec<u16>>::new();
        let mut dst = BTreeMap::<u16, Vec<u16>>::new();
        for (h, p) in [(0, u), (1, v)] {
            for (i, j) in boxes(p) {
                src.entry(2 * j + h).or_default().push(i);
            }
        }
        for (a, b) in boxes(w) {
            dst.entry(a).or_default().push(b);
        }
        let mut groups = src.into_iter().collect::<Vec<_>>();
        groups.sort_unstable_by_key(|(tag, rows)| {
            (
                *rows.last().unwrap(),
                std::cmp::Reverse(rows.len()),
                std::cmp::Reverse(*tag),
            )
        });
        Self {
            groups,
            targets: dst.into_iter().collect(),
            n: w.len() as u16,
        }
    }
    fn estimate(&self) -> u128 {
        self.groups.iter().fold(1u128, |prod, (_, is)| {
            let m = self
                .targets
                .partition_point(|(a, _)| a <= is.last().unwrap());
            let ways = (0..is.len()).fold(1u128, |x, i| {
                x * m.saturating_sub(i) as u128 / (i + 1) as u128
            });
            prod.saturating_mul(ways)
        })
    }
}

#[derive(Default)]
struct Products {
    ids: HashMap<Product, usize>,
    list: Vec<Product>,
}
impl Products {
    fn id(&mut self, mut p: Product) -> Result<usize, Error> {
        p.sort_unstable();
        span::intern(&mut self.list, &mut self.ids, p)
    }
}
struct Cut<'a> {
    diagram: Diagram,
    incoming: Vec<Vec<u16>>,
    factors: Product,
    left: Products,
    right: Products,
    rows: Vec<BigUint>,
    run: &'a mut Run,
}

impl Cut<'_> {
    fn emit(&mut self) -> Result<(), Error> {
        self.run.report.diagrams += 1;
        if self.run.report.diagrams > 4096 {
            return Err(Error::Capacity("more than 4096 intermediate diagrams"));
        }
        let mut y = Vec::new();
        let m = self.diagram.n + 1;
        for (r, (_, bs)) in self.diagram.targets.iter().enumerate() {
            // Reverse both endpoint orders to use the same triangular test on both sides.
            let indices = self.incoming[r]
                .iter()
                .rev()
                .map(|j| 2 * m + 1 - j)
                .collect::<Vec<_>>();
            let labels = bs.iter().rev().map(|b| m - b).collect::<Vec<_>>();
            if !span::split(&indices, &labels, &mut y) {
                return Ok(());
            }
        }
        let i = self.left.id(self.factors.clone())?;
        let j = self.right.id(y)? as u64;
        if i == self.rows.len() {
            self.rows.push(BigUint::default());
        }
        let row = &mut self.rows[i];
        row.set_bit(j, !row.bit(j));
        Ok(())
    }

    fn visit(&mut self, k: usize) -> Result<(), Error> {
        self.run.tick()?;
        if k == self.diagram.groups.len() {
            return self.emit();
        }
        self.choose(k, 0, &mut Vec::new())
    }

    fn choose(&mut self, k: usize, start: usize, chosen: &mut Vec<u16>) -> Result<(), Error> {
        let (tag, indices) = &self.diagram.groups[k];
        let tag = *tag;
        let need = indices.len() - chosen.len();
        let left = self.diagram.groups.len() - k;
        if need == 0 {
            if (start..self.incoming.len())
                .any(|r| self.diagram.targets[r].1.len() - self.incoming[r].len() >= left)
            {
                return Ok(());
            }
            let rows = indices.iter().map(|i| 2 * i + tag % 2).collect::<Vec<_>>();
            let saved = self.factors.len();
            if span::split(&rows, chosen, &mut self.factors) {
                self.visit(k + 1)?;
            }
            self.factors.truncate(saved);
            return Ok(());
        }
        let bound = indices[chosen.len()];
        for r in start..self.incoming.len() {
            if self.incoming.len() - r < need {
                break;
            }
            let (a, bs) = &self.diagram.targets[r];
            let a = *a;
            if a > bound {
                break;
            }
            let incoming = &mut self.incoming[r];
            let demand = bs.len() - incoming.len();
            if demand == 0 {
                continue;
            }
            if demand > left {
                break;
            }
            self.run.tick()?;
            let idx = incoming.partition_point(|&z| z < tag);
            incoming.insert(idx, tag);
            if incoming
                .iter()
                .rev()
                .zip(bs.iter().rev())
                .all(|(j, b)| j / 2 <= *b)
            {
                chosen.push(a);
                self.choose(k, r + 1, chosen)?;
                chosen.pop();
            }
            self.incoming[r].remove(idx);
            if demand == left {
                break;
            }
        }
        Ok(())
    }
    fn finish(self) -> Result<BigUint, Error> {
        let Self {
            left,
            right,
            rows,
            run,
            ..
        } = self;
        let (n, m) = (left.list.len(), right.list.len());
        let x = span::coefficients(left.list, run)?;
        let y = span::coefficients(right.list, run)?;
        let mut mid = Basis::new(m);
        if let Some(x) = x {
            run.report.dependencies += n - x.len();
            for vector in x.vectors() {
                let mut row = BigUint::default();
                for (k, r) in rows.iter().enumerate() {
                    if vector.bit(k as u64) {
                        row ^= r;
                    }
                }
                mid.insert(row);
            }
        } else {
            for r in rows {
                mid.insert(r);
            }
        }
        let Some(y) = y else {
            return Ok(mid.len().into());
        };
        run.report.dependencies += m - y.len();
        let mut result = Basis::new(y.len());
        for a in mid.vectors() {
            let mut row = BigUint::default();
            for (j, b) in y.vectors().enumerate() {
                run.tick()?;
                if (a & b).count_ones() % 2 == 1 {
                    row.set_bit(j as u64, true);
                }
            }
            result.insert(row);
        }
        Ok(result.len().into())
    }
}

pub(super) fn rank(
    u: &[usize],
    v: &[usize],
    w: &[usize],
    degree: usize,
    run: &mut Run,
) -> Result<BigUint, Error> {
    if degree > 32 {
        return Err(Error::Capacity("placement component degree exceeds 32"));
    }
    let reflect = |p: &[usize]| p.iter().rev().map(|x| p.len() + 1 - x).collect::<Vec<_>>();
    let forward = Diagram::new(u, v, w);
    let mirror = Diagram::new(&reflect(u), &reflect(v), &reflect(w));
    let diagram = if mirror.estimate() < forward.estimate() {
        mirror
    } else {
        forward
    };
    let mut search = Cut {
        incoming: vec![Vec::new(); diagram.targets.len()],
        diagram,
        factors: Vec::new(),
        left: Products::default(),
        right: Products::default(),
        rows: Vec::new(),
        run,
    };
    search.visit(0)?;
    search.finish()
}

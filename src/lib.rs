//! Exact ordinary type A Schubert structure constants.
//!
//! Permutations use one-based, one-line notation. All three must have the same size.
//!
//! ```
//! use schubert_kernels::prelude::*;
//! let u = [1, 3, 2, 5, 6, 4];
//! let w = [2, 4, 3, 5, 6, 1];
//! assert_eq!(coefficient(&u, &u, &w)?, 2u32.into());
//! # Ok::<(), Error>(())
//! ```
#![forbid(unsafe_code)]

mod family;
mod placement;
mod recurrence;
mod span;
mod tableaux;
mod tournament;
pub use tournament::TournamentReport;

pub use num_bigint::BigUint;
use std::{collections::HashMap, fmt};

/// Common imports for coefficient queries.
pub mod prelude {
    pub use crate::{
        BigUint, Error, Kernel, Method, Report, TournamentReport, Triple, coefficient,
    };
}

/// A calculation never returns an estimate on failure.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// All inputs must have the same positive size.
    SizeMismatch,
    /// The partition entries or staircase scale are invalid.
    InvalidPartition(&'static str),
    /// A repeated, zero or out-of-range value, with its input name and one-based position.
    InvalidEntry(&'static str, usize, usize),
    /// The selected method has reached its work allowance.
    WorkLimit,
    /// A shape or storage bound was exceeded.
    Capacity(&'static str),
    /// A negative result would violate the ordinary coefficient identity.
    NegativeResult,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SizeMismatch => write!(f, "expected three nonempty permutations of equal size"),
            Self::InvalidPartition(reason) => f.write_str(reason),
            Self::InvalidEntry(p, i, x) => {
                write!(f, "invalid or repeated value {x} at position {i} in {p}")
            }
            Self::WorkLimit => write!(f, "work limit exhausted before the coefficient was known"),
            Self::Capacity(reason) => f.write_str(reason),
            Self::NegativeResult => f.write_str("unexpected negative coefficient"),
        }
    }
}
impl std::error::Error for Error {}

/// How to evaluate a connected component.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum Method {
    /// Use recognized families, tournaments and tableaux before divided differences.
    #[default]
    Auto,
    /// Use the divided-difference recurrence even on a recognized family.
    Recurrence,
    /// Compute binary placement rank without using the recurrence.
    Placement,
}

/// An exact result and operations performed in this query.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Report {
    /// Ordinary coefficient, in arbitrary precision.
    pub value: BigUint,
    /// Number of nontrivial target components visited.
    pub blocks: usize,
    /// Number of repeated components answered from a query-local cache.
    pub reused: usize,
    /// Components handled by family, tableau or tournament shortcuts.
    pub shortcuts: usize,
    /// Work charged against the configured limit.
    pub work: usize,
    /// Total intermediate diagrams emitted by placement searches.
    pub diagrams: usize,
    /// Dependent product coordinates removed by exact polynomial reduction.
    pub dependencies: usize,
}

/// Borrowed one-line permutations in the order (left, right, target).
pub type Triple<'a> = (&'a [usize], &'a [usize], &'a [usize]);

/// Immutable solver settings. Every call owns its temporary storage.
#[derive(Debug, Clone, Copy)]
pub struct Kernel {
    method: Method,
    limit: usize,
}

impl Default for Kernel {
    fn default() -> Self {
        Self::new()
    }
}

struct Run {
    limit: usize,
    report: Report,
}

impl Run {
    fn tick(&mut self) -> Result<(), Error> {
        if self.report.work >= self.limit {
            return Err(Error::WorkLimit);
        }
        self.report.work += 1;
        Ok(())
    }
}

impl Kernel {
    /// Automatic method with a two-million-unit work budget per query.
    pub const fn new() -> Self {
        Self {
            method: Method::Auto,
            limit: 2_000_000,
        }
    }
    /// Select the algorithm.
    #[must_use]
    pub const fn method(mut self, m: Method) -> Self {
        self.method = m;
        self
    }
    /// Bound the number of search steps. Validation and trivial cases are uncharged.
    #[must_use]
    pub const fn work_limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    /// Evaluate an ordered batch. Equal queries and exchanged factors reuse
    /// a result. Each distinct triple receives a fresh work budget.
    ///
    /// ```
    /// use schubert_kernels::prelude::*;
    /// let u = [1,3,2,5,6,4];
    /// let w = [2,4,3,5,6,1];
    /// let values = Kernel::new().batch(&[(&u,&u,&w), (&u,&u,&u)])?;
    /// assert_eq!(values, vec![BigUint::from(2u32), BigUint::from(0u32)]);
    /// # Ok::<(), Error>(())
    /// ```
    pub fn batch(&self, queries: &[Triple<'_>]) -> Result<Vec<BigUint>, Error> {
        let mut cache = HashMap::new();
        let mut values: Vec<BigUint> = Vec::with_capacity(queries.len());
        for &(u, v, w) in queries {
            let key = if u <= v { (u, v, w) } else { (v, u, w) };
            let idx = *cache.entry(key).or_insert(values.len());
            let x = if idx < values.len() {
                values[idx].clone()
            } else {
                self.solve(u, v, w)?.value
            };
            values.push(x);
        }
        Ok(values)
    }

    /// Evaluate one triple and return diagnostics. Input positions and values start at 1.
    ///
    /// ```
    /// use schubert_kernels::prelude::*;
    /// let u = [2,1,5,4,3,7,6];
    /// let v = [1,3,5,4,2,7,6];
    /// let w = [3,4,6,5,1,7,2];
    /// let result = Kernel::new().method(Method::Placement).solve(&u, &v, &w)?;
    /// assert_eq!(result.value, 3u32.into());
    /// # Ok::<(), Error>(())
    /// ```
    pub fn solve(&self, u: &[usize], v: &[usize], w: &[usize]) -> Result<Report, Error> {
        let n = w.len();
        if n == 0 || u.len() != n || v.len() != n {
            return Err(Error::SizeMismatch);
        }
        let mut local = [false; 129];
        let mut storage;
        let seen = if n <= 128 {
            &mut local[..=n]
        } else {
            storage = vec![false; n + 1];
            &mut storage[..]
        };
        for (name, p) in [("u", u), ("v", v), ("w", w)] {
            seen.fill(false);
            for (pos, &x) in p.iter().enumerate() {
                if x == 0 || x > n || seen[x] {
                    return Err(Error::InvalidEntry(name, pos + 1, x));
                }
                seen[x] = true;
            }
        }
        let mut run = Run {
            limit: self.limit,
            report: Report {
                value: 1u32.into(),
                ..Report::default()
            },
        };
        let mut memo = HashMap::new();
        let (mut start, mut high) = (0, 0);
        for (idx, &letter) in w.iter().enumerate() {
            high = high.max(letter);
            let end = idx + 1;
            if high != end {
                continue;
            }
            if start == 0 && end == n && n > 1 {
                run.report.blocks = 1;
                run.report.value = self.component(u, v, w, &mut run)?;
                return Ok(run.report);
            }
            if u[start..end]
                .iter()
                .chain(&v[start..end])
                .any(|&x| x <= start || x > end)
            {
                run.report.value = BigUint::default();
                break;
            }
            if end > start + 1 {
                run.report.blocks += 1;
                let block =
                    |p: &[usize]| p[start..end].iter().map(|x| x - start).collect::<Vec<_>>();
                let (mut a, mut b, c) = (block(u), block(v), block(w));
                if a > b {
                    std::mem::swap(&mut a, &mut b)
                }
                let key = (a, b, c);
                if let Some(value) = memo.get(&key) {
                    run.report.reused += 1;
                    run.report.value *= value;
                } else {
                    let value = self.component(&key.0, &key.1, &key.2, &mut run)?;
                    run.report.value *= &value;
                    if end < n {
                        memo.insert(key, value);
                    }
                }
                if run.report.value == BigUint::default() {
                    break;
                }
            }
            start = end;
        }
        Ok(run.report)
    }

    fn component(
        &self,
        u: &[usize],
        v: &[usize],
        w: &[usize],
        run: &mut Run,
    ) -> Result<BigUint, Error> {
        if u.is_sorted() {
            return Ok(BigUint::from(u32::from(v == w)));
        }
        if v.is_sorted() {
            return Ok(BigUint::from(u32::from(u == w)));
        }
        if self.method == Method::Auto
            && let Some(d) = family::choices(u, v, w)
        {
            run.report.shortcuts += 1;
            return Ok(BigUint::from(1u32) << d);
        }
        if w.len() > 128 {
            return Err(Error::Capacity(
                "unrecognized component exceeds 128 letters",
            ));
        }
        if self.method == Method::Auto
            && let Some(value) = tableaux::try_solve(u, v, w, run)?
        {
            run.report.shortcuts += 1;
            return Ok(value);
        }
        let degree = |p: &[usize]| {
            p.iter()
                .enumerate()
                .map(|(i, x)| p[..i].iter().filter(|&y| y > x).count())
                .sum::<usize>()
        };
        let (a, b, c) = (degree(u), degree(v), degree(w));
        if a + b != c {
            return Ok(BigUint::default());
        }
        match self.method {
            Method::Placement => placement::rank(u, v, w, c, run),
            _ => recurrence::solve(u, v, w, a, b, run),
        }
    }
}

/// Return the coefficient of the Schubert polynomial indexed by `w` in the product
/// indexed by `u` and `v`. Use [Kernel::solve] to obtain work counters.
pub fn coefficient(u: &[usize], v: &[usize], w: &[usize]) -> Result<BigUint, Error> {
    Ok(Kernel::new().solve(u, v, w)?.value)
}

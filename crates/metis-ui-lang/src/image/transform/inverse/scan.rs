//! Exact scan conversion. Euclidean quotient and remainder give the
//! sample's floor and its phase in a cell, including negative steps.
use num_bigint::BigInt;
use num_integer::Integer;
use std::ops::{AddAssign, SubAssign};

#[derive(Clone)]
struct Phase<T> {
    cell: T,
    remainder: T,
}

pub(super) struct Axis<T> {
    origin: Phase<T>,
    column: Phase<T>,
    row: Phase<T>,
    period: T,
    extent: i64,
}

impl Axis<BigInt> {
    pub(super) fn new(numerators: [BigInt; 3], denominator: &BigInt, extent: i32) -> Self {
        let terms = numerators.map(|n| n * extent);
        let common = terms.iter().fold(denominator.clone(), |g, t| g.gcd(t));
        let period = denominator / &common;
        let [origin, column, row] = terms.map(|n| {
            let (cell, remainder) = (n / &common).div_mod_floor(&period);
            Phase { cell, remainder }
        });
        Self {
            origin,
            column,
            row,
            period,
            extent: i64::from(extent),
        }
    }

    /// Each phase addition produces a remainder below 2*period. At most
    /// two positive i32 extents of increments contribute to a cell, plus
    /// at most one carry per addition. Reserve 33 magnitude bits for them.
    pub(super) fn compact(&self) -> Option<Axis<i128>> {
        if self.period.bits() > 126 {
            return None;
        }
        let compact = |p: &Phase<BigInt>| {
            if p.cell.bits() > 127 - 33 {
                return None;
            }
            Some(Phase {
                cell: i128::try_from(&p.cell).ok()?,
                remainder: i128::try_from(&p.remainder).ok()?,
            })
        };
        Some(Axis {
            origin: compact(&self.origin)?,
            column: compact(&self.column)?,
            row: compact(&self.row)?,
            period: i128::try_from(&self.period).ok()?,
            extent: self.extent,
        })
    }
}

pub(super) trait Counter:
    Ord + Clone + From<u8> + for<'a> AddAssign<&'a Self> + for<'a> SubAssign<&'a Self>
{
    fn coordinate(&self) -> Option<i64>;
}

impl Counter for i128 {
    #[inline]
    fn coordinate(&self) -> Option<i64> {
        i64::try_from(*self).ok()
    }
}

impl Counter for BigInt {
    #[inline]
    fn coordinate(&self) -> Option<i64> {
        i64::try_from(self).ok()
    }
}

impl<T: Counter> Phase<T> {
    /// If x=qP+r and dx=kP+s with 0<=r,s<P, only one carry
    /// is possible and the new quotient is q+k+[r+s>=P].
    #[inline]
    fn advance(&mut self, delta: &Self, period: &T, carry: &T) {
        self.cell += &delta.cell;
        self.remainder += &delta.remainder;
        if &self.remainder >= period {
            self.remainder -= period;
            self.cell += carry;
        }
    }

    #[inline]
    fn index(&self, extent: i64) -> Option<i64> {
        self.cell.coordinate().filter(|i| (0..extent).contains(i))
    }
}

pub(super) fn visit<T: Counter>(
    [mut x, mut y]: [Axis<T>; 2],
    (left, top, right, bottom): (i64, i64, i64, i64),
    mut pixel: impl FnMut(i64, i64, i64, i64),
) {
    let carry = T::from(1);
    for j in top..bottom {
        let mut u = x.origin.clone();
        let mut v = y.origin.clone();
        for i in left..right {
            if let (Some(s), Some(t)) = (u.index(x.extent), v.index(y.extent)) {
                pixel(i, j, s, t);
            }
            u.advance(&x.column, &x.period, &carry);
            v.advance(&y.column, &y.period, &carry);
        }
        x.origin.advance(&x.row, &x.period, &carry);
        y.origin.advance(&y.row, &y.period, &carry);
    }
}

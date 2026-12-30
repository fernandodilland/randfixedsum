use crate::Error;
use crate::chance::{shuffle, unit};
use crate::error::table;
use rand_core::Rng;
use std::ops::RangeInclusive;

/// Parts that are real numbers, all of them with the same limits.
///
/// ```
/// use randfixedsum::Reals;
///
/// // 100 % among 5, and each one gets from 5 to 40.
/// let shares = Reals::new(5, 100.0, 5.0..=40.0)?.sample(&mut rand::rng());
///
/// assert_eq!(shares.len(), 5);
/// assert!((shares.iter().sum::<f64>() - 100.0).abs() < 1e-12);
/// assert!(shares.iter().all(|share| (5.0..=40.0).contains(share)));
/// # Ok::<(), randfixedsum::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct Reals {
    parts: usize,
    total: f64,
    limits: RangeInclusive<f64>,
    /// What there is to share when the lowest limit is 0 and the highest is 1. If it is more
    /// than half, what is missing.
    rest: f64,
    missing: bool,
    /// How likely it is that a part is at 0 in the wall of the cone, and not at 1. There is a
    /// row for each number of parts, from 2, and a column for each part that is already at 1.
    at_zero: Vec<f64>,
}

impl Reals {
    /// Prepares the parts, the total and the limits of each part.
    ///
    /// It takes time and memory in proportion to the square of the parts, at most.
    ///
    /// # Errors
    ///
    /// If there are no parts, the limits are not valid, or the total is not possible.
    pub fn new(parts: usize, total: f64, limits: RangeInclusive<f64>) -> Result<Self, Error> {
        let (low, high) = (*limits.start(), *limits.end());
        let count = float(parts);
        let (lowest, highest, width) = (low * count, high * count, high - low);
        if parts == 0 {
            return Err(Error::Empty);
        }
        if !total.is_finite() || !(highest - lowest).is_finite() || width < 0.0 {
            return Err(Error::Limits(0));
        }
        // The products are rounded, so the total can seem to be out by very little.
        let margin = 4.0 * f64::EPSILON * lowest.abs().max(highest.abs());
        if total < lowest - margin || total > highest + margin {
            return Err(Error::Impossible { lowest, highest });
        }
        let share = if width > 0.0 {
            ((total - lowest) / width).clamp(0.0, count)
        } else {
            0.0
        };
        let missing = share > count / 2.0;
        let rest = if missing {
            ((highest - total) / width).clamp(0.0, count)
        } else {
            share
        };
        Ok(Self {
            parts,
            total,
            limits,
            rest,
            missing,
            at_zero: walls(parts, rest)?,
        })
    }

    /// Chooses one of the combinations, all of them equally likely.
    ///
    /// The parts add up to the total except for the rounding of the last digits.
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Vec<f64> {
        // The region is a polytope. From its center, it is divided in cones that end in each
        // wall, where one part is 0 or 1 and the others are a region with one part less.
        let mut parts = Vec::with_capacity(self.parts);
        let columns = columns(self.rest);
        let (mut at_one, mut rest) = (0, self.rest);
        // What all the parts that are left have already, and how much the rest is worth.
        let (mut base, mut scale) = (0.0, 1.0);
        for left in (2..=self.parts).rev() {
            let center = rest / float(left);
            // How far from the center to the wall, with as many dimensions as parts but one.
            let far = unit(rng).powf(1.0 / float(left - 1));
            base += scale * center * (1.0 - far);
            scale *= far;
            if unit(rng) < self.at_zero[(left - 2) * columns + at_one] {
                parts.push(base);
            } else {
                parts.push(base + scale);
                at_one += 1;
                rest = (self.rest - float(at_one)).max(0.0);
            }
        }
        parts.push(base + scale * rest);
        shuffle(&mut parts, rng);
        let (low, high) = (*self.limits.start(), *self.limits.end());
        for part in &mut parts {
            let share = *part * (high - low);
            *part = if self.missing {
                high - share
            } else {
                low + share
            }
            .clamp(low, high);
        }
        self.round(&mut parts);
        parts
    }

    /// Moves the last digits of a few parts, so that they add up to the total.
    fn round(&self, parts: &mut [f64]) {
        let (low, high) = (*self.limits.start(), *self.limits.end());
        for index in 0..parts.len().min(8) {
            let error = self.total - parts.iter().sum::<f64>();
            if error == 0.0 {
                return;
            }
            parts[index] = (parts[index] + error).clamp(low, high);
        }
    }
}

/// How many parts can be at 1, and none.
fn columns(rest: f64) -> usize {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // It is not negative.
    let whole = rest as usize;
    whole + 1
}

/// The size of the region with n parts that add up to s follows the recurrence of the B-splines:
/// (n − 1) fₙ(s) = s fₙ₋₁(s) + (n − s) fₙ₋₁(s − 1). The first term are the cones that end where a
/// part is 0, and the second one, where it is 1.
fn walls(parts: usize, rest: f64) -> Result<Vec<f64>, Error> {
    // The sizes can be too small for a number, but it only needs how many times larger is
    // each one than the next. This is instead of infinity.
    const MOST: f64 = 1e300;
    let columns = columns(rest);
    let mut at_zero = Vec::with_capacity(table(parts, columns)?);
    // With one part, only the last one is possible.
    let mut times = vec![0.0; columns];
    times[columns - 1] = MOST;
    for left in 2..=parts {
        let shares = |at_one: usize| {
            let zero = rest - float(at_one);
            (zero, (float(left) - zero).max(0.0))
        };
        for at_one in 0..columns {
            let (zero, one) = shares(at_one);
            let size = zero * times[at_one] + one;
            let Some(&next) = times.get(at_one + 1) else {
                at_zero.push(1.0);
                break;
            };
            at_zero.push(if size > 0.0 { 1.0 - one / size } else { 1.0 });
            let (next_zero, next_one) = shares(at_one + 1);
            let next_size = if next > 0.0 {
                next_zero + next_one / next
            } else {
                f64::INFINITY
            };
            times[at_one] = (size / next_size).min(MOST);
        }
    }
    Ok(at_zero)
}

#[allow(clippy::cast_precision_loss)] // A table never has so many parts.
fn float(number: usize) -> f64 {
    number as f64
}

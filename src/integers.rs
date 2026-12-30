use crate::Error;
use crate::chance::unit;
use crate::error::table;
use rand_core::Rng;
use std::ops::RangeInclusive;

/// Parts that are whole numbers, each one with its own limits.
///
/// ```
/// use randfixedsum::Integers;
///
/// // 9 seats among four groups.
/// let seats = Integers::new(9, &[0..=3, 0..=5, 0..=2, 1..=4])?;
/// let shared = seats.sample(&mut rand::rng());
///
/// assert_eq!(shared.iter().sum::<u64>(), 9);
/// assert!(shared[2] <= 2);
/// assert_eq!(seats.count(), Some(38));
/// # Ok::<(), randfixedsum::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct Integers {
    limits: Vec<RangeInclusive<u64>>,
    /// What there is to share after giving each part its lowest limit. If it is more than half
    /// of what fits, what is missing to have all of them at the highest one.
    rest: usize,
    missing: bool,
    /// How much less each unit counts. All the combinations have the same units, so they are
    /// still equally likely, but the usual ones are never too small for a number.
    tilt: f64,
    /// In how many ways the parts after this one can add up to each number, with the tilt, and
    /// divided by the highest of the row.
    ways: Vec<f64>,
}

impl Integers {
    /// Prepares the total and the limits of each part.
    ///
    /// It takes time and memory in proportion to the parts multiplied by what is left to share
    /// after the lowest limits, or by what is missing for the highest ones, if it is less.
    ///
    /// # Errors
    ///
    /// If there are no parts, some limits are not valid, the total is not possible, or it needs
    /// too much memory.
    pub fn new(total: u64, limits: &[RangeInclusive<u64>]) -> Result<Self, Error> {
        if limits.is_empty() {
            return Err(Error::Empty);
        }
        if let Some(part) = limits
            .iter()
            .position(|limits| limits.start() > limits.end())
        {
            return Err(Error::Limits(part));
        }
        let sum = |limit: fn(&RangeInclusive<u64>) -> &u64| {
            limits
                .iter()
                .map(|limits| u128::from(*limit(limits)))
                .sum::<u128>()
        };
        let (lowest, highest) = (sum(RangeInclusive::start), sum(RangeInclusive::end));
        let total = u128::from(total);
        if total < lowest || total > highest {
            #[allow(clippy::cast_precision_loss)] // They are only for the message.
            return Err(Error::Impossible {
                lowest: lowest as f64,
                highest: highest as f64,
            });
        }
        let missing = total - lowest > highest - total;
        let rest = if missing {
            highest - total
        } else {
            total - lowest
        };
        let rest = usize::try_from(rest).map_err(|_| Error::TooLarge)?;
        let tilt = tilt(limits, rest);
        let mut integers = Self {
            limits: limits.to_vec(),
            rest,
            missing,
            tilt,
            ways: Vec::new(),
        };
        let columns = rest.checked_add(1).ok_or(Error::TooLarge)?;
        integers.ways = vec![0.0; table(limits.len(), columns)?];
        // From the last part to the first one, that is not needed.
        let mut row = first_row(columns, 1.0);
        for part in (0..limits.len()).rev() {
            integers.ways[part * columns..][..columns].copy_from_slice(&row);
            row = windows(&row, integers.width(part), tilt, |a, b| a + b, |a, b| a * b);
            let highest = row.iter().copied().fold(0.0, f64::max);
            for ways in &mut row {
                *ways /= highest;
            }
        }
        Ok(integers)
    }

    /// Chooses one of the combinations, all of them equally likely.
    pub fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Vec<u64> {
        let columns = self.rest + 1;
        let mut rest = self.rest;
        let choose = |(part, limits): (usize, &RangeInclusive<u64>)| {
            // In how many ways the next parts can add up to what each choice leaves.
            let row = &self.ways[part * columns..][..=rest];
            let most = self.width(part).min(rest);
            let powers = std::iter::successors(Some(1.0), |power| Some(power * self.tilt));
            let ways = row[rest - most..]
                .iter()
                .rev()
                .zip(powers)
                .map(|(ways, power)| ways * power);
            let mut left = unit(rng) * ways.clone().sum::<f64>();
            let mut chosen = 0;
            for (share, ways) in ways.enumerate().filter(|(_, ways)| *ways > 0.0) {
                chosen = share;
                if left < ways {
                    break;
                }
                left -= ways;
            }
            rest -= chosen;
            let chosen = chosen as u64;
            if self.missing {
                limits.end() - chosen
            } else {
                limits.start() + chosen
            }
        };
        self.limits.iter().enumerate().map(choose).collect()
    }

    /// How many combinations there are, or `None` if they do not fit in the number.
    #[must_use]
    pub fn count(&self) -> Option<u128> {
        let row = (0..self.limits.len()).fold(first_row(self.rest + 1, 1), |row, part| {
            windows(&row, self.width(part), 1, u128::saturating_add, |a, _| a)
        });
        row.last().copied().filter(|count| *count < u128::MAX)
    }

    /// How much a part can have over its lowest limit, without passing what there is.
    fn width(&self, part: usize) -> usize {
        let limits = &self.limits[part];
        usize::try_from(limits.end() - limits.start())
            .map_or(self.rest, |width| width.min(self.rest))
    }
}

/// Without parts, they can only add up to nothing.
fn first_row<T: Copy + Default>(columns: usize, one: T) -> Vec<T> {
    let mut row = vec![T::default(); columns];
    row[0] = one;
    row
}

/// The sum of each number and the ones before it, up to this many, and multiplied by the tilt
/// for each step. It does not subtract, so that the small ones are not lost.
fn windows<T: Copy>(
    row: &[T],
    before: usize,
    tilt: T,
    add: impl Fn(T, T) -> T,
    multiply: impl Fn(T, T) -> T,
) -> Vec<T> {
    let length = before + 1;
    let mut sums = Vec::with_capacity(row.len());
    // Each window ends in a block and starts in the previous one. This is the sum of the end of
    // the previous one, from each number, as it is seen from its last number.
    let mut ends: Vec<T> = Vec::new();
    for block in row.chunks(length) {
        let mut sum = block[0];
        for (index, &number) in block.iter().enumerate() {
            if index > 0 {
                sum = add(multiply(sum, tilt), number);
            }
            sums.push(sum);
        }
        let start = sums.len() - block.len();
        let mut power = tilt;
        for (sum, &end) in sums[start..].iter_mut().zip(ends.iter().skip(1)) {
            *sum = add(*sum, multiply(end, power));
            power = multiply(power, tilt);
        }
        ends = block.to_vec();
        let mut power = tilt;
        for index in (1..block.len()).rev() {
            ends[index - 1] = add(ends[index], multiply(ends[index - 1], power));
            power = multiply(power, tilt);
        }
    }
    sums
}

/// The tilt that makes that the parts, chosen without looking at the total, add up to it on
/// average. It does not have to be exact.
#[allow(clippy::cast_precision_loss)]
fn tilt(limits: &[RangeInclusive<u64>], rest: usize) -> f64 {
    let average = |tilt: f64| {
        let part = |limits: &RangeInclusive<u64>| {
            let choices = (limits.end() - limits.start()) as f64 + 1.0;
            let last = tilt.powf(choices);
            tilt / (1.0 - tilt) - choices * last / (1.0 - last)
        };
        limits.iter().map(part).sum::<f64>()
    };
    let (mut low, mut high) = (0.0, 1.0 - 1e-9);
    for _ in 0..50 {
        let middle = f64::midpoint(low, high);
        if average(middle) < rest as f64 {
            low = middle;
        } else {
            high = middle;
        }
    }
    high
}

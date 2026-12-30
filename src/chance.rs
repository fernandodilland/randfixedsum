//! Random numbers from random bits.

use rand_core::Rng;

/// Between 0 and 1, without either of them.
#[allow(clippy::cast_precision_loss)] // They have 52 bits.
pub(crate) fn unit<R: Rng + ?Sized>(rng: &mut R) -> f64 {
    ((rng.next_u64() >> 12) as f64 + 0.5) / (1_u64 << 52) as f64
}

/// The method of Fisher and Yates. The numbers are so large that what they favor some orders
/// cannot be noticed.
pub(crate) fn shuffle<R: Rng + ?Sized, T>(values: &mut [T], rng: &mut R) {
    for last in (1..values.len()).rev() {
        let other = (u128::from(rng.next_u64()) * (last as u128 + 1)) >> 64;
        values.swap(last, usize::try_from(other).unwrap_or(last));
    }
}

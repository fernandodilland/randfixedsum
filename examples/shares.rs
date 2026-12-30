//! Shares 100 % among 5 at random, each one from 5 to 40, and compares it with the shortcut.

use rand::{RngExt, SeedableRng, rngs::SmallRng};
use randfixedsum::{Integers, Reals};

fn main() -> Result<(), randfixedsum::Error> {
    let mut rng = SmallRng::seed_from_u64(1);
    let shares = Reals::new(5, 100.0, 5.0..=40.0)?;
    for _ in 0..3 {
        println!("{:5.1?}", shares.sample(&mut rng));
    }

    // The shortcut: choose them inside of the limits, and divide by what they add up to.
    let mut outside = 0;
    for _ in 0..100_000 {
        let parts: [f64; 5] = std::array::from_fn(|_| rng.random_range(5.0..=40.0));
        let total: f64 = parts.iter().sum();
        outside += u32::from(
            parts
                .iter()
                .any(|part| !(5.0..=40.0).contains(&(part / total * 100.0))),
        );
    }
    println!(
        "the shortcut is outside of the limits {:.1} % of the time",
        f64::from(outside) / 1_000.0
    );

    let seats = Integers::new(9, &[0..=3, 0..=5, 0..=2, 0..=4])?;
    println!(
        "{:?}, one of {} combinations",
        seats.sample(&mut rng),
        seats.count().unwrap_or(u128::MAX)
    );
    Ok(())
}

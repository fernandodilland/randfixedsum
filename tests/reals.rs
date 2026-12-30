//! The real parts against the exact probabilities, and against a slow method.

#![allow(
    missing_docs,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use proptest::prelude::*;
use rand::rngs::SmallRng;
use rand::{RngExt, SeedableRng};
use randfixedsum::{Error, Reals};

/// The parts, the total and the chance that a part is under 0.1, 0.25, 0.5, 0.75 and 0.9.
/// They are from exact fractions, with the formula of Irwin and Hall, in Python.
const CHANCES: [(usize, f64, [f64; 5]); 12] = [
    (2, 0.5, [0.2, 0.5, 1.0, 1.0, 1.0]),
    (2, 1.5, [0.0, 0.0, 0.0, 0.5, 0.8]),
    (3, 1.0, [0.19, 0.4375, 0.75, 0.9375, 0.99]),
    (
        3,
        1.25,
        [
            0.116_363_636_364,
            0.318_181_818_182,
            0.636_363_636_364,
            0.863_636_363_636,
            0.956_363_636_364,
        ],
    ),
    (4, 0.5, [0.488, 0.875, 1.0, 1.0, 1.0]),
    (4, 2.0, [0.082, 0.226_562_5, 0.5, 0.773_437_5, 0.918]),
    (
        5,
        4.25,
        [
            0.0,
            0.0,
            0.012_345_679_012,
            0.197_530_864_198,
            0.564_167_901_235,
        ],
    ),
    (
        6,
        2.5,
        [
            0.136_267_491_082,
            0.334_534_780_024,
            0.627_824_019_025,
            0.851_813_317_479,
            0.949_403_852_556,
        ],
    ),
    (
        10,
        3.0,
        [
            0.239_190_591_904,
            0.513_340_052_744,
            0.796_975_811_627,
            0.937_853_450_712,
            0.981_512_971_153,
        ],
    ),
    (10, 9.5, [0.0, 0.0, 0.0, 0.001_953_125, 0.134_217_728]),
    (
        40,
        13.0,
        [
            0.223_886_416_337,
            0.480_999_395_432,
            0.758_268_855_592,
            0.914_308_457_041,
            0.971_857_644_751,
        ],
    ),
    (
        200,
        60.0,
        [
            0.251_273_532_598,
            0.522_978_075_567,
            0.792_087_564_598,
            0.929_846_750_684,
            0.977_465_870_961,
        ],
    ),
];

#[test]
fn exact_chances() {
    const TIMES: u32 = 60_000;
    let mut rng = SmallRng::seed_from_u64(1);
    for (parts, total, chances) in CHANCES {
        // The same region, also with other limits.
        let (low, width) = (-3.0, 4.0);
        let reals =
            Reals::new(parts, low * parts as f64 + width * total, low..=low + width).unwrap();
        let mut under = [[0_u32; 5]; 2];
        for _ in 0..TIMES {
            let sample = reals.sample(&mut rng);
            // The first and the last one, to see that the order does not matter.
            for (under, part) in under.iter_mut().zip([sample[0], sample[parts - 1]]) {
                for (under, limit) in under.iter_mut().zip([0.1, 0.25, 0.5, 0.75, 0.9]) {
                    *under += u32::from(part < low + width * limit);
                }
            }
        }
        for (under, chance) in under.iter().flat_map(|under| under.iter().zip(chances)) {
            let real = f64::from(*under) / f64::from(TIMES);
            let error = 4.5 * (chance * (1.0 - chance) / f64::from(TIMES)).sqrt();
            assert!(
                (real - chance).abs() <= error,
                "{parts} {total}: {real} and not {chance}"
            );
        }
    }
}

type Together = (usize, f64, [(f64, f64); 2]);

/// The parts, the total, the chance that all of them are under a limit, and the chance that all of
/// them are over another one. They depend on how the parts go together, not only on each one.
const TOGETHER: [Together; 9] = [
    (2, 0.5, [(0.375, 0.5), (0.125, 0.5)]),
    (3, 1.0, [(0.592, 0.500_608), (0.097_631, 0.500_000_309_449)]),
    (
        3,
        1.25,
        [(0.71, 0.500_145_454_545), (0.140_281, 0.500_000_967_745)],
    ),
    (
        4,
        2.0,
        [(0.844, 0.500_752_576), (0.156_24, 0.500_000_800_997)],
    ),
    (
        5,
        4.25,
        [(0.976, 0.497_871_36), (0.672_288, 0.500_000_999_592)],
    ),
    (
        6,
        2.5,
        [(0.832, 0.500_582_229_443), (0.071_984, 0.500_002_548_313)],
    ),
    (
        10,
        3.0,
        [(0.768, 0.501_119_763_728), (0.024_759, 0.499_993_984_533)],
    ),
    (
        10,
        9.5,
        [(0.996, 0.472_161_363_287), (0.860_726, 0.500_000_286_097)],
    ),
    (
        200,
        60.0,
        [(0.983, 0.500_065_419_396), (0.001_209, 0.499_968_617_031)],
    ),
];

#[test]
fn exact_chances_together() {
    const TIMES: u32 = 60_000;
    let mut rng = SmallRng::seed_from_u64(5);
    for (parts, total, chances) in TOGETHER {
        let reals = Reals::new(parts, total, 0.0..=1.0).unwrap();
        let mut times = [0_u32; 2];
        for _ in 0..TIMES {
            let sample = reals.sample(&mut rng);
            times[0] += u32::from(sample.iter().all(|part| *part < chances[0].0));
            times[1] += u32::from(sample.iter().all(|part| *part > chances[1].0));
        }
        for (times, (limit, chance)) in times.into_iter().zip(chances) {
            let real = f64::from(times) / f64::from(TIMES);
            let error = 4.5 * (chance * (1.0 - chance) / f64::from(TIMES)).sqrt();
            assert!(
                (real - chance).abs() <= error,
                "{parts} {total} {limit}: {real} and not {chance}"
            );
        }
    }
}

/// Draws all the parts but one, and starts again if the last one does not fit.
fn slow<const PARTS: usize>(total: f64, rng: &mut SmallRng) -> [f64; PARTS] {
    loop {
        let mut parts = [0.0; PARTS];
        parts[1..].iter_mut().for_each(|part| *part = rng.random());
        parts[0] = total - parts.iter().sum::<f64>();
        if (0.0..=1.0).contains(&parts[0]) {
            return parts;
        }
    }
}

/// Divides the region in cells, and compares how many times each method falls in each one.
fn same_as_slow<const PARTS: usize>(total: f64, side: usize) {
    const TIMES: u32 = 200_000;
    let mut rng = SmallRng::seed_from_u64(2);
    let reals = Reals::new(PARTS, total, 0.0..=1.0).unwrap();
    let mut cells = vec![[0.0_f64; 2]; side.pow(PARTS as u32 - 1)];
    for _ in 0..TIMES {
        let samples = [
            reals.sample(&mut rng),
            slow::<PARTS>(total, &mut rng).to_vec(),
        ];
        for (method, sample) in samples.iter().enumerate() {
            let cell = |part: &f64| ((part * side as f64) as usize).min(side - 1);
            let cell = sample[1..]
                .iter()
                .fold(0, |index, part| index * side + cell(part));
            cells[cell][method] += 1.0;
        }
    }
    cells.retain(|[a, b]| a + b > 20.0);
    let distance: f64 = cells.iter().map(|[a, b]| (a - b) * (a - b) / (a + b)).sum();
    let expected = cells.len() as f64 - 1.0;
    let error = 4.5 * (2.0 * expected).sqrt();
    assert!(
        (distance - expected).abs() < error,
        "{distance} and not {expected}"
    );
}

#[test]
fn same_as_the_slow_method() {
    same_as_slow::<2>(0.7, 20);
    same_as_slow::<3>(1.0, 12);
    same_as_slow::<3>(1.25, 12);
    same_as_slow::<3>(2.6, 24);
    same_as_slow::<4>(1.8, 6);
    same_as_slow::<4>(2.0, 6);
    same_as_slow::<5>(1.3, 5);
}

#[test]
fn only_one_combination() {
    let mut rng = SmallRng::seed_from_u64(3);
    let mut sample =
        |parts, total, limits| Reals::new(parts, total, limits).unwrap().sample(&mut rng);
    assert_eq!(sample(1, 7.0, 0.0..=10.0), [7.0]);
    assert_eq!(sample(3, 6.0, 2.0..=2.0), [2.0; 3]);
    assert_eq!(sample(4, 4.0, 1.0..=9.0), [1.0; 4]);
    assert_eq!(sample(4, 36.0, 1.0..=9.0), [9.0; 4]);
    assert_eq!(sample(4, 0.0, 0.0..=1.0), [0.0; 4]);
    // 0.1 + 0.1 + 0.1 is not 0.3.
    assert_eq!(sample(3, 0.3, 0.1..=0.2), [0.1; 3]);
    assert_eq!(sample(3, 0.3, -7.0..=0.1).iter().sum::<f64>(), 0.3);
}

#[test]
fn not_possible() {
    let error = |parts, total, limits| Reals::new(parts, total, limits).unwrap_err();
    assert_eq!(error(0, 0.0, 0.0..=1.0), Error::Empty);
    assert_eq!(
        error(3, 3.1, 0.0..=1.0),
        Error::Impossible {
            lowest: 0.0,
            highest: 3.0
        }
    );
    assert_eq!(
        error(3, -0.1, 0.0..=1.0),
        Error::Impossible {
            lowest: 0.0,
            highest: 3.0
        }
    );
    assert_eq!(error(3, 1.0, 1.0..=0.0), Error::Limits(0));
    assert_eq!(error(3, f64::NAN, 0.0..=1.0), Error::Limits(0));
    assert_eq!(error(3, 1.0, f64::NAN..=1.0), Error::Limits(0));
    assert_eq!(error(3, 1.0, 0.0..=f64::INFINITY), Error::Limits(0));
    assert_eq!(error(3, 0.0, -f64::MAX..=f64::MAX), Error::Limits(0));
    assert_eq!(error(2, 1e308, -8e307..=8e307), Error::Limits(0));
    assert_eq!(error(usize::MAX, 1e19, 0.0..=1.0), Error::TooLarge);
    assert_eq!(error(100_000, 50_000.0, 0.0..=1.0), Error::TooLarge);
}

/// With so many parts, the sizes of the regions do not fit in a number.
#[test]
fn many_parts() {
    let mut rng = SmallRng::seed_from_u64(4);
    for (parts, total) in [
        (5_000, 2_500.0),
        (5_000, 1_000.0),
        (100_000, 90.5),
        (300, 299.5),
    ] {
        let reals = Reals::new(parts, total, 0.0..=1.0).unwrap();
        let sample = reals.sample(&mut rng);
        assert!((sample.iter().sum::<f64>() - total).abs() < 1e-9);
        // The parts are almost independent, so each one is like an exponential that is cut at 1.
        // This rate is the one that has the average of the parts.
        let rate = match parts {
            5_000 if total > 2_000.0 => 1e-9,
            5_000 => 4.801_f64,
            100_000 => 100_000.0 / total,
            _ => continue,
        };
        let limit = total / parts as f64;
        let chance = (1.0 - (-rate * limit).exp()) / (1.0 - (-rate).exp());
        let under = sample.iter().filter(|part| **part < limit).count() as f64 / parts as f64;
        let error = 4.5 * (chance * (1.0 - chance) / parts as f64).sqrt();
        assert!(
            (under - chance).abs() < error,
            "{parts} {total}: {under} and not {chance}"
        );
    }
}

proptest! {
    #[test]
    fn inside_of_the_limits(
        parts in 1_usize..60, low in -1e6..1e6, width in prop_oneof![0.0..1e6, 0.0..1e-9, Just(0.0)],
        share in prop_oneof![0.0..=1.0, Just(0.0), Just(0.5), Just(1.0)], seed: u64,
    ) {
        let high = low + width;
        let total = parts as f64 * (low + share * (high - low));
        let reals = Reals::new(parts, total, low..=high).unwrap();
        let sample = reals.sample(&mut SmallRng::seed_from_u64(seed));
        prop_assert_eq!(sample.len(), parts);
        prop_assert!(sample.iter().all(|part| (low..=high).contains(part)));
        let error = (sample.iter().sum::<f64>() - total).abs();
        prop_assert!(error <= f64::EPSILON * (parts * parts) as f64 * low.abs().max(high.abs()), "{}", error);
    }

    #[test]
    fn any_numbers(parts in 0_usize..9, total: f64, low: f64, high: f64, seed: u64) {
        if let Ok(reals) = Reals::new(parts, total, low..=high) {
            let sample = reals.sample(&mut SmallRng::seed_from_u64(seed));
            prop_assert!(sample.iter().all(|part| (low..=high).contains(part)));
        }
    }
}

//! The whole parts against a list of all the combinations.

#![allow(
    missing_docs,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use proptest::prelude::*;
use rand::SeedableRng;
use rand::rngs::SmallRng;
use randfixedsum::{Error, Integers};
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

/// All the combinations, one by one.
fn all(total: u64, limits: &[RangeInclusive<u64>]) -> Vec<Vec<u64>> {
    let Some((first, others)) = limits.split_first() else {
        return if total == 0 {
            vec![Vec::new()]
        } else {
            Vec::new()
        };
    };
    let with = |part: u64| {
        let others = total
            .checked_sub(part)
            .map(|total| all(total, others))
            .unwrap_or_default();
        others
            .into_iter()
            .map(move |others| [vec![part], others].concat())
    };
    first.clone().flat_map(with).collect()
}

/// How far are the times of each combination from being equal, in standard deviations.
fn unfairness(total: u64, limits: &[RangeInclusive<u64>], each: u32, seed: u64) -> f64 {
    let all = all(total, limits);
    let integers = Integers::new(total, limits).unwrap();
    assert_eq!(integers.count(), Some(all.len() as u128));
    let mut times: BTreeMap<_, _> = all.into_iter().map(|parts| (parts, 0.0_f64)).collect();
    let mut rng = SmallRng::seed_from_u64(seed);
    let expected = f64::from(each);
    for _ in 0..times.len() * each as usize {
        *times
            .get_mut(&integers.sample(&mut rng))
            .expect("a combination that is not possible") += 1.0;
    }
    let distance: f64 = times
        .values()
        .map(|times| (times - expected).powi(2) / expected)
        .sum();
    let free = times.len() as f64 - 1.0;
    if free == 0.0 {
        0.0
    } else {
        (distance - free) / (2.0 * free).sqrt()
    }
}

#[test]
fn equally_likely() {
    let cases: &[(u64, &[RangeInclusive<u64>])] = &[
        (9, &[0..=3, 0..=5, 0..=2, 0..=4]),
        (9, &[0..=3, 0..=5, 0..=2, 1..=4]),
        (4, &[0..=9, 0..=9, 0..=9, 0..=9]),
        (30, &[0..=9, 2..=9, 0..=9, 0..=9]),
        (1_000_005, &[1_000_000..=1_000_009, 0..=1, 0..=6, 0..=2]),
        (12, &[0..=100, 0..=1, 0..=1, 0..=7]),
        (6, &vec![0..=1; 12]),
        (5, &[3..=3, 0..=2, 0..=0, 0..=2]),
        (7, &[7..=7, 0..=0]),
    ];
    for (total, limits) in cases {
        let unfairness = unfairness(*total, limits, 300, 1);
        assert!(unfairness.abs() < 4.5, "{total} {limits:?}: {unfairness}");
    }
}

#[test]
fn how_many() {
    let count =
        |total, limits: &[RangeInclusive<u64>]| Integers::new(total, limits).unwrap().count();
    assert_eq!(count(9, &[0..=3, 0..=5, 0..=2, 0..=4]), Some(41));
    // 5 of 50 numbers, and 64 of 128.
    assert_eq!(count(5, &vec![0..=1; 50]), Some(2_118_760));
    assert_eq!(
        count(64, &vec![0..=1; 128]),
        Some(23_951_146_041_928_082_866_135_587_776_380_551_750)
    );
    // 65 of 130 fit, and 66 of 132 do not.
    assert_eq!(
        count(65, &vec![0..=1; 130]),
        Some(95_067_625_827_960_698_145_584_333_020_095_113_100)
    );
    assert_eq!(count(66, &vec![0..=1; 132]), None);
    assert_eq!(count(5_000, &vec![0..=9; 2_000]), None);
}

#[test]
fn not_possible() {
    let error = |total, limits: &[RangeInclusive<u64>]| Integers::new(total, limits).unwrap_err();
    assert_eq!(error(0, &[]), Error::Empty);
    #[allow(clippy::reversed_empty_ranges)]
    let wrong = [0..=1, 3..=2];
    assert_eq!(error(3, &wrong), Error::Limits(1));
    assert_eq!(
        error(8, &[0..=3, 1..=4]),
        Error::Impossible {
            lowest: 1.0,
            highest: 7.0
        }
    );
    assert_eq!(
        error(0, &[0..=3, 1..=4]),
        Error::Impossible {
            lowest: 1.0,
            highest: 7.0
        }
    );
    assert_eq!(error(u64::MAX, &vec![0..=u64::MAX; 3]), Error::TooLarge);
    assert_eq!(
        error(u64::MAX, &[0..=u64::MAX, 0..=1 << 40]),
        Error::TooLarge
    );
}

/// Only what is left to share takes memory, not the size of the numbers.
#[test]
fn large_numbers() {
    let mut rng = SmallRng::seed_from_u64(2);
    let most = u64::MAX;
    let integers = Integers::new(most, &[0..=most, 0..=0]).unwrap();
    assert_eq!(integers.sample(&mut rng), [most, 0]);
    let integers = Integers::new(most, &[most - 5..=most, 0..=5]).unwrap();
    assert_eq!(integers.count(), Some(6));
    assert_eq!(integers.sample(&mut rng).iter().sum::<u64>(), most);
}

/// What is usual here is 10^346 times less than the highest, which does not fit in a number.
/// The average is from the exact formula, in Python.
#[test]
fn many_parts() {
    let mut limits = vec![0..=1; 3_500];
    limits.extend(vec![0..=3_500; 3_500]);
    let sample = Integers::new(3_500, &limits)
        .unwrap()
        .sample(&mut SmallRng::seed_from_u64(3));
    assert_eq!(sample.iter().sum::<u64>(), 3_500);
    let ones = sample[..3_500].iter().sum::<u64>() as f64;
    assert!((ones - 1_025.251).abs() < 4.5 * 24.875, "{ones}");
}

proptest! {
    #[test]
    fn inside_of_the_limits(
        limits in prop::collection::vec((0_u64..1_000, 0_u64..40), 1..20), share in 0.0..=1.0, seed: u64,
    ) {
        let limits: Vec<_> = limits.iter().map(|(low, width)| *low..=low + width).collect();
        let lowest: u64 = limits.iter().map(RangeInclusive::start).sum();
        let highest: u64 = limits.iter().map(RangeInclusive::end).sum();
        let total = lowest + (share * (highest - lowest) as f64) as u64;
        let sample = Integers::new(total, &limits).unwrap().sample(&mut SmallRng::seed_from_u64(seed));
        prop_assert_eq!(sample.iter().sum::<u64>(), total);
        prop_assert!(sample.iter().zip(&limits).all(|(part, limits)| limits.contains(part)));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]
    #[test]
    fn equally_likely_with_any_limits(
        limits in prop::collection::vec((0_u64..3, 0_u64..5), 1..5), share in 0.0..=1.0, seed: u64,
    ) {
        let limits: Vec<_> = limits.iter().map(|(low, width)| *low..=low + width).collect();
        let lowest: u64 = limits.iter().map(RangeInclusive::start).sum();
        let highest: u64 = limits.iter().map(RangeInclusive::end).sum();
        let total = lowest + (share * (highest - lowest) as f64) as u64;
        let unfairness = unfairness(total, &limits, 200, seed);
        prop_assert!(unfairness.abs() < 9.0, "{}", unfairness);
    }
}

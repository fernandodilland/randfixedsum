# randfixedsum

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![crates.io downloads](https://img.shields.io/crates/d/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![docs.rs](https://img.shields.io/docsrs/randfixedsum?style=social&logo=docsdotrs)](https://docs.rs/randfixedsum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/randfixedsum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/randfixedsum/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804147-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804147)

Random numbers that add up to a total, each one between two limits, with all the combinations
equally likely.

This is an independent implementation of what
[randfixedsum](https://www.mathworks.com/matlabcentral/fileexchange/9700), by Roger Stafford, does in MATLAB. It also has whole numbers.

```rust
use randfixedsum::{Integers, Reals};

// 100 % among 5, and each one gets from 5 to 40.
let shares = Reals::new(5, 100.0, 5.0..=40.0)?;
shares.sample(&mut rng); // [10.8, 20.8, 14.2, 15.2, 39.0]

// 9 seats among four groups, each one with its own limits.
let seats = Integers::new(9, &[0..=3, 0..=5, 0..=2, 0..=4])?;
seats.sample(&mut rng); // [3, 3, 0, 3]
seats.count(); // Some(41) combinations
```

It is for simulations, test data, games, and to divide the load of a test among tasks.

The usual shortcut is to choose the numbers and divide them by what they add up to. With the
limits of the example, 9.8 % of 100,000 results had a number outside of them. The ones that are
inside are not equally likely either, and nothing seems wrong. You can see it with
`cargo run --example shares`.

## Usage

```sh
cargo add randfixedsum rand
```

- `Reals::new(parts, total, limits)` is for real numbers, all with the same limits.
- `Integers::new(total, limits)` is for whole numbers, each one with its own limits. `count` says
  how many combinations there are.
- Prepare it once and call `sample` many times. It accepts any generator of `rand` 0.10.
- If the total is not possible with those limits, `new` returns an error that says between which
  ones it has to be.

## Paper

The proof that all the combinations are equally likely, a bound on the effect of rounding,
and the exact bias of dividing random numbers by their sum are in a preprint by
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Uniform Random Vectors with a Fixed Sum: Proof, Rounding Errors and the Bias of Normalisation"](https://doi.org/10.5281/zenodo.25804147), 2026.

To cite the paper or this crate, use [CITATION.cff](CITATION.cff).

## Before you use it

- `Reals` does not accept different limits for each part. That needs another method, such as that of
  [drs](https://pypi.org/project/drs/) in Python.
- The real numbers add up to the total except for the rounding of the last digits. In 8,000
  samples from 5 to 5,000 parts between 0 and 1, added in the order in which they come, the
  largest difference was 2.2 × 10⁻¹⁶ of the total. Their exact sum differs a little more: up to
  5.1 × 10⁻¹⁵ with 5,000 parts.
- `Integers` takes memory and time in proportion to the parts multiplied by what there is to
  share over the lowest limits. To share millions, use `Reals` and round, if a small difference
  does not matter. Both return an error if they would need more than 256 MB.
- If you do not have limits, a Dirichlet distribution, such as that of `rand_distr`, is enough.
- It is not for secrets or for lotteries.

On a server with 4 cores, a sample of 5 real numbers took 0.2 µs, and one of 1,000, 40 µs.

## How it is tested

- Real numbers: with 2 to 200 parts, the chance that a part, the largest one and the smallest one
  are under several limits, against the exact values, calculated with fractions in Python.
- Also against a slow and simple method, which chooses at random and discards what does not fit,
  with 2 to 5 parts.
- Whole numbers: against a list of all the combinations, which have to appear equally often.
- With up to 100,000 parts, where the usual calculations do not fit in a number.

The method is explained in the documentation and in
[Emberson, Stafford and Davis (2010)](https://www-users.cs.york.ac.uk/rd17/papers/WATERS2010RandFixedSum.pdf).

## Minimum supported Rust version

Rust 1.88. The crate only depends on `rand_core`.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/randfixedsum/discussions) for questions.

## License

[randfixedsum](https://github.com/fernandodilland/randfixedsum) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

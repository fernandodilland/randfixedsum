# randfixedsum

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![crates.io downloads](https://img.shields.io/crates/d/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![docs.rs](https://img.shields.io/docsrs/randfixedsum?style=social&logo=docsdotrs)](https://docs.rs/randfixedsum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/randfixedsum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/randfixedsum/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804147-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804147)

生成总和等于指定值的随机数，每个数都在两个界限之间，并且所有组合出现的可能性相等。

这是一个独立实现，功能对应 Roger Stafford 的 [randfixedsum](https://www.mathworks.com/matlabcentral/fileexchange/9700) 在 MATLAB 中所做的事。它还支持整数。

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

它适用于模拟、测试数据、游戏，以及在多个任务之间分配测试负载。

常见的捷径是先选出这些数，再把它们除以它们的总和。按示例中的界限，100,000 个结果中有 9.8 % 包含超出界限的数。落在界限内的那些结果出现的可能性也不相等，而表面上看不出任何问题。可以用 `cargo run --example shares` 亲眼看看。

## 用法

```sh
cargo add randfixedsum rand
```

- `Reals::new(parts, total, limits)` 用于实数，所有数使用相同的界限。
- `Integers::new(total, limits)` 用于整数，每个数有自己的界限。`count` 给出一共有多少种组合。
- 构造一次，然后多次调用 `sample`。它接受 `rand` 0.10 的任意随机数生成器。
- 如果在这些界限下无法得到该总和，`new` 会返回错误，说明总和必须在什么范围之间。

## 论文

所有组合概率相同的证明、舍入影响的上界，以及把随机数除以其总和这种做法的精确偏差，见 [Fernando Dilland](https://orcid.org/0009-0009-4639-2082) 的预印本 ["Uniform Random Vectors with a Fixed Sum: Proof, Rounding Errors and the Bias of Normalisation"](https://doi.org/10.5281/zenodo.25804147)（2026 年，英文）。

引用论文或这个 crate 时，请使用 [CITATION.cff](../CITATION.cff)。

## 使用之前

- `Reals` 不支持为各部分设置不同的界限。那需要另一种方法，例如 Python 中 [drs](https://pypi.org/project/drs/) 所用的方法。
- 除末位数字的舍入误差外，实数之和等于总和。在 0 到 1 之间取 5 到 5,000 个部分的 8,000 个样本中，按输出顺序相加时，最大偏差为总和的 2.2 × 10⁻¹⁶。它们的精确和偏差稍大：5,000 个部分时最多为 5.1 × 10⁻¹⁵。
- `Integers` 占用的内存和时间，与部分数乘以超出各下限之和的待分配量成正比。如果要分配数以百万计的量，并且细微差别无关紧要，请使用 `Reals` 再取整。如果所需内存超过 256 MB，两者都会返回错误。
- 如果没有界限要求，用 Dirichlet 分布（例如 `rand_distr` 中的实现）就够了。
- 它不适用于密钥等机密数据，也不适用于抽奖。

在一台 4 核服务器上，生成一个含 5 个实数的样本耗时 0.2 µs，含 1,000 个实数的样本耗时 40 µs。

## 它是如何测试的

- 实数：取 2 到 200 个部分，把某个部分、最大部分和最小部分低于若干界限的概率，与在 Python 中用分数计算出的精确值进行对比。
- 还与一种缓慢而简单的方法对比，即随机选取并丢弃不符合条件的结果，部分数为 2 到 5。
- 整数：与全部组合的列表对比，各组合出现的频率必须相同。
- 部分数多达 100,000 的情况，此时常规计算的中间结果超出了数值类型的表示范围。

该方法的说明见文档，以及 [Emberson、Stafford 和 Davis (2010)](https://www-users.cs.york.ac.uk/rd17/papers/WATERS2010RandFixedSum.pdf)。

## 最低支持的 Rust 版本

Rust 1.88。本 crate 只依赖 `rand_core`。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/randfixedsum/discussions) 提问。

## 许可证

[randfixedsum](https://github.com/fernandodilland/randfixedsum) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。

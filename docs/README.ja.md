# randfixedsum

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![crates.io downloads](https://img.shields.io/crates/d/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![docs.rs](https://img.shields.io/docsrs/randfixedsum?style=social&logo=docsdotrs)](https://docs.rs/randfixedsum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/randfixedsum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/randfixedsum/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804147-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804147)

合計が指定した値になる乱数を、それぞれ上下限の範囲内で生成します。すべての組み合わせは同じ確率で現れます。

Roger Stafford による [randfixedsum](https://www.mathworks.com/matlabcentral/fileexchange/9700) が MATLAB で行う処理の、独立した実装です。整数にも対応しています。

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

シミュレーション、テストデータ、ゲーム、テストの負荷を複数のタスクに分配する場合などに使えます。

よくある近道は、数を無作為に選び、それらの合計で割る方法です。この例の上下限では、100,000 個の結果のうち 9.8 % に、範囲外の数が含まれていました。範囲内に収まった結果も同じ確率では現れず、しかも見た目には何もおかしくありません。`cargo run --example shares` で確認できます。

## 使い方

```sh
cargo add randfixedsum rand
```

- `Reals::new(parts, total, limits)` は実数用で、すべての数に同じ上下限を使います。
- `Integers::new(total, limits)` は整数用で、数ごとに上下限を指定します。`count` は組み合わせが何通りあるかを返します。
- 一度準備すれば、`sample` を何度でも呼び出せます。`rand` 0.10 の任意の乱数生成器を使えます。
- 指定した上下限では合計を実現できない場合、`new` は、合計がどの範囲になければならないかを示すエラーを返します。

## 論文

すべての組み合わせが同じ確率になることの証明、丸めの影響の上限、そして乱数をその合計で割る方法の偏りの正確な値は、[Fernando Dilland](https://orcid.org/0009-0009-4639-2082) のプレプリント ["Uniform Random Vectors with a Fixed Sum: Proof, Rounding Errors and the Bias of Normalisation"](https://doi.org/10.5281/zenodo.25804147)（2026 年、英語）にまとめてあります。

論文またはこのクレートを引用するときは、[CITATION.cff](../CITATION.cff) を使ってください。

## 使う前に

- `Reals` は、部分ごとに異なる上下限を指定できません。それには、Python の [drs](https://pypi.org/project/drs/) のような別の手法が必要です。
- 実数の合計は、末尾の桁の丸めを除いて指定した値になります。0 と 1 の間の部分が 5 個から 5,000 個の標本 8,000 個では、返された順に足したときの最大の差は、合計の 2.2 × 10⁻¹⁶ 倍でした。正確に足した合計の差はもう少し大きく、5,000 個の部分で最大 5.1 × 10⁻¹⁵ 倍です。
- `Integers` のメモリと時間は、部分の数と、下限の合計を超えて分配する量との積に比例します。数百万を分配する場合、小さな差が問題にならなければ、`Reals` を使って丸めてください。どちらも、256 MB を超えるメモリが必要になる場合はエラーを返します。
- 上下限がない場合は、`rand_distr` にあるようなディリクレ分布で十分です。
- 秘密情報の生成や、賞品のある抽選には向きません。

4 コアのサーバーでは、実数 5 個の標本の生成に 0.2 µs、1,000 個では 40 µs かかりました。

## テスト方法

- 実数：部分が 2 個から 200 個の場合について、ある部分、最大の部分、最小の部分がいくつかの境界を下回る確率を、Python で分数を使って計算した厳密な値と照合しています。
- 無作為に選んで条件に合わないものを捨てる、遅くて単純な方法とも、部分が 2 個から 5 個の場合で比較しています。
- 整数：すべての組み合わせの一覧と照合し、どれも同じ頻度で現れることを確かめています。
- 通常の計算では数値型に収まらない、部分が最大 100,000 個の場合も確認しています。

手法は、ドキュメントと [Emberson, Stafford and Davis (2010)](https://www-users.cs.york.ac.uk/rd17/papers/WATERS2010RandFixedSum.pdf) で解説しています。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートは `rand_core` だけです。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/randfixedsum/discussions) をご利用ください。

## ライセンス

[randfixedsum](https://github.com/fernandodilland/randfixedsum) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

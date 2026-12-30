# randfixedsum

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![crates.io downloads](https://img.shields.io/crates/d/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![docs.rs](https://img.shields.io/docsrs/randfixedsum?style=social&logo=docsdotrs)](https://docs.rs/randfixedsum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/randfixedsum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/randfixedsum/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804147-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804147)

Zufallszahlen, die eine Gesamtsumme ergeben, jede zwischen zwei Grenzen, wobei alle
Kombinationen gleich wahrscheinlich sind.

Dies ist eine unabhängige Implementierung dessen, was
[randfixedsum](https://www.mathworks.com/matlabcentral/fileexchange/9700) von Roger Stafford in
MATLAB tut. Sie kann auch ganze Zahlen.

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

Es ist für Simulationen, Testdaten, Spiele und um die Last eines Tests auf Tasks zu verteilen.

Die übliche Abkürzung ist, die Zahlen zu ziehen und durch ihre Summe zu teilen. Mit den
Grenzen des Beispiels hatten 9,8 % von 100.000 Ergebnissen eine Zahl außerhalb davon. Die
innerhalb liegenden sind auch nicht gleich wahrscheinlich, und nichts wirkt falsch. Du kannst
es mit `cargo run --example shares` sehen.

## Verwendung

```sh
cargo add randfixedsum rand
```

- `Reals::new(parts, total, limits)` ist für reelle Zahlen, alle mit denselben Grenzen.
- `Integers::new(total, limits)` ist für ganze Zahlen, jede mit eigenen Grenzen. `count` sagt,
  wie viele Kombinationen es gibt.
- Bereite es einmal vor und rufe `sample` viele Male auf. Es akzeptiert jeden Generator von
  `rand` 0.10.
- Wenn die Gesamtsumme mit diesen Grenzen nicht möglich ist, gibt `new` einen Fehler zurück,
  der sagt, zwischen welchen Werten sie liegen muss.

## Artikel

Der Beweis, dass alle Kombinationen gleich wahrscheinlich sind, eine Schranke für die
Wirkung der Rundung und die genaue Verzerrung, wenn man Zufallszahlen durch ihre Summe
teilt, stehen in einem Preprint von
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Uniform Random Vectors with a Fixed Sum: Proof, Rounding Errors and the Bias of Normalisation"](https://doi.org/10.5281/zenodo.25804147), 2026 (auf Englisch).

Um den Artikel oder dieses Crate zu zitieren, verwende [CITATION.cff](../CITATION.cff).

## Bevor du es verwendest

- `Reals` akzeptiert keine unterschiedlichen Grenzen je Teil. Dafür braucht es eine andere
  Methode, etwa die von [drs](https://pypi.org/project/drs/) in Python.
- Die reellen Zahlen ergeben die Gesamtsumme bis auf die Rundung der letzten Stellen. In 8.000
  Stichproben mit 5 bis 5.000 Teilen zwischen 0 und 1, in der ausgegebenen Reihenfolge addiert,
  war die größte Abweichung das 2,2 × 10⁻¹⁶-Fache der Gesamtsumme. Ihre exakte Summe weicht
  etwas mehr ab: bis zum 5,1 × 10⁻¹⁵-Fachen bei 5.000 Teilen.
- `Integers` braucht Speicher und Zeit im Verhältnis zu den Teilen mal dem, was über die
  unteren Grenzen hinaus zu verteilen ist. Um Millionen zu verteilen, nimm `Reals` und runde,
  wenn eine kleine Abweichung keine Rolle spielt. Beide geben einen Fehler zurück, wenn sie
  mehr als 256 MB bräuchten.
- Wenn du keine Grenzen hast, genügt eine Dirichlet-Verteilung, etwa die von `rand_distr`.
- Es ist nicht für Geheimnisse oder Lotterien.

Auf einem Server mit 4 Kernen dauerte eine Stichprobe von 5 reellen Zahlen 0,2 µs, eine von
1.000 dauerte 40 µs.

## Wie es getestet wird

- Reelle Zahlen: mit 2 bis 200 Teilen die Wahrscheinlichkeit, dass ein Teil, der größte und der
  kleinste unter verschiedenen Grenzen liegen, gegen die exakten Werte, die in Python mit
  Brüchen berechnet wurden.
- Außerdem gegen eine langsame und einfache Methode, die zufällig zieht und verwirft, was nicht
  passt, mit 2 bis 5 Teilen.
- Ganze Zahlen: gegen eine Liste aller Kombinationen, die gleich oft vorkommen müssen.
- Mit bis zu 100.000 Teilen, wo die üblichen Rechnungen nicht in eine Zahl passen.

Die Methode wird in der Dokumentation und in
[Emberson, Stafford und Davis (2010)](https://www-users.cs.york.ac.uk/rd17/papers/WATERS2010RandFixedSum.pdf)
erklärt.

## Minimal unterstützte Rust-Version

Rust 1.88. Das Crate hängt nur von `rand_core` ab.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/randfixedsum/discussions) für
Fragen.

## Lizenz

[randfixedsum](https://github.com/fernandodilland/randfixedsum) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

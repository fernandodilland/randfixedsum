# randfixedsum

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![crates.io downloads](https://img.shields.io/crates/d/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![docs.rs](https://img.shields.io/docsrs/randfixedsum?style=social&logo=docsdotrs)](https://docs.rs/randfixedsum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/randfixedsum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/randfixedsum/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804147-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804147)

Números al azar que suman un total, cada uno entre dos límites, y con todas las combinaciones
igual de probables.

Es una implementación independiente de lo que hace en MATLAB
[randfixedsum](https://www.mathworks.com/matlabcentral/fileexchange/9700), de Roger Stafford. También tiene números enteros.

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

Sirve para simulaciones, datos de prueba, juegos, y para repartir la carga de una prueba entre
tareas.

El atajo de siempre es sortear los números y dividirlos entre lo que suman. Con los límites del
ejemplo, el 9.8 % de 100,000 resultados tuvo un número fuera de ellos. Los que quedan dentro
tampoco son igual de probables, y nada parece estar mal. Puedes verlo con
`cargo run --example shares`.

## Uso

```sh
cargo add randfixedsum rand
```

- `Reals::new(partes, total, límites)` es para números reales, con los mismos límites.
- `Integers::new(total, límites)` es para números enteros, cada uno con sus límites. `count` dice
  cuántas combinaciones hay.
- Prepáralo una vez y llama a `sample` muchas veces. Acepta cualquier generador de `rand` 0.10.
- Si el total no es posible con esos límites, `new` devuelve un error que dice entre cuáles tiene
  que estar.

## Artículo

La demostración de que todas las combinaciones son igual de probables, un límite para el
efecto del redondeo y el sesgo exacto de dividir números al azar entre su suma están en un
preprint de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Uniform Random Vectors with a Fixed Sum: Proof, Rounding Errors and the Bias of Normalisation"](https://doi.org/10.5281/zenodo.25804147), 2026 (en inglés).

Para citar el artículo o esta librería, usa [CITATION.cff](../CITATION.cff).

## Antes de usarla

- `Reals` no acepta límites distintos para cada parte. Eso necesita otro método, como el de
  [drs](https://pypi.org/project/drs/) en Python.
- Los números reales suman el total salvo por el redondeo de las últimas cifras. En 8,000
  muestras de 5 a 5,000 partes entre 0 y 1, sumadas en el orden en que salen, la mayor
  diferencia fue de 2.2 × 10⁻¹⁶ del total. Su suma exacta difiere un poco más: hasta 5.1 × 10⁻¹⁵
  con 5,000 partes.
- `Integers` ocupa memoria y tiempo en proporción a las partes multiplicadas por lo que hay que
  repartir sobre los límites más bajos. Para repartir millones, usa `Reals` y redondea, si no
  importa una diferencia pequeña. Los dos devuelven un error si necesitarían más de 256 MB.
- Si no tienes límites, basta con una distribución de Dirichlet, como la de `rand_distr`.
- No es para secretos ni para sorteos con premio.

En un servidor de 4 núcleos, una muestra de 5 números reales tomó 0.2 µs, y una de 1,000, 40 µs.

## Cómo se prueba

- Números reales: con 2 a 200 partes, la probabilidad de que una parte, la mayor y la menor queden
  debajo de varios límites, contra los valores exactos, calculados con fracciones en Python.
- También contra un método lento y sencillo, que sortea y descarta lo que no cabe, con 2 a 5
  partes.
- Números enteros: contra una lista de todas las combinaciones, que tienen que salir las mismas
  veces.
- Con hasta 100,000 partes, donde las cuentas de siempre no caben en un número.

El método está explicado en la documentación y en
[Emberson, Stafford y Davis (2010)](https://www-users.cs.york.ac.uk/rd17/papers/WATERS2010RandFixedSum.pdf).

## Versión mínima de Rust

Rust 1.88. Solo depende de `rand_core`.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/randfixedsum/discussions) para las preguntas.

## Licencia

[randfixedsum](https://github.com/fernandodilland/randfixedsum) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

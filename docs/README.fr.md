# randfixedsum

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![crates.io downloads](https://img.shields.io/crates/d/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![docs.rs](https://img.shields.io/docsrs/randfixedsum?style=social&logo=docsdotrs)](https://docs.rs/randfixedsum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/randfixedsum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/randfixedsum/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804147-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804147)

Des nombres aléatoires dont la somme est un total donné, chacun compris entre deux limites, et
avec toutes les combinaisons également probables.

C'est une implémentation indépendante de ce que fait dans MATLAB
[randfixedsum](https://www.mathworks.com/matlabcentral/fileexchange/9700), de Roger Stafford. Elle gère aussi les nombres entiers.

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

Il sert aux simulations, aux données de test, aux jeux, et à répartir la charge d'un test entre
des tâches.

Le raccourci habituel consiste à tirer les nombres et à les diviser par leur somme. Avec les
limites de l'exemple, 9,8 % de 100 000 résultats contenaient un nombre hors de ces limites. Ceux
qui restent à l'intérieur ne sont pas non plus également probables, et rien ne semble anormal.
Vous pouvez le voir avec `cargo run --example shares`.

## Utilisation

```sh
cargo add randfixedsum rand
```

- `Reals::new(parts, total, limits)` est destiné aux nombres réels, tous avec les mêmes limites.
- `Integers::new(total, limits)` est destiné aux nombres entiers, chacun avec ses propres
  limites. `count` indique combien il y a de combinaisons.
- Préparez-le une fois et appelez `sample` autant de fois que nécessaire. Il accepte n'importe
  quel générateur de `rand` 0.10.
- Si le total est impossible avec ces limites, `new` renvoie une erreur qui indique entre quelles
  valeurs il doit se trouver.

## Article

La démonstration que toutes les combinaisons sont également probables, une borne de l'effet
de l'arrondi et le biais exact de la division de nombres aléatoires par leur somme se
trouvent dans une prépublication de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082) : ["Uniform Random Vectors with a Fixed Sum: Proof, Rounding Errors and the Bias of Normalisation"](https://doi.org/10.5281/zenodo.25804147), 2026 (en anglais).

Pour citer l'article ou ce crate, utilisez [CITATION.cff](../CITATION.cff).

## Avant de l'utiliser

- `Reals` n'accepte pas de limites différentes pour chaque part. Il faut pour cela une autre
  méthode, comme celle de [drs](https://pypi.org/project/drs/) en Python.
- La somme des nombres réels donne le total, à l'arrondi des derniers chiffres près. Sur 8 000
  échantillons de 5 à 5 000 parts entre 0 et 1, additionnées dans l'ordre où elles sortent, le
  plus grand écart était de 2,2 × 10⁻¹⁶ du total. Leur somme exacte s'en écarte un peu plus :
  jusqu'à 5,1 × 10⁻¹⁵ avec 5 000 parts.
- `Integers` consomme de la mémoire et du temps en proportion du nombre de parts multiplié par ce
  qu'il reste à répartir au-dessus des limites basses. Pour répartir des millions, utilisez
  `Reals` et arrondissez, si un petit écart n'a pas d'importance. Les deux renvoient une erreur
  s'ils devaient utiliser plus de 256 Mo.
- Si vous n'avez pas de limites, une distribution de Dirichlet, comme celle de `rand_distr`,
  suffit.
- Il n'est pas fait pour des secrets ni pour des loteries.

Sur un serveur à 4 cœurs, un échantillon de 5 nombres réels a pris 0,2 µs, et un de 1 000,
40 µs.

## Comment il est testé

- Nombres réels : avec 2 à 200 parts, la probabilité qu'une part, la plus grande et la plus
  petite soient inférieures à plusieurs seuils, face aux valeurs exactes, calculées avec des
  fractions en Python.
- Également face à une méthode lente et simple, qui tire au hasard et rejette ce qui ne convient
  pas, avec 2 à 5 parts.
- Nombres entiers : face à la liste de toutes les combinaisons, qui doivent apparaître aussi
  souvent les unes que les autres.
- Avec jusqu'à 100 000 parts, là où les calculs habituels ne tiennent pas dans un nombre.

La méthode est expliquée dans la documentation et dans
[Emberson, Stafford et Davis (2010)](https://www-users.cs.york.ac.uk/rd17/papers/WATERS2010RandFixedSum.pdf).

## Version minimale de Rust prise en charge

Rust 1.88. Le crate ne dépend que de `rand_core`.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/randfixedsum/discussions) pour
vos questions.

## Licence

[randfixedsum](https://github.com/fernandodilland/randfixedsum) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

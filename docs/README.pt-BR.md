# randfixedsum

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![crates.io downloads](https://img.shields.io/crates/d/randfixedsum?style=social&logo=rust)](https://crates.io/crates/randfixedsum)
[![docs.rs](https://img.shields.io/docsrs/randfixedsum?style=social&logo=docsdotrs)](https://docs.rs/randfixedsum)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/randfixedsum/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/randfixedsum/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25804147-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25804147)

Números aleatórios que somam um total, cada um entre dois limites, com todas as combinações
igualmente prováveis.

É uma implementação independente do que o
[randfixedsum](https://www.mathworks.com/matlabcentral/fileexchange/9700), de Roger Stafford, faz no MATLAB. Ela também tem números inteiros.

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

Serve para simulações, dados de teste, jogos e para dividir a carga de um teste entre tarefas.

O atalho habitual é sortear os números e dividi-los pelo que eles somam. Com os limites do
exemplo, 9,8 % de 100.000 resultados tiveram um número fora deles. Os que ficam dentro também
não são igualmente prováveis, e nada parece estar errado. Você pode ver isso com
`cargo run --example shares`.

## Uso

```sh
cargo add randfixedsum rand
```

- `Reals::new(parts, total, limits)` é para números reais, todos com os mesmos limites.
- `Integers::new(total, limits)` é para números inteiros, cada um com seus próprios limites.
  `count` diz quantas combinações existem.
- Prepare uma vez e chame `sample` muitas vezes. Ele aceita qualquer gerador do `rand` 0.10.
- Se o total não é possível com esses limites, `new` devolve um erro que diz entre quais ele
  precisa estar.

## Artigo

A demonstração de que todas as combinações são igualmente prováveis, um limite para o efeito
do arredondamento e o viés exato de dividir números aleatórios pela sua soma estão em um
preprint de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Uniform Random Vectors with a Fixed Sum: Proof, Rounding Errors and the Bias of Normalisation"](https://doi.org/10.5281/zenodo.25804147), 2026 (em inglês).

Para citar o artigo ou este crate, use [CITATION.cff](../CITATION.cff).

## Antes de usar

- `Reals` não aceita limites diferentes para cada parte. Isso exige outro método, como o do
  [drs](https://pypi.org/project/drs/) em Python.
- Os números reais somam o total, salvo pelo arredondamento dos últimos dígitos. Em 8.000
  amostras de 5 a 5.000 partes entre 0 e 1, somadas na ordem em que saem, a maior diferença foi
  de 2,2 × 10⁻¹⁶ do total. A sua soma exata difere um pouco mais: até 5,1 × 10⁻¹⁵ com 5.000
  partes.
- `Integers` usa memória e tempo em proporção às partes multiplicadas pelo que há para
  repartir acima dos limites mais baixos. Para repartir milhões, use `Reals` e arredonde, se
  uma pequena diferença não importa. Os dois devolvem um erro se fossem precisar de mais de
  256 MB.
- Se você não tem limites, uma distribuição de Dirichlet, como a do `rand_distr`, é
  suficiente.
- Não serve para segredos nem para loterias.

Em um servidor com 4 núcleos, uma amostra de 5 números reais levou 0,2 µs, e uma de 1.000,
40 µs.

## Como é testado

- Números reais: com 2 a 200 partes, a probabilidade de uma parte, a maior e a menor ficarem
  abaixo de vários limites, contra os valores exatos, calculados com frações em Python.
- Também contra um método lento e simples, que sorteia ao acaso e descarta o que não cabe, com
  2 a 5 partes.
- Números inteiros: contra uma lista de todas as combinações, que precisam aparecer com a mesma
  frequência.
- Com até 100.000 partes, em que os cálculos habituais não cabem em um número.

O método é explicado na documentação e em
[Emberson, Stafford e Davis (2010)](https://www-users.cs.york.ac.uk/rd17/papers/WATERS2010RandFixedSum.pdf).

## Versão mínima de Rust suportada

Rust 1.88. O crate depende apenas de `rand_core`.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/randfixedsum/discussions) para
perguntas.

## Licença

O [randfixedsum](https://github.com/fernandodilland/randfixedsum) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

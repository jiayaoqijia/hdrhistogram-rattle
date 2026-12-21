# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `hdrhistogram`

Copyright 2016, Jon Gjengset, and the crate's other authors, under the [MIT](licenses/hdrhistogram/LICENSE-MIT) or the
[Apache 2.0](licenses/hdrhistogram/LICENSE-APACHE) license.

| Files | Follow |
|:--|:--|
| `hdrhistogram/src/lib.rt` | `src/lib.rs` of version 7.6.0: the interface, the conditions for an error and their order, and the steps of `mean` and `stdev`, so that floats are the same |
| `hdrhistogram/src/layout.rt` | The same: which values share a bucket, and that leading zeros give its number |
| `hdrhistogram/src/errors.rt` | `src/errors/mod.rs`: the kinds of errors and their text |
| `hdrhistogram/src/iterators.rt` | `src/iterators`: which items there are |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## HdrHistogram

The crate is a port of Gil Tene's [HdrHistogram](https://github.com/HdrHistogram/HdrHistogram) in Java, which is in the
public domain. No code was taken from there directly.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.

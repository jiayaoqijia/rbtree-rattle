# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere.

## Rust's `BTreeMap`

`rbtree/src/lib.rt` and `rbtree/src/iter.rt` follow the interface of `std::collections::BTreeMap`: the names, the
signatures and what each method does. The code inside is new, and no source of Rust's library is in this repository.

## The algorithm

Red-black trees are from L. J. Guibas and R. Sedgewick, "A dichromatic framework for balanced trees" (1978), and from
R. Bayer's symmetric binary B-trees (1972). The cases of insertion and removal are those of the textbooks. The code is
new, and nothing in it is copied from Linux, nginx or a crate.

## The Rust crate `rbtree`

`tests/oracle` and `bench/rust` depend on [`rbtree`](https://crates.io/crates/rbtree) 0.2.0, which is under the Apache
License 2.0 or the MIT license, as you choose. `cargo` downloads it. No copy of it is in this repository.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.

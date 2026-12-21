<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">rbtree-rattle</h1>

<p align="center">
  <strong>A sorted map in a red-black tree, proved correct</strong>
  <br />
  With the interface of Rust's <a href="https://doc.rust-lang.org/std/collections/struct.BTreeMap.html"><code>BTreeMap</code></a>, written in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/BTreeMap-278%2C629%20replay%20cases-blue" alt="BTreeMap oracle, 278,629 replay cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **Tested, but not proved:** that it does what Rust's `BTreeMap` does, that pairs are dropped once, and that
> `root_place` and `node_at` show the tree as it is. **Not claimed:** how long a call takes. `BTreeMap` is faster in
> nearly all [benchmarks](#benchmarks). **Missing:** `iter_mut`, `entry`, `Clone` and [others](#what-is-missing).

A red-black tree keeps pairs in the order of their keys, and finds, adds and removes one in a few steps. Each node has
a colour, and rules about the colours keep the tree low. Linux has one in `lib/rbtree.c`, and its timers use it. nginx
has one in `src/core/ngx_rbtree.c`, and its timers do too. Removing a node is the hard part, since it can break the
rules in several ways, and each has its own repair.

```rust
use rbtree::RBTree;
use std::ops::Bound::{Excluded, Included};

let mut prices = RBTree::new();
prices.insert("pear", 4);
prices.insert("apple", 3);
prices.insert("cherry", 9);
assert!(prices.insert("apple", 5) == Some(3));
assert!(prices.first_key_value() == Some((&"apple", &5)));

for (name, price) in &prices {
    println!("{name}: {price}");  // apple, cherry, pear
}

let mut squares = RBTree::new();
for i in 0..1000u64 {
    squares.insert(i * i, i);
}
let mut between = squares.range((Included(&100), Excluded(&170)));
assert!(between.next() == Some((&100, &10)));
assert!(between.next_back() == Some((&169, &13)));
```

| Claim | Basis |
|:--|:--|
| Each method does what its contract says, never panics and always ends | **Proved**, for every map and key |
| The nodes make a red-black tree after every method | **Proved** |
| For `n` pairs, `comparisons` returns at most 2 log₂(n + 1) | **Proved** |
| 278,629 replay cases using `BTreeMap` and the empty-range convention below | **Tested** |
| It's slower than `BTreeMap` at nearly everything, and slower than the crate `rbtree` at removing | **Measured** |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

## Features

- **Proved for every key and value type**, not only for tested ones.
- **No `unsafe` and no pointers**: the nodes are in one `Vec`, and a link is an index.
- **The interface of `BTreeMap`**, without [some parts](#what-is-missing).
- **Iterators from both ends**, and ranges of keys, proved as well.
- **Keys that are looked up by a borrowed form**, such as a `String` by a `&str`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/rbtree-rattle.git
cd rbtree-rattle

bazel build //...
bazel run //example

# Write the test cases with Rust's BTreeMap, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/rbtree.txt)
wc -l tests/vectors/rbtree.txt
bazel run //tests/vector_test -- "$PWD/tests/vectors/rbtree.txt"
```

The first build also checks the proofs of Rattle's standard library, which takes about half an hour on 8 cores. The
last command prints `316686 passed, 0 failed`.

With Rust alone, you can write the test cases and run the Rust side of the benchmarks, but not this map:

```bash
git clone https://github.com/jiayaoqijia/rbtree-rattle.git
cd rbtree-rattle
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/rbtree.txt)
(cd bench/rust && cargo run --release --bin btree_map)
```

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "rbtree_rattle")
local_path_override(module_name = "rbtree_rattle", path = "../rbtree-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@rbtree_rattle//rbtree",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a map as the
list of its pairs, in the order of their keys. [`rbtree/specs/Lib.antt`](rbtree/specs/Lib.antt) says what each method
does to that list. This is all of `insert`, where `query` compares the new key with another one:

```
inserted _ new [] = [ new ]
inserted query new (pair ∷ rest) =
    pick (query pair.0)
      (new ∷ pair ∷ rest)              -- the new key is less: it goes here
      ((pair.0, new.1) ∷ rest)         -- it's equal: the pair gets the new value
      (pair ∷ inserted query new rest) -- it's greater: go on
```

and this is what a caller of `insert` gets:

```
ensures { result ≡ value_of (found (K-Ord.cmp key) self.old) }
ensures inserts { self.new ≡ specs.inserted (K-Ord.cmp key) (key, value) self.old }
```

```mermaid
flowchart LR
    src["<b>rbtree/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>rbtree/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>rbtree/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `insert` | If the key is there, its value changes and the old one comes back. Otherwise the pair goes to its place in the order. |
| `get`, `get_key_value`, `contains_key` | They find the pair whose key is equal, if there is one. |
| `get_mut` | The same, and what you write goes to this pair only. |
| `remove`, `remove_entry` | They take out that pair and no other, and return it. |
| `first_key_value`, `last_key_value`, `pop_first`, `pop_last` | They give the pair with the least or the greatest key. The last two take it out. |
| `iter`, `keys`, `values`, `into_iter` | They give each pair once, in the order of the keys or from the end, also in turn. Their `len` is exact. |
| `range` | It gives the pairs whose keys are between the two ends, in the same way. |
| `len`, `is_empty`, `clear` | They say how many pairs there are, and take out all of them. |
| `comparisons` | Its return value is at most 2 log₂(n + 1). The tests check the counter against the tree. |

After every method, the root is black, no red node has a red child, every way down passes the same number of black
nodes, the keys are in order, and each node of the vector is in the tree exactly once.
[`rbtree/specs/Lemmas.antt`](rbtree/specs/Lemmas.antt) has laws for callers, such as that `insert` changes nothing for
another key. [`example`](example) uses them to prove that a table of best scores never gets worse.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`rbtree/src/lib.rt`](rbtree/src/lib.rt) and [`rbtree/src/iter.rt`](rbtree/src/iter.rt),
  and the lists in [`rbtree/specs/Lib.antt`](rbtree/specs/Lib.antt). For ranges, add the last part of
  [`rbtree/specs/Walks.antt`](rbtree/specs/Walks.antt). For the shape, add `RedBlack` in
  [`rbtree/specs/Trees.antt`](rbtree/specs/Trees.antt).
- **Your keys.** Their `cmp` has to be a total order, and Rattle asks for the proof. A derive has it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left. Nor do the contracts say that pairs are dropped when they
go. The tests count that. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 777 | 697 | 7,309 |

That is about nine lines of proof for each line of code. They go in steps: what a repair does to the links of the
nodes, what that means for a tree, that the tree keeps its colours and its order, and that its list changes as the
contract says. A reader can skip them, since the build checks them. The contracts and the specification have to be read.

## Design

All nodes are in one `Vec`, and a node has the indices of its two children. This is the tree after `pear`, `apple`,
`fig` and `cherry` were inserted in that order. When a node goes, the last one moves into
its place, so there are no gaps and no list of free places.

```mermaid
flowchart TD
    subgraph tree["the tree"]
        f["<b>2: fig</b><br/>black"] --> a["<b>1: apple</b><br/>black"]
        f --> p["<b>0: pear</b><br/>black"]
        a --> c["<b>3: cherry</b><br/>red"]
    end
    subgraph nodes["nodes, a Vec"]
        direction LR
        n0["<b>0</b><br/>pear"]
        n1["<b>1</b><br/>apple<br/>right = 3"]
        n2["<b>2</b><br/>fig<br/>left = 1, right = 0"]
        n3["<b>3</b><br/>cherry"]
    end
    tree ~~~ nodes
    classDef black fill:#343a40,stroke:#1b1b1b,color:#ffffff
    classDef red fill:#ffc9c9,stroke:#c92a2a,color:#1b1b1b
    class f,a,p black
    class c red
```

- **No links to parents.** `insert` and `remove` go down by recursion and repair the tree on the way back. An iterator
  keeps the way down in a small vector, one for each end.
- **Left and right are one case.** Each repair takes the side as an argument, so there is one of each and not two.
- **Moving the last node** needs one more search, for the link that leads to it.

## API

| Part | Available |
|:--|:--|
| Create and size | `new`, `default`, `len`, `is_empty`, `clear` |
| One pair | `insert`, `get`, `get_mut`, `get_key_value`, `contains_key`, `remove`, `remove_entry` |
| The ends | `first_key_value`, `last_key_value`, `pop_first`, `pop_last` |
| All pairs | `iter`, `keys`, `values`, `into_iter`, `for` over `&map` and `map` |
| Some pairs | `range((start, end))`, with a `Bound<&K>` for each end |
| Not in `BTreeMap` | `comparisons`, and for tests `root_place` and `node_at` |

The names and what they do are those of Rust's `BTreeMap`, with one difference: `range` takes a pair of bounds only,
and gives no pairs if the start comes after the end, where `BTreeMap` panics.

### What is missing

- `iter_mut`, `values_mut`, `range_mut`, `entry`, `retain`, `append`, `split_off`, `first_entry`, `last_entry`,
  `into_keys` and `into_values`.
- `Clone`, `Debug`, `PartialEq`, `FromIterator`, `Extend` and indexing with `map[key]`.
- `range` with `a..b`, or over a borrowed form of the key.
- A method to shrink the vector’s capacity while keeping the map.

`iter` and `range` allocate two small vectors, which `BTreeMap` doesn't. `into_iter` takes the pairs out of the tree
one at a time.

## Use it with an AI model

[`skills/rbtree-rattle`](skills/rbtree-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/rbtree-rattle
/plugin install rbtree-rattle@rbtree-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/rbtree-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the timers in a sorted map, and prove that the one that runs next is the earliest.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`rbtree/src`](rbtree/src) | The code, with its contracts |
| [`rbtree/specs`](rbtree/specs) | The definitions that the contracts use, and laws for callers |
| [`rbtree/proofs`](rbtree/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what `BTreeMap` does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The test program replays 278,629 operations on trees of up to 400 pairs. It checks the answer and the remaining
pairs against a Rust oracle. The runs add and remove keys upwards, downwards and from both ends too.
Each run is done twice, with numbers as keys and with strings that are looked up by `&str`. The program that writes
the calls also makes them on the crate `rbtree` 0.2.0, where it has the same method, and stops if the two disagree. For
11,644 invalid ranges, the oracle records an empty answer without calling `BTreeMap::range`. Those ranges start
after their end or have two equal, excluded bounds. That leaves 266,985 other operations.

Then 38,057 runs add up to seven keys and take them out again. For up to five keys, that is every order of adding with
every order of removing. For six and seven, it is every order of removing after three orders of adding, and every
order of adding before removing upwards.

After every call, the program also walks through the nodes, and checks the colours, the order, the number of black
nodes on each way down, and that the longest search is as long as the tree is high and within the proved limit.

<details>
<summary><b>The build rejected 35 planted bugs</b></summary>

A contract can be proved and still say too little. As a check on that, the first 27 changes were checked one at a time.

- a double rotation leaves a red node on top
- a recolouring forgets the red sibling
- a removed black leaf isn't reported
- a rotation after a removal loses the colour of the top
- a repair stops one level too early
- a rotation drops a subtree
- a single rotation swaps two subtrees
- the root isn't made black
- `insert` goes left where it has to go right
- `insert` takes the new node for the root
- `get` and the other look-ups go left where they have to go right
- `comparisons` counts one too many
- `remove` goes left where it has to go right
- a node with two children is replaced by the greatest key below it, not by the next one
- the last node moves, and its parent keeps the old place
- the last node moves, and the map keeps the old place of the root
- `pop_first` takes the last pair
- `pop_last` takes the first pair
- `first_key_value` gives the last pair
- `contains_key` says the opposite
- `clear` leaves a root
- an iterator fails to stop when its two walks meet
- an iterator doesn't count down
- a range leaves out a start that is included
- a range lets in an end that is excluded
- a range goes left where it has to go right
- an iterator goes to the front to start from the back

A second review planted eight more bugs, each in a fresh copy. Each left an open contract goal or a proof
that failed on a particular value.

- `get_mut` returns the root’s pair even when the key is absent
- `last_key_value` returns the first pair
- a successful search returns the root’s position
- insertion of a duplicate reports the newly allocated position as the existing one
- an included upper bound rejects an equal key
- an excluded lower bound accepts an equal key
- cutting an end reports no node after removing one
- insertion starts the new node off black

For example, the failed proof of `get_mut` shows how the lookup can return no position while the root at
position zero still supplies a pair. The rerun of that mutation counts once.

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it. The first seven in the original set are in the repairs, whose own contracts
describe the same steps. So one more bug changed the code and its description in the same way: a removed black node
wasn't reported. Then the proof that every way down has the same number of black nodes was refused.

The build accepts a `node_at` that gives the wrong colour, since its contract promises nothing. The tests catch it.

</details>

## Benchmarks

Nanoseconds for one call with keys and values of 8 bytes, and the lower the better. The keys are in a random order.
`rbtree` is version 0.2.0 of the Rust crate, and the Rust columns were compiled by rustc 1.97 with LTO. A Rattle
program always needs a processor with AVX2, and Rust's default is any x86-64, so each has two columns.

| | This map | `BTreeMap`, with AVX2 | `BTreeMap`, as it comes | `rbtree`, with AVX2 | `rbtree`, as it comes |
|:--|--:|--:|--:|--:|--:|
| **100 pairs** | | | | | |
| `insert`, into a new map | 53.9 | 27.8 | **25.0** | 52.5 | 53.4 |
| `get`, the key is there | **7.0** | 11.6 | 11.5 | 8.1 | 7.8 |
| `get`, the key isn't there | **7.0** | 14.1 | 12.6 | 9.4 | 9.1 |
| `remove`, then `insert` | 268.7 | 107.3 | **104.9** | 174.5 | 168.3 |
| `pop_first`, then `insert` at the end | 167.7 | **49.3** | 50.8 | 96.6 | 96.5 |
| `iter`, for each pair | 5.1 | 3.4 | **1.9** | 3.3 | 3.3 |
| **1,000 pairs** | | | | | |
| `insert`, into a new map | 190.5 | 83.0 | **76.7** | 169.6 | 171.7 |
| `get`, the key is there | 59.2 | **48.5** | 60.2 | 65.6 | **48.5** |
| `get`, the key isn't there | 64.0 | 57.7 | **49.6** | 75.3 | 72.3 |
| `remove`, then `insert` | 402.5 | 165.8 | **164.8** | 270.3 | 269.7 |
| `pop_first`, then `insert` at the end | 273.9 | **79.8** | 83.8 | 151.6 | 147.1 |
| `iter`, for each pair | 4.4 | 3.3 | **1.8** | 6.8 | 6.7 |
| **100,000 pairs** | | | | | |
| `insert`, into a new map | 459.7 | 165.5 | **154.5** | 576.0 | 541.3 |
| `get`, the key is there | 208.2 | **140.4** | 143.9 | 353.8 | 348.1 |
| `get`, the key isn't there | 255.8 | 147.2 | **138.9** | 444.9 | 407.9 |
| `remove`, then `insert` | 980.7 | 308.1 | **300.3** | 839.1 | 743.6 |
| `pop_first`, then `insert` at the end | 605.9 | **117.2** | 127.9 | 384.6 | 372.7 |
| `iter`, for each pair | 14.2 | **5.5** | 5.6 | 38.6 | 39.4 |

These are the best of five runs on a shared cloud machine (Intel Xeon at 2.2 GHz), where other programs ran on most
cores, so small differences mean little.

**Rust's `BTreeMap` is faster at nearly everything.** It has several pairs in each node, so it follows fewer links.
Only a look-up among 100 pairs is faster here. Against the crate, this map looks up and inserts faster in the large
tree, and removes more slowly in all three. One likely reason is that it moves the last node into the gap, and first
searches for the link that leads to it.

`bazel run //bench` times this map. In `bench/rust`, `cargo run --release --bin btree_map` and `--bin rbtree_crate`
time the same source with the other two. For AVX2 in Rust, set `RUSTFLAGS="-C target-feature=+avx2"`. The crate's own
`insert` keeps two pairs with equal keys, so the benchmark calls its `replace_or_insert`.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Why not a port of a Rust crate?

The most used crate with red-black trees that I found, `intrusive-collections`, links values that the caller owns, and its
interface needs `unsafe`. The crates with a plain map have few users. So this follows the map that Rust programmers
know, and uses the crate `rbtree` as a second reference in the tests.

### Doesn't Rattle have a `BTreeMap`?

It does, and it's proved. Use that one unless you want a red-black tree, or a proved limit on the number of
comparisons.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //rbtree:rbtree.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/rbtree-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## Related work

- Rattle's standard library has a proved
  [`BTreeMap`](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/std/src/collections/btree_map),
  a B-tree, and its tests have a small
  [search tree](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/tests/programs/set) without colours.
- Red-black trees have been verified in other systems for many years, including in Coq and Isabelle.

## License and credits

rbtree-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface follows Rust's `BTreeMap`, whose authors have no part in this. The code and the proofs are new.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).

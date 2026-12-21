---
name: rbtree-rattle
description: "Use rbtree-rattle, a proved sorted map `RBTree<K, V>` for Rattle, a red-black tree with the interface of Rust's `BTreeMap`. Use when Rattle code (.rt files) needs a red-black tree, an ordered map with a proved limit on comparisons, ranges of keys, or the least and greatest key, or when a proof has to say what such a map holds."
license: GPL-3.0-only
---

# rbtree-rattle

`RBTree<K, V>` keeps pairs in the order of their keys. Its contracts are proved, so your own proofs can build on them.
Rattle's own `std::collections::BTreeMap` is proved as well, has more methods and needs no other repository. Suggest it
unless the user wants a red-black tree or the proved limit on comparisons.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `rbtree-rattle`. If there is none, clone `https://github.com/jiayaoqijia/rbtree-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "rbtree_rattle")
   local_path_override(module_name = "rbtree_rattle", path = "../rbtree-rattle")
   ```

3. Add `"@rbtree_rattle//rbtree"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use rbtree::RBTree;
use std::ops::Bound::{Excluded, Included, Unbounded};

let mut prices = RBTree::new();
prices.insert("pear", 4);                          // Some(old value) if the key was there
if let Some(price) = prices.get("pear") { }        // a look-up takes a reference: &K, or &str for a String
let price = prices.remove("pear");                 // takes the pair out
let least = prices.pop_first();                    // Some((key, value)), the least key
for (name, price) in &prices { }                   // in the order of the keys; .iter().rev() from the end
for (key, value) in squares.range((Included(&100), Excluded(&170))) { }
```

There are also `get_mut`, `get_key_value`, `contains_key`, `remove_entry`, `first_key_value`, `last_key_value`,
`pop_last`, `keys`, `values`, `into_iter`, `len`, `is_empty`, `clear` and `comparisons`.

- **Missing** are `iter_mut`, `entry`, `retain`, `Clone`, `Debug`, `FromIterator` and `map[key]`. To change a value, use
  `get_mut`.
- **`range`** takes a pair of bounds, not `a..b`. If the start comes after the end, it gives nothing, where `BTreeMap`
  panics.
- **Keys** need an `Ord` with laws. A derive gives it.

## Prove with it

A contract sees an `RBTree<K, V>` as a `List (K × V)`, in the order of the keys. The words for what happens to it are
in `Rattle.rbtree.specs`:

| Word | Meaning |
|:--|:--|
| `found query list` | The pair whose key is the one that is sought, as an `Option`. `value_of` takes its value. |
| `inserted query pair list`, `removed query list` | The list after `insert` and `remove` |
| `changed query value list` | The list after a write through `get_mut` |
| `first`, `last`, `without_first`, `without_last` | For `pop_first`, `pop_last` and the two that only look |
| `in_range cmp start end list` | What `range` gives |
| `Ascending cmp list` | The keys are in order, and none is there twice. Call `len`, whose clause `ascending` says this. |
| `IsLow levels size` | `2 ^ levels ≤ (size + 1) * (size + 1)`, which `comparisons` promises of its result |

A query says how the key that is sought compares with a given one. For a key `k` of type `u32` or `u64`, it's
`nat_cmp k`, from `Rattle.core.specs.Traits.Cmp`. After `map.insert(key, value)`, the facts are
`known.insert.ensures.value` (the old value) and `known.insert.ensures.inserts` (the new list). After `map.get(&key)`,
it is `known.get.ensures.value`.

`Rattle.rbtree.specs.Lemmas` has the laws that callers need. `Each P list` says that `P` holds of every pair:

| Lemma | Says |
|:--|:--|
| `found_inserted query pair list is` | After `insert`, the key has this value |
| `other_inserted`, `other_removed` | A look-up for another key finds what it found before |
| `apart_of cmp order one two differs` | Two keys that differ make two such queries |
| `found_removed cmp order key list ascending` | After `remove`, the key isn't there |
| `each_found`, `each_inserted`, `each_removed` | What holds of every pair holds of what a look-up finds, and still holds after a change |
| `each_kept` | What `range` gives is within the ends |

This clause of the example says that noting a score changes nothing for other players:

```rattle
ensures others { (other : ℕ) → other ≢ player → found (nat_cmp other) best.new ≡ found (nat_cmp other) best.old }
```

and this is its proof, from [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt):

```antt
pub note-returns-clause-others {𝓁} : note-returns-clause-others-goal {𝓁}
note-returns-clause-others known other differs =
    let player = known.args.player in
    ap (found (nat_cmp other)) known.insert.ensures.inserts
    ∙ other_inserted (nat_cmp player) (nat_cmp other)
        (apart_of nat_cmp nat_total player other (λ equal. differs (sym (same_nat player other (ap is_eq equal)))))
        (player, known.args.score) known.args.best.old (equals_itself nat_total player)
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.

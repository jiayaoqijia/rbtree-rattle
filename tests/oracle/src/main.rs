// Copyright 2026 The rbtree-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random and regular runs of calls on a map, with what Rust's `BTreeMap` gives and has after each call.
// Where the crate `rbtree` has the same call, this checks that it does the same.
//
// A line is `CALL A B = ANSWER LEFT`. ANSWER and LEFT are numbers with commas between them, and `-` is an empty
// list or no answer. LEFT has each key, followed by its value, in order. `new` starts a run. An end of a range is 0
// for none, 2 * KEY + 1 if the key is included, and 2 * KEY + 2 if it isn't.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::ops::Bound::{self, Excluded, Included, Unbounded};

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }
}

fn shown(items: &[usize]) -> String {
    if items.is_empty() {
        return "-".to_string();
    }
    let words: Vec<String> = items.iter().map(|x| x.to_string()).collect();
    words.join(",")
}

fn end(code: usize) -> Bound<usize> {
    if code == 0 {
        Unbounded
    } else if code % 2 == 1 {
        Included(code / 2)
    } else {
        Excluded(code / 2 - 1)
    }
}

// Whether `BTreeMap::range` panics for these ends.
fn is_backward(a: Bound<usize>, b: Bound<usize>) -> bool {
    match (a, b) {
        (Excluded(a), Excluded(b)) => a >= b,
        (Included(a) | Excluded(a), Included(b) | Excluded(b)) => a > b,
        _ => false,
    }
}

struct Both {
    map: BTreeMap<usize, usize>,
    tree: rbtree::RBTree<usize, usize>,
    out: String,
    backward: usize,
}

impl Both {
    fn new() -> Both {
        Both { map: BTreeMap::new(), tree: rbtree::RBTree::new(), out: String::new(), backward: 0 }
    }

    fn call(&mut self, name: &str, a: usize, b: usize) {
        let mut answer: Vec<usize> = Vec::new();
        let (map, tree) = (&mut self.map, &mut self.tree);
        match name {
            "new" => {
                *map = BTreeMap::new();
                *tree = rbtree::RBTree::new();
            }
            "insert" => {
                answer.extend(map.insert(a, b));
                // The crate's `insert` keeps both pairs.
                assert_eq!(tree.replace_or_insert(a, b), answer.first().copied());
            }
            "get" => {
                answer.extend(map.get(&a).copied());
                assert_eq!(tree.get(&a).copied(), answer.first().copied());
            }
            "get_mut" => {
                if let Some(value) = map.get_mut(&a) {
                    answer.push(*value);
                    *value = b;
                }
                if let Some(value) = tree.get_mut(&a) {
                    assert_eq!(*value, answer[0]);
                    *value = b;
                }
            }
            "get_key_value" => answer.extend(map.get_key_value(&a).map(|(k, v)| [*k, *v]).into_iter().flatten()),
            "contains_key" => {
                answer.push(map.contains_key(&a) as usize);
                assert_eq!(tree.contains_key(&a) as usize, answer[0]);
            }
            "first" => {
                answer.extend(map.first_key_value().map(|(k, v)| [*k, *v]).into_iter().flatten());
                assert_eq!(tree.get_first(), map.first_key_value());
            }
            "last" => {
                answer.extend(map.last_key_value().map(|(k, v)| [*k, *v]).into_iter().flatten());
                assert_eq!(tree.get_last(), map.last_key_value());
            }
            "remove" => {
                answer.extend(map.remove(&a));
                assert_eq!(tree.remove(&a), answer.first().copied());
            }
            "remove_entry" => {
                answer.extend(map.remove_entry(&a).map(|(k, v)| [k, v]).into_iter().flatten());
                assert_eq!(tree.remove(&a), answer.get(1).copied());
            }
            "pop_first" => {
                let pair = map.pop_first();
                assert_eq!(tree.pop_first(), pair);
                answer.extend(pair.map(|(k, v)| [k, v]).into_iter().flatten());
            }
            "pop_last" => {
                let pair = map.pop_last();
                assert_eq!(tree.pop_last(), pair);
                answer.extend(pair.map(|(k, v)| [k, v]).into_iter().flatten());
            }
            "clear" => {
                map.clear();
                tree.clear();
            }
            "keys" => answer.extend(map.keys()),
            "keys_rev" => answer.extend(map.keys().rev()),
            "values" => answer.extend(map.values()),
            "values_rev" => answer.extend(map.values().rev()),
            "iter_rev" => answer.extend(map.iter().rev().flat_map(|(k, v)| [*k, *v])),
            // From both ends in turn.
            "iter_both" | "into_iter" => {
                let mut left = map.iter();
                loop {
                    answer.push(left.len());
                    let Some((k, v)) = left.next() else { break };
                    answer.extend([*k, *v]);
                    let Some((k, v)) = left.next_back() else { break };
                    answer.extend([*k, *v]);
                }
            }
            "range" | "range_rev" | "range_both" => {
                let (from, to) = (end(a), end(b));
                if is_backward(from, to) {
                    // `BTreeMap` panics here. The port gives no pairs.
                    self.backward += 1;
                } else if name == "range" {
                    answer.extend(map.range((from, to)).flat_map(|(k, v)| [*k, *v]));
                } else if name == "range_rev" {
                    answer.extend(map.range((from, to)).rev().flat_map(|(k, v)| [*k, *v]));
                } else {
                    let mut left = map.range((from, to));
                    loop {
                        let Some((k, v)) = left.next_back() else { break };
                        answer.extend([*k, *v]);
                        let Some((k, v)) = left.next() else { break };
                        answer.extend([*k, *v]);
                    }
                }
            }
            _ => panic!("no such call"),
        }
        let left: Vec<usize> = map.iter().flat_map(|(k, v)| [*k, *v]).collect();
        let other: Vec<usize> = tree.iter().flat_map(|(k, v)| [*k, *v]).collect();
        assert_eq!(left, other);
        assert_eq!(map.len(), tree.len());
        writeln!(self.out, "{name} {a} {b} = {} {}", shown(&answer), shown(&left)).unwrap();
    }
}

const ASKS: [&str; 16] = [
    "get", "get", "get_mut", "get_mut", "get_key_value", "contains_key", "first", "last", "keys", "keys_rev", "values",
    "values_rev", "iter_rev", "iter_both", "into_iter", "clear",
];

// `grows` calls in `28 + grows` insert a pair.
fn run(random: &mut Random, both: &mut Both, calls: usize, keys: usize, grows: usize) {
    both.call("new", 0, 0);
    for _ in 0..calls {
        let (a, b) = (random.below(keys), random.below(100));
        match random.below(28 + grows) {
            i @ 0..=14 => {
                let name = ASKS[i];
                let has_key = matches!(name, "get" | "get_mut" | "get_key_value" | "contains_key");
                both.call(name, if has_key { a } else { 0 }, if name == "get_mut" { b } else { 0 });
            }
            15 if random.below(8) == 0 => both.call("clear", 0, 0),
            16 | 17 => both.call("range", random.below(2 * keys + 2), random.below(2 * keys + 2)),
            18 => both.call("range_rev", random.below(2 * keys + 2), random.below(2 * keys + 2)),
            19 => both.call("range_both", random.below(2 * keys + 2), random.below(2 * keys + 2)),
            20..=22 => both.call("remove", a, 0),
            23 | 24 => both.call("remove_entry", a, 0),
            25 => both.call("pop_first", 0, 0),
            26 => both.call("pop_last", 0, 0),
            _ => both.call("insert", a, b),
        }
    }
}

// Up, down, or from both ends to the middle.
fn regular(which: usize, n: usize) -> Vec<usize> {
    match which {
        0 => (0..n).collect(),
        1 => (0..n).rev().collect(),
        _ => (0..n).map(|i| if i % 2 == 0 { i / 2 } else { n - 1 - i / 2 }).collect(),
    }
}

fn main() {
    let mut random = Random(20261221);
    let mut both = Both::new();
    for i in 0..5000 {
        let keys = 2 + random.below(30);
        run(&mut random, &mut both, 50, keys, if i % 2 == 0 { 4 } else { 24 });
    }
    // Larger trees.
    for _ in 0..20 {
        run(&mut random, &mut both, 1000, 400, 40);
    }
    for add in 0..3 {
        for remove in 0..3 {
            both.call("new", 0, 0);
            for key in regular(add, 200) {
                both.call("insert", key, key + 1);
            }
            for key in regular(remove, 200) {
                both.call("remove", key, 0);
            }
        }
    }
    eprintln!("{} backward ranges, where `BTreeMap` panics", both.backward);
    print!("{}", both.out);
}

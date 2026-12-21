// Copyright 2026 The rbtree-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the runs of calls in the files named on the command line, which tests/oracle wrote. It compares what
// each call gives and leaves with what Rust's `BTreeMap` gave and had, and looks at the tree itself. Each run is
// done twice: with numbers as keys, and with strings that are looked up by `&str`. Then it adds up to seven keys
// and takes them out again in every order.

use rbtree::RBTree;
use std::ops::Bound::{self, Excluded, Included, Unbounded};
use std::rc::Rc;

struct Call<'a> {
    name: &'a [u8],
    a: usize,
    b: usize,
    answer: Vec<usize>,
    left: Vec<usize>,
}

fn number(shown: &[u8]) -> usize {
    let mut n = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

fn numbers(shown: &[u8]) -> Vec<usize> {
    let mut all: Vec<usize> = Vec::new();
    if shown == b"-" {
        return all;
    }
    let mut start = 0;
    let mut i = 0;
    while i <= shown.len() {
        if i == shown.len() || shown[i] == b',' {
            all.push(number(&shown[start..i]));
            start = i + 1;
        }
        i += 1;
    }
    all
}

// The words of a line.
fn words(line: &[u8]) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= line.len() {
        if i == line.len() || line[i] == b' ' {
            all.push(&line[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn call_of<'a>(line: &'a [u8]) -> Call<'a> {
    let w = words(line);
    Call { name: w[0], a: number(w[1]), b: number(w[2]), answer: numbers(w[4]), left: numbers(w[5]) }
}

// ---- The tree itself

// The number of black nodes on each way down, if the shape is right, and how many levels there are. The keys
// of the nodes go into `keys`, in order.
fn shape(s: &RBTree<usize, usize>, at: usize, above_is_red: bool, keys: &mut Vec<usize>) -> Option<(usize, usize)> {
    let Some((key, left, right, red)) = s.node_at(at) else {
        return if at == usize::MAX { Some((0, 0)) } else { None };
    };
    if above_is_red && red {
        return None;
    }
    let (one, high) = shape(s, left, red, keys)?;
    keys.push(*key);
    let (other, high_too) = shape(s, right, red, keys)?;
    if one != other {
        return None;
    }
    let levels = 1 + if high > high_too { high } else { high_too };
    Some((if red { one } else { one + 1 }, levels))
}

// Whether the tree is a red-black tree with these pairs, and searches are as short as the contract says.
fn is_sound(s: &RBTree<usize, usize>, pairs: &[usize]) -> bool {
    let n = pairs.len() / 2;
    let mut keys: Vec<usize> = Vec::new();
    let root = s.root_place();
    if let Some((_, _, _, true)) = s.node_at(root) {
        return false;
    }
    let Some((_, levels)) = shape(s, root, false, &mut keys) else { return false };
    if keys.len() != n || (1 << levels) > (n + 1) * (n + 1) {
        return false;
    }
    let mut i = 0;
    let mut most = 0;
    while i < n {
        if keys[i] != pairs[2 * i] {
            return false;
        }
        let steps = s.comparisons(&keys[i]);
        if steps > most {
            most = steps;
        }
        i += 1;
    }
    most == levels
}

// ---- Numbers as keys

fn contents(s: &RBTree<usize, usize>) -> Vec<usize> {
    let mut all: Vec<usize> = Vec::new();
    for (key, value) in s {
        all.push(*key);
        all.push(*value);
    }
    all
}

fn add(all: &mut Vec<usize>, pair: Option<(&usize, &usize)>) {
    if let Some((key, value)) = pair {
        all.push(*key);
        all.push(*value);
    }
}

fn add_owned(all: &mut Vec<usize>, pair: Option<(usize, usize)>) {
    if let Some((key, value)) = pair {
        all.push(key);
        all.push(value);
    }
}

fn end(code: usize, key: &usize) -> Bound<&usize> {
    if code == 0 {
        Unbounded
    } else if code % 2 == 1 {
        Included(key)
    } else {
        Excluded(key)
    }
}

fn end_key(code: usize) -> usize {
    if code == 0 { 0 } else { (code - 1) / 2 }
}

fn do_call(s: &mut RBTree<usize, usize>, call: &Call) -> Vec<usize> {
    let mut answer: Vec<usize> = Vec::new();
    let (name, a, b) = (call.name, call.a, call.b);
    if name == b"new" {
        *s = RBTree::new();
    } else if name == b"insert" {
        answer.extend(s.insert(a, b));
    } else if name == b"get" {
        if let Some(value) = s.get(&a) {
            answer.push(*value);
        }
    } else if name == b"get_mut" {
        if let Some(value) = s.get_mut(&a) {
            answer.push(*value);
            *value = b;
        }
    } else if name == b"get_key_value" {
        add(&mut answer, s.get_key_value(&a));
    } else if name == b"contains_key" {
        answer.push(s.contains_key(&a) as usize);
    } else if name == b"first" {
        add(&mut answer, s.first_key_value());
    } else if name == b"last" {
        add(&mut answer, s.last_key_value());
    } else if name == b"remove" {
        answer.extend(s.remove(&a));
    } else if name == b"remove_entry" {
        add_owned(&mut answer, s.remove_entry(&a));
    } else if name == b"pop_first" {
        add_owned(&mut answer, s.pop_first());
    } else if name == b"pop_last" {
        add_owned(&mut answer, s.pop_last());
    } else if name == b"clear" {
        s.clear();
    } else if name == b"keys" {
        for key in s.keys() {
            answer.push(*key);
        }
    } else if name == b"keys_rev" {
        for key in s.keys().rev() {
            answer.push(*key);
        }
    } else if name == b"values" {
        for value in s.values() {
            answer.push(*value);
        }
    } else if name == b"values_rev" {
        for value in s.values().rev() {
            answer.push(*value);
        }
    } else if name == b"iter_rev" {
        for (key, value) in s.iter().rev() {
            answer.push(*key);
            answer.push(*value);
        }
    } else if name == b"iter_both" {
        let mut left = s.iter();
        loop {
            answer.push(left.len());
            let Some((key, value)) = left.next() else { break };
            answer.push(*key);
            answer.push(*value);
            let Some((key, value)) = left.next_back() else { break };
            answer.push(*key);
            answer.push(*value);
        }
    } else if name == b"into_iter" {
        // There is no `clone`, so this fills another map.
        let mut copy: RBTree<usize, usize> = RBTree::new();
        for (key, value) in s.iter().rev() {
            copy.insert(*key, *value);
        }
        let mut left = copy.into_iter();
        loop {
            answer.push(left.len());
            let Some((key, value)) = left.next() else { break };
            answer.push(key);
            answer.push(value);
            let Some((key, value)) = left.next_back() else { break };
            answer.push(key);
            answer.push(value);
        }
    } else if name == b"range" {
        let (from, to) = (end_key(a), end_key(b));
        for (key, value) in s.range((end(a, &from), end(b, &to))) {
            answer.push(*key);
            answer.push(*value);
        }
    } else if name == b"range_rev" {
        let (from, to) = (end_key(a), end_key(b));
        for (key, value) in s.range((end(a, &from), end(b, &to))).rev() {
            answer.push(*key);
            answer.push(*value);
        }
    } else if name == b"range_both" {
        let (from, to) = (end_key(a), end_key(b));
        let mut left = s.range((end(a, &from), end(b, &to)));
        loop {
            let Some((key, value)) = left.next_back() else { break };
            answer.push(*key);
            answer.push(*value);
            let Some((key, value)) = left.next() else { break };
            answer.push(*key);
            answer.push(*value);
        }
        // It stays at its end.
        assert!(left.next() == None && left.next_back() == None);
    } else {
        panic!("no such call");
    }
    answer
}

fn passes(s: &mut RBTree<usize, usize>, call: &Call) -> bool {
    let answer = do_call(s, call);
    answer == call.answer
        && contents(s) == call.left
        && s.len() == call.left.len() / 2
        && s.is_empty() == call.left.is_empty()
        && is_sound(s, &call.left)
}

// ---- Strings as keys

fn spelled(key: usize) -> String {
    format!("key {key:04}")
}

fn read(key: &str) -> usize {
    number(&key.as_bytes()[4..])
}

// The calls that look up a key or change the map.
fn do_named(s: &mut RBTree<String, usize>, call: &Call) -> bool {
    let (name, a, b) = (call.name, call.a, call.b);
    let key = spelled(a);
    let mut answer: Vec<usize> = Vec::new();
    if name == b"new" {
        *s = RBTree::new();
    } else if name == b"insert" {
        answer.extend(s.insert(key, b));
    } else if name == b"get" {
        if let Some(value) = s.get(key.as_str()) {
            answer.push(*value);
        }
    } else if name == b"get_mut" {
        if let Some(value) = s.get_mut(key.as_str()) {
            answer.push(*value);
            *value = b;
        }
    } else if name == b"get_key_value" {
        if let Some((key, value)) = s.get_key_value(key.as_str()) {
            answer.push(read(key));
            answer.push(*value);
        }
    } else if name == b"contains_key" {
        answer.push(s.contains_key(key.as_str()) as usize);
    } else if name == b"remove" {
        answer.extend(s.remove(key.as_str()));
    } else if name == b"remove_entry" {
        if let Some((key, value)) = s.remove_entry(key.as_str()) {
            answer.push(read(&key));
            answer.push(value);
        }
    } else if name == b"pop_first" {
        if let Some((key, value)) = s.pop_first() {
            answer.push(read(&key));
            answer.push(value);
        }
    } else if name == b"pop_last" {
        if let Some((key, value)) = s.pop_last() {
            answer.push(read(&key));
            answer.push(value);
        }
    } else if name == b"clear" {
        s.clear();
    } else {
        return true;
    }
    let mut left: Vec<usize> = Vec::new();
    for (key, value) in &*s {
        left.push(read(key));
        left.push(*value);
    }
    answer == call.answer && left == call.left
}

fn replay(data: &[u8]) -> (usize, usize) {
    let mut s: RBTree<usize, usize> = RBTree::new();
    let mut named: RBTree<String, usize> = RBTree::new();
    let (mut passed, mut failed) = (0, 0);
    let mut start = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\n' {
            let line = &data[start..i];
            let call = call_of(line);
            let one = passes(&mut s, &call);
            let other = do_named(&mut named, &call);
            if one && other {
                passed += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    println!("failed: {}", String::from_utf8_lossy(line));
                }
            }
            start = i + 1;
        }
        i += 1;
    }
    (passed, failed)
}

// ---- Every order

// Moves to the next order of these numbers, or says that this was the last one.
fn next_order(order: &mut [usize]) -> bool {
    let n = order.len();
    let mut i = n;
    while i >= 2 && order[i - 2] >= order[i - 1] {
        i -= 1;
    }
    if i < 2 {
        return false;
    }
    let mut j = n - 1;
    while order[j] <= order[i - 2] {
        j -= 1;
    }
    order.swap(i - 2, j);
    order[i - 1..].reverse();
    true
}

fn up_to(n: usize) -> Vec<usize> {
    let mut all: Vec<usize> = Vec::new();
    for i in 0..n {
        all.push(i);
    }
    all
}

// The pairs that are left, from which keys are there.
fn pairs_of(there: &[bool]) -> Vec<usize> {
    let mut all: Vec<usize> = Vec::new();
    for i in 0..there.len() {
        if there[i] {
            all.push(i);
            all.push(i + 100);
        }
    }
    all
}

// Adds the keys in one order, removes them in another, and checks the map after each call.
fn there_and_back(adds: &[usize], removes: &[usize]) -> bool {
    let mut s: RBTree<usize, usize> = RBTree::new();
    let mut there = [false; 7];
    for &key in adds {
        there[key] = true;
        let left = pairs_of(&there);
        if s.insert(key, key + 100) != None || contents(&s) != left || !is_sound(&s, &left) {
            return false;
        }
    }
    for &key in removes {
        there[key] = false;
        let left = pairs_of(&there);
        if s.remove(&key) != Some(key + 100) || contents(&s) != left || !is_sound(&s, &left) {
            return false;
        }
    }
    s.is_empty()
}

// For up to five keys, every order of adding with every order of removing. For six and seven keys, every order of
// removing after adding upwards, downwards and from both ends, and every order of adding before removing upwards.
fn every_order() -> (usize, usize) {
    let (mut passed, mut failed) = (0, 0);
    for n in 1..6 {
        let mut adds = up_to(n);
        loop {
            let mut removes = up_to(n);
            loop {
                if there_and_back(&adds, &removes) { passed += 1 } else { failed += 1 }
                if !next_order(&mut removes) {
                    break;
                }
            }
            if !next_order(&mut adds) {
                break;
            }
        }
    }
    for n in 6..8 {
        let up = up_to(n);
        let mut down = up_to(n);
        down.reverse();
        let mut ends: Vec<usize> = Vec::new();
        for i in 0..n {
            ends.push(if i % 2 == 0 { i / 2 } else { n - 1 - i / 2 });
        }
        let mut order = up_to(n);
        loop {
            if there_and_back(&up, &order) { passed += 1 } else { failed += 1 }
            if there_and_back(&down, &order) { passed += 1 } else { failed += 1 }
            if there_and_back(&ends, &order) { passed += 1 } else { failed += 1 }
            if there_and_back(&order, &up) { passed += 1 } else { failed += 1 }
            if !next_order(&mut order) {
                break;
            }
        }
    }
    (passed, failed)
}

// Counts the clones of an `Rc` that are alive, so a value that is dropped twice or never shows.
fn counts() {
    let one = Rc::new(7u32);
    {
        let mut s: RBTree<usize, Rc<u32>> = RBTree::new();
        for i in 0..20 {
            s.insert(i, one.clone());
        }
        assert!(Rc::strong_count(&one) == 21);
        s.insert(19, one.clone());
        assert!(Rc::strong_count(&one) == 21);
        s.remove(&7);
        assert!(Rc::strong_count(&one) == 20);
        s.pop_first();
        s.pop_last();
        assert!(Rc::strong_count(&one) == 18);
        let mut left = s.into_iter();
        left.next();
        left.next_back();
        assert!(Rc::strong_count(&one) == 16);
    }
    assert!(Rc::strong_count(&one) == 1);
    let mut s: RBTree<Rc<u32>, u8> = RBTree::new();
    s.insert(one.clone(), 1);
    s.insert(one.clone(), 2);
    assert!(Rc::strong_count(&one) == 2);
    s.clear();
    assert!(Rc::strong_count(&one) == 1);
}

fn main() {
    counts();
    let (mut passed, mut failed) = every_order();
    let mut calls = 0;
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let (p, f) = replay(&data);
        calls += p + f;
        passed += p;
        failed += f;
    }
    println!("{passed} passed, {failed} failed");
    if calls == 0 || failed > 0 {
        std::process::exit(1);
    }
}

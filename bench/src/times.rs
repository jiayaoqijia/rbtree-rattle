// Copyright 2026 The rbtree-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a map. The three programs that include this file each say what `Map` is: see README.md.

use crate::Map;
use std::hint::black_box;
use std::time::Instant;

fn report(name: &str, start: Instant, steps: usize) {
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / steps as u64;
    println!("{:<34} {:>4}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn next(state: u64) -> u64 {
    state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

// Keys in a random order, all different.
fn keys(size: usize) -> Vec<u64> {
    let mut keys: Vec<u64> = Vec::new();
    let mut state: u64 = 20261221;
    for i in 0..size {
        keys.push(i as u64 * 2);
    }
    let mut i = size;
    while i > 1 {
        state = next(state);
        let j = (state >> 33) as usize % i;
        i -= 1;
        keys.swap(i, j);
    }
    keys
}

fn full(keys: &[u64]) -> Map<u64, u64> {
    let mut s: Map<u64, u64> = Map::new();
    for &key in keys {
        s.insert(key, key);
    }
    s
}

fn timed(size: usize, rounds: usize) {
    println!("{size} pairs");
    let keys = keys(size);
    let steps = rounds * size;

    let start = Instant::now();
    for _ in 0..rounds {
        black_box(full(black_box(&keys)));
    }
    report("insert, into a new map", start, steps);

    let mut s = full(&keys);
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..rounds {
        for key in &keys {
            if let Some(value) = s.get(black_box(key)) {
                sum = sum.wrapping_add(*value);
            }
        }
    }
    report("get, the key is there", start, steps);

    let start = Instant::now();
    for _ in 0..rounds {
        for key in &keys {
            if s.get(black_box(&(*key + 1))).is_some() {
                sum += 1;
            }
        }
    }
    report("get, the key isn't there", start, steps);

    let start = Instant::now();
    for _ in 0..rounds {
        for key in &keys {
            if let Some(value) = s.remove(black_box(key)) {
                s.insert(*key, value);
            }
        }
    }
    report("remove, then insert", start, steps);

    let start = Instant::now();
    for _ in 0..rounds {
        for _ in 0..size {
            if let Some((key, value)) = s.pop_first() {
                s.insert(key + 2 * size as u64, value);
            }
        }
    }
    report("pop_first, then insert at the end", start, steps);

    let start = Instant::now();
    for _ in 0..rounds {
        for (key, value) in black_box(&s).iter() {
            sum = sum.wrapping_add(*key ^ *value);
        }
    }
    report("iter, for each pair", start, steps);
    black_box(sum);
}

pub fn all() {
    timed(100, 40000);
    timed(1000, 4000);
    timed(100000, 20);
}

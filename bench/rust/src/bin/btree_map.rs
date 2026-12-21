// Copyright 2026 The rbtree-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../../src/times.rs"]
mod times;

pub use std::collections::BTreeMap as Map;

fn main() {
    times::all();
}

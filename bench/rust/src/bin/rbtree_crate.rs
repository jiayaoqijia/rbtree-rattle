// Copyright 2026 The rbtree-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../../src/times.rs"]
mod times;

// The crate's own `insert` keeps two pairs with equal keys, so this calls the one that doesn't.
pub struct Map<K: Ord, V>(rbtree::RBTree<K, V>);

impl<K: Ord, V> Map<K, V> {
    #[inline]
    pub fn new() -> Self {
        Map(rbtree::RBTree::new())
    }

    #[inline]
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.0.replace_or_insert(key, value)
    }
}

impl<K: Ord, V> std::ops::Deref for Map<K, V> {
    type Target = rbtree::RBTree<K, V>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<K: Ord, V> std::ops::DerefMut for Map<K, V> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

fn main() {
    times::all();
}

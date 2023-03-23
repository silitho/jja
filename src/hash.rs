//
// jja: swiss army knife for chess file formats
// src/hash.rs: Utilities for Zobrist Hashing
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};

use shakmaty::zobrist::{Zobrist64, ZobristHash};
use shakmaty::{Chess, EnPassantMode};

use crate::abk::SBookMoveEntry;
use crate::polyglot::BookEntry;

pub fn zobrist_hash(position: &Chess) -> u64 {
    position.zobrist_hash::<Zobrist64>(EnPassantMode::Legal).0
}

// Avoid duplicate hashing while using HashMap with Zobrist hashes.
pub struct ZobristHasher {
    value: u64,
}

impl Hasher for ZobristHasher {
    fn write(&mut self, _bytes: &[u8]) {
        unreachable!("ZobristHasher should only be used for u64 keys");
    }

    fn write_u64(&mut self, i: u64) {
        self.value = i;
    }

    fn finish(&self) -> u64 {
        self.value
    }
}

pub struct ZobristHasherBuilder;

impl Default for ZobristHasherBuilder {
    fn default() -> Self {
        Self
    }
}

impl BuildHasher for ZobristHasherBuilder {
    type Hasher = ZobristHasher;

    fn build_hasher(&self) -> Self::Hasher {
        ZobristHasher { value: 0 }
    }
}

pub type ZobristHashSet = HashMap<u64, (), ZobristHasherBuilder>;
pub type ZobristHashMap = HashMap<u64, Chess, ZobristHasherBuilder>;
pub type EpdHashMap = HashMap<u64, String, ZobristHasherBuilder>;
pub type BookEntryHashMap = HashMap<u64, Vec<BookEntry>, ZobristHasherBuilder>;
pub type SBookMoveEntryHashMap = HashMap<u64, Vec<SBookMoveEntry>, ZobristHasherBuilder>;

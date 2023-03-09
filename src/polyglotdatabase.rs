//
// jja: swiss army knife for chess file formats
// src/polyglotdatabase.rs: PolyGlot book file interface
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon PolyGlot 1.4 which is:
//     Copyright 2004-2006 Fabien Letouzey.
//     Licensed under the GNU General Public License, version 2.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs::File;
use std::io::{Error, Read, Seek, SeekFrom};

use shakmaty::{CastlingSide, Color, EnPassantMode, Position, Square};

use crate::polyglot::*;

pub struct PolyGlotDatabase {
    pub num_entries: usize,
    book: File,
}

impl PolyGlotDatabase {
    pub fn open(filename: &str) -> Result<Self, Error> {
        assert_eq!(std::mem::size_of::<BookEntry>(), BOOK_ENTRY_SIZE);

        let book = File::open(filename)?;
        let num_bytes = book.metadata()?.len();
        let num_entries = (num_bytes / BOOK_ENTRY_SIZE as u64) as usize;

        Ok(Self { num_entries, book })
    }

    pub fn close(&mut self) -> Result<(), Error> {
        Ok(())
    }

    pub fn lookup_moves(
        &mut self,
        position: &dyn Position,
    ) -> Result<Option<Vec<BookEntry>>, Error> {
        let key = self.book_hash(position);
        let offset = self.find_book_key(key)?;
        if offset.is_none() {
            return Ok(None);
        }

        // Read all book entries with the correct key. They're all stored
        // contiguously, so just scan through as long as the key matches.
        let mut book = Vec::new();
        let mut index = 0;
        let mut entry: BookEntry;
        let offset = offset.unwrap();
        loop {
            entry = self.read_book_entry(offset + index)?;
            if entry.key != key {
                break;
            }
            book.push(entry);
            index += 1;
        }

        if index == 0 {
            Ok(None)
        } else {
            Ok(Some(book))
        }
    }

    fn find_book_key(&mut self, target_key: u64) -> Result<Option<usize>, Error> {
        let mut high = self.num_entries;
        let mut low = 0;
        let mut mid;
        let mut entry;

        // Since the positions are all in sorted order, just binary search to find
        // the target key.
        while low < high {
            mid = (high + low) / 2;
            entry = self.read_book_entry(mid as usize)?;
            if target_key <= entry.key {
                high = mid;
            } else {
                low = mid + 1;
            }
        }

        entry = self.read_book_entry(low as usize)?;
        assert_eq!(high, low);

        if entry.key == target_key {
            Ok(Some(low))
        } else {
            Ok(None)
        }
    }

    fn read_book_entry(&mut self, index: usize) -> Result<BookEntry, Error> {
        let mut entry = BookEntry::default();
        let enptr = &mut entry;
        let offset = (index * 16) as u64;
        self.book.seek(SeekFrom::Start(offset))?;
        self.book.read_exact(unsafe {
            std::slice::from_raw_parts_mut(enptr as *mut BookEntry as *mut u8, 16)
        })?;
        entry.key = entry.key.to_be();
        entry.mv = entry.mv.to_be();
        entry.weight = entry.weight.to_be();
        entry.learn = entry.learn.to_be();
        Ok(entry)
    }

    fn book_hash(&self, position: &dyn Position) -> u64 {
        let mut hash = 0;

        for sq in 0..64 {
            let square = Square::new(sq);

            if position.board().piece_at(square).is_none() {
                continue;
            }

            let piece = position.board().piece_at(square).unwrap();
            let piece_idx = piece_index(piece) as usize;
            let index = 64usize * piece_idx + 8 * square.rank() as usize + square.file() as usize;

            hash ^= BOOK_RANDOM[PIECE_OFFSET + index];
        }

        let castles = position.castles();
        if castles.has(Color::White, CastlingSide::KingSide) {
            hash ^= BOOK_RANDOM[CASTLE_OFFSET + 0];
        }
        if castles.has(Color::White, CastlingSide::QueenSide) {
            hash ^= BOOK_RANDOM[CASTLE_OFFSET + 1];
        }
        if castles.has(Color::Black, CastlingSide::KingSide) {
            hash ^= BOOK_RANDOM[CASTLE_OFFSET + 2];
        }
        if castles.has(Color::Black, CastlingSide::QueenSide) {
            hash ^= BOOK_RANDOM[CASTLE_OFFSET + 3];
        }

        if let Some(ep_square) = position.ep_square(EnPassantMode::Legal) {
            hash ^= BOOK_RANDOM[EP_OFFSET + ep_square.file() as usize];
        }

        if position.turn() == Color::White {
            hash ^= BOOK_RANDOM[TURN_OFFSET];
        }

        hash
    }
}

//
// jja: swiss army knife for chess file formats
// src/polyglotbook.rs: PolyGlot book file interface
//
// Copyright (c) 2023 Ali Polatel <alip@chesswob.org>
// Based in part upon PolyGlot 1.4 which is:
//     Copyright 2004-2006 Fabien Letouzey.
//     Licensed under the GNU General Public License, version 2.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufReader, Error, Read, Seek, SeekFrom};
use std::path::Path;

use shakmaty::fen::Epd;
use shakmaty::san::San;
use shakmaty::{Chess, EnPassantMode, Position};

use crate::hash::{zobrist_hash, ZobristHashSet, ZobristHasherBuilder};
use crate::polyglot::*;

use termtree::Tree;

/// `PolyGlotBook` is a struct that represents a Polyglot opening book.
pub struct PolyGlotBook {
    /// The number of entries in the Polyglot opening book.
    pub num_entries: usize,
    /// The `File` handle to the Polyglot opening book file.
    pub book: BufReader<File>,
}

/// `PolyGlotBookIter` is an iterator to iterate through the entries grouped by key.
pub struct PolyGlotBookIter<'a> {
    book: &'a mut PolyGlotBook,
    index: usize,
    pending_entry: Option<Result<BookEntry, std::io::Error>>,
}

impl<'a> Iterator for PolyGlotBookIter<'a> {
    type Item = Result<Vec<BookEntry>, std::io::Error>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.book.num_entries {
            return None;
        }

        let mut group_entries: Vec<BookEntry> = Vec::new();
        while self.index < self.book.num_entries {
            let entry = match self.pending_entry.take() {
                Some(Ok(entry)) => entry,
                Some(Err(e)) => return Some(Err(e)),
                None => match self.book.read_book_entry(self.index) {
                    Ok(entry) => entry,
                    Err(e) => return Some(Err(e)),
                },
            };

            if let Some(last_entry) = group_entries.last() {
                if last_entry.key != entry.key {
                    self.pending_entry = Some(Ok(entry));
                    break;
                }
            }
            group_entries.push(entry);
            self.index += 1;
        }

        if group_entries.is_empty() {
            None
        } else {
            Some(Ok(group_entries))
        }
    }
}

impl<'a> IntoIterator for &'a mut PolyGlotBook {
    type Item = Result<Vec<BookEntry>, std::io::Error>;
    type IntoIter = PolyGlotBookIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        PolyGlotBookIter {
            book: self,
            index: 0,
            pending_entry: None,
        }
    }
}

impl PolyGlotBook {
    /// Opens a Polyglot opening book file.
    ///
    /// # Arguments
    ///
    /// * `file_name` - The path to the opening book file.
    ///
    /// # Returns
    ///
    /// * `Result<Self, Error>` - Returns a `Result` containing a `PolyGlotBook` instance if
    /// successful, or an error if there was an issue opening the file.
    pub fn open<P: AsRef<Path>>(file_name: P) -> Result<Self, Error> {
        let book = File::open(file_name)?;
        let num_bytes = book.metadata()?.len();
        let num_entries = (num_bytes / BOOK_ENTRY_SIZE as u64) as usize;

        Ok(Self {
            num_entries,
            book: BufReader::new(book),
        })
    }

    /// Clones the `PolyGlotBook` by duplicating the underlying file descriptor.
    pub fn try_clone(&self) -> io::Result<PolyGlotBook> {
        let cloned_file = self.book.get_ref().try_clone()?;
        Ok(PolyGlotBook {
            num_entries: self.num_entries,
            book: BufReader::new(cloned_file),
        })
    }

    /// Looks up the moves available in the opening book for the given chess position.
    ///
    /// # Arguments
    ///
    /// * `key: u64` - Zobrist hash of the chess position to look up.
    ///
    /// # Returns
    ///
    /// * `Result<Option<Vec<BookEntry>>, Error>` - Returns a `Result` containing an `Option` with
    /// a vector of `BookEntry` instances representing the possible moves if found, or `None` if no
    /// moves are found, or an error if there was an issue reading the book.
    pub fn lookup_moves(&mut self, key: u64) -> Result<Option<Vec<BookEntry>>, Error> {
        let offset = match self.find_book_key(key)? {
            None => return Ok(None),
            Some(n) => n,
        };

        let mut book = Vec::new();
        let mut index = 0;

        // Read all book entries with the correct key. They're all stored
        // contiguously, so just scan through as long as the key matches.
        while offset + index < self.num_entries {
            let entry = self.read_book_entry(offset + index)?;

            if entry.key != key {
                break;
            }
            book.push(entry);
            index += 1;
        }

        if book.is_empty() {
            Ok(None)
        } else {
            Ok(Some(book))
        }
    }

    /// A method that generates a tree of moves from a given position using an opening book.
    pub fn tree(
        &mut self,
        position: &Chess,
        max_ply: u16,
    ) -> Result<Tree<String>, Box<dyn std::error::Error>> {
        fn build_tree(
            book: &mut PolyGlotBook,
            position: &Chess,
            parent: &mut Tree<String>,
            ply: u16,
            max_ply: u16,
            visited_keys: &mut ZobristHashSet,
        ) {
            if ply >= max_ply {
                return;
            }

            let moves = match book.lookup_moves(zobrist_hash(position)) {
                Ok(moves) => moves,
                Err(_) => return,
            };

            if let Some(mut book_entries) = moves {
                book_entries.sort_unstable_by_key(|mov| std::cmp::Reverse(mov.weight));
                for entry in book_entries {
                    let mov = entry.mov;
                    let m = match to_move(position, mov) {
                        Some(m) => m,
                        None => continue,
                    };
                    let mut new_position = position.clone();
                    new_position.play_unchecked(&m);

                    let key = zobrist_hash(&new_position);
                    if visited_keys.contains(&key) {
                        continue;
                    }

                    let mut new_visited_keys = visited_keys.clone(); // Clone visited_keys
                    new_visited_keys.insert(key);

                    let mut new_tree = Tree::new(San::from_move(position, &m).to_string());
                    build_tree(
                        book,
                        &new_position,
                        &mut new_tree,
                        ply + 1,
                        max_ply,
                        &mut new_visited_keys,
                    );

                    parent.push(new_tree);
                }
            }
        }

        let epd = format!(
            "{}",
            Epd::from_position(position.clone(), EnPassantMode::PseudoLegal)
        );
        let mut root_tree = Tree::new(epd);

        let key = zobrist_hash(position);
        let mut visited_keys: ZobristHashSet = HashSet::with_hasher(ZobristHasherBuilder);
        visited_keys.insert(key);

        build_tree(
            self,
            position,
            &mut root_tree,
            0,
            max_ply,
            &mut visited_keys,
        );

        Ok(root_tree)
    }

    /// Helper function to find the index of the first book entry matching a target key.
    ///
    /// # Arguments
    ///
    /// * `target_key: u64` - The target key to find in the book.
    ///
    /// # Returns
    ///
    /// * `Result<Option<usize>, Error>` - Returns a `Result` containing an `Option` with
    /// the index of the first book entry with a matching key if found, or `None` if no match is found,
    /// or an error if there was an issue reading the book.
    pub fn find_book_key(&mut self, target_key: u64) -> Result<Option<usize>, Error> {
        let mut low = 0;
        let mut high = self.num_entries;

        // Since the positions are all in sorted order, we use a binary search to find the target key.
        while low < high {
            let mid = low + (high - low) / 2;
            let entry_key = self.read_book_key(mid)?;

            if target_key <= entry_key {
                high = mid;
            } else {
                low = mid + 1;
            }
        }

        // If the key at the low index matches the target key, we've found a match.
        if low < self.num_entries && self.read_book_key(low)? == target_key {
            Ok(Some(low))
        } else {
            Ok(None)
        }
    }

    /// Helper function to read a book entry from the opening book file.
    ///
    /// # Arguments
    ///
    /// * `index: usize` - The index of the book entry to read.
    ///
    /// # Panics
    ///
    /// This function panics if the index argument is not smaller than the total number of entries
    /// in the book.
    ///
    /// # Returns
    ///
    /// * `Result<BookEntry, Error>` - Returns a `Result` containing a `BookEntry` instance if
    /// the read operation is successful, or an error if there was an issue reading the book.
    pub fn read_book_entry(&mut self, index: usize) -> Result<BookEntry, Error> {
        assert!(index < self.num_entries, "index out of bounds");

        let offset = (index * BOOK_ENTRY_SIZE) as u64;
        self.book.seek(SeekFrom::Start(offset))?;

        let mut buf = [0; BOOK_ENTRY_SIZE];
        self.book.read_exact(&mut buf)?;

        let key = u64::from_be_bytes([
            buf[0], buf[1], buf[2], buf[3], buf[4], buf[5], buf[6], buf[7],
        ]);
        let mov = u16::from_be_bytes([buf[8], buf[9]]);
        let weight = u16::from_be_bytes([buf[10], buf[11]]);
        let learn = u32::from_be_bytes([buf[12], buf[13], buf[14], buf[15]]);

        Ok(BookEntry {
            key,
            mov,
            weight,
            learn,
        })
    }

    /// Helper function to read a book entry key from the opening book file.
    ///
    /// # Arguments
    ///
    /// * `index: usize` - The index of the book entry to read.
    ///
    /// # Panics
    ///
    /// This function panics if the index argument is not smaller than the total number of entries
    /// in the book.
    ///
    /// # Returns
    ///
    /// * `Result<BookEntry, Error>` - Returns a `Result` containing a `BookEntry` instance if
    /// the read operation is successful, or an error if there was an issue reading the book.
    pub fn read_book_key(&mut self, index: usize) -> Result<u64, Error> {
        assert!(index < self.num_entries, "index out of bounds");

        let offset = (index * BOOK_ENTRY_SIZE) as u64;
        self.book.seek(SeekFrom::Start(offset))?;

        let mut buf = [0; 8];
        self.book.read_exact(&mut buf)?;

        Ok(u64::from_be_bytes([
            buf[0], buf[1], buf[2], buf[3], buf[4], buf[5], buf[6], buf[7],
        ]))
    }
}

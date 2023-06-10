//
// jja: swiss army knife for chess file formats
// src/polyglotbook.rs: PolyGlot book file interface
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon PolyGlot 1.4 which is:
//     Copyright 2004-2006 Fabien Letouzey.
//     Licensed under the GNU General Public License, version 2.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Error, Read, Seek, SeekFrom};
use std::path::Path;

use shakmaty::fen::Epd;
use shakmaty::san::San;
use shakmaty::{Chess, EnPassantMode, Position};

use crate::hash::zobrist_hash;
use crate::polyglot::*;

use termtree::Tree;

/// `PolyGlotBook` is a struct that represents a PolyGlot opening book.
pub struct PolyGlotBook {
    /// The number of entries in the PolyGlot opening book.
    pub num_entries: usize,
    /// The `File` handle to the PolyGlot opening book file.
    pub book: File,
}

/// `PolyGlotBookIter` is an iterator to iterate through the entries grouped by key.
pub struct PolyGlotBookIter<'a> {
    book: &'a mut PolyGlotBook,
    index: usize,
    pending_entry: Option<BookEntry>,
    reached_eof: bool,
}

impl<'a> Iterator for PolyGlotBookIter<'a> {
    type Item = Vec<BookEntry>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.book.num_entries || self.reached_eof {
            return None;
        }

        let mut group_entries: Vec<BookEntry> = vec![];

        while self.index < self.book.num_entries {
            match self.pending_entry.take() {
                Some(entry) => {
                    group_entries.push(entry);
                    self.index += 1;
                }
                None => match self.book.read_book_entry(self.index) {
                    Ok(entry) => {
                        if let Some(last_entry) = group_entries.last() {
                            if last_entry.key != entry.key {
                                self.pending_entry = Some(entry);
                                break;
                            }
                        }
                        group_entries.push(entry);
                        self.index += 1;
                    }
                    Err(e) => {
                        if e.kind() == std::io::ErrorKind::UnexpectedEof {
                            self.reached_eof = true;
                            break;
                        } else {
                            return None;
                        }
                    }
                },
            };
        }

        if group_entries.is_empty() {
            None
        } else {
            Some(group_entries)
        }
    }
}

impl<'a> IntoIterator for &'a mut PolyGlotBook {
    type Item = Vec<BookEntry>;
    type IntoIter = PolyGlotBookIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        PolyGlotBookIter {
            book: self,
            index: 0,
            pending_entry: None,
            reached_eof: false,
        }
    }
}

impl PolyGlotBook {
    /// Opens a PolyGlot opening book file.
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
        assert_eq!(std::mem::size_of::<BookEntry>(), BOOK_ENTRY_SIZE);

        let book = File::open(file_name)?;
        let num_bytes = book.metadata()?.len();
        let num_entries = (num_bytes / BOOK_ENTRY_SIZE as u64) as usize;

        Ok(Self { num_entries, book })
    }

    /// Closes the PolyGlotBook. Currently, this function does nothing and always returns `Ok(())`.
    pub fn close(&mut self) -> Result<(), Error> {
        Ok(())
    }

    /// Clones the PolyGlotBook by duplicating the underlying file descriptor.
    pub fn try_clone(&self) -> io::Result<PolyGlotBook> {
        let cloned_file = self.book.try_clone()?;
        Ok(PolyGlotBook {
            num_entries: self.num_entries,
            book: cloned_file,
        })
    }

    /// Looks up the moves available in the opening book for the given chess position.
    ///
    /// # Arguments
    ///
    /// * `position: &dyn Position` - A reference to a chess position.
    ///
    /// # Returns
    ///
    /// * `Result<Option<Vec<BookEntry>>, Error>` - Returns a `Result` containing an `Option` with
    /// a vector of `BookEntry` instances representing the possible moves if found, or `None` if no
    /// moves are found, or an error if there was an issue reading the book.
    pub fn lookup_moves(&mut self, position: &Chess) -> Result<Option<Vec<BookEntry>>, Error> {
        let key = zobrist_hash(position);
        let offset = match self.find_book_key(key) {
            Ok(offset) => offset,
            Err(ref e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(e) => return Err(e),
        };
        if offset.is_none() {
            return Ok(None);
        }

        // Read all book entries with the correct key. They're all stored
        // contiguously, so just scan through as long as the key matches.
        let mut book = Vec::new();
        let mut index = 0;
        let offset = offset.unwrap();
        loop {
            match self.read_book_entry(offset + index) {
                Ok(entry) => {
                    if entry.key != key {
                        break;
                    }
                    book.push(entry);
                    index += 1;
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                    // If we've hit EOF, return the moves we've read so far.
                    if index == 0 {
                        return Ok(None);
                    } else {
                        return Ok(Some(book));
                    }
                }
                Err(err) => return Err(err),
            }
        }

        if index == 0 {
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
            visited_keys: &mut HashSet<u64>,
        ) {
            if ply >= max_ply {
                return;
            }

            let moves = match book.lookup_moves(position) {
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
                    visited_keys.insert(key);

                    let mut new_tree = Tree::new(San::from_move(position, &m).to_string());
                    build_tree(
                        book,
                        &new_position,
                        &mut new_tree,
                        ply + 1,
                        max_ply,
                        visited_keys,
                    );

                    //visited_keys.remove(&key);
                    parent.push(new_tree);
                }
            }
        }

        let epd = format!(
            "{}",
            Epd::from_position(position.clone(), EnPassantMode::Legal)
        );
        let mut root_tree = Tree::new(epd);

        let key = zobrist_hash(position);
        let mut visited_keys = HashSet::new();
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

    // Helper function to find the book key for a target key.
    fn find_book_key(&mut self, target_key: u64) -> Result<Option<usize>, Error> {
        let mut high = self.num_entries;
        let mut low = 0;
        let mut mid;
        let mut entry;

        // Since the positions are all in sorted order, just binary search to find
        // the target key.
        while low < high {
            mid = (high + low) / 2;
            entry = self.read_book_entry(mid)?;
            if target_key <= entry.key {
                high = mid;
            } else {
                low = mid + 1;
            }
        }

        entry = self.read_book_entry(low)?;
        assert_eq!(high, low);

        if entry.key == target_key {
            Ok(Some(low))
        } else {
            Ok(None)
        }
    }

    // Helper function to read a book entry from the opening book file.
    fn read_book_entry(&mut self, index: usize) -> Result<BookEntry, Error> {
        let mut entry = BookEntry::default();
        let enptr = &mut entry;
        let offset = (index * 16) as u64;
        self.book.seek(SeekFrom::Start(offset))?;
        self.book.read_exact(unsafe {
            std::slice::from_raw_parts_mut(enptr as *mut BookEntry as *mut u8, 16)
        })?;
        entry.key = entry.key.to_be();
        entry.mov = entry.mov.to_be();
        entry.weight = entry.weight.to_be();
        entry.learn = entry.learn.to_be();
        Ok(entry)
    }
}

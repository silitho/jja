//
// jja: swiss army knife for chess file formats
// src/brainlearnbook.rs: BrainLearn experience file interface
//
// Copyright (c) 2023 Ali Polatel <alip@chesswob.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Error;
use std::path::Path;

use indicatif::ProgressBar;

use memmap::Mmap;

use shakmaty::fen::Epd;
use shakmaty::san::San;
use shakmaty::{Chess, EnPassantMode, Position};

use termtree::Tree;

use crate::brainlearn::*;
use crate::hash::{ExperienceEntryHashMap, ZobristHashSet, ZobristHasherBuilder};
use crate::stockfish::stockfish_hash;
use crate::tr;

/// `BrainLearnFile` is a struct that represents a Brainlearn experience file.
pub struct BrainLearnFile {
    /// The number of entries in the BrainLearn experience file.
    pub num_entries: usize,
    /// The experience data
    pub data: ExperienceEntryHashMap,
    /// The `Mmap` handle to the BrainLearn experience file.
    /// This is `Some` if num_entries > 0, None otherwise.
    book: Option<Mmap>,
}

impl BrainLearnFile {
    /// Opens a Brainlearn experience file.
    ///
    /// # Arguments
    ///
    /// * `file_name` - The path to the experience file.
    ///
    /// # Returns
    ///
    /// * `Result<Self, Error>` - Returns a `Result` containing a `BrainLearnFile` instance if
    /// successful, or an error if there was an issue opening the file.
    pub fn open<P: AsRef<Path>>(file_name: P) -> Result<Self, Error> {
        let file = File::open(file_name)?;
        let num_bytes = file.metadata()?.len();
        let num_entries = (num_bytes / EXPERIENCE_ENTRY_SIZE as u64) as usize;

        let book = if num_bytes == 0 {
            None
        } else {
            // SAFETY: Mmap::map is unsafe because it involves file I/O which might lead to data races
            // if the underlying file is modified while the memory map is active. Here, it's safe
            // because we assume that the EXP files are not concurrently modified while they're
            // memory-mapped.
            Some(unsafe { Mmap::map(&file)? })
        };

        Ok(Self {
            book,
            num_entries,
            data: HashMap::with_capacity_and_hasher(num_entries, ZobristHasherBuilder),
        })
    }

    /// Loads a Brainlearn experience file into memory.
    ///
    /// # Arguments
    ///
    /// * `depth_cutoff` - Skip moves with depth lower than or equal to this optional value.
    /// * `progress_bar` - An optional progress bar to report progress.
    pub fn load(&mut self, depth_cutoff: Option<u16>, progress_bar: Option<&ProgressBar>) {
        if let Some(pb) = progress_bar {
            pb.println(tr!(
                "Parsing and loading BrainLearn file entries into memory."
            ));
            pb.set_message(tr!("Loading:"));
            pb.set_length(self.num_entries as u64);
            pb.set_position(0);
        }

        if let Some(book) = &self.book {
            for i in 0..self.num_entries {
                let offset = i * EXPERIENCE_ENTRY_SIZE;
                let slice = &book[offset..offset + EXPERIENCE_ENTRY_SIZE];

                let depth = i32::from_le_bytes(slice[8..12].try_into().unwrap());
                if let Some(depth_cutoff) = depth_cutoff {
                    if depth <= depth_cutoff as i32 {
                        if let Some(pb) = progress_bar {
                            pb.inc(1);
                        }
                        continue;
                    }
                }

                let key = u64::from_le_bytes(slice[0..8].try_into().unwrap());
                let score = i32::from_le_bytes(slice[12..16].try_into().unwrap());
                let mov = i32::from_le_bytes(slice[16..20].try_into().unwrap());
                let perf = i32::from_le_bytes(slice[20..24].try_into().unwrap());

                let entry = ExperienceEntry {
                    key,
                    depth,
                    score,
                    mov,
                    perf,
                };

                self.data.entry(key).or_insert_with(Vec::new).push(entry);

                if let Some(pb) = progress_bar {
                    pb.inc(1);
                }
            }
        }

        if let Some(pb) = progress_bar {
            pb.println(tr!(
                "Success loading {} BrainLearn file entries into memory.",
                self.num_entries
            ));
            pb.finish_with_message(tr!("Loading done."));
        }
    }

    /// Looks up the moves available in the opening book for the given chess position.
    ///
    /// # Arguments
    ///
    /// * `key: u64` - Zobrist hash of the chess position to look up.
    ///
    /// # Returns
    ///
    /// * `Option<Vec<ExperienceEntry>>` - Returns an `Option` with a vector of `ExperienceEntry`
    /// instances representing the possible moves if found, or `None` if no moves are found.
    pub fn lookup_moves(&self, key: u64) -> Option<Vec<ExperienceEntry>> {
        self.data.get(&key).cloned()
    }

    /// A method that generates a tree of moves from a given position using an opening book.
    pub fn tree(&self, position: &Chess, max_ply: u16) -> Tree<String> {
        fn build_tree(
            book: &BrainLearnFile,
            position: &Chess,
            parent: &mut Tree<String>,
            ply: u16,
            max_ply: u16,
            visited_keys: &mut ZobristHashSet,
        ) {
            if ply >= max_ply {
                return;
            }

            let moves = book.lookup_moves(stockfish_hash(position));
            if let Some(mut book_entries) = moves {
                book_entries
                    .sort_unstable_by_key(|entry| Reverse((entry.depth, entry.score, entry.perf)));
                for entry in book_entries {
                    let mov = entry.mov;
                    let m = match to_move(position, mov) {
                        Some(m) => m,
                        None => continue,
                    };
                    let mut new_position = position.clone();
                    new_position.play_unchecked(&m);

                    let key = stockfish_hash(&new_position);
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

        let key = stockfish_hash(position);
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

        root_tree
    }
}

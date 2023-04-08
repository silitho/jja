//
// jja: swiss army knife for chess file formats
// src/obk.rs: Interface to Chessmaster book files (aka `obk')
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{Error, ErrorKind, Read};
use std::path::Path;

use shakmaty::fen::Epd;
use shakmaty::san::San;
use shakmaty::uci::Uci;
use shakmaty::{Chess, EnPassantMode, Position, Square};

use indicatif::ProgressBar;

use termtree::Tree;

use crate::hash::{zobrist_hash, BookEntryHashMap, ZobristHashSet, ZobristHasherBuilder};
use crate::obk::{uci_from_obk_move_and_position, ObkMoveEntry, ObkNoteEntry};
use crate::polyglot::{from_uci, BookEntry};

pub struct ObkBook {
    /// The version of the OBK file.
    pub version: u8,
    /// The total number of moves in the opening book.
    pub move_count: u32,
    /// The total number of bytes of names and notes in the opening book.
    pub text_notes_count: Option<u32>,
    /// The raw data of the opening book.
    book: Vec<u8>,
    /// A list of move entries in the book.
    pub moves: Vec<ObkMoveEntry>,
    /// A list of notes associated with moves in the book.
    pub notes: Vec<ObkNoteEntry>,
    /// Progress bar to update
    pub progress_bar: Option<ProgressBar>,
}

impl ObkBook {
    /// Reads an OBK file into the current ObkBook instance.
    ///
    /// This function will validate if the file is a valid Chessmaster book by
    /// checking the header bytes and verifying that the book has moves.
    ///
    /// # Arguments
    ///
    /// * `file_name` - The name of the OBK file to read.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be opened, read, or if the file is
    /// not a valid Chessmaster book or has no moves.
    pub fn open<P: AsRef<Path>>(file_name: P) -> Result<Self, Error> {
        let name = file_name.as_ref().display();
        let mut file = File::open(file_name.as_ref())?;
        let mut book = Vec::new();
        file.read_to_end(&mut book)?;

        // Read and validate the header bytes
        let version;
        let header = if book.starts_with(b"BOO!") {
            version = 2;
            &book[0..12]
        } else if book.starts_with(b"UGWS") {
            version = 1;
            &book[0..8]
        } else {
            return Err(Error::new(
                ErrorKind::InvalidData,
                format!(
                    "File `{}' is not a Chessmaster book, invalid header `{}'",
                    name,
                    String::from_utf8_lossy(&book[0..4])
                ),
            ));
        };

        let move_count = u32::from_le_bytes(header[4..8].try_into().unwrap());
        if move_count == 0 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                format!("File `{}' has no moves", name),
            ));
        }

        let text_notes_count = if version == 2 {
            Some(u32::from_le_bytes(header[8..12].try_into().unwrap()))
        } else {
            None /* Version 1 has no notes */
        };

        let moves = Vec::new();
        let notes = Vec::new();

        Ok(Self {
            book,
            moves,
            notes,
            version,
            move_count,
            text_notes_count,
            progress_bar: None,
        })
    }

    /// Reads moves from the opening book and populates the moves and notes vectors.
    ///
    /// # Errors
    ///
    /// Returns an error if the book is malformed or if the move is not valid in the given position.
    pub fn read_moves(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let mut pos: Chess = Chess::default();
        let mut position_stack: Vec<Chess> = Vec::new();
        let mut unique_key_uci_pairs: HashSet<(u64, Uci)> = HashSet::new();

        let mut book_index: usize = if self.version == 2 {
            12
        } else {
            8 /* no notes, -4 bytes */
        };
        for _ in 0..self.move_count {
            let key = zobrist_hash(&pos);
            let move_bytes = [self.book[book_index], self.book[book_index + 1]];
            let obk_move = ObkMoveEntry::from_bytes(move_bytes, key);

            let uci = uci_from_obk_move_and_position(obk_move, &pos);
            match uci {
                Uci::Normal {
                    from,
                    to,
                    promotion: _,
                } => {
                    if from == Square::A1 && to == Square::A1 {
                        book_index += 2;
                        continue;
                    }
                }
                _ => unreachable!("Unexpected null move or put move in book?"),
            };
            let mov = match uci.to_move(&pos) {
                Ok(mov) => mov,
                Err(err) => {
                    let epd = format!("{}", Epd::from_position(pos.clone(), EnPassantMode::Legal));
                    eprintln!("Error making move uci:{} in epd:{}: {}", uci, epd, err);
                    book_index += 2;
                    continue;
                }
            };

            let prev_pos = pos.clone();
            pos.play_unchecked(&mov);

            /* Avoid duplicate UCI moves.
             * Keep `self.moves` sorted so we can binary search.
             */
            let key_uci_pair = (key, uci.clone());
            if unique_key_uci_pairs.insert(key_uci_pair) {
                match self
                    .moves
                    .binary_search_by_key(&obk_move.key, |entry| entry.key)
                {
                    Ok(index) => {
                        // If the key is already present, we need to check if the current move is different.
                        // If it is, we can insert it right after the last entry with the same key.
                        let mut insertion_index = index;
                        while insertion_index < self.moves.len()
                            && self.moves[insertion_index].key == obk_move.key
                        {
                            if self.moves[insertion_index] == obk_move {
                                // The move is already present, so we can skip the insertion.
                                return Ok(());
                            }
                            insertion_index += 1;
                        }
                        self.moves.insert(insertion_index, obk_move);
                    }
                    Err(index) => {
                        // If the key is not present, we can insert the move at the returned index.
                        self.moves.insert(index, obk_move);
                    }
                }
            }

            if !obk_move.is_last_at_level {
                position_stack.push(prev_pos);
            }

            if obk_move.is_last_in_variation {
                if let Some(last_pos) = position_stack.pop() {
                    pos = last_pos;
                }
            }

            book_index += 2;
            if let Some(progress_bar) = &self.progress_bar {
                progress_bar.inc(1);
            }
        }

        /*
        // TODO: Read the notes
        let mut note_index: usize = 0;
        while note_index < self.text_notes_count as usize {
            let note_type = self.book[book_index];
            let note_length = self.book[book_index + 1];
            let note_text = String::from_utf8_lossy(
                &self.book[book_index + 2..book_index + 2 + note_length as usize],
            )
            .to_string();

            let move_number = u32::from_le_bytes([
                self.book[book_index + 2 + note_length as usize],
                self.book[book_index + 3 + note_length as usize],
                0,
                0,
            ]);

            self.notes.push(ObkNoteEntry {
                move_number,
                note_length,
                note_type,
                note_text,
            });

            book_index += 4 + note_length as usize;
            note_index += 4 + note_length as usize;
        }
        */

        Ok(())
    }

    pub fn traverse_tree(&mut self, pos: Chess) -> BookEntryHashMap {
        let mut book: BookEntryHashMap = HashMap::with_hasher(ZobristHasherBuilder::default());
        let mut queue = VecDeque::new();
        let mut visited: ZobristHashSet = HashSet::with_hasher(ZobristHasherBuilder::default());
        let initial_zobrist = zobrist_hash(&pos);

        queue.push_back((pos, initial_zobrist));

        while let Some((pos, key)) = queue.pop_front() {
            if !visited.insert(key) {
                continue;
            }

            let mut entries: Vec<&ObkMoveEntry> = Vec::new();
            if let Ok(index) = self.moves.binary_search_by_key(&key, |entry| entry.key) {
                let mut current_index = index;
                while current_index < self.moves.len() && self.moves[current_index].key == key {
                    entries.push(&self.moves[current_index]);
                    current_index += 1;
                }
            }

            if entries.is_empty() {
                continue;
            }
            let mut book_entries = Vec::new();

            for entry in entries {
                let uci = uci_from_obk_move_and_position(*entry, &pos);
                let chess_move = match uci.to_move(&pos) {
                    Ok(move_) => move_,
                    Err(_) => {
                        /* illegal uci, mmph */
                        continue;
                    }
                };
                let mov = from_uci(uci);
                let weight = entry.weight as u16;

                let book_entry = BookEntry {
                    key,
                    mov,
                    weight,
                    learn: 0,
                };

                book_entries.push(book_entry);

                let mut pos = pos.clone();
                pos.play_unchecked(&chess_move);
                let new_zobrist = zobrist_hash(&pos);
                if !book.contains_key(&new_zobrist) {
                    queue.push_back((pos, new_zobrist));
                }
            }

            let len = book_entries.len();
            book.insert(key, book_entries);

            if let Some(progress_bar) = &self.progress_bar {
                progress_bar.inc(len as u64);
            }
        }

        book
    }

    pub fn tree(
        &mut self,
        position: &Chess,
        max_ply: u16,
    ) -> Result<Tree<String>, Box<dyn std::error::Error>> {
        fn build_tree(
            moves: &Vec<ObkMoveEntry>,
            position: &Chess,
            parent: &mut Tree<String>,
            ply: u16,
            max_ply: u16,
            visited_keys: &mut HashSet<u64>,
        ) {
            if ply >= max_ply {
                return;
            }

            let key = zobrist_hash(position);
            let mut book_entries: Vec<&ObkMoveEntry> =
                moves.iter().filter(|entry| entry.key == key).collect();
            if book_entries.is_empty() {
                return;
            }
            book_entries.sort_unstable_by_key(|mov| std::cmp::Reverse(mov.weight));

            for entry in book_entries {
                let m = match Uci::from(*entry).to_move(position) {
                    Ok(m) => m,
                    Err(_) => continue,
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
                    moves,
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

        let epd = format!(
            "{}",
            Epd::from_position(position.clone(), EnPassantMode::Legal)
        );
        let mut root_tree = Tree::new(epd);

        let key = zobrist_hash(position);
        let mut visited_keys = HashSet::new();
        visited_keys.insert(key);

        build_tree(
            &self.moves,
            position,
            &mut root_tree,
            0,
            max_ply,
            &mut visited_keys,
        );

        Ok(root_tree)
    }
}

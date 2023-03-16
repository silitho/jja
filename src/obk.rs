//
// jja: swiss army knife for chess file formats
// src/obk.rs: Interface to Chessmaster book files (aka `obk')
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, HashSet, VecDeque};
use std::convert::From;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use shakmaty::fen::Epd;
use shakmaty::uci::Uci;
use shakmaty::{Chess, EnPassantMode, Position, Square};

use crate::inc_progress_bar_if_tty;
use crate::polyglot::{from_uci, zobrist_hash, BookEntry};
use crate::system::IS_TTY;

/// `ObkMoveEntry` represents a single move entry in an OBK opening book.
///
/// The struct contains the move's properties, such as whether it is the last move
/// in a variation or at a level, the move's from/to rank and file, and its weight.
#[derive(Copy, Clone, Debug)]
pub struct ObkMoveEntry {
    /// Zobrist Hash
    pub key: u64,
    /// Indicates if this is the last move in the variation.
    pub is_last_in_variation: bool,
    /// Indicates if this is the last move at this level.
    pub is_last_at_level: bool,
    /// The move's from rank (0..7 meaning 1..8).
    pub from_rank: u8,
    /// The move's from file (0..7 meaning A..H).
    pub from_file: u8,
    /// The move's weight (0..3 meaning 0, 25, 50, 100).
    pub weight: u8,
    /// The move's to rank (0..7 meaning 1..8).
    pub to_rank: u8,
    /// The move's to file (0..7 meaning A..H).
    pub to_file: u8,
}

/// `ObkNoteEntry` represents a single note entry in an OBK opening book.
///
/// The struct contains the move number associated with the note, the note length,
/// the note type, and the note text.
pub struct ObkNoteEntry {
    /// The move number associated with the note.
    pub move_number: u32,
    /// The length of the note text.
    pub note_length: u8,
    /// The type of the note (80: Variation name, 81: Move annotation, 82: EOC code).
    pub note_type: u8,
    /// The note text.
    pub note_text: String,
}

pub struct ObkReader {
    /// The total number of moves in the opening book.
    pub move_count: u32,
    /// The total number of bytes of names and notes in the opening book.
    pub text_notes_count: u32,
    /// The raw data of the opening book.
    book: Vec<u8>,
    /// A list of move entries in the book.
    pub moves: Vec<ObkMoveEntry>,
    /// A list of notes associated with moves in the book.
    pub notes: Vec<ObkNoteEntry>,
}

/// Implementing the conversion of an `ObkMoveEntry` into a `shakmaty::Uci`.
impl From<ObkMoveEntry> for Uci {
    /// Converts an `ObkMoveEntry` into a `shakmaty::Uci`.
    ///
    /// This implementation assumes that the given `ObkMoveEntry` contains
    /// valid move information. It will create a `shakmaty::Uci` using the from/to
    /// rank and file information from the `ObkMoveEntry`.
    fn from(obk_move: ObkMoveEntry) -> Self {
        let from_square = Square::from_coords(
            shakmaty::File::new(obk_move.from_file as u32),
            shakmaty::Rank::new(obk_move.from_rank as u32),
        );
        let to_square = Square::from_coords(
            shakmaty::File::new(obk_move.to_file as u32),
            shakmaty::Rank::new(obk_move.to_rank as u32),
        );

        Uci::Normal {
            from: from_square,
            to: to_square,
            promotion: None, // No promotion for ObkMoveEntry
        }
    }
}

impl ObkMoveEntry {
    /// Creates an `ObkMoveEntry` from a two-byte representation and a Zobrist hash.
    ///
    /// # Arguments
    ///
    /// * `bytes` - A two-byte array representing an ObkMoveEntry.
    /// * `position_hash` - The Zobrist hash of the position.
    ///
    /// # Returns
    ///
    /// Returns an `ObkMoveEntry` created from the given bytes and position hash.
    pub fn from_bytes(bytes: [u8; 2], key: u64) -> Self {
        let byte1 = bytes[0];
        let byte2 = bytes[1];

        let weight = match (byte2 >> 6) & 0x03 {
            0 => 0,
            1 => 25,
            2 => 50,
            3 => 100,
            _ => 0, /* TODO: warn? let user pick? */
        };

        ObkMoveEntry {
            key,
            weight,
            is_last_in_variation: (byte1 & 0x80) != 0,
            is_last_at_level: (byte1 & 0x40) != 0,
            from_rank: (byte1 >> 3) & 0x07,
            from_file: byte1 & 0x07,
            to_rank: (byte2 >> 3) & 0x07,
            to_file: byte2 & 0x07,
        }
    }
}

/// Provide a default implementation for `ObkReader`.
///
/// This implementation initializes a new `ObkReader` with default values.
impl Default for ObkReader {
    fn default() -> Self {
        Self::new()
    }
}

impl ObkReader {
    /// Creates a new ObkReader instance.
    pub fn new() -> Self {
        Self {
            move_count: 0,
            text_notes_count: 0,
            book: Vec::new(),
            moves: Vec::new(),
            notes: Vec::new(),
        }
    }

    /// Reads an OBK file into the current ObkReader instance.
    ///
    /// This function will validate if the file is a valid Chessmaster book by
    /// checking the header bytes and verifying that the book has moves.
    ///
    /// # Arguments
    ///
    /// * `filename` - The name of the OBK file to read.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be opened, read, or if the file is
    /// not a valid Chessmaster book or has no moves.
    pub fn read_file<P: Clone + AsRef<Path> + std::fmt::Display>(
        &mut self,
        file_name: P,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut file = File::open(file_name.clone())?;
        self.book = Vec::new();
        file.read_to_end(&mut self.book)?;

        // Read and validate the header bytes
        let header = &self.book[0..12];

        if &header[0..4] != b"BOO!" {
            return Err(format!("File `{}' is not a Chessmaster book", file_name).into());
        }

        self.move_count = u32::from_le_bytes(header[4..8].try_into().unwrap());
        if self.move_count == 0 {
            return Err(format!("File `{}' has no moves", file_name).into());
        }

        self.text_notes_count = u32::from_le_bytes(header[8..12].try_into().unwrap());

        Ok(())
    }

    /// Reads moves from the opening book and populates the moves and notes vectors.
    ///
    /// # Errors
    ///
    /// Returns an error if the book is malformed or if the move is not valid in the given position.
    pub fn read_moves(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let mut pos: Chess = Chess::default();
        let mut position_stack: Vec<Chess> = Vec::new();

        let mut book_index: usize = 12;
        for _ in 0..self.move_count {
            let move_bytes = [self.book[book_index], self.book[book_index + 1]];
            let obk_move = ObkMoveEntry::from_bytes(move_bytes, zobrist_hash(&pos));

            let uci = Uci::from(obk_move);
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
            self.moves.push(obk_move);

            if !obk_move.is_last_at_level {
                position_stack.push(prev_pos);
            }

            if obk_move.is_last_in_variation {
                if let Some(last_pos) = position_stack.pop() {
                    pos = last_pos;
                }
            }

            book_index += 2;
            inc_progress_bar_if_tty!();
        }

        /*
        // Read the notes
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

    pub fn traverse_tree(&mut self, pos: Chess) -> BTreeMap<u64, Vec<BookEntry>> {
        let mut book = BTreeMap::new();
        let mut queue = VecDeque::new();
        let mut visited = HashSet::new();
        let initial_zobrist = zobrist_hash(&pos);

        queue.push_back((pos, initial_zobrist));

        while let Some((pos, key)) = queue.pop_front() {
            if visited.contains(&key) {
                continue;
            }
            visited.insert(key);

            let entries: Vec<&ObkMoveEntry> =
                self.moves.iter().filter(|entry| entry.key == key).collect();
            if entries.is_empty() {
                continue;
            }
            let mut book_entries = Vec::new();

            for entry in entries {
                let uci = Uci::from(*entry);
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
            if *IS_TTY {
                for _ in 0..len {
                    progress_bar::inc_progress_bar();
                }
            }
        }

        book
    }
}

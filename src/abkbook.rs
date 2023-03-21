// jja: swiss army knife for chess file formats
// src/abkbook.rs: Interface to Arena book files (aka `abk')
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon ChessX's src/database/*.cpp which is:
//     Copyright (C) 2015, 2017 by Jens Nissen jens-chessx@gmx.net
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Error, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;

use byteorder::{LittleEndian, WriteBytesExt};

use shakmaty::uci::Uci;
use shakmaty::{Chess, Position};

use crate::abk::SBookMoveEntry;
use crate::inc_progress_bar_if_tty;
use crate::polyglot::zobrist_hash;
use crate::system::IS_TTY;

/// `AbkBook` is a reader for the ABK format used for opening books in chess engines.
///
/// The struct contains the author, a comment, the depth of the book, the number of moves in the
/// book, the raw book data, and a list of move entries.
pub struct AbkBook {
    /// The author of the opening book.
    pub author: String,
    /// A comment about the opening book.
    pub comment: String,
    /// The depth of the book, measured in ply.
    pub book_depth: u32,
    /// The total number of moves in the book.
    pub book_moves: u32,
    /// The raw data of the opening book.
    book: Vec<u8>,
    /// A list of move entries in the book.
    pub moves: Vec<SBookMoveEntry>,
    /// The minimum number of games for moves in the opening book.
    pub min_games: u32,
    /// The minimum number of wins for moves in the opening book.
    pub min_wins: u32,
    /// The win percentage for white in the opening book.
    pub win_percent_white: u32,
    /// The win percentage for black in the opening book.
    pub win_percent_black: u32,
    /// The priority probability used for move selection in the opening book.
    pub probability_priority: u32,
    /// The number of games probability used for move selection in the opening book.
    pub probability_games: u32,
    /// The win percentage probability used for move selection in the opening book.
    pub probability_win_percent: u32,
    /// The maximum half move depth the book can be used for.
    pub use_book_half_move: u32,
}

impl Default for AbkBook {
    fn default() -> Self {
        Self::new()
    }
}

impl AbkBook {
    pub fn new() -> Self {
        AbkBook {
            author: String::new(),
            comment: String::new(),
            book_depth: 0,
            book_moves: 0,
            book: Vec::new(),
            moves: Vec::new(),
            min_games: 0,
            min_wins: 0,
            win_percent_white: 0,
            win_percent_black: 0,
            probability_priority: 0,
            probability_games: 0,
            probability_win_percent: 0,
            use_book_half_move: 0,
        }
    }

    /// Reads an ABK file and populates the fields of the `AbkBook` instance.
    ///
    /// # Arguments
    ///
    /// * `file_name` - A file path reference to the ABK file to be read.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be opened or read.
    pub fn open<P: Copy + std::fmt::Display + AsRef<Path>>(file_name: P) -> Result<Self, Error> {
        let mut file = File::open(file_name)?;
        let mut book = Vec::new();
        file.read_to_end(&mut book)?;

        let header = &book[0..254];

        // Read the magic number
        let magic_number = &header[0..4];
        if magic_number != b"\x03ABK" {
            eprintln!("Invalid magic number `{:?}' in ABK header in file `{}', expected `[0x03, 0x41, 0x42, 0x4B]'.",
                magic_number, file_name);
            return Err(Error::from(ErrorKind::InvalidInput));
        }

        let comment_len = header[12] as usize;
        let author_len = header[133] as usize;

        let comment = String::from_utf8_lossy(&header[13..13 + comment_len]).to_string();
        let author = String::from_utf8_lossy(&header[134..134 + author_len]).to_string();

        let book_depth = u32::from_le_bytes(header[214..218].try_into().unwrap());
        let book_moves = u32::from_le_bytes(header[218..222].try_into().unwrap());

        let min_games = u32::from_le_bytes(header[222..226].try_into().unwrap());
        let min_wins = u32::from_le_bytes(header[226..230].try_into().unwrap());
        let win_percent_white = u32::from_le_bytes(header[230..234].try_into().unwrap());
        let win_percent_black = u32::from_le_bytes(header[234..238].try_into().unwrap());
        let probability_priority = u32::from_le_bytes(header[238..242].try_into().unwrap());
        let probability_games = u32::from_le_bytes(header[242..246].try_into().unwrap());
        let probability_win_percent = u32::from_le_bytes(header[246..250].try_into().unwrap());
        let use_book_half_move = u32::from_le_bytes(header[250..254].try_into().unwrap());

        let moves = Vec::new();

        Ok(Self {
            moves,
            book,
            comment,
            author,
            book_depth,
            book_moves,
            min_games,
            min_wins,
            win_percent_white,
            win_percent_black,
            probability_priority,
            probability_games,
            probability_win_percent,
            use_book_half_move,
        })
    }

    /// Writes the `AbkBook` instance to an ABK file.
    ///
    /// # Arguments
    ///
    /// * `file` - A mutable reference to the file being written to.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be created or written to.
    pub fn write_file(&mut self, file: &mut File) -> io::Result<()> {
        self.write_headers(file)?;

        // Write the move entries
        for (index, entry) in self.moves.iter().enumerate() {
            // Seek to the correct position (ABK_INDEX_OFFSET * 28 + index * 28)
            file.seek(SeekFrom::Start(((900 + index) * 28).try_into().unwrap()))?;

            file.write_u8(entry.from)?;
            file.write_u8(entry.to)?;
            file.write_i8(entry.promotion)?;
            file.write_u8(entry.priority)?;
            file.write_u32::<LittleEndian>(entry.ngames)?;
            file.write_u32::<LittleEndian>(entry.nwon)?;
            file.write_u32::<LittleEndian>(entry.nlost)?;
            file.write_u32::<LittleEndian>(entry.plycount)?;
            file.write_u32::<LittleEndian>(entry.next_move)?;
            file.write_u32::<LittleEndian>(entry.next_sibling)?;
            inc_progress_bar_if_tty!();
        }

        Ok(())
    }

    /// Writes the header of an ABK file.
    ///
    /// The header contains metadata about the opening book, such as the author, comment, and various
    /// statistical information.
    ///
    /// # Arguments
    ///
    /// * `file` - A mutable reference to the file being written to.
    ///
    /// # Errors
    ///
    /// Returns an error if the header cannot be written to the file.
    fn write_headers(&self, file: &mut File) -> io::Result<()> {
        let mut header = vec![0u8; 254];

        let author_bytes = self.author.as_bytes();
        let comment_bytes = self.comment.as_bytes();

        // Write the magic number
        header[0..4].copy_from_slice(b"\x03ABK");

        header[12] = comment_bytes.len() as u8;
        header[133] = author_bytes.len() as u8;

        header[13..13 + comment_bytes.len()].copy_from_slice(comment_bytes);
        header[134..134 + author_bytes.len()].copy_from_slice(author_bytes);

        header[214..218].copy_from_slice(&self.book_depth.to_le_bytes());
        header[218..222].copy_from_slice(&self.book_moves.to_le_bytes());
        header[222..226].copy_from_slice(&self.min_games.to_le_bytes());
        header[226..230].copy_from_slice(&self.min_wins.to_le_bytes());
        header[230..234].copy_from_slice(&self.win_percent_white.to_le_bytes());
        header[234..238].copy_from_slice(&self.win_percent_black.to_le_bytes());
        header[238..242].copy_from_slice(&self.probability_priority.to_le_bytes());
        header[242..246].copy_from_slice(&self.probability_games.to_le_bytes());
        header[246..250].copy_from_slice(&self.probability_win_percent.to_le_bytes());
        header[250..254].copy_from_slice(&self.use_book_half_move.to_le_bytes());

        file.write_all(&header)?;
        Ok(())
    }

    /// Looks up moves from the book for a given position.
    ///
    /// # Arguments
    ///
    /// * `position` - A reference to a `Chess` position.
    ///
    /// # Returns
    ///
    /// Returns an `Option` containing a `Vec` of `SBookMoveEntry` for the given position, or
    /// `None` if no moves are found.
    pub fn lookup_moves(&mut self, position: &Chess) -> Option<Vec<SBookMoveEntry>> {
        let key = zobrist_hash(position);
        let mut stack = vec![(Chess::default(), 900)];

        while let Some((board, current_index)) = stack.pop() {
            self.get_moves(Some(current_index));

            if zobrist_hash(&board) == key {
                return Some(self.moves.clone());
            }

            // Iterate through each move and traverse its next moves
            let moves = self.moves.clone();
            for book_move in moves {
                let mut new_board = board.clone();
                let uci = Uci::from(book_move);
                match uci.to_move(&new_board) {
                    Ok(move_) => {
                        new_board.play_unchecked(&move_);
                    }
                    Err(_ /*err*/) => {
                        /*
                        let key = zobrist_hash(&new_board);
                        let epd = format!(
                            "{}",
                            shakmaty::fen::Epd::from_position(
                                new_board,
                                shakmaty::EnPassantMode::Legal
                            )
                        );
                        eprintln!(
                            "Error making move key:{:#x} uci:{} in epd:{}, ent:{:?}: {}",
                            key, uci, epd, book_move, err
                        );
                        */
                        continue;
                    }
                };

                if book_move.next_move != 0
                    && (book_move.next_move as usize).saturating_mul(28) < self.book.len()
                {
                    let next_move_pointer = book_move.next_move as usize;
                    stack.push((new_board, next_move_pointer));
                }
            }
        }

        None
    }

    /// Traverses the book and builds a `HashMap` with the Zobrist hash of the position as the key
    /// and the corresponding moves as the value.
    ///
    /// # Returns
    ///
    /// Returns a `HashMap` containing the Zobrist hash of positions and their corresponding moves.
    pub fn traverse_book(&mut self) -> HashMap<u64, Vec<SBookMoveEntry>> {
        let mut opening_book: HashMap<u64, Vec<SBookMoveEntry>> = HashMap::new();

        let next_move_pointer = Some(900); // Start from the first move
        let initial_position = Chess::default();

        self.traverse_book_helper(&initial_position, next_move_pointer, &mut opening_book);

        opening_book
    }

    fn traverse_book_helper(
        &mut self,
        position: &Chess,
        next_move_pointer: Option<usize>,
        opening_book: &mut HashMap<u64, Vec<SBookMoveEntry>>,
    ) {
        // Get the moves for the current position
        if let Some(ptr) = next_move_pointer {
            self.get_moves(Some(ptr));
        } else {
            return;
        }

        let moves = self.moves.clone();
        /*
        let epd = format!(
            "{}",
            shakmaty::fen::Epd::from_position(
                position.clone(),
                shakmaty::EnPassantMode::Legal
            )
        );
        */

        // Filter out illegal moves
        let filtered_moves: Vec<SBookMoveEntry> = moves
            .iter()
            .filter(|book_move| {
                let uci = Uci::from(**book_move);
                uci.to_move(position).is_ok()
            })
            .cloned()
            .collect();

        // Only insert positions with actual moves if it does not exist
        if !filtered_moves.is_empty() {
            let zobrist_key = zobrist_hash(position);

            if let Some(book_moves) = opening_book.get_mut(&zobrist_key) {
                // If the key exists, extend the book_moves vector with the current moves
                for book_move in filtered_moves.iter() {
                    if !book_moves.contains(book_move) {
                        book_moves.push(book_move.clone());
                    }
                }
            } else {
                // If the key does not exist, insert a new entry with the current moves
                opening_book.insert(zobrist_key, filtered_moves.clone());
            }
        }

        // Iterate through each move and traverse its next moves
        for book_move in filtered_moves {
            let mut new_position = position.clone();
            let uci = Uci::from(book_move);
            match uci.to_move(&new_position) {
                Ok(move_) => {
                    new_position.play_unchecked(&move_);
                }
                Err(_ /*err*/) => {
                    /*
                    let epd = format!(
                        "{}",
                        shakmaty::fen::Epd::from_position(
                            new_position,
                            shakmaty::EnPassantMode::Legal
                        )
                    );
                    eprintln!(
                        "Error making move uci:{} with entry:{:?} in epd:{}: {}",
                        uci, book_move, epd, err
                    );
                    */
                    continue;
                }
            };

            let next_move_pointer = if book_move.next_move != 0
                && book_move.next_move as usize * 28 < self.book.len()
            {
                Some(book_move.next_move as usize)
            } else {
                None
            };

            self.traverse_book_helper(&new_position, next_move_pointer, opening_book);
        }
    }

    fn get_moves(&mut self, next_move_pointer: Option<usize>) {
        // 900 is first move
        let pointer = next_move_pointer.unwrap_or(900);

        if self.book.is_empty() {
            return;
        }

        self.moves.clear(); // Clear previous moves

        let mut current_pointer = pointer;
        while current_pointer != 0
            && current_pointer.saturating_mul(28).saturating_add(28) <= self.book.len()
        {
            let move_bytes = &self.book[current_pointer * 28..(current_pointer + 1) * 28].to_vec();
            self.get_moves_helper(move_bytes);

            let sibling_pointer =
                u32::from_le_bytes(move_bytes[24..28].try_into().unwrap()) as usize;
            current_pointer = sibling_pointer;
        }

        self.adjust_book_moves();
    }

    fn get_moves_helper(&mut self, move_bytes: &[u8]) {
        let ply_count = u32::from_le_bytes(move_bytes[16..20].try_into().unwrap());
        let next_move_pointer = u32::from_le_bytes(move_bytes[20..24].try_into().unwrap());
        let sibling_pointer = u32::from_le_bytes(move_bytes[24..28].try_into().unwrap());
        let no_of_games = u32::from_le_bytes(move_bytes[4..8].try_into().unwrap());
        let no_of_wins = u32::from_le_bytes(move_bytes[8..12].try_into().unwrap());
        let no_of_loss = u32::from_le_bytes(move_bytes[12..16].try_into().unwrap());
        let priority = move_bytes[3];
        let entry = SBookMoveEntry {
            from: move_bytes[0],
            to: move_bytes[1],
            promotion: move_bytes[2] as i8,
            priority,
            ngames: no_of_games,
            nwon: no_of_wins,
            nlost: no_of_loss,
            plycount: ply_count,
            next_move: next_move_pointer,
            next_sibling: sibling_pointer,
        };
        self.moves.push(entry);
        inc_progress_bar_if_tty!();
    }

    fn adjust_book_moves(&mut self) {
        let max = self.moves.iter().map(|m| m.ngames).max().unwrap_or(0);

        for book_move in &mut self.moves {
            if book_move.priority > 0 {
                let factor = (book_move.ngames as f64) / (max as f64);
                let factor = if factor <= 0.01 && factor > 0.001 {
                    0.05
                } else {
                    factor
                };
                book_move.priority = (book_move.priority as f64 * factor).round() as u8;
            }
        }
    }
}

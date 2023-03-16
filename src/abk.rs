//
// jja: swiss army knife for chess file formats
// src/abk.rs: Interface to Arena book files (aka `abk')
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon ChessX's src/database/*.cpp which is:
//     Copyright (C) 2015, 2017 by Jens Nissen jens-chessx@gmx.net
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fs::File;
use std::io::{self, Error, Read};
use std::path::Path;

use byteorder::{LittleEndian, WriteBytesExt};

use shakmaty::uci::Uci;
use shakmaty::{Chess, Position, Role, Square};

use crate::polyglot::{from_uci, zobrist_hash, BookEntry};

use crate::inc_progress_bar_if_tty;
use crate::system::IS_TTY;

pub const FIELDS: [&str; 64] = [
    "a1", "b1", "c1", "d1", "e1", "f1", "g1", "h1", "a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2",
    "a3", "b3", "c3", "d3", "e3", "f3", "g3", "h3", "a4", "b4", "c4", "d4", "e4", "f4", "g4", "h4",
    "a5", "b5", "c5", "d5", "e5", "f5", "g5", "h5", "a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6",
    "a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7", "a8", "b8", "c8", "d8", "e8", "f8", "g8", "h8",
];

/// `SBookMoveEntry` represents an entry in the opening book.
///
/// The struct contains information about a move, such as the origin square, the target square, the
/// promotion piece, and other statistics (priority, number of games, wins, losses, etc.).
#[derive(Clone, Copy, Debug)]
pub struct SBookMoveEntry {
    /// The origin square of the move, from 0 to 63 (a1 to h8).
    from: u8, // a1 0, b1 1, ..., h1 7, ... h8 63
    /// The target square of the move, from 0 to 63 (a1 to h8).
    to: u8, // a1 0, b1 1, ..., h1 7, ... h8 63
    /// The promotion piece, if any.
    /// Values: 0 for none, ±1 for rook, ±2 for knight, ±3 for bishop, ±4 for queen.
    promotion: i8, // 0 none, +-1 rook, +-2 knight, +-3 bishop, +-4 queen
    /// The priority of the move.
    pub priority: u8,
    /// The number of games in which the move was played.
    pub ngames: u32,
    /// The number of games in which the move led to a win.
    pub nwon: u32,
    /// The number of games in which the move led to a loss.
    pub nlost: u32,
    /// The number of ply in the book for this move.
    plycount: u32,
    /// The index of the next move in the book.
    next_move: u32,
    /// The index of the next sibling move in the book.
    next_sibling: u32,
}

/// `AbkReader` is a reader for the ABK format used for opening books in chess engines.
///
/// The struct contains the author, a comment, the depth of the book, the number of moves in the
/// book, the raw book data, and a list of move entries.
pub struct AbkReader {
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
    moves: Vec<SBookMoveEntry>,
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

/// Implement conversion from `SBookMoveEntry` to `Uci`.
///
/// This implementation allows converting an opening book move entry into a UCI format move.
impl From<SBookMoveEntry> for Uci {
    fn from(entry: SBookMoveEntry) -> Uci {
        let from = Square::new(entry.from as u32);
        let to = Square::new(entry.to as u32);
        let promotion = match entry.promotion {
            1 | -1 => Some(Role::Rook),
            2 | -2 => Some(Role::Knight),
            3 | -3 => Some(Role::Bishop),
            4 | -4 => Some(Role::Queen),
            _ => None,
        };
        Uci::Normal {
            from,
            to,
            promotion,
        }
    }
}

/// Provide a default implementation for `AbkReader`.
///
/// This implementation initializes a new `AbkReader` with default values.
impl Default for AbkReader {
    fn default() -> Self {
        Self::new()
    }
}

impl AbkReader {
    /// Creates a new AbkReader instance.
    pub fn new() -> Self {
        Self {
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

    /// Reads an ABK file and populates the fields of the `AbkReader` instance.
    ///
    /// # Arguments
    ///
    /// * `file_name` - A file path reference to the ABK file to be read.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be opened or read.
    pub fn read_file<P: AsRef<Path>>(&mut self, file_name: P) -> Result<(), Error> {
        let mut file = File::open(file_name)?;
        self.book = Vec::new();
        file.read_to_end(&mut self.book)?;

        let header = &self.book[0..254];
        let comment_len = header[12] as usize;
        let author_len = header[133] as usize;

        self.comment = String::from_utf8_lossy(&header[13..13 + comment_len]).to_string();
        self.author = String::from_utf8_lossy(&header[134..134 + author_len]).to_string();

        self.book_depth = u32::from_le_bytes(header[214..218].try_into().unwrap());
        self.book_moves = u32::from_le_bytes(header[218..222].try_into().unwrap());

        self.min_games = u32::from_le_bytes(header[222..226].try_into().unwrap());
        self.min_wins = u32::from_le_bytes(header[226..230].try_into().unwrap());
        self.win_percent_white = u32::from_le_bytes(header[230..234].try_into().unwrap());
        self.win_percent_black = u32::from_le_bytes(header[234..238].try_into().unwrap());
        self.probability_priority = u32::from_le_bytes(header[238..242].try_into().unwrap());
        self.probability_games = u32::from_le_bytes(header[242..246].try_into().unwrap());
        self.probability_win_percent = u32::from_le_bytes(header[246..250].try_into().unwrap());
        self.use_book_half_move = u32::from_le_bytes(header[250..254].try_into().unwrap());

        Ok(())
    }

    /// Writes the entries to an ABK file.
    ///
    /// # Arguments
    ///
    /// * `path` - A file path reference to the output ABK file.
    /// * `entries` - A slice of `SBookMoveEntry` to be written to the file.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be created or written to.
    pub fn write_file<P: AsRef<Path>>(
        &self,
        path: P,
        entries: &[SBookMoveEntry],
    ) -> io::Result<()> {
        let mut file = File::create(path)?;

        for entry in entries {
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
        }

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
        let mut stack = vec![(Chess::default(), 900)];

        while let Some((board, current_index)) = stack.pop() {
            self.get_moves(Some(current_index));

            if zobrist_hash(&board) == zobrist_hash(position) {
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
                    Err(_) => {
                        //let epd = format!("{}", Epd::from_position(new_board, EnPassantMode::Legal));
                        //eprintln!("Error making move uci:{} in epd:{}: {}",
                        //    uci, epd, err);
                        continue;
                    }
                };

                if book_move.next_move != u32::MAX
                    && book_move.next_move as usize * 28 < self.book.len()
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

        // Only insert positions with actual moves
        if !moves.is_empty() {
            // Save the moves for the current position in the HashMap
            opening_book.insert(zobrist_hash(position), moves.clone());
        }

        // Iterate through each move and traverse its next moves
        for book_move in moves {
            let mut new_position = position.clone();
            let uci = Uci::from(book_move);
            match uci.to_move(&new_position) {
                Ok(move_) => {
                    new_position.play_unchecked(&move_);
                }
                Err(_) => {
                    //let epd = format!("{}", Epd::from_position(new_position, EnPassantMode::Legal));
                    //eprintln!("Error making move uci:{} with entry:{:?} in epd:{}: {}",
                    //    uci, book_move, epd, err);
                    continue;
                }
            };

            let next_move_pointer = if book_move.next_move != u32::MAX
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
        while current_pointer < u32::MAX as usize && current_pointer * 28 < self.book.len() {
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

/// Traverses a tree of moves and builds a BTreeMap containing the Zobrist hash of the position as
/// the key and the corresponding moves as the value.
///
/// # Arguments
///
/// * tree - A reference to a HashMap containing the Zobrist hash of positions and their
/// corresponding moves.  * pos - A Chess position.
///
/// # Returns
///
/// Returns a BTreeMap containing the Zobrist hash of positions and their corresponding moves.
pub fn traverse_tree(
    tree: &HashMap<u64, Vec<SBookMoveEntry>>,
    pos: Chess,
) -> BTreeMap<u64, Vec<BookEntry>> {
    let mut book = BTreeMap::new();
    let mut queue = VecDeque::new();
    let initial_zobrist = zobrist_hash(&pos);

    queue.push_back((pos, initial_zobrist));

    while let Some((pos, key)) = queue.pop_front() {
        if let Some(entries) = tree.get(&key) {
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
                let ngames = std::cmp::max(entry.ngames, 1);
                let nwon = std::cmp::max(entry.nwon, 1);
                let weight = std::cmp::min(ngames.saturating_mul(nwon), u32::from(u16::MAX)) as u16;

                let book_entry = BookEntry {
                    key,
                    mov,
                    weight,
                    learn: entry.priority as u32,
                };

                book_entries.push(book_entry);

                let mut pos = pos.clone();
                pos.play_unchecked(&chess_move);
                let new_zobrist = zobrist_hash(&pos);
                if !book.contains_key(&new_zobrist) {
                    queue.push_back((pos, new_zobrist));
                }
            }

            book.insert(key, book_entries);
        }
    }

    book
}

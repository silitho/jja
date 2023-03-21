//
// jja: swiss army knife for chess file formats
// src/abk.rs: Arena book constants and utilities
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon ChessX's src/database/*.cpp which is:
//     Copyright (C) 2015, 2017 by Jens Nissen jens-chessx@gmx.net
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cmp::PartialEq;
use std::collections::{BTreeMap, HashMap, VecDeque};

use shakmaty::uci::Uci;
use shakmaty::{Chess, Position, Role, Square};

use crate::polyglot::{from_uci, zobrist_hash, BookEntry};
use crate::system::IS_TTY;
use crate::{inc_progress_bar_if_tty, print_progress_bar_info_if_tty};

pub const ABK_INDEX_OFFSET: usize = 900;

pub const FIELDS: [&str; 64] = [
    "a1", "b1", "c1", "d1", "e1", "f1", "g1", "h1", "a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2",
    "a3", "b3", "c3", "d3", "e3", "f3", "g3", "h3", "a4", "b4", "c4", "d4", "e4", "f4", "g4", "h4",
    "a5", "b5", "c5", "d5", "e5", "f5", "g5", "h5", "a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6",
    "a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7", "a8", "b8", "c8", "d8", "e8", "f8", "g8", "h8",
];

lazy_static! {
    /// A static string containing comments about the CSV file format used for Arena book entries.
    ///
    /// This string contains detailed information about the file format, UCI moves, and the role of
    /// priority, ngames, nwon and nlost fields in the book entries. It can be used as a comment in
    /// a CSV file or displayed to users when editing Arena book entries.
    pub static ref ABK_EDIT_COMMENT: String = {
        format!(
            "#
# The file is in CSV (comma-separated-values) format.
# Lines starting with `#' are comments and ignored.
#
# Moves are given in UCI (universal chess interface) format
# which is a variation of a long algebraic format for chess
# moves commonly used by chess engines.
#
# Examples:
#   e2e4, e7e5, e1g1 (white short castling), e7e8q (for promotion)
#
# Priority is a measure for the quality of the move.
# Ngames, Nwon and Nlost are game statistics about the move.
#
# All of priority, ngames, nwon and nlost are positive integers.
# Priority has a maximum of {}.
# Ngames, Nwon and Nlost has a maximum of {}.
#
# Edit the file as you like, the moves you deleted will be removed from the book.
# If you delete all the movest the position will be removed from the book.
# Exit without saving to abort the action.
",
            u8::MAX,
            i32::MAX
        )
    };
}

/// NagPriority is a structure to store priorities associated with
/// different types of moves in a chess game, using Numeric Annotation Glyphs (NAGs).
///
/// The structure contains the following fields:
/// * good - Represents a good move, also denoted by "!".
/// * mistake - Represents a mistake in the move, also denoted by "?".
/// * hard - Represents a hard-to-find good move, also denoted by "!!".
/// * blunder - Represents a significantly bad move, a major mistake or howler, also denoted by "??".
/// * interesting - Represents a speculative or interesting move, traditionally denoted by "!?", Nunn Convention.
/// * dubious - Represents a questionable or dubious move, traditionally denoted by "?!", Nunn Convention.
/// * forced - Represents a forced move, a move that is the only reasonable option in a given position.
///
/// Each field is a u8 representing the priority associated with the corresponding move type.
pub struct NagPriority {
    pub good: u8,
    pub mistake: u8,
    pub hard: u8,
    pub blunder: u8,
    pub interesting: u8,
    pub dubious: u8,
    pub forced: u8,
}

/// `SBookMoveEntry` represents an entry in the opening book.
///
/// The struct contains information about a move, such as the origin square, the target square, the
/// promotion piece, and other statistics (priority, number of games, wins, losses, etc.).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct SBookMoveEntry {
    /// The origin square of the move, from 0 to 63 (a1 to h8).
    pub from: u8, // a1 0, b1 1, ..., h1 7, ... h8 63
    /// The target square of the move, from 0 to 63 (a1 to h8).
    pub to: u8, // a1 0, b1 1, ..., h1 7, ... h8 63
    /// The promotion piece, if any.
    /// Values: 0 for none, ±1 for rook, ±2 for knight, ±3 for bishop, ±4 for queen.
    pub promotion: i8, // 0 none, +-1 rook, +-2 knight, +-3 bishop, +-4 queen
    /// The priority of the move.
    pub priority: u8,
    /// The number of games in which the move was played.
    pub ngames: u32,
    /// The number of games in which the move led to a win.
    pub nwon: u32,
    /// The number of games in which the move led to a loss.
    pub nlost: u32,
    /// The number of ply in the book for this move.
    pub plycount: u32,
    /// The index of the next move in the book.
    pub next_move: u32,
    /// The index of the next sibling move in the book.
    pub next_sibling: u32,
}

impl PartialEq for SBookMoveEntry {
    fn eq(&self, other: &Self) -> bool {
        self.from == other.from && self.to == other.to && self.promotion == other.promotion
    }
}

/// Implement conversion from `SBookMoveEntry` to `Uci`.
///
/// This implementation allows converting an opening book move entry into a UCI format move.
impl From<SBookMoveEntry> for Uci {
    fn from(entry: SBookMoveEntry) -> Uci {
        if entry.from >= 64 || entry.to >= 64 {
            // There're entries such as the one below in HS-Book.abk:
            // SBookMoveEntry { from: 255, to: 255, promotion: 0, priority: 5, ngames: 1, nwon: 0,
            // nlost: 0, plycount: 0, next_move: 4294967295, next_sibling: 4294967295 }
            // page end?
            return Uci::Null;
        }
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

impl SBookMoveEntry {
    /// Calculates the weight of a SBookMoveEntry.
    ///
    /// The weight is computed as follows:
    /// * If the priority is greater than 0, the weight is the product of the priority and 2500,
    /// limited by the maximum value representable by a u16.
    /// * If the priority is 0, the weight is the difference between the number of won games and
    /// the number of lost games, limited by the minimum and maximum values representable by a u16.
    pub fn weight(&self) -> u16 {
        if self.priority > 0 {
            (self.priority as u16).saturating_mul(2500)
        } else if self.nwon > 0 {
            (self.nwon as u16).saturating_sub(self.nlost as u16)
        } else {
            self.ngames as u16
        }
    }
}

/// Formats a list of opening book entries as a CSV-like string.
///
/// This function takes a vector of `SBookMoveEntry` objects, and returns a formatted string
/// representing the book entries in a CSV-like format. Each line in the output string contains the
/// index, UCI notation of the move, weight, and priority value of a book entry, separated by
/// commas.
///
/// # Arguments
///
/// * `entries` - A vector of `SBookMoveEntry` objects to format.
///
/// # Returns
///
/// A `String` containing the formatted book entries in a CSV-like format.
pub fn format_abk_entries(entries: Vec<SBookMoveEntry>) -> String {
    let mut ret = String::new();

    ret.push_str("*,uci,priority,ngames,nwon,nlost\n");
    let mut i = 1;
    for entry in &entries {
        let uci = Uci::from(*entry);
        let ngames = entry.ngames;
        let nwon = entry.nwon;
        let nlost = entry.nlost;
        ret.push_str(&format!(
            "{},{},{},{},{},{}\n",
            i, uci, entry.priority, ngames, nwon, nlost,
        ));
        i += 1;
    }

    ret
}

pub fn traverse_book_and_merge(
    pos: &Chess,
    moves: &mut HashMap<u64, Vec<SBookMoveEntry>>,
    output_book: &mut Vec<SBookMoveEntry>,
) -> Result<u32, Box<dyn std::error::Error>> {
    let mut max_depth = 0;
    let initial_zobrist = zobrist_hash(pos);
    traverse_book_and_merge_helper(pos, 0, moves, output_book, &mut max_depth, initial_zobrist);
    Ok(max_depth)
}

fn traverse_book_and_merge_helper(
    pos: &Chess,
    parent_idx: usize,
    moves: &mut HashMap<u64, Vec<SBookMoveEntry>>,
    output_book: &mut Vec<SBookMoveEntry>,
    max_depth: &mut u32,
    key: u64,
) {
    let mut queue = VecDeque::new();
    queue.push_back((pos.clone(), parent_idx, key, 0));

    while let Some((pos, parent_idx, key, depth)) = queue.pop_front() {
        if let Some(mut entries) = moves.remove(&key) {
            if entries.is_empty() {
                continue;
            }

            // Sort moves by descending priority
            entries.sort_unstable_by(|a, b| b.priority.cmp(&a.priority));

            let first_index = output_book.len();
            let last_index = first_index + entries.len() - 1;

            for (idx, mut entry) in entries.into_iter().enumerate() {
                let current_index = first_index + idx;
                let uci = Uci::from(entry);
                let chess_move = match uci.to_move(&pos) {
                    Ok(mov) => mov,
                    Err(err) => {
                        let epd = format!(
                            "{}",
                            shakmaty::fen::Epd::from_position(
                                pos.clone(),
                                shakmaty::EnPassantMode::Legal
                            )
                        );
                        eprintln!(
                            "Skipping illegal move with fen:{} uci:{} ent:{:?} err:{:?}",
                            epd, uci, entry, err
                        );
                        continue; // Illegal move. Skip it.
                    }
                };

                // Set next_sibling
                if idx < last_index - first_index {
                    entry.next_sibling = (current_index + 1 + ABK_INDEX_OFFSET) as u32;
                } else {
                    entry.next_sibling = u32::MAX;
                }

                if parent_idx != 0 && parent_idx >= ABK_INDEX_OFFSET {
                    output_book[parent_idx - ABK_INDEX_OFFSET].next_move =
                        (first_index + ABK_INDEX_OFFSET) as u32;
                }

                // Update plycount based on the current depth
                // FIXME: For some reason if we write the plycount here,
                // the Arena GUI is unable to find moves beyond the root
                // position in the book. We don't know the cause of this.
                entry.plycount = 0/* depth */;

                output_book.push(entry);
                inc_progress_bar_if_tty!();

                // Update max_depth based on the current depth
                let current_depth = depth + 1;
                if current_depth > *max_depth {
                    *max_depth = current_depth;
                }

                let mut new_pos = pos.clone();
                new_pos.play_unchecked(&chess_move);
                let new_key = zobrist_hash(&new_pos);
                queue.push_back((
                    new_pos,
                    current_index + ABK_INDEX_OFFSET,
                    new_key,
                    current_depth,
                ));
            }
        }
    }

    if !moves.is_empty() {
        print_progress_bar_info_if_tty!(
            "Failed",
            &format!(
                "to traverse some positions, {} positions unreachable!",
                moves.len()
            ),
            progress_bar::Color::Red,
            progress_bar::Style::Bold
        );
    }
}

/// Traverses a tree of moves and builds a BTreeMap containing the Zobrist hash of the position as
/// the key and the corresponding moves as the value.
///
/// # Arguments
///
/// * tree - A reference to a HashMap containing the Zobrist hash of positions and their
/// corresponding moves.
/// * pos - A Chess position.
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

                let book_entry = BookEntry {
                    key,
                    mov,
                    weight: entry.weight(),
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

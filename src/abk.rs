//
// jja: swiss army knife for chess file formats
// src/abk.rs: Arena book constants and utilities
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon ChessX's src/database/*.cpp which is:
//     Copyright (C) 2015, 2017 by Jens Nissen jens-chessx@gmx.net
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, HashMap, VecDeque};

use shakmaty::uci::Uci;
use shakmaty::{Chess, Position, Role, Square};

use crate::polyglot::{from_uci, zobrist_hash, BookEntry};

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

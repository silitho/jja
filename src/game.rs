//
// jja: swiss army knife for chess file formats
// src/game.rs: Chess game representation
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt::{self, Display, Formatter};

use shakmaty::{Chess, Move};

/// A (possibly partial) calendar date of a game or an event.
///
/// Unknown components are zero, e.g. `1972.??.??` is `{ year: 1972, month: 0, day: 0 }`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct GameDate {
    /// Year, zero if unknown.
    pub year: u16,
    /// Month in range `1..=12`, zero if unknown.
    pub month: u8,
    /// Day in range `1..=31`, zero if unknown.
    pub day: u8,
}

impl GameDate {
    /// Returns true if no component of the date is known.
    pub fn is_unknown(&self) -> bool {
        self.year == 0 && self.month == 0 && self.day == 0
    }
}

impl Display for GameDate {
    /// Formats the date in PGN format, e.g. `1972.07.11` or `1972.??.??`.
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if self.year == 0 {
            write!(f, "????")?;
        } else {
            write!(f, "{:04}", self.year)?;
        }
        if self.month == 0 {
            write!(f, ".??")?;
        } else {
            write!(f, ".{:02}", self.month)?;
        }
        if self.day == 0 {
            write!(f, ".??")
        } else {
            write!(f, ".{:02}", self.day)
        }
    }
}

/// The result of a game.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum GameResult {
    /// Unknown or ongoing game, `*` in PGN.
    #[default]
    Unknown,
    /// White won, `1-0` in PGN.
    WhiteWins,
    /// Black won, `0-1` in PGN.
    BlackWins,
    /// The game was drawn, `1/2-1/2` in PGN.
    Draw,
}

impl Display for GameResult {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            GameResult::Unknown => "*",
            GameResult::WhiteWins => "1-0",
            GameResult::BlackWins => "0-1",
            GameResult::Draw => "1/2-1/2",
        })
    }
}

/// A move of a game together with its annotations.
#[derive(Clone, Debug, Default)]
pub struct GameNode {
    /// The move, `None` for a null move.
    pub mov: Option<Move>,
    /// Numeric Annotation Glyphs of the move.
    pub nags: Vec<u8>,
    /// Comment after the move, empty if there is none.
    pub comment: String,
    /// Alternatives to this move, in order.
    pub variations: Vec<GameLine>,
}

/// A sequence of moves, the main line or a variation.
#[derive(Clone, Debug, Default)]
pub struct GameLine {
    /// Comment before the first move of the line, empty if there is none.
    pub comment: String,
    /// Moves of the line.
    pub nodes: Vec<GameNode>,
}

impl GameLine {
    /// Returns true if the line has neither moves nor a comment.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty() && self.comment.is_empty()
    }
}

/// A chess game with its header and its move tree.
#[derive(Clone, Debug, Default)]
pub struct Game {
    /// Event tag.
    pub event: String,
    /// Site tag.
    pub site: String,
    /// Date tag.
    pub date: GameDate,
    /// Round tag.
    pub round: String,
    /// White tag.
    pub white: String,
    /// Black tag.
    pub black: String,
    /// Result tag.
    pub result: GameResult,
    /// Elo rating of the white player, zero if unknown.
    pub white_elo: u16,
    /// Elo rating of the black player, zero if unknown.
    pub black_elo: u16,
    /// ECO code, e.g. `B33`, empty if unknown.
    pub eco: String,
    /// EventDate tag.
    pub event_date: GameDate,
    /// Scid style flags of the game, see `ScidFlags` in the README.
    pub flags: String,
    /// Additional tag pairs in order.
    pub tags: Vec<(String, String)>,
    /// Start position, `None` for the standard starting position.
    pub setup: Option<Chess>,
    /// The main line of the game.
    pub line: GameLine,
}

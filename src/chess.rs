//
// jja: swiss army knife for chess file formats
// src/chess.rs: Chess logic
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon ChessX's src/database/*.cpp which is:
//     Copyright (C) 2015, 2017 by Jens Nissen jens-chessx@gmx.net
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::ffi::OsStr;

use shakmaty::fen::Epd;
use shakmaty::san::San;
use shakmaty::uci::Uci;
use shakmaty::{CastlingMode, Chess, EnPassantMode, File, Move, Piece, Position, Role, Square};

use crate::hash::zobrist_hash;

/// A constant representing the initial FEN string for a standard chess game.
pub const ROOT: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -";

/// Represents a chess move as a UCI (Universal Chess Interface) string.
#[derive(Clone, Debug)]
pub struct ChessMove(pub Uci);

/// Implements a `ValueParserFactory` for the `ChessMove` type.
impl clap::builder::ValueParserFactory for ChessMove {
    type Parser = ChessMoveValueParser;
    fn value_parser() -> Self::Parser {
        ChessMoveValueParser
    }
}

/// Provides a value parser to parse a UCI chess move from command line arguments.
#[derive(Clone, Debug)]
pub struct ChessMoveValueParser;

/// Implements the `TypedValueParser` trait for `ChessMoveValueParser`.
impl clap::builder::TypedValueParser for ChessMoveValueParser {
    type Value = ChessMove;

    ///
    /// # Arguments
    ///
    /// * `cmd` - A reference to the `clap::Command`.
    /// * `_arg` - An optional reference to the `clap::Arg`.
    /// * `value` - A reference to the `OsStr` value containing the UCI move to parse.
    ///
    /// # Returns
    ///
    /// * `Result<Self::Value, clap::Error>` - Returns a `ChessMove` if the parsing is successful,
    /// otherwise returns a `clap::Error`.
    fn parse_ref(
        &self,
        cmd: &clap::Command,
        _arg: Option<&clap::Arg>,
        value: &OsStr,
    ) -> Result<Self::Value, clap::Error> {
        let value_str = value.to_str().ok_or_else(|| {
            let mut cmd = cmd.clone();
            cmd.error(
                clap::error::ErrorKind::InvalidValue,
                "Unable to parse UCI move",
            )
        })?;

        let uci = Uci::from_ascii(value_str.as_bytes()).map_err(|_| {
            let mut cmd = cmd.clone();
            cmd.error(clap::error::ErrorKind::InvalidValue, "Invalid UCI move")
        })?;

        Ok(ChessMove(uci))
    }
}

/// Generates a comment string for editing a Polyglot book entry based on the
/// given chess position.
///
/// # Arguments
///
/// * `position` - A `Chess` position for which to generate the comment.
///
/// # Returns
///
/// A `String` containing the generated comment.
pub fn edit_comment(position: Chess) -> String {
    let hash = zobrist_hash(&position);
    let epd = format!(
        "{}",
        Epd::from_position(position.clone(), EnPassantMode::Legal)
    );
    let mut moves = BTreeMap::new();
    for move_ in position.legal_moves() {
        let san = San::from_move(&position, &move_);
        let uci = move_.to_uci(CastlingMode::Standard);

        moves.insert(format!("{}", san), format!("{}", uci));
    }

    let header = format!("# key: {:#x}\n# epd: {}", hash, epd);
    let mut san_line = String::from("# san: ");
    let mut uci_line = String::from("# uci: ");

    for (idx, (san, uci)) in moves.iter().enumerate() {
        if idx != 0 {
            san_line.push_str(", ");
            uci_line.push_str(", ");
        }
        san_line.push_str(san);
        uci_line.push_str(uci);
    }

    format!("{}\n{}\n{}", header, san_line, uci_line)
}

/// Returns the square with the rank mirrored along the center of the board.
///
/// # Arguments
///
/// * `s` - A `Square` to be mirrored.
///
/// # Returns
///
/// A `Square` with the mirrored rank.
pub fn square_mirror_rank(s: Square) -> Square {
    Square::try_from(s as u8 ^ 0x38).expect("mirror rank square")
}

/// Returns the square with the file mirrored along the center of the board.
///
/// # Arguments
///
/// * `s` - A `Square` to be mirrored.
///
/// # Returns
///
/// A `Square` with the mirrored file.
pub fn square_mirror_file(s: Square) -> Square {
    Square::try_from(s as u8 ^ 0x07).expect("mirror file square")
}

/// Returns the file of the king for the side to move in the given position.
///
/// # Arguments
///
/// * `position` - A reference to a `dyn Position` object representing the chess position.
///
/// # Returns
///
/// A `File` representing the file of the king for the side to move.
pub fn king_file(position: &dyn Position) -> File {
    position
        .board()
        .by_piece(Piece {
            color: position.turn(),
            role: Role::King,
        })
        .single_square()
        .unwrap()
        .file()
}

/// Checks if there is an en passant square in the given position.
///
/// # Arguments
///
/// * `position` - A reference to a `dyn Position` object representing the chess position.
///
/// # Returns
///
/// A `bool` indicating if there is an en passant square in the position.
pub fn has_en_passant(position: &dyn Position) -> bool {
    for mv in position.legal_moves() {
        if let Move::EnPassant { from: _, to: _ } = mv {
            return true;
        }
    }
    false
}

pub fn print_board(position: &Chess) {
    let epd = format!(
        "{}",
        Epd::from_position(position.clone(), EnPassantMode::Always)
    );
    eprintln!("Board: `{}'", epd);
}

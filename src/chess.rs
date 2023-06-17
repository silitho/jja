//
// jja: swiss army knife for chess file formats
// src/chess.rs: Chess logic
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon ChessX's src/database/*.cpp which is:
//     Copyright (C) 2015, 2017 by Jens Nissen jens-chessx@gmx.net
// Based in part upon chess-tactics-cli in get_board_lines(), piece_ascii() functions which is:
//     Copyright Marcus Bufett, distributed under the MIT license
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::Write;

use shakmaty::fen::Epd;
use shakmaty::san::San;
use shakmaty::uci::Uci;
use shakmaty::{
    Board, CastlingMode, Chess, Color, EnPassantMode, File, Move, Piece, Position, Role, Square,
};

use console::style;

use prettytable::{Cell, Row, Table};
use termtree::Tree;

use crate::built_info;
use crate::hash::zobrist_hash;
use crate::tr;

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
                tr!("Unable to parse UCI move"),
            )
        })?;

        let uci = Uci::from_ascii(value_str.as_bytes()).map_err(|_| {
            let mut cmd = cmd.clone();
            cmd.error(
                clap::error::ErrorKind::InvalidValue,
                tr!("Invalid UCI move"),
            )
        })?;

        Ok(ChessMove(uci))
    }
}

/// Generates a table containing opening lines from a given tree of opening moves.
///
/// The tree parameter is a Tree<String> representing the opening moves, where
/// each node in the tree corresponds to a single move.
///
/// The max_ply parameter determines the maximum number of plies (half-moves) to include
/// in the opening lines.
///
/// # Returns
///
/// * Result<Table, Box<dyn std::error::Error>> - Returns a Result containing a
///   a table if successful, or an error if there was an issue.
pub fn lines_from_tree(
    tree: &Tree<String>,
    max_ply: u16,
) -> Result<Table, Box<dyn std::error::Error>> {
    let mut table = Table::new();

    // Set the table headers
    table.set_titles(Row::new(vec![Cell::new(&tree.root)]));

    let is_white_to_move = tree.root.contains(" w ");

    // Traverse the tree and generate the table rows
    fn traverse_tree(
        tree: &Tree<String>,
        table: &mut Table,
        path: &mut Vec<String>,
        max_ply: u16,
        is_white_to_move: bool,
    ) {
        if path.len() == max_ply as usize * 2 || tree.leaves.is_empty() {
            if !path.is_empty() {
                let mut opening = String::new();
                let offset = if is_white_to_move { 0 } else { 1 };
                if !is_white_to_move {
                    opening.push_str("1. ... ");
                }
                for (i, move_str) in path.iter().enumerate() {
                    if (i + offset) % 2 == 0 {
                        opening.push_str(&format!("{}. ", (i + offset) / 2 + 1));
                    }
                    opening.push_str(&format!("{} ", move_str));
                }

                table.add_row(Row::new(vec![Cell::new(opening.trim())]));
            }
        } else {
            for child in &tree.leaves {
                path.push(child.root.clone());
                traverse_tree(child, table, path, max_ply, is_white_to_move);
                path.pop();
            }
        }
    }

    traverse_tree(tree, &mut table, &mut vec![], max_ply, is_white_to_move);

    Ok(table)
}

/// Generates a PGN file from the given opening tree.
///
/// The tree argument is the tree containing opening variations.
/// The output argument is a mutable reference to a boxed Write trait object where the generated PGN will be written.
/// The event, site, date, white, black, and result arguments are used to fill in the corresponding PGN tags for each game.
/// The max_ply argument limits the depth of variations to be considered.
///
/// If tree.root is equal to chess::ROOT, which is the starting position, the FEN header will not be printed.
/// In other cases, a [SetUp "1"] tag will be added along with the FEN and other tags.
#[allow(clippy::too_many_arguments)]
pub fn pgn_from_tree(
    tree: &Tree<String>,
    output: &mut Box<dyn Write + Send>,
    event: &str,
    site: &str,
    date: &str,
    white: &str,
    black: &str,
    result: &str,
    max_ply: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut round = 1;
    let root = tree.root.as_str();
    let black_to_move = root.contains(" b ");

    #[allow(clippy::too_many_arguments)]
    fn traverse_tree(
        root: &str,
        tree: &Tree<String>,
        output: &mut Box<dyn Write + Send>,
        path: &mut Vec<String>,
        max_ply: u16,
        round: &mut usize,
        event: &str,
        site: &str,
        date: &str,
        white: &str,
        black: &str,
        result: &str,
        black_to_move: bool,
    ) {
        if path.len() == max_ply as usize * 2 || tree.leaves.is_empty() {
            if !path.is_empty() {
                let opening = path
                    .iter()
                    .enumerate()
                    .map(|(i, move_text)| {
                        let move_number = (i + (if black_to_move { 1 } else { 0 })) / 2 + 1;
                        if i == 0 || i % 2 == if black_to_move { 1 } else { 0 } {
                            format!(
                                "{}.{} {}",
                                move_number,
                                if black_to_move && i == 0 { " ..." } else { "" },
                                move_text
                            )
                        } else {
                            move_text.to_string()
                        }
                    })
                    .collect::<Vec<String>>()
                    .join(" ");

                writeln!(
                    output,
                    "[Event \"{}\"]\n\
                     [Site \"{}\"]\n\
                     [Date \"{}\"]\n\
                     [Round \"{}\"]\n\
                     [White \"{}\"]\n\
                     [Black \"{}\"]\n\
                     [Result \"{}\"]\n\
                     [Annotator \"{} v{}\"]",
                    event,
                    site,
                    date,
                    round,
                    white,
                    black,
                    result,
                    built_info::PKG_NAME,
                    built_info::PKG_VERSION,
                )
                .unwrap();

                if root != ROOT {
                    writeln!(output, "[FEN \"{} 0 1\"]", root).unwrap();
                    writeln!(output, "[SetUp \"1\"]").unwrap();
                }

                write!(output, "\n{} {}\n\n", opening, result).unwrap();
                *round += 1;
            }
        } else {
            for child in &tree.leaves {
                path.push(child.root.clone());
                traverse_tree(
                    root,
                    child,
                    output,
                    path,
                    max_ply,
                    round,
                    event,
                    site,
                    date,
                    white,
                    black,
                    result,
                    black_to_move,
                );
                path.pop();
            }
        }
    }

    traverse_tree(
        root,
        tree,
        output,
        &mut vec![],
        max_ply,
        &mut round,
        event,
        site,
        date,
        white,
        black,
        result,
        black_to_move,
    );

    Ok(())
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

    let key_prefix = tr!("# key: ");
    let epd_prefix = tr!("# epd: ");
    let mut san_line = tr!("# san: ");
    let mut uci_line = tr!("# uci: ");

    for (idx, (san, uci)) in moves.iter().enumerate() {
        if idx != 0 {
            san_line.push_str(", ");
            uci_line.push_str(", ");
        }
        san_line.push_str(san);
        uci_line.push_str(uci);
    }

    format!(
        "{}{:#x}\n{}{}\n{}\n{}",
        key_prefix, hash, epd_prefix, epd, san_line, uci_line
    )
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
    // SAFETY: argument type guarantees the mirror index is within range 0..=63
    unsafe { Square::new_unchecked((s as u8 ^ 0x07) as u32) }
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
    for mv in position.en_passant_moves() {
        if let Move::EnPassant { from: _, to: _ } = mv {
            return true;
        }
    }
    false
}

/// Returns a vector of strings representing the board lines of the given chess position.
///
/// # Arguments
///
/// * position: &Chess - The chess position to generate the board lines for.
/// * color: bool - A boolean flag that indicates whether to use color for the board pieces.
pub fn get_board_lines(position: &Chess, color: bool) -> Vec<String> {
    let board: &Board = position.board();
    let mut board_lines = Vec::new();

    for row in 0..8 {
        let mut line = format!("  {}  ", 8 - row);
        for col in 0..8 {
            let idx = 64 - (row + 1) * 8 + col;
            let square = Square::new(idx);
            let piece = board.piece_at(square);
            let square_is_white = (row + col) % 2 == 0;
            let c = if square_is_white { 140 } else { 80 };
            let mut piece_char = piece
                .map(|p: Piece| {
                    let mut ch = piece_ascii(&p);
                    if color {
                        ch = if p.color == Color::White {
                            style(ch).blue().to_string()
                        } else {
                            style(ch).red().to_string()
                        };
                    }
                    ch
                })
                .unwrap_or("·".to_string());
            if color {
                piece_char = style(piece_char).on_color256(c).to_string();
            }

            let formatted_piece_char = format!("{} ", piece_char);
            line.push_str(&formatted_piece_char);
        }
        board_lines.push(line);
    }

    let bottom_line = format!(
        "     {}",
        (b'a'..=b'h')
            .map(char::from)
            .map(|c| c.to_string())
            .collect::<Vec<String>>()
            .join(" ")
    );
    board_lines.push(bottom_line);

    board_lines
}

fn piece_ascii(piece: &Piece) -> String {
    match (piece.role, piece.color) {
        (shakmaty::Role::Pawn, shakmaty::Color::Black) => "♟︎",
        (shakmaty::Role::Pawn, shakmaty::Color::White) => "♟︎",
        (shakmaty::Role::Knight, shakmaty::Color::Black) => "♞",
        (shakmaty::Role::Knight, shakmaty::Color::White) => "♞",
        (shakmaty::Role::Bishop, shakmaty::Color::Black) => "♝",
        (shakmaty::Role::Bishop, shakmaty::Color::White) => "♝",
        (shakmaty::Role::Rook, shakmaty::Color::Black) => "♜",
        (shakmaty::Role::Rook, shakmaty::Color::White) => "♜",
        (shakmaty::Role::Queen, shakmaty::Color::Black) => "♛",
        (shakmaty::Role::Queen, shakmaty::Color::White) => "♛",
        (shakmaty::Role::King, shakmaty::Color::Black) => "♚",
        (shakmaty::Role::King, shakmaty::Color::White) => "♚",
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use shakmaty::fen::Epd;
    use shakmaty::{CastlingMode, Chess, File};

    use super::*;

    #[test]
    fn test_king_file_white() {
        // Create a position with the white king on the e-file
        let epd =
            Epd::from_ascii(b"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        let pos: Chess = epd.into_position(CastlingMode::Standard).unwrap();

        // Check if king_file returns the correct file for the white king
        let white_king_file = king_file(&pos);
        assert_eq!(white_king_file, File::E);
    }

    #[test]
    fn test_king_file_black() {
        // Create a position with the black king on the e-file
        let epd =
            Epd::from_ascii(b"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        let pos: Chess = epd.into_position(CastlingMode::Standard).unwrap();

        // Check if king_file returns the correct file for the black king
        let black_king_file = king_file(&pos);
        assert_eq!(black_king_file, File::E);
    }

    #[test]
    fn test_king_file_custom_position() {
        // Create a custom position with the white king on the c-file and the black king on the g-file
        let epd = Epd::from_ascii(
            b"r1bqr1k1/1pp2ppp/p1np1n2/2b1p1B1/2B1P3/2NP4/PPPQNPPP/2KR3R w - - 0 9",
        )
        .unwrap();
        let pos: Chess = epd.into_position(CastlingMode::Standard).unwrap();

        // Check if king_file returns the correct file for the white king
        let white_king_file = king_file(&pos);
        assert_eq!(white_king_file, File::C);

        // Check if king_file returns the correct file for the black king
        let pos = pos.swap_turn().unwrap();
        let black_king_file = king_file(&pos);
        assert_eq!(black_king_file, File::G);
    }

    #[test]
    fn test_has_en_passant_true() {
        // Create a position with an en passant opportunity
        let epd =
            Epd::from_ascii(b"rnbqkbnr/ppp3pp/4p3/3pPp2/3P4/8/PPP2PPP/RNBQKBNR w KQkq f6 0 4")
                .unwrap();
        let pos: Chess = epd.into_position(CastlingMode::Standard).unwrap();

        // Check if has_en_passant returns true
        assert_eq!(has_en_passant(&pos), true);
    }

    #[test]
    fn test_has_en_passant_false() {
        // Create a position without an en passant opportunity
        let epd =
            Epd::from_ascii(b"rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
        let pos: Chess = epd.into_position(CastlingMode::Standard).unwrap();

        // Check if has_en_passant returns false
        assert_eq!(has_en_passant(&pos), false);
    }
}

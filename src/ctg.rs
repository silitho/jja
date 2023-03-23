//
// jja: swiss army knife for chess file formats
// src/ctg.rs: CTG constants and utilities
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon remoteglot which is:
//     Copyright 2007 Steinar H. Gunderson <steinar+remoteglot@gunderson.no>
//     Licensed under the GNU General Public License, version 2.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::{Error, ErrorKind};

use shakmaty::fen::Epd;
use shakmaty::{
    Bitboard, Board, CastlingMode, CastlingSide, Chess, EnPassantMode, File, FromSetup, Piece,
    Position, PositionError, Rank, Role, Square,
};

use colored::*;

use crate::chess::print_board;

/// A structure representing page boundaries.
#[derive(Debug)]
pub struct PageBounds {
    pub pad: i32,
    pub low: i32,
    pub high: i32,
}

// A constant table of 64-bit values used in the `gen_hash` function.
const TBL2: [u32; 64] = [
    0x3100d2bf, 0x3118e3de, 0x34ab1372, 0x2807a847, 0x1633f566, 0x2143b359, 0x26d56488, 0x3b9e6f59,
    0x37755656, 0x3089ca7b, 0x18e92d85, 0x0cd0e9d8, 0x1a9e3b54, 0x3eaa902f, 0x0d9bfaae, 0x2f32b45b,
    0x31ed6102, 0x3d3c8398, 0x146660e3, 0x0f8d4b76, 0x02c77a5f, 0x146c8799, 0x1c47f51f, 0x249f8f36,
    0x24772043, 0x1fbc1e4d, 0x1e86b3fa, 0x37df36a6, 0x16ed30e4, 0x02c3148e, 0x216e5929, 0x0636b34e,
    0x317f9f56, 0x15f09d70, 0x131026fb, 0x38c784b1, 0x29ac3305, 0x2b485dc5, 0x3c049ddc, 0x35a9fbcd,
    0x31d5373b, 0x2b246799, 0x0a2923d3, 0x08a96e9d, 0x30031a9f, 0x08f525b5, 0x33611c06, 0x2409db98,
    0x0ca4feb2, 0x1000b71e, 0x30566e32, 0x39447d31, 0x194e3752, 0x08233a95, 0x0f38fe36, 0x29c7cd57,
    0x0f7b3a39, 0x328e8a16, 0x1e7d1388, 0x0fba78f5, 0x274c7e7c, 0x1e8be65c, 0x2fa0b0bb, 0x1eb6c371,
];

/// Returns a colored string representation of a UCI move according to the recommendation and NAGs.
///
/// This function takes a recommendation value, NAGs, and a UCI move as input.
/// If the recommendation ix 0xa4, the move will be colored green.
/// If the recommendation is 0x80, the move will be colored green, unless the NAGs
/// include the '?' character, in which case the move will be colored blue.
/// If the recommendation is 0x40, the move will be colored red.
/// For any other recommendation, the UCI move will not be colored.
///
/// # Arguments
///
/// * `recommendation` - An unsigned 8-bit integer representing the recommendation value.
/// * `nags` - An `Option<String>` containing the NAGs for the move.
/// * `uci` - A string slice containing the UCI move.
pub fn colored_uci(recommendation: u8, nags: &Option<String>, uci: &str) -> String {
    let is_question_mark = nags.as_ref().map_or(false, |s| s.contains('?'));

    match recommendation {
        0xa4 => uci.green().to_string(),
        0x80 => {
            if is_question_mark {
                uci.blue().to_string()
            } else {
                uci.green().to_string()
            }
        }
        0x40 => uci.red().to_string(),
        _ => uci.to_string(),
    }
}

pub fn find_piece(chess: &Chess, piece: Piece, num: i32) -> Result<i32, Error> {
    let mut num = num;
    let board = chess.board();

    for x in 0..8 {
        for y in (0..8).rev() {
            let square = Square::from_coords(File::new(x), Rank::new(y));
            let piece_at_square = board.piece_at(square);

            if piece_at_square != Some(piece) {
                continue;
            }

            if num == 1 {
                return Ok((y * 8 + x) as i32);
            }
            num -= 1;
        }
    }

    Err(Error::from(ErrorKind::InvalidInput))
}

/// Generates a hash value for the input slice of i8 integers.
///
/// This function takes a slice of i8 integers and generates a hash value
/// using a custom algorithm that incorporates the values in the `TBL2` constant.
///
/// # Arguments
///
/// * `ptr` - A slice of i8 integers to generate the hash value for.
/// * `len` - The length of the input slice.
///
/// # Returns
///
/// * `i32` - The generated hash value.
pub fn gen_hash(ptr: &[i8], len: usize) -> i32 {
    let mut hash: i32 = 0;
    let mut tmp: i16 = 0;

    for ch in ptr.iter().take(len) {
        let ch: i16 = *ch as i16;
        tmp += ((0x0f - (ch & 0x0f)) << 2) + 1;
        hash = hash.wrapping_add(TBL2[(tmp & 0x3f) as usize] as i32);
        tmp += ((0xf0 - (ch & 0xf0)) >> 2) + 1;
        hash = hash.wrapping_add(TBL2[(tmp & 0x3f) as usize] as i32);
    }

    hash
}

/*
pub fn rotate_board(position: &mut Chess) -> Result<(bool, bool), Box<dyn std::error::Error>> {
    let e = format!(
        "{}",
        Epd::from_position(position.clone(), EnPassantMode::Always)
    );
    eprintln!("bare: {}", e);
    let flip_board = position.turn() == shakmaty::Color::Black;
    if !flip_board {
        return Ok((false, false));
    }

    let mut board: String = String::from("");
    for rank in (0..8).rev() {
        for file in 0..8 {
            let sq = Square::from_coords(File::new(file as u32), Rank::new(rank as u32));
            if let Some(piece) = position.board().piece_at(sq) {
                board.push(piece.char());
            } else {
                board.push(' ');
            }
        }
    }

    // Invert the board and flip vertically.
    let mut chars: Vec<char> = board.chars().collect();

    // flip the board
    for y in 0..4 {
        for x in 0..8 {
            chars.swap(y * 8 + x, (7 - y) * 8 + x)
        }
    }

    // invert the colors
    for c in &mut chars {
        if c.is_ascii_uppercase() {
            *c = c.to_ascii_lowercase();
        } else {
            *c = c.to_ascii_uppercase();
        }
    }

    let cr = position.castles().castling_rights();

    // Horizontal mirroring.
    let mut mirror_board = false;
    if cr.is_empty() {
    'out: for y in 0..8 {
            for x in 0..4 {
                if chars[y * 8 + x] == 'K' {
                    mirror_board = true;
                    break 'out;
                }
            }
        }
    }

    let mut ep_square = position.maybe_ep_square();
    if mirror_board {
        // flip the board
        for y in 0..4 {
            for x in 0..8 {
                chars.swap(y * 8 + x, (7 - y) * 8 + x)
            }
        }

        if let Some(epsq) = ep_square {
            let epsc = epsq.file().char() as u8 - b'a';
            let flip = (b'a' + (7 - epsc)) as char;
            ep_square = Some(Square::from_coords(File::from_char(flip).expect("flip en-passant"), epsq.rank()));
        }
    }

    // construct EPD string
    board = chars.iter().collect();

    let mut epd = String::new();

    // Piece placement
    let mut rank_strings = Vec::new();
    for rank_chars in board.as_bytes().chunks(8) {
        let mut rank_string = String::new();
        let mut empty_count = 0;
        for &c in rank_chars {
            if c == b' ' {
                empty_count += 1;
            } else {
                if empty_count > 0 {
                    rank_string.push_str(&empty_count.to_string());
                    empty_count = 0;
                }
                rank_string.push(c as char);
            }
        }
        if empty_count > 0 {
            rank_string.push_str(&empty_count.to_string());
        }
        rank_strings.push(rank_string);
    }

    epd.push_str(&rank_strings.join("/"));

    // Side to move, always white.
    epd.push_str(" w ");

    if cr.is_empty() {
        epd.push('-');
    } else { // flip the castling rights
        if cr.contains(Square::H8) {
            epd.push('K');
        }
        if cr.contains(Square::A8) {
            epd.push('Q');
        }
        if cr.contains(Square::H1) {
            epd.push('k');
        }
        if cr.contains(Square::A1) {
            epd.push('q');
        }
    }

    if let Some(epsq) = ep_square {
        epd.push_str(&format!(" {}", epsq));
    } else {
        epd.push_str(" -");
    }

    // Convert to shakmaty::Chess object
    let epd = Epd::from_ascii(epd.as_bytes())?;
    *position = epd.into_position(CastlingMode::Standard)
        .or_else(PositionError::ignore_invalid_castling_rights)
        .or_else(PositionError::ignore_invalid_ep_square)?;

    let e = format!(
        "{}",
        Epd::from_position(position.clone(), EnPassantMode::Always)
    );
    eprintln!("rotate: `{}' flip:{} mirror:{}", e, flip_board, mirror_board);

    Ok((flip_board, mirror_board))
}
*/

pub fn switch_case(c: char) -> char {
    if c.is_lowercase() {
        c.to_uppercase().next().unwrap()
    } else {
        c.to_lowercase().next().unwrap()
    }
}

pub fn rotate_board(position: &mut Chess) -> Result<(bool, bool), Box<dyn std::error::Error>> {
    if position.turn() != shakmaty::Color::Black {
        return Ok((false, false));
    }

    let mut setup = position.clone().into_setup(EnPassantMode::Always);

    let mut board = position.board().clone();
    invert_board(&mut board);

    // Always white to move due to flipping.
    setup.turn = shakmaty::Color::White;

    let king_square = board.king_of(shakmaty::Color::White).expect("king nothing");
    let mirror = king_square.file() < File::E && setup.castling_rights.is_empty();

    if mirror {
        let mut eps = position.maybe_ep_square();
        let mut eps_mut = eps.as_mut();
        mirror_board(&mut board, &mut eps_mut);

        let eps: Option<Square> = eps_mut.map(|square| *square);
        setup.ep_square = eps;
    }

    // Set up the board
    setup.board = board;

    // Invert castling rights
    let mut crights = Bitboard(0);
    let castles = position.castles();
    if castles.has(shakmaty::Color::White, CastlingSide::KingSide) {
        crights.set(Square::H8, true);
    }
    if castles.has(shakmaty::Color::White, CastlingSide::QueenSide) {
        crights.set(Square::A8, true);
    }
    if castles.has(shakmaty::Color::Black, CastlingSide::KingSide) {
        crights.set(Square::H1, true);
    }
    if castles.has(shakmaty::Color::Black, CastlingSide::QueenSide) {
        crights.set(Square::A1, true);
    }

    *position = Chess::from_setup(setup, CastlingMode::Standard)
        .or_else(PositionError::ignore_invalid_castling_rights)
        .or_else(PositionError::ignore_invalid_ep_square)?;
    Ok((true, mirror))
}

/// Inverts the given shakmaty::Board.
///
/// This function flips the board vertically and inverts the colors of all pieces.
/// It is useful for rotating the board to query opening books or databases that
/// only store positions from the perspective of one player, typically White.
///
/// # Arguments
///
/// * `board` - A mutable reference to a shakmaty::Board that will be modified
///             in place.
pub fn invert_board(board: &mut Board) {
    for rank in 0..4 {
        for file in 0..8 {
            // SAFETY: The loop range guarantees safe
            // conversion from integers to File & Rank
            // respectively.
            let from_square = unsafe {
                Square::from_coords(File::new_unchecked(file), Rank::new_unchecked(rank))
            };
            let to_square = unsafe {
                Square::from_coords(File::new_unchecked(file), Rank::new_unchecked(7 - rank))
            };

            let from_piece = board.piece_at(from_square);
            let to_piece = board.piece_at(to_square);

            if let Some(from_piece) = from_piece {
                let inverted_from_piece = Piece {
                    color: !from_piece.color,
                    role: from_piece.role,
                };
                board.discard_piece_at(from_square);
                board.set_piece_at(to_square, inverted_from_piece);
            } else {
                board.discard_piece_at(to_square);
            }

            if let Some(to_piece) = to_piece {
                let inverted_to_piece = Piece {
                    color: !to_piece.color,
                    role: to_piece.role,
                };
                board.set_piece_at(from_square, inverted_to_piece);
            } else {
                board.discard_piece_at(from_square);
            }
        }
    }
}

/// Flips the given board horizontally.
///
/// This function flips the board horizontally and adjusts the en passant square
/// accordingly. It is useful for mirroring positions in opening books or databases.
///
/// # Arguments
///
/// * `board` - A mutable reference to a `shakmaty::Board` representing the board position
///             that will be modified in place.
/// * `eps`   - A mutable reference to a `shakmaty::Square` representing the en passant square
///             that will be adjusted in place.
fn mirror_board(board: &mut Board, eps: &mut Option<&mut Square>) {
    for rank in 0..8 {
        for file in 0..4 {
            let from = unsafe {
                Square::from_coords(File::new_unchecked(file), Rank::new_unchecked(rank))
            };
            let to = unsafe {
                Square::from_coords(File::new_unchecked(7 - file), Rank::new_unchecked(rank))
            };
            let tmp = board.remove_piece_at(from);
            let to_piece = board.remove_piece_at(to);
            if let Some(to_piece) = to_piece {
                board.set_piece_at(from, to_piece);
            }
            if let Some(tmp) = tmp {
                board.set_piece_at(to, tmp);
            }
        }
    }

    if let Some(eps) = eps.as_mut() {
        // SAFETY: Square.file() guarantees the correct range for File conversion.
        let flipped_file = unsafe { File::new_unchecked(7 - eps.file() as u32) };
        **eps = Square::from_coords(flipped_file, eps.rank());
    }
}

pub fn execute_move(
    position: &Chess,
    from: Square,
    to: Square,
) -> Result<Chess, shakmaty::uci::IllegalUciError> {
    if let Some(move_) = position.legal_moves().into_iter().find(|m| {
        m.from() == Some(from) && m.to() == to &&
            /* CTG does not support underpromotion. */
            m.promotion().unwrap_or(Role::Queen) == Role::Queen
    }) {
        // Clone the position
        let mut position = position.clone();

        eprint!("executing move:{:?} with position: ", move_);
        print_board(&position);

        // Play the move on the position
        position.play_unchecked(&move_);

        // Return the new position
        Ok(position)
    } else {
        Err(shakmaty::uci::IllegalUciError)
    }
}

/// A struct representing an encoded chess move.
///
/// This struct is used to store information about a chess move, including the
/// move encoding, the piece involved, the number of moves, and the directions
/// of the move (forward and right).
///
/// # Fields
///
/// * `encoding` - A `char` representing the move encoding.
/// * `piece` - A `char` representing the chess piece involved in the move.
/// * `num` - An `i32` representing the number of moves.
/// * `forward` - An `i32` representing the forward direction of the move.
/// * `right` - An `i32` representing the right direction of the move.
pub struct MoveEnc {
    pub encoding: char,
    pub piece: char,
    pub num: i32,
    pub forward: i32,
    pub right: i32,
}

/// A constant representing the maximum number of elements in the `MOVETABLE`.
pub const MOVETABLE_MAX: usize = 166;

/// A static array of `MoveEnc` structs representing a table of encoded chess moves.
///
/// This table is used to store information about encoded chess moves for use
/// in move generation and validation.
pub static MOVETABLE: [MoveEnc; MOVETABLE_MAX] = [
    MoveEnc {
        encoding: 0x00 as char,
        piece: 'P',
        num: 5,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x01 as char,
        piece: 'N',
        num: 2,
        forward: -1,
        right: -2,
    },
    MoveEnc {
        encoding: 0x03 as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 2,
    },
    MoveEnc {
        encoding: 0x04 as char,
        piece: 'P',
        num: 2,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x05 as char,
        piece: 'Q',
        num: 1,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x06 as char,
        piece: 'P',
        num: 4,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x08 as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 4,
    },
    MoveEnc {
        encoding: 0x09 as char,
        piece: 'B',
        num: 2,
        forward: 6,
        right: 6,
    },
    MoveEnc {
        encoding: 0x0a as char,
        piece: 'K',
        num: 1,
        forward: -1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x0c as char,
        piece: 'P',
        num: 1,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x0d as char,
        piece: 'B',
        num: 1,
        forward: 3,
        right: 3,
    },
    MoveEnc {
        encoding: 0x0e as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 3,
    },
    MoveEnc {
        encoding: 0x0f as char,
        piece: 'N',
        num: 1,
        forward: -1,
        right: -2,
    },
    MoveEnc {
        encoding: 0x12 as char,
        piece: 'B',
        num: 1,
        forward: 7,
        right: 7,
    },
    MoveEnc {
        encoding: 0x13 as char,
        piece: 'K',
        num: 1,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x14 as char,
        piece: 'P',
        num: 8,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x15 as char,
        piece: 'B',
        num: 1,
        forward: 5,
        right: 5,
    },
    MoveEnc {
        encoding: 0x18 as char,
        piece: 'P',
        num: 7,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x1a as char,
        piece: 'Q',
        num: 2,
        forward: 6,
        right: 0,
    },
    MoveEnc {
        encoding: 0x1b as char,
        piece: 'B',
        num: 1,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x1d as char,
        piece: 'B',
        num: 2,
        forward: 7,
        right: 7,
    },
    MoveEnc {
        encoding: 0x21 as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 7,
    },
    MoveEnc {
        encoding: 0x22 as char,
        piece: 'B',
        num: 2,
        forward: 2,
        right: -2,
    },
    MoveEnc {
        encoding: 0x23 as char,
        piece: 'Q',
        num: 2,
        forward: 6,
        right: 6,
    },
    MoveEnc {
        encoding: 0x24 as char,
        piece: 'P',
        num: 8,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x26 as char,
        piece: 'B',
        num: 1,
        forward: 7,
        right: -7,
    },
    MoveEnc {
        encoding: 0x27 as char,
        piece: 'P',
        num: 3,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x28 as char,
        piece: 'Q',
        num: 1,
        forward: 5,
        right: 5,
    },
    MoveEnc {
        encoding: 0x29 as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 6,
    },
    MoveEnc {
        encoding: 0x2a as char,
        piece: 'N',
        num: 2,
        forward: -2,
        right: 1,
    },
    MoveEnc {
        encoding: 0x2d as char,
        piece: 'P',
        num: 6,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x2e as char,
        piece: 'B',
        num: 1,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x2f as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 1,
    },
    MoveEnc {
        encoding: 0x30 as char,
        piece: 'N',
        num: 2,
        forward: -2,
        right: -1,
    },
    MoveEnc {
        encoding: 0x31 as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 3,
    },
    MoveEnc {
        encoding: 0x32 as char,
        piece: 'B',
        num: 2,
        forward: 5,
        right: 5,
    },
    MoveEnc {
        encoding: 0x34 as char,
        piece: 'N',
        num: 1,
        forward: 2,
        right: 1,
    },
    MoveEnc {
        encoding: 0x36 as char,
        piece: 'N',
        num: 1,
        forward: 1,
        right: 2,
    },
    MoveEnc {
        encoding: 0x37 as char,
        piece: 'Q',
        num: 1,
        forward: 4,
        right: 0,
    },
    MoveEnc {
        encoding: 0x38 as char,
        piece: 'Q',
        num: 2,
        forward: 4,
        right: -4,
    },
    MoveEnc {
        encoding: 0x39 as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 5,
    },
    MoveEnc {
        encoding: 0x3a as char,
        piece: 'B',
        num: 1,
        forward: 6,
        right: 6,
    },
    MoveEnc {
        encoding: 0x3b as char,
        piece: 'Q',
        num: 2,
        forward: 5,
        right: -5,
    },
    MoveEnc {
        encoding: 0x3c as char,
        piece: 'B',
        num: 1,
        forward: 5,
        right: -5,
    },
    MoveEnc {
        encoding: 0x41 as char,
        piece: 'Q',
        num: 2,
        forward: 5,
        right: 5,
    },
    MoveEnc {
        encoding: 0x42 as char,
        piece: 'Q',
        num: 1,
        forward: 7,
        right: -7,
    },
    MoveEnc {
        encoding: 0x44 as char,
        piece: 'K',
        num: 1,
        forward: -1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x45 as char,
        piece: 'Q',
        num: 1,
        forward: 3,
        right: 3,
    },
    MoveEnc {
        encoding: 0x4a as char,
        piece: 'P',
        num: 8,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0x4b as char,
        piece: 'Q',
        num: 1,
        forward: 5,
        right: -5,
    },
    MoveEnc {
        encoding: 0x4c as char,
        piece: 'N',
        num: 2,
        forward: 2,
        right: 1,
    },
    MoveEnc {
        encoding: 0x4d as char,
        piece: 'Q',
        num: 2,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x50 as char,
        piece: 'R',
        num: 1,
        forward: 6,
        right: 0,
    },
    MoveEnc {
        encoding: 0x52 as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 6,
    },
    MoveEnc {
        encoding: 0x54 as char,
        piece: 'B',
        num: 2,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x55 as char,
        piece: 'P',
        num: 3,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x5c as char,
        piece: 'P',
        num: 7,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x5f as char,
        piece: 'P',
        num: 5,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0x61 as char,
        piece: 'Q',
        num: 1,
        forward: 6,
        right: 6,
    },
    MoveEnc {
        encoding: 0x62 as char,
        piece: 'P',
        num: 2,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0x63 as char,
        piece: 'Q',
        num: 2,
        forward: 7,
        right: -7,
    },
    MoveEnc {
        encoding: 0x66 as char,
        piece: 'B',
        num: 1,
        forward: 3,
        right: -3,
    },
    MoveEnc {
        encoding: 0x67 as char,
        piece: 'K',
        num: 1,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x69 as char,
        piece: 'R',
        num: 2,
        forward: 7,
        right: 0,
    },
    MoveEnc {
        encoding: 0x6a as char,
        piece: 'B',
        num: 1,
        forward: 4,
        right: 4,
    },
    MoveEnc {
        /* short castling */
        encoding: 0x6b as char,
        piece: 'K',
        num: 1,
        forward: 0,
        right: 2,
    },
    MoveEnc {
        encoding: 0x6e as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 5,
    },
    MoveEnc {
        encoding: 0x6f as char,
        piece: 'Q',
        num: 2,
        forward: 7,
        right: 7,
    },
    MoveEnc {
        encoding: 0x72 as char,
        piece: 'B',
        num: 2,
        forward: 7,
        right: -7,
    },
    MoveEnc {
        encoding: 0x74 as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 2,
    },
    MoveEnc {
        encoding: 0x79 as char,
        piece: 'B',
        num: 2,
        forward: 6,
        right: -6,
    },
    MoveEnc {
        encoding: 0x7a as char,
        piece: 'R',
        num: 1,
        forward: 3,
        right: 0,
    },
    MoveEnc {
        encoding: 0x7b as char,
        piece: 'R',
        num: 2,
        forward: 6,
        right: 0,
    },
    MoveEnc {
        encoding: 0x7c as char,
        piece: 'P',
        num: 3,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x7d as char,
        piece: 'R',
        num: 2,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x7e as char,
        piece: 'Q',
        num: 1,
        forward: 3,
        right: -3,
    },
    MoveEnc {
        encoding: 0x7f as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 1,
    },
    MoveEnc {
        encoding: 0x80 as char,
        piece: 'Q',
        num: 1,
        forward: 6,
        right: -6,
    },
    MoveEnc {
        encoding: 0x81 as char,
        piece: 'R',
        num: 1,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x82 as char,
        piece: 'P',
        num: 6,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x85 as char,
        piece: 'N',
        num: 1,
        forward: 2,
        right: -1,
    },
    MoveEnc {
        encoding: 0x86 as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 7,
    },
    MoveEnc {
        encoding: 0x87 as char,
        piece: 'R',
        num: 1,
        forward: 5,
        right: 0,
    },
    MoveEnc {
        encoding: 0x8a as char,
        piece: 'N',
        num: 1,
        forward: -2,
        right: 1,
    },
    MoveEnc {
        encoding: 0x8b as char,
        piece: 'P',
        num: 1,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x8c as char,
        piece: 'K',
        num: 1,
        forward: -1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x8e as char,
        piece: 'Q',
        num: 2,
        forward: 2,
        right: -2,
    },
    MoveEnc {
        encoding: 0x8f as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 7,
    },
    MoveEnc {
        encoding: 0x92 as char,
        piece: 'Q',
        num: 2,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x94 as char,
        piece: 'Q',
        num: 1,
        forward: 3,
        right: 0,
    },
    MoveEnc {
        encoding: 0x96 as char,
        piece: 'P',
        num: 2,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x97 as char,
        piece: 'K',
        num: 1,
        forward: 0,
        right: -1,
    },
    MoveEnc {
        encoding: 0x98 as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 3,
    },
    MoveEnc {
        encoding: 0x99 as char,
        piece: 'R',
        num: 1,
        forward: 4,
        right: 0,
    },
    MoveEnc {
        encoding: 0x9a as char,
        piece: 'Q',
        num: 1,
        forward: 6,
        right: 0,
    },
    MoveEnc {
        encoding: 0x9b as char,
        piece: 'P',
        num: 3,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0x9d as char,
        piece: 'Q',
        num: 1,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0x9f as char,
        piece: 'B',
        num: 2,
        forward: 4,
        right: -4,
    },
    MoveEnc {
        encoding: 0xa0 as char,
        piece: 'Q',
        num: 2,
        forward: 3,
        right: 0,
    },
    MoveEnc {
        encoding: 0xa2 as char,
        piece: 'Q',
        num: 1,
        forward: 2,
        right: 2,
    },
    MoveEnc {
        encoding: 0xa3 as char,
        piece: 'P',
        num: 8,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0xa5 as char,
        piece: 'R',
        num: 2,
        forward: 5,
        right: 0,
    },
    MoveEnc {
        encoding: 0xa9 as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 2,
    },
    MoveEnc {
        encoding: 0xab as char,
        piece: 'Q',
        num: 2,
        forward: 6,
        right: -6,
    },
    MoveEnc {
        encoding: 0xad as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 4,
    },
    MoveEnc {
        encoding: 0xae as char,
        piece: 'Q',
        num: 2,
        forward: 3,
        right: 3,
    },
    MoveEnc {
        encoding: 0xb0 as char,
        piece: 'Q',
        num: 2,
        forward: 4,
        right: 0,
    },
    MoveEnc {
        encoding: 0xb1 as char,
        piece: 'P',
        num: 6,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xb2 as char,
        piece: 'B',
        num: 1,
        forward: 6,
        right: -6,
    },
    MoveEnc {
        encoding: 0xb5 as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 5,
    },
    MoveEnc {
        encoding: 0xb7 as char,
        piece: 'Q',
        num: 1,
        forward: 5,
        right: 0,
    },
    MoveEnc {
        encoding: 0xb9 as char,
        piece: 'B',
        num: 2,
        forward: 3,
        right: 3,
    },
    MoveEnc {
        encoding: 0xbb as char,
        piece: 'P',
        num: 5,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0xbc as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 5,
    },
    MoveEnc {
        encoding: 0xbd as char,
        piece: 'Q',
        num: 2,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xbe as char,
        piece: 'K',
        num: 1,
        forward: 0,
        right: 1,
    },
    MoveEnc {
        encoding: 0xc1 as char,
        piece: 'B',
        num: 1,
        forward: 2,
        right: 2,
    },
    MoveEnc {
        encoding: 0xc2 as char,
        piece: 'B',
        num: 2,
        forward: 2,
        right: 2,
    },
    MoveEnc {
        encoding: 0xc3 as char,
        piece: 'B',
        num: 1,
        forward: 2,
        right: -2,
    },
    MoveEnc {
        encoding: 0xc4 as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 1,
    },
    MoveEnc {
        encoding: 0xc5 as char,
        piece: 'R',
        num: 2,
        forward: 4,
        right: 0,
    },
    MoveEnc {
        encoding: 0xc6 as char,
        piece: 'Q',
        num: 2,
        forward: 5,
        right: 0,
    },
    MoveEnc {
        encoding: 0xc7 as char,
        piece: 'P',
        num: 7,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xc8 as char,
        piece: 'P',
        num: 7,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xc9 as char,
        piece: 'Q',
        num: 2,
        forward: 7,
        right: 0,
    },
    MoveEnc {
        encoding: 0xca as char,
        piece: 'B',
        num: 2,
        forward: 3,
        right: -3,
    },
    MoveEnc {
        encoding: 0xcb as char,
        piece: 'P',
        num: 6,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0xcc as char,
        piece: 'B',
        num: 2,
        forward: 5,
        right: -5,
    },
    MoveEnc {
        encoding: 0xcd as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 2,
    },
    MoveEnc {
        encoding: 0xcf as char,
        piece: 'P',
        num: 4,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0xd1 as char,
        piece: 'P',
        num: 2,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xd2 as char,
        piece: 'N',
        num: 2,
        forward: 1,
        right: 2,
    },
    MoveEnc {
        encoding: 0xd3 as char,
        piece: 'N',
        num: 2,
        forward: 1,
        right: -2,
    },
    MoveEnc {
        encoding: 0xd7 as char,
        piece: 'Q',
        num: 1,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xd8 as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 6,
    },
    MoveEnc {
        encoding: 0xd9 as char,
        piece: 'Q',
        num: 1,
        forward: 2,
        right: -2,
    },
    MoveEnc {
        encoding: 0xda as char,
        piece: 'N',
        num: 1,
        forward: -2,
        right: -1,
    },
    MoveEnc {
        encoding: 0xdb as char,
        piece: 'P',
        num: 1,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xde as char,
        piece: 'P',
        num: 5,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xdf as char,
        piece: 'K',
        num: 1,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xe0 as char,
        piece: 'N',
        num: 2,
        forward: -1,
        right: 2,
    },
    MoveEnc {
        encoding: 0xe1 as char,
        piece: 'R',
        num: 1,
        forward: 7,
        right: 0,
    },
    MoveEnc {
        encoding: 0xe3 as char,
        piece: 'R',
        num: 2,
        forward: 3,
        right: 0,
    },
    MoveEnc {
        encoding: 0xe5 as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 4,
    },
    MoveEnc {
        encoding: 0xe6 as char,
        piece: 'P',
        num: 4,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xe7 as char,
        piece: 'Q',
        num: 1,
        forward: 4,
        right: 4,
    },
    MoveEnc {
        encoding: 0xe8 as char,
        piece: 'R',
        num: 1,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xe9 as char,
        piece: 'N',
        num: 1,
        forward: -1,
        right: 2,
    },
    MoveEnc {
        encoding: 0xeb as char,
        piece: 'P',
        num: 4,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0xec as char,
        piece: 'P',
        num: 1,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0xed as char,
        piece: 'Q',
        num: 1,
        forward: 7,
        right: 7,
    },
    MoveEnc {
        encoding: 0xee as char,
        piece: 'Q',
        num: 2,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xef as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 4,
    },
    MoveEnc {
        encoding: 0xf0 as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 7,
    },
    MoveEnc {
        encoding: 0xf1 as char,
        piece: 'Q',
        num: 1,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0xf3 as char,
        piece: 'N',
        num: 2,
        forward: 2,
        right: -1,
    },
    MoveEnc {
        encoding: 0xf4 as char,
        piece: 'R',
        num: 2,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xf5 as char,
        piece: 'B',
        num: 2,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        /* long castling */
        encoding: 0xf6 as char,
        piece: 'K',
        num: 1,
        forward: 0,
        right: -2,
    },
    MoveEnc {
        encoding: 0xf7 as char,
        piece: 'N',
        num: 1,
        forward: 1,
        right: -2,
    },
    MoveEnc {
        encoding: 0xf8 as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 1,
    },
    MoveEnc {
        encoding: 0xf9 as char,
        piece: 'Q',
        num: 2,
        forward: 6,
        right: 0,
    },
    MoveEnc {
        encoding: 0xfa as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 3,
    },
    MoveEnc {
        encoding: 0xfb as char,
        piece: 'Q',
        num: 2,
        forward: 2,
        right: 2,
    },
    MoveEnc {
        encoding: 0xfd as char,
        piece: 'Q',
        num: 1,
        forward: 7,
        right: 0,
    },
    MoveEnc {
        encoding: 0xfe as char,
        piece: 'Q',
        num: 2,
        forward: 3,
        right: -3,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use shakmaty::fen::Epd;
    use shakmaty::CastlingMode;

    #[test]
    fn test_rotation() {
        let src = "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq d3";
        let dst = "RNBQKBNR/PPPPPPPP/8/8/3p4/8/ppp1pppp/rnbqkbnr w - -";

        let epd = Epd::from_ascii(src.as_bytes()).expect("epd");
        let mut pos: Chess = epd.into_position(CastlingMode::Standard).expect("che");

        let (f, m) = rotate_board(&mut pos).expect("rotate");
        let exp = format!("{}", Epd::from_position(pos.clone(), EnPassantMode::Legal));

        let sq = Square::A2;

        assert_eq!(sq.flip_vertical(), Square::A7);
        assert_eq!(exp, dst);
        assert_eq!(f, true);
        assert_eq!(m, false);
    }

    #[test]
    fn test_board_str() {
        //let mut board: String = String::from("");

        assert_eq!(0, 1);
    }
}

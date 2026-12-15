//
// jja: swiss army knife for chess file formats
// src/cbh2.rs: ChessBase 2 database constants and utilities
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
// Based in part upon cbvault which is:
//     Copyright (c) 2026 the cbvault contributors
//     Copyright (c) 2026 the oschess-cb-bridge contributors
//     Licensed under the MIT License.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use once_cell::sync::Lazy;
use shakmaty::{Color, Role, Square};

use crate::cbh::cb_square;

/// Minimum size of a record of the game index (`.2cbh`), the first record is the file header.
pub const CB2H_RECORD_SIZE: usize = 192;

/// Magic of a record of the move and annotation files (`.2cbg` and `.2cba`).
pub const CB2_RECORD_MAGIC: [u8; 8] = [0x88, 0x77, 0x66, 0x55, 0x44, 0x33, 0x22, 0x11];
/// Size of the header of a record of the move and annotation files.
pub const CB2_RECORD_HEADER_SIZE: usize = 26;
/// Size of the header and the trailer of a record of the move and annotation files.
pub const CB2_RECORD_OVERHEAD: usize = 34;

/// Tag of a move record of a Chess960 game, in the low byte.
pub const CB2G_TAG_CHESS960: u16 = 2;

/// Move word: null move.
pub const CB2G_NULL_MOVE: u16 = 0xfffa;
/// Move word: start of the setup position.
pub const CB2G_START_POSITION: u16 = 0xfffb;
/// Move word: start of the moves.
pub const CB2G_MOVES: u16 = 0xfffc;
/// Move word: the previous move has an alternative, which follows the end of its line.
pub const CB2G_ALTERNATIVE: u16 = 0xfffd;
/// Move word: end of a line.
pub const CB2G_END_OF_LINE: u16 = 0xffff;
/// Move word of the setup position of a Chess960 game with castling squares.
pub const CB2G_CHESS960_SETUP: u16 = 1000;

/// First castling move word.
const CB2G_FIRST_CASTLE: u16 = 0xb129;
/// First castling move word of a Chess960 game.
const CB2G_FIRST_CASTLE_960: u16 = 0xb12d;
/// First piece word of a setup position.
const CB2G_FIRST_PIECE: u16 = 0xc02d;
/// Last piece word of a setup position.
const CB2G_LAST_PIECE: u16 = 0xc30c;

/// Annotation position of the game as a whole.
pub const CB2A_GAME: i32 = -1;
/// Annotation position which ends the annotations of a game.
pub const CB2A_END: i32 = 0x7fff_ffff;

/// Entity type of the name file (`.2lid`): players and annotators.
pub const CB2L_PLAYER: usize = 0;
/// Entity type of the name file (`.2lid`): tournaments.
pub const CB2L_TOURNAMENT: usize = 1;
/// Entity type of the name file (`.2lid`): sources.
pub const CB2L_SOURCE: usize = 2;
/// Entity type of the name file (`.2lid`): teams.
pub const CB2L_TEAM: usize = 4;
/// Magic of a deleted entity of the name file (`.2lid`).
pub const CB2L_DELETED: [u8; 8] = [0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99];

/// A piece captured by a `ChessBase` 2 move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cb2Capture {
    /// No piece is captured.
    Nothing,
    /// A piece of the given role is captured.
    Piece(Role),
    /// A pawn is captured en passant.
    EnPassant,
}

/// A decoded `ChessBase` 2 move word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cb2Move {
    /// A null move.
    Null,
    /// A move of a piece, which captures and promotes as stated.
    Normal {
        /// Color of the moving piece.
        color: Color,
        /// Role of the moving piece.
        role: Role,
        /// Origin square.
        from: Square,
        /// Target square.
        to: Square,
        /// The captured piece.
        capture: Cb2Capture,
        /// The promotion piece.
        promotion: Option<Role>,
    },
    /// Castling with the castling rook of the position.
    Castle {
        /// Color of the castling side.
        color: Color,
        /// True for castling king side.
        king_side: bool,
    },
}

/// The move words below the castling words: the moves of the pieces on an empty board, with
/// each possible capture and promotion.
static CB2_MOVES: Lazy<Vec<Cb2Move>> = Lazy::new(|| {
    const KING: &[(i8, i8)] = &[
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];
    const KNIGHT: &[(i8, i8)] = &[
        (-2, -1),
        (-2, 1),
        (2, -1),
        (2, 1),
        (-1, -2),
        (-1, 2),
        (1, -2),
        (1, 2),
    ];
    const BISHOP: &[(i8, i8)] = &[(-1, -1), (1, -1), (1, 1), (-1, 1)];
    const ROOK: &[(i8, i8)] = &[(-1, 0), (0, -1), (1, 0), (0, 1)];
    const QUEEN: &[(i8, i8)] = &[
        (-1, -1),
        (1, -1),
        (1, 1),
        (-1, 1),
        (-1, 0),
        (0, -1),
        (1, 0),
        (0, 1),
    ];
    const CAPTURES: [Cb2Capture; 6] = [
        Cb2Capture::Nothing,
        Cb2Capture::Piece(Role::Queen),
        Cb2Capture::Piece(Role::Knight),
        Cb2Capture::Piece(Role::Bishop),
        Cb2Capture::Piece(Role::Rook),
        Cb2Capture::Piece(Role::Pawn),
    ];
    const PROMOTIONS: [Role; 4] = [Role::Queen, Role::Knight, Role::Bishop, Role::Rook];

    let square = |file: i8, rank: i8| Square::new((rank * 8 + file) as u32);

    // Word 0 is unused.
    let mut moves = vec![Cb2Move::Null];
    for color in [Color::White, Color::Black] {
        for (role, directions, slides) in [
            (Role::King, KING, false),
            (Role::Queen, QUEEN, true),
            (Role::Knight, KNIGHT, false),
            (Role::Bishop, BISHOP, true),
            (Role::Rook, ROOK, true),
        ] {
            for cb in 0..64i8 {
                let (file, rank) = (cb / 8, cb % 8);
                for &(df, dr) in directions {
                    let mut step = 1;
                    loop {
                        let (to_file, to_rank) = (file + df * step, rank + dr * step);
                        if !(0..8).contains(&to_file) || !(0..8).contains(&to_rank) {
                            break;
                        }
                        for capture in CAPTURES {
                            moves.push(Cb2Move::Normal {
                                color,
                                role,
                                from: square(file, rank),
                                to: square(to_file, to_rank),
                                capture,
                                promotion: None,
                            });
                        }
                        if !slides {
                            break;
                        }
                        step += 1;
                    }
                }
            }
        }
    }
    for color in [Color::White, Color::Black] {
        let (forward, start, last, en_passant) = match color {
            Color::White => (1i8, 1i8, 6i8, 4i8),
            Color::Black => (-1, 6, 1, 3),
        };
        for file in 0..8i8 {
            for rank in 1..7i8 {
                let pawn = |to, capture, promotion| Cb2Move::Normal {
                    color,
                    role: Role::Pawn,
                    from: square(file, rank),
                    to,
                    capture,
                    promotion,
                };
                let to = square(file, rank + forward);
                if rank == start {
                    moves.push(pawn(
                        square(file, rank + 2 * forward),
                        Cb2Capture::Nothing,
                        None,
                    ));
                    moves.push(pawn(to, Cb2Capture::Nothing, None));
                } else if rank == last {
                    for promotion in PROMOTIONS {
                        moves.push(pawn(to, Cb2Capture::Nothing, Some(promotion)));
                    }
                } else {
                    moves.push(pawn(to, Cb2Capture::Nothing, None));
                }
                for to_file in [file - 1, file + 1] {
                    if !(0..8).contains(&to_file) {
                        continue;
                    }
                    let to = square(to_file, rank + forward);
                    if rank == last {
                        for capture in PROMOTIONS {
                            for promotion in PROMOTIONS {
                                moves.push(pawn(to, Cb2Capture::Piece(capture), Some(promotion)));
                            }
                        }
                    } else {
                        for &capture in &CAPTURES[1..] {
                            moves.push(pawn(to, capture, None));
                        }
                        if rank == en_passant {
                            moves.push(pawn(to, Cb2Capture::EnPassant, None));
                        }
                    }
                }
            }
        }
    }
    debug_assert_eq!(moves.len(), usize::from(CB2G_FIRST_CASTLE));
    moves
});

/// Decodes a `ChessBase` 2 move word, `None` if the word is not a move.
pub fn cb2_move(word: u16) -> Option<Cb2Move> {
    let castle = |index: u16| Cb2Move::Castle {
        color: if index < 2 {
            Color::White
        } else {
            Color::Black
        },
        king_side: index % 2 == 1,
    };
    match word {
        CB2G_NULL_MOVE => Some(Cb2Move::Null),
        0 => None,
        word if word < CB2G_FIRST_CASTLE => CB2_MOVES.get(usize::from(word)).copied(),
        word if word < CB2G_FIRST_CASTLE_960 => Some(castle(word - CB2G_FIRST_CASTLE)),
        // The Chess960 castling words also hold the start position, the castling rook of the
        // position is used instead.
        word if word < CB2G_FIRST_PIECE => Some(castle((word - CB2G_FIRST_CASTLE_960) % 4)),
        _ => None,
    }
}

/// Decodes a piece word of a `ChessBase` 2 setup position, `None` if the word is not one.
pub fn cb2_piece(word: u16) -> Option<(Color, Role, Square)> {
    const ROLES: [Role; 5] = [
        Role::King,
        Role::Queen,
        Role::Knight,
        Role::Bishop,
        Role::Rook,
    ];
    const BLACK_PIECES: u16 = CB2G_FIRST_PIECE + 5 * 64;
    const WHITE_PAWNS: u16 = BLACK_PIECES + 5 * 64;
    const BLACK_PAWNS: u16 = WHITE_PAWNS + 48;

    let piece = |base: u16, color| {
        let index = word - base;
        let sq = cb_square((index % 64) as u8);
        (
            color,
            ROLES[usize::from(index / 64)],
            Square::new(u32::from(sq)),
        )
    };
    // Pawns are on the second to the seventh rank, six squares per file.
    let pawn = |base: u16, color| {
        let index = word - base;
        let sq = cb_square(((index / 6) * 8 + index % 6 + 1) as u8);
        (color, Role::Pawn, Square::new(u32::from(sq)))
    };
    match word {
        CB2G_FIRST_PIECE..BLACK_PIECES => Some(piece(CB2G_FIRST_PIECE, Color::White)),
        BLACK_PIECES..WHITE_PAWNS => Some(piece(BLACK_PIECES, Color::Black)),
        WHITE_PAWNS..BLACK_PAWNS => Some(pawn(WHITE_PAWNS, Color::White)),
        BLACK_PAWNS..=CB2G_LAST_PIECE => Some(pawn(BLACK_PAWNS, Color::Black)),
        _ => None,
    }
}

/// Returns the pieces on the first rank of the given Chess960 start position, `None` if the
/// number is not one.
pub fn chess960_rank(number: u16) -> Option<[Role; 8]> {
    const KNIGHTS: [(usize, usize); 10] = [
        (0, 1),
        (0, 2),
        (0, 3),
        (0, 4),
        (1, 2),
        (1, 3),
        (1, 4),
        (2, 3),
        (2, 4),
        (3, 4),
    ];
    if number >= 960 {
        return None;
    }
    let number = usize::from(number);
    let light = 2 * (number % 4) + 1;
    let dark = 2 * ((number / 4) % 4);
    let queen = (number / 16) % 6;
    let (knight1, knight2) = KNIGHTS[number / 96];

    let mut rank = [Role::Rook; 8];
    rank[light] = Role::Bishop;
    rank[dark] = Role::Bishop;
    let mut free: Vec<usize> = (0..8).filter(|&f| f != light && f != dark).collect();
    rank[free.remove(queen)] = Role::Queen;
    rank[free.remove(knight1)] = Role::Knight;
    rank[free.remove(knight2 - 1)] = Role::Knight;
    // The remaining files hold a rook, the king and a rook.
    rank[free[1]] = Role::King;
    Some(rank)
}

/// Returns the checksum of the content of a record of the move and annotation files.
///
/// Byte `i` of the checksum is the sum of the `i`th of eight equal parts of the content, a
/// content shorter than eight bytes is taken as it is.
pub fn cb2_checksum(content: &[u8]) -> u64 {
    let size = content.len() / 8;
    if size == 0 {
        let mut bytes = [0u8; 8];
        bytes[..content.len()].copy_from_slice(content);
        return u64::from_le_bytes(bytes);
    }
    let mut checksum = 0u64;
    for (i, part) in content.chunks_exact(size).take(8).enumerate() {
        let sum = part.iter().fold(0u8, |sum, &byte| sum.wrapping_add(byte));
        checksum |= u64::from(sum) << (8 * i);
    }
    checksum
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(color: Color, role: Role) -> u16 {
        (1..CB2G_FIRST_CASTLE)
            .find(|&word| {
                matches!(cb2_move(word), Some(Cb2Move::Normal { color: c, role: r, .. }) if c == color && r == role)
            })
            .unwrap()
    }

    #[test]
    fn test_cb2_move_blocks() {
        assert_eq!(CB2_MOVES.len(), usize::from(CB2G_FIRST_CASTLE));
        assert_eq!(first(Color::White, Role::Queen), 0x09d9);
        assert_eq!(first(Color::White, Role::Knight), 0x2bf9);
        assert_eq!(first(Color::White, Role::Bishop), 0x33d9);
        assert_eq!(first(Color::White, Role::Rook), 0x40f9);
        assert_eq!(first(Color::Black, Role::King), 0x55f9);
        assert_eq!(first(Color::Black, Role::Queen), 0x5fd1);
        assert_eq!(first(Color::Black, Role::Knight), 0x81f1);
        assert_eq!(first(Color::Black, Role::Bishop), 0x89d1);
        assert_eq!(first(Color::Black, Role::Rook), 0x96f1);
        assert_eq!(first(Color::White, Role::Pawn), 0xabf1);
        assert_eq!(first(Color::Black, Role::Pawn), 0xae8d);
        assert_eq!(
            cb2_move(0xb12a),
            Some(Cb2Move::Castle {
                color: Color::White,
                king_side: true
            })
        );
        assert_eq!(
            cb2_move(CB2G_FIRST_CASTLE_960 + 4 * 518 + 2),
            Some(Cb2Move::Castle {
                color: Color::Black,
                king_side: false
            })
        );
        assert_eq!(cb2_move(0), None);
        assert_eq!(cb2_move(CB2G_FIRST_PIECE), None);
    }

    #[test]
    fn test_cb2_piece() {
        assert_eq!(
            cb2_piece(0xc02d),
            Some((Color::White, Role::King, Square::A1))
        );
        assert_eq!(
            cb2_piece(0xc16d),
            Some((Color::Black, Role::King, Square::A1))
        );
        assert_eq!(
            cb2_piece(0xc2ad),
            Some((Color::White, Role::Pawn, Square::A2))
        );
        assert_eq!(
            cb2_piece(0xc2dd),
            Some((Color::Black, Role::Pawn, Square::A2))
        );
        assert_eq!(
            cb2_piece(0xc02d + 4 * 64 + 6 * 8),
            Some((Color::White, Role::Rook, Square::G1))
        );
        assert_eq!(cb2_piece(CB2G_FIRST_PIECE - 1), None);
        assert_eq!(cb2_piece(CB2G_LAST_PIECE + 1), None);
    }

    #[test]
    fn test_chess960_rank() {
        use Role::*;
        assert_eq!(
            chess960_rank(518),
            Some([Rook, Knight, Bishop, Queen, King, Bishop, Knight, Rook])
        );
        assert_eq!(
            chess960_rank(0),
            Some([Bishop, Bishop, Queen, Knight, Knight, Rook, King, Rook])
        );
        assert_eq!(chess960_rank(960), None);
    }

    #[test]
    fn test_cb2_checksum() {
        assert_eq!(cb2_checksum(&[1, 2, 3]), 0x030201);
        let content: Vec<u8> = (0..17).collect();
        let expect: u64 = (0..8)
            .map(|i| ((2 * i + 2 * i + 1) as u64) << (8 * i))
            .sum();
        assert_eq!(cb2_checksum(&content), expect);
    }
}

//
// jja: swiss army knife for chess file formats
// src/chess.rs: Chess logic
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon ChessX's src/database/*.cpp which is:
//     Copyright (C) 2015, 2017 by Jens Nissen jens-chessx@gmx.net
//
// SPDX-License-Identifier: GPL-3.0-or-later

use shakmaty::{File, Move, Piece, Position, Role, Square};

pub const ROOT: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -";

pub fn square_mirror_rank(s: Square) -> Square {
    Square::try_from(s as u8 ^ 0x38).expect("mirror rank square")
}

pub fn square_mirror_file(s: Square) -> Square {
    Square::try_from(s as u8 ^ 0x07).expect("mirror file square")
}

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

pub fn has_en_passant(position: &dyn Position) -> bool {
    for mv in position.legal_moves() {
        if let Move::EnPassant { from: _, to: _ } = mv {
            return true;
        }
    }
    false
}

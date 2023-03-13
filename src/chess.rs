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

use shakmaty::fen::Epd;
use shakmaty::san::San;
use shakmaty::{CastlingMode, Chess, EnPassantMode, File, Move, Piece, Position, Role, Square};

use crate::polyglot::zobrist_hash;

pub const ROOT: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -";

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

    let header = String::from(format!("# key: {:#x}\n# epd: {}", hash, epd));
    let mut san_line = String::from("# san: ");
    let mut uci_line = String::from("# uci: ");

    let mut idx = 0;
    for (san, uci) in &moves {
        if idx != 0 {
            san_line.push_str(", ");
            uci_line.push_str(", ");
        }
        san_line.push_str(san);
        uci_line.push_str(uci);
        idx += 1;
    }

    return String::from(format!("{}\n{}\n{}", header, san_line, uci_line));
}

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

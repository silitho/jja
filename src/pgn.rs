//
// jja: swiss army knife for chess file formats
// src/pgn.rs: Portable Game Notation utilities
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use pgn_reader::{BufferedReader, SanPlus, Skip, Visitor};

use shakmaty::fen::Epd;
use shakmaty::{Chess, EnPassantMode, Position};

struct PositionTracker {
    position: Chess,
    valid: bool,
}

impl PositionTracker {
    fn new() -> Self {
        PositionTracker {
            position: Chess::default(),
            valid: true,
        }
    }
}

impl Visitor for PositionTracker {
    type Result = Chess;

    fn san(&mut self, san_plus: SanPlus) {
        if !self.valid {
            return;
        }

        let san = san_plus.san;
        let mov = match san.to_move(&self.position) {
            Ok(mov) => mov,
            Err(err) => {
                let epd = format!(
                    "{}",
                    Epd::from_position(self.position.clone(), EnPassantMode::Legal)
                );
                eprintln!("illegal SAN move `{}' in position `{}': {}", san, epd, err);
                self.valid = false;
                return;
            }
        };

        self.position.play_unchecked(&mov);
    }

    fn begin_variation(&mut self) -> Skip {
        Skip(true) // stay in the mainline
    }

    fn end_game(&mut self) -> Self::Result {
        let p = self.position.clone();
        self.position = Chess::default();
        p
    }
}

pub fn pgn2epd(pgn: &str) -> String {
    let mut reader = BufferedReader::new_cursor(&pgn[..]);

    let mut tracker = PositionTracker::new();
    let position = reader
        .read_game(&mut tracker)
        .expect("pgn")
        .expect("invalid pgn argument");

    format!("{}", Epd::from_position(position, EnPassantMode::Legal))
}

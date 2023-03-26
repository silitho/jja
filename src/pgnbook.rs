//
// jja: swiss army knife for chess file formats
// src/pgn.rs: Portable Game Notation parsing and import
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    fs::File,
    io::Read,
    mem,
    sync::{Arc, Mutex},
};

use std::collections::BTreeMap;

use pgn_reader::{BufferedReader, RawHeader, San, SanPlus, Skip, Visitor};

use shakmaty::uci::Uci;
use shakmaty::{fen::Fen, CastlingMode, Chess, Position};

use crate::hash::zobrist_hash;
use crate::inc_progress_bar_if_tty;
use crate::polyglot::from_uci;
use crate::system::{DISPLAY_PROGRESS, IS_TTY};

#[derive(Copy, Clone, Default, Debug)]
#[repr(C, packed)]
pub struct GameEntry {
    pub key: u64,
    pub mov: u16,
    pub turn: bool,
    pub ngames: u64,
    pub nwon: u64,
    pub nlost: u64,
}

impl GameEntry {
    pub fn weight(self) -> u64 {
        let draws: u64 = self
            .ngames
            .saturating_sub(self.nwon.saturating_add(self.nlost));
        2u64.saturating_mul(self.nwon).saturating_add(draws)
    }
}

pub struct Game {
    pos: Chess,
    sans: Vec<San>,
    result: i8,
    valid: bool,
}

impl Game {
    fn merge(self, opening_book: &Arc<Mutex<BTreeMap<u64, Vec<GameEntry>>>>) {
        let mut pos = self.pos;
        let mut hash = zobrist_hash(&pos);

        for san in self.sans {
            let mov = san.to_move(&pos).unwrap();
            let uci = Uci::from_move(&mov, CastlingMode::Standard);
            let entry_key = hash;

            pos.play_unchecked(&mov);
            hash = zobrist_hash(&pos);

            let mut opening_book = opening_book.lock().unwrap();
            let entry_vec = opening_book.entry(entry_key).or_insert_with(Vec::new);

            let found_entry = entry_vec
                .iter_mut()
                .find(|entry| entry.mov == from_uci(uci.clone()));

            if let Some(entry) = found_entry {
                entry.ngames += 1;
                match self.result {
                    1 => {
                        if pos.turn().is_white() {
                            entry.nwon += 1;
                        } else {
                            entry.nlost += 1;
                        }
                    }
                    -1 => {
                        if pos.turn().is_white() {
                            entry.nlost += 1;
                        } else {
                            entry.nwon += 1;
                        }
                    }
                    _ => {}
                }
            } else {
                let new_entry = GameEntry {
                    key: entry_key,
                    mov: from_uci(uci),
                    ngames: 1,
                    nwon: if self.result == 1 && pos.turn().is_white()
                        || self.result == -1 && pos.turn().is_black()
                    {
                        1
                    } else {
                        0
                    },
                    nlost: if self.result == 1 && pos.turn().is_black()
                        || self.result == -1 && pos.turn().is_white()
                    {
                        1
                    } else {
                        0
                    },
                    turn: pos.turn().is_white(),
                };
                entry_vec.push(new_entry);
            }
        }
    }
}

pub struct OpeningBookMaker {
    games: usize,
    game: Game,
}

impl OpeningBookMaker {
    fn new() -> OpeningBookMaker {
        OpeningBookMaker {
            games: 0,
            game: Game {
                pos: Chess::default(),
                sans: Vec::new(),
                result: 0,
                valid: true,
            },
        }
    }
}

impl Visitor for OpeningBookMaker {
    type Result = Game;

    fn begin_game(&mut self) {
        self.games += 1;
    }

    fn header(&mut self, key: &[u8], value: RawHeader<'_>) {
        // Support games from a non-standard starting position.
        if key == b"FEN" {
            let fen = match Fen::from_ascii(value.as_bytes()) {
                Ok(fen) => fen,
                Err(err) => {
                    eprintln!(
                        "invalid fen header in game {}: {} ({:?})",
                        self.games, err, value
                    );
                    self.game.valid = false;
                    return;
                }
            };

            self.game.pos = match fen.into_position(CastlingMode::Chess960) {
                Ok(pos) => pos,
                Err(err) => {
                    eprintln!(
                        "illegal FEN header in game {}: {} ({:?})",
                        self.games, err, value
                    );
                    self.game.valid = false;
                    return;
                }
            };
        } else if key == b"Result" {
            let result_str = match std::str::from_utf8(value.as_bytes()) {
                Ok(s) => s,
                Err(_) => {
                    eprintln!("invalid Result header in game {}: {:?}", self.games, value);
                    self.game.valid = false;
                    return;
                }
            };

            let result_str = result_str.trim();
            self.game.result = if result_str.starts_with("1-") {
                1
            } else if result_str.starts_with('0') {
                -1
            } else if result_str.starts_with("1/") {
                0
            } else if result_str.starts_with('*') || result_str.starts_with('?') {
                self.game.valid = false;
                return;
            } else {
                eprintln!("invalid Result header in game {}: {:?}", self.games, value);
                self.game.valid = false;
                return;
            };
        }
    }

    fn end_headers(&mut self) -> Skip {
        Skip(!self.game.valid)
    }

    fn begin_variation(&mut self) -> Skip {
        Skip(true) // stay in the mainline
    }

    fn san(&mut self, san_plus: SanPlus) {
        if self.game.valid {
            self.game.sans.push(san_plus.san);
        }
    }

    fn end_game(&mut self) -> Self::Result {
        mem::replace(
            &mut self.game,
            Game {
                pos: Chess::default(),
                sans: Vec::with_capacity(80),
                result: 0,
                valid: true,
            },
        )
    }
}

pub fn create_opening_book(
    pgn_files: &[String],
    threads: usize,
) -> Result<BTreeMap<u64, Vec<GameEntry>>, Box<dyn std::error::Error>> {
    let opening_book = Arc::new(Mutex::new(BTreeMap::new()));

    for arg in pgn_files {
        let file = File::open(arg)?;

        let uncompressed: Box<dyn Read + Send> = if arg.ends_with(".zst") {
            Box::new(zstd::Decoder::new(file)?)
        } else if arg.ends_with(".bz2") {
            Box::new(bzip2::read::MultiBzDecoder::new(file))
        } else if arg.ends_with(".xz") {
            Box::new(xz2::read::XzDecoder::new(file))
        } else if arg.ends_with(".gz") {
            Box::new(flate2::read::GzDecoder::new(file))
        } else if arg.ends_with(".lz4") {
            Box::new(lz4::Decoder::new(file)?)
        } else {
            Box::new(file)
        };

        let mut opening_book_maker = OpeningBookMaker::new();
        let (send, recv) = crossbeam::channel::bounded(128);
        let (progress_sender, progress_receiver) = crossbeam::channel::unbounded();

        crossbeam::scope(|scope| {
            scope.spawn(move |_| {
                for game in BufferedReader::new(uncompressed).into_iter(&mut opening_book_maker) {
                    send.send(game.expect("io")).unwrap();
                    progress_sender.send(()).unwrap();
                }
            });

            // Progress reporting thread
            scope.spawn(move |_| {
                for _ in progress_receiver {
                    inc_progress_bar_if_tty!();
                }
            });

            for _ in 0..threads {
                let recv = recv.clone();
                let opening_book = Arc::clone(&opening_book);
                scope.spawn(move |_| {
                    for game in recv {
                        game.merge(&opening_book);
                    }
                });
            }
        })
        .unwrap();
    }

    let book = opening_book.lock().unwrap().clone();
    Ok(book)
}

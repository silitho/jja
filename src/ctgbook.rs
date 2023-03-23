//
// jja: swiss army knife for chess file formats
// src/ctgdatabase.rs: CTG book file interface
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon remoteglot which is:
//     Copyright 2007 Steinar H. Gunderson <steinar+remoteglot@gunderson.no>
//     Licensed under the GNU General Public License, version 2.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::cmp::Ordering;
use std::collections::HashMap;
use std::io::{Error, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;

use shakmaty::fen::Epd;
use shakmaty::uci::Uci;
use shakmaty::{
    Bitboard, CastlingMode, CastlingSide, Chess, Color, EnPassantMode, File, Piece, Position, Rank,
    Role, Square,
};

use crate::chess::print_board;
use crate::ctg::*;
use crate::hash::{zobrist_hash, ZobristHashMap, ZobristHashSet, ZobristHasherBuilder};
use crate::inc_progress_bar_if_tty;
use crate::system::{DISPLAY_PROGRESS, IS_TTY};

/// A structure representing a ChessBase CTG entry with data on the move and game statistics.
#[derive(Debug)]
pub struct CtgEntry {
    pub uci: String,
    pub win: u32,
    pub draw: u32,
    pub loss: u32,
    pub nags: Option<String>,
    pub comment: Option<String>,
    pub recommendation: u8,
    pub avg_rating_games: u32,
    pub avg_rating_score: u32,
    pub perf_rating_games: u32,
    pub perf_rating_score: u32,
}

/// A structure representing a ChessBase CTG database with associated files and metadata.
pub struct CtgBook {
    /* ctg */
    path: Box<Path>,
    ctg_file: Option<std::fs::File>,
    cto_file: Option<std::fs::File>,
    ctb_file: Option<std::fs::File>,
    pub page_bounds: PageBounds,
    /* position encoder */
    position: [i8; 32],
    pos_len: u8,
    bits_left: u8,
}

impl CtgEntry {
    pub fn avg(&self) -> f64 {
        if self.avg_rating_games == 0 {
            0.0
        } else {
            self.avg_rating_score as f64 / self.avg_rating_games as f64
        }
    }
    pub fn perf(&self) -> f64 {
        if self.perf_rating_games == 0 {
            0.0
        } else {
            self.perf_rating_score as f64 / self.perf_rating_games as f64
        }
    }
}

/// Sorts a list of CtgEntry moves according to the following criteria:
///
/// 1. Moves with NAG "!!" are prioritized.
/// 2. Moves with recommendation 0xa4 or 0x80 (without "?") are prioritized.
/// 3. Moves with recommendation 0x80 are prioritized.
/// 4. If no NAGs, no colors, and performance ratings are equal, prioritize moves with more points.
///    Points are calculated as the sum of wins and half of draws.
///
/// # Arguments
///
/// * `moves` - A mutable slice of CtgEntry that needs to be sorted.
///
pub fn sort_ctg_moves(moves: &mut [CtgEntry]) {
    moves.sort_by(|a, b| {
        let a_color = if a.recommendation == 0xa4
            || (a.recommendation == 0x80 && !a.nags.as_deref().unwrap_or("").contains('?'))
        {
            2
        } else if a.nags.as_deref().unwrap_or("").contains("!!") {
            1
        } else if a.recommendation == 0x80 {
            0
        } else {
            -1
        };

        let b_color = if b.recommendation == 0xa4
            || (b.recommendation == 0x80 && !b.nags.as_deref().unwrap_or("").contains('?'))
        {
            2
        } else if b.nags.as_deref().unwrap_or("").contains("!!") {
            1
        } else if b.recommendation == 0x80 {
            0
        } else {
            -1
        };

        let a_points = a.win + a.draw / 2;
        let b_points = b.win + b.draw / 2;

        let a_priority = (
            a_color,
            a.nags.as_deref().unwrap_or("").contains("!!"),
            a.perf(),
            a_points,
        );
        let b_priority = (
            b_color,
            b.nags.as_deref().unwrap_or("").contains("!!"),
            b.perf(),
            b_points,
        );

        b_priority
            .partial_cmp(&a_priority)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

/*
 * Database Interface Implementation
 */
impl CtgBook {
    /// Opens a CTG database with the given filename.
    ///
    /// # Arguments
    ///
    /// * `file_name` - A string slice containing the filename of the CTG database.
    ///
    /// # Returns
    ///
    /// A `Result` containing a `CtgBook` instance if successful, or an `Error` otherwise.
    pub fn open<P: AsRef<Path>>(file_name: P) -> Result<Self, Error> {
        let mut db = CtgBook {
            path: file_name.as_ref().into(),
            ctg_file: None,
            cto_file: None,
            ctb_file: None,
            page_bounds: PageBounds {
                pad: 0,
                low: 0,
                high: 0,
            },
            position: [0; 32],
            pos_len: 0,
            bits_left: 0,
        };

        db.open_file(true)?;

        let mut buf = [0; 12];
        let ctb_file = db.ctb_file.as_mut().unwrap();
        ctb_file.read_exact(&mut buf)?;

        // Read out upper and lower page limits.
        db.page_bounds.low = i32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]);
        db.page_bounds.high = i32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]);
        // Actually, closing ctb here would be ok

        Ok(db)
    }

    /// Opens the associated CTG, CTO, and CTB files.
    ///
    /// # Arguments
    ///
    /// * `_read_only` - A boolean indicating if the files should be opened in read-only mode.
    ///
    /// # Returns
    ///
    /// A `Result` containing an empty `()` if successful, or an `Error` otherwise.
    fn open_file(&mut self, _read_only: bool) -> Result<(), Error> {
        let filename_cto = self.path.with_extension("cto");
        let filename_ctb = self.path.with_extension("ctb");

        let file = std::fs::File::open(&self.path)?;
        let file_cto = std::fs::File::open(filename_cto)?;
        let file_ctb = std::fs::File::open(filename_ctb)?;

        self.ctg_file = Some(file);
        self.cto_file = Some(file_cto);
        self.ctb_file = Some(file_ctb);

        Ok(())
    }

    /// Closes the associated CTG, CTO, and CTB files.
    ///
    /// # Returns
    ///
    /// A `Result` containing an empty `()` if successful, or an `Error` otherwise.
    pub fn close(&mut self) -> Result<(), Error> {
        if let Some(mut ctg_file) = self.ctg_file.take() {
            ctg_file.flush()?;
            drop(ctg_file);
            self.ctg_file = None;
        }
        if let Some(mut cto_file) = self.cto_file.take() {
            cto_file.flush()?;
            drop(cto_file);
            self.cto_file = None;
        }
        if let Some(mut ctb_file) = self.ctb_file.take() {
            ctb_file.flush()?;
            drop(ctb_file);
            self.ctb_file = None;
        }

        Ok(())
    }

    /// Returns the total number of entries in the CTG database.
    ///
    /// # Returns
    ///
    /// A `Result` containing the number of entries as `usize` if successful, or an `Error` otherwise.
    pub fn num_entries(&mut self) -> Result<usize, Error> {
        let mut num: usize = 0;

        // Pages are a uniform 4096 bytes.
        let mut buf = [0u8; 4096];

        for page_index in self.page_bounds.low..=self.page_bounds.high {
            self.ctg_file
                .as_mut()
                .expect("database closed")
                .seek(SeekFrom::Start(4096 * (page_index + 1) as u64))?;
            match self
                .ctg_file
                .as_mut()
                .expect("database closed")
                .read_exact(&mut buf)
            {
                Ok(_) => {}
                Err(ref e) if e.kind() == ErrorKind::UnexpectedEof => break,
                Err(err) => return Err(err),
            };

            num += (buf[0] as usize) << 8 | (buf[1] as usize);
        }

        Ok(num)
    }

    /// Extracts all positions from the CTG database, starting from the given EPD string.
    ///
    /// # Arguments
    ///
    /// * `epd` - A string slice containing the EPD of the initial position.
    ///
    /// # Returns
    ///
    /// A `Result` containing a reference to a `BTreeMap` with positions if successful,
    /// or a `Box<dyn std::error::Error>` otherwise.
    pub fn extract_all(&mut self, epd: &str) -> Result<ZobristHashMap, Box<dyn std::error::Error>> {
        let epd = Epd::from_ascii(epd.as_bytes())?;
        let root: Chess = epd.into_position(CastlingMode::Standard)?;

        self.extract_all2(root)
    }

    /// Extracts all positions from the CTG database, starting from the given `root` position.
    ///
    /// # Arguments
    ///
    /// * `root` - A `Chess` instance representing the initial position.
    ///
    /// # Returns
    ///
    /// A Result containing a reference to a BTreeMap with positions if successful,
    /// or a Box<dyn std::error::Error> otherwise.
    pub fn extract_all2(
        &mut self,
        root: Chess,
    ) -> Result<ZobristHashMap, Box<dyn std::error::Error>> {
        let mut stack: Vec<Chess> = Vec::new();
        let mut visited: ZobristHashSet = HashMap::with_hasher(ZobristHasherBuilder::default());
        let mut tree: ZobristHashMap = HashMap::with_hasher(ZobristHasherBuilder::default());

        stack.push(root.clone());

        let hash = zobrist_hash(&root);
        visited.insert(hash, ());

        while !stack.is_empty() {
            let pos = stack.pop().unwrap();

            match self.lookup_moves(&pos) {
                Err(ref e) if e.kind() == ErrorKind::UnexpectedEof => {}
                Err(e) => return Err(Box::new(e)),
                Ok(None) => {}
                Ok(Some(moves)) => {
                    let hash = zobrist_hash(&pos);
                    tree.insert(hash, pos.clone());
                    inc_progress_bar_if_tty!();

                    for entry in moves.iter() {
                        let mut child_pos = pos.clone();
                        let uci = match Uci::from_ascii(entry.uci.as_bytes()) {
                            Ok(uci) => uci,
                            Err(err) => {
                                let epd = format!(
                                    "{}",
                                    Epd::from_position(child_pos, EnPassantMode::Legal)
                                );
                                if *IS_TTY {
                                    progress_bar::print_progress_bar_info(
                                        "Skipping",
                                        &format!(
                                            "invalid move with fen:{} uci:{} err:{:?}",
                                            epd, entry.uci, err
                                        ),
                                        progress_bar::Color::Red,
                                        progress_bar::Style::Bold,
                                    );
                                } else {
                                    eprintln!(
                                        "Skipping invalid move with fen:{} uci:{} err:{:?}",
                                        epd, entry.uci, err
                                    );
                                }
                                continue;
                            }
                        };
                        let mov = match uci.to_move(&child_pos) {
                            Ok(mov) => mov,
                            Err(err) => {
                                let epd = format!(
                                    "{}",
                                    Epd::from_position(child_pos, EnPassantMode::Legal)
                                );
                                if *IS_TTY {
                                    progress_bar::print_progress_bar_info(
                                        "Skipping",
                                        &format!(
                                            "illegal move with fen:{} uci:{} err:{:?}",
                                            epd, entry.uci, err
                                        ),
                                        progress_bar::Color::Red,
                                        progress_bar::Style::Bold,
                                    );
                                } else {
                                    eprintln!(
                                        "Skipping illegal move with fen:{} uci:{} err:{:?}",
                                        epd, entry.uci, err
                                    );
                                }
                                continue;
                            }
                        };
                        child_pos.play_unchecked(&mov);

                        let hash = zobrist_hash(&child_pos);
                        visited.entry(hash).or_insert_with(|| {
                            stack.push(child_pos.clone());
                            /*()*/
                        });
                    }
                }
            };
        }

        Ok(tree)
    }

    /// Searches for a position in the CTG database.
    ///
    /// # Arguments
    ///
    /// * `c` - A `u32` value representing the position index.
    /// * `result` - A mutable byte slice to store the result.
    ///
    /// # Returns
    ///
    /// A `Result` containing a boolean value indicating whether the position is found if successful,
    /// or an `Error` otherwise.
    fn search_position(&mut self, c: u32, result: &mut [u8]) -> Result<bool, Error> {
        let mut buf = [0u8; 4];
        self.cto_file
            .as_mut()
            .expect("database closed")
            .seek(SeekFrom::Start((c * 4 + 16) as u64))?;
        self.cto_file
            .as_mut()
            .expect("database closed")
            .read_exact(&mut buf)?;

        let page = u32::from_be_bytes(buf) as i32;
        if page < 0 {
            return Ok(false);
        }

        self.read_page(page, result)
    }

    /// Reads a page from the CTG database.
    ///
    /// # Arguments
    ///
    /// * `page` - An `i32` value representing the page index.
    /// * `result` - A mutable byte slice to store the result.
    ///
    /// # Returns
    ///
    /// A `Result` containing a boolean value indicating whether the position is found if successful,
    /// or an `Error` otherwise.
    fn read_page(&mut self, page: i32, result: &mut [u8]) -> Result<bool, Error> {
        let mut pagebuf = [0u8; 4096];
        self.ctg_file
            .as_mut()
            .expect("database closed")
            .seek(SeekFrom::Start((page * 4096 + 4096) as u64))?;
        self.ctg_file
            .as_mut()
            .expect("database closed")
            .read_exact(&mut pagebuf)?;

        let mut pos = 4;
        let page_end = i16::from_be_bytes([pagebuf[2], pagebuf[3]]) as usize;

        let position_u8 = unsafe {
            std::slice::from_raw_parts(self.position.as_ptr() as *const u8, self.pos_len as usize)
        };
        while pos < page_end {
            if pagebuf[pos] != position_u8[0]
                || &pagebuf[pos..pos + self.pos_len as usize] != position_u8
            {
                pos += (pagebuf[pos] & 0x1f) as usize;
                pos += pagebuf[pos] as usize;
                pos += 33;
                continue;
            }
            pos += (pagebuf[pos] & 0x1f) as usize;
            let len = pagebuf[pos] as usize + 33;
            result[..len].copy_from_slice(&pagebuf[pos..pos + len]);
            return Ok(true);
        }

        Ok(false)
    }

    /// Looks up the position in the CTG database.
    ///
    /// # Arguments
    ///
    /// * `result` - A mutable byte slice to store the result.
    ///
    /// # Returns
    ///
    /// A `Result` containing a boolean value indicating whether the position is found if successful,
    /// or an `Error` otherwise.
    fn lookup_position(&mut self, result: &mut [u8]) -> Result<bool, Error> {
        let hash = gen_hash(&self.position, self.pos_len as usize);
        let mut key = 0u32;

        let mut mask = 0;
        while key <= self.page_bounds.high as u32 {
            key = ((hash as u32) & mask) + mask;
            if key >= self.page_bounds.low as u32 && self.search_position(key, result)? {
                return Ok(true);
            }
            mask = 2 * mask + 1;
        }

        Ok(false)
    }

    /// Puts a bit into the position array.
    ///
    /// # Arguments
    ///
    /// * `x` - A boolean value representing the bit to put.
    fn put_bit(&mut self, x: bool) {
        self.position[self.pos_len as usize] <<= 1;
        if x {
            self.position[self.pos_len as usize] |= 1;
        }

        if self.bits_left == 1 {
            self.pos_len += 1;
            self.bits_left = 8;
        } else {
            self.bits_left -= 1;
        }
    }

    fn encode_position(&mut self, position: &Chess, invert: bool, castling_rights: Bitboard) {
        // clear out
        self.position = [0; 32];

        // leave some room for the header byte, which will be filled last
        self.pos_len = 1;
        self.bits_left = 8;

        // slightly unusual ordering
        for x in 0..8 {
            for y in 0..8 {
                // SAFETY: The loop range guarantees safe
                // conversion from integers to File & Rank
                // respectively.
                let square = unsafe {
                    Square::from_coords(
                        File::new_unchecked(x as u32),
                        Rank::new_unchecked((7 - y) as u32),
                    )
                };
                let piece = position.board().piece_at(square);
                let piece_char = piece.map_or(' ', |p| {
                    let c = p.char();
                    if c.is_ascii_uppercase() {
                        c.to_ascii_lowercase()
                    } else {
                        c.to_ascii_uppercase()
                    }
                });
                match piece_char {
                    ' ' => self.put_bit(false),
                    'p' => {
                        self.put_bit(true);
                        self.put_bit(true);
                        self.put_bit(true);
                    }
                    'P' => {
                        self.put_bit(true);
                        self.put_bit(true);
                        self.put_bit(false);
                    }
                    'r' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(true);
                        self.put_bit(true);
                    }
                    'R' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(true);
                        self.put_bit(false);
                    }
                    'b' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(true);
                    }
                    'B' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                    }
                    'n' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(true);
                    }
                    'N' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(false);
                    }
                    'q' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(true);
                    }
                    'Q' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(false);
                    }
                    'k' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(true);
                    }
                    'K' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                    }
                    _ => unreachable!("invalid piece char `{:?}'", piece_char),
                };

                eprintln!(
                    "Square:{} Piece:{} Position:{:?}",
                    square, piece_char, self.position
                );
            }
        }

        // en passant
        let mut ep_any = false;
        let ep_column = position
            .maybe_ep_square()
            .map(|square| (square.file() as u8 + b'a') as char)
            .map(|c| c.to_string())
            .unwrap_or_else(|| String::from("-"));

        if !ep_column.is_empty() && ep_column != "-" {
            let epcn: usize = (ep_column.chars().next().unwrap() as u8 - b'a') as usize;
            ep_any = Square::ALL
                .iter()
                .filter(|&&square| match position.board().piece_at(square) {
                    Some(Piece {
                        color,
                        role: Role::Pawn,
                    }) => color == position.turn(),
                    _ => false,
                })
                .any(|&square| {
                    square.rank() as u8 == 3 && (square.file() as isize - epcn as isize).abs() == 1
                });
        }

        // really odd padding
        // find the right number of bits
        let mut right = if ep_any { 3 } else { 8 };

        // castling needs four more
        if !castling_rights.is_empty() {
            right += 4;
            if right > 8 {
                right %= 8;
            }
        }

        let mut nb = match self.bits_left.cmp(&right) {
            Ordering::Greater => self.bits_left - right,
            Ordering::Less => self.bits_left + 8 - right,
            Ordering::Equal => 0,
        };

        if self.bits_left == 8 && castling_rights.is_empty() && !ep_any {
            nb = 8;
        }

        for _ in 0..nb {
            self.put_bit(false);
        }
        ///////////////////////

        // en passant
        if ep_any {
            let epcn = ep_column.as_bytes()[0] - b'a';
            self.put_bit(epcn & 0x04 != 0);
            self.put_bit(epcn & 0x02 != 0);
            self.put_bit(epcn & 0x01 != 0);
        }

        // castling rights
        if !castling_rights.is_empty() {
            if invert {
                self.put_bit(castling_rights.contains(Square::H1));
                self.put_bit(castling_rights.contains(Square::A1));
                self.put_bit(castling_rights.contains(Square::H8));
                self.put_bit(castling_rights.contains(Square::A8));
            } else {
                self.put_bit(castling_rights.contains(Square::H8));
                self.put_bit(castling_rights.contains(Square::A8));
                self.put_bit(castling_rights.contains(Square::H1));
                self.put_bit(castling_rights.contains(Square::A1));
            }
        }

        // padding stuff
        if self.bits_left == 8 {
            // self.pos_len += 1;
        } else {
            // self.pos_len += 1;
            let nd = 8 - self.bits_left;
            for _ in 0..nd {
                self.put_bit(false);
            }
        }

        // and the header byte
        self.position[0] = self.pos_len as i8;

        if !castling_rights.is_empty() {
            self.position[0] |= 0x40;
        }
        if ep_any {
            self.position[0] |= 0x20;
        }
        eprintln!("Position: {:?}", self.position);
        eprintln!("ep_any:{} castling:{}", ep_any, !castling_rights.is_empty());
    }

    /// `lookup_moves` takes a mutable reference to `CtgBook`, an EPD (Extended Position Description)
    /// string, and returns a `Result` type containing an `Option` of a vector of `CtgEntry` structures
    /// or an `Error`. This function is responsible for encoding the position, processing the moves, and
    /// returning a vector of `CtgEntry` structures corresponding to the available moves in the position.
    pub fn lookup_moves(&mut self, position: &Chess) -> Result<Option<Vec<CtgEntry>>, Error> {
        let mut result = [0; 256];
        let mut position = position.clone();

        let castling_rights = position.castles().castling_rights();

        eprint!("before ");
        print_board(&position);
        // The board is flipped if it's black's turn, and mirrored if the king is
        // on the queenside with no castling rights for either side.
        let (invert, mirror) = rotate_board(&mut position).map_err(|err| {
            let epd = format!(
                "{}",
                Epd::from_position(position.clone(), EnPassantMode::Always)
            );
            Error::new(
                ErrorKind::InvalidData,
                format!("Error during rotating board for epd:`{}': {}", epd, err),
            )
        })?;
        eprint!("after ");
        print_board(&position);

        self.encode_position(&position, invert, castling_rights);
        if !self.lookup_position(&mut result)? {
            //eprintln!("Not found in book.");
            return Ok(None);
        }

        let mut book = Vec::new();
        let book_moves = (result[0] >> 1) as usize;

        for i in 0..book_moves {
            if let Some(entry) = self.process_move(
                &position,
                invert,
                mirror,
                result[i * 2 + 1],
                result[i * 2 + 2],
            )? {
                book.push(entry);
            }
        }

        Ok(Some(book))
    }

    pub fn process_move(
        &mut self,
        position: &Chess,
        invert: bool,
        mirror: bool,
        move_: u8,
        annotation: u8,
    ) -> Result<Option<CtgEntry>, Error> {
        for movetable in MOVETABLE.iter().take(MOVETABLE_MAX) {
            if move_ != movetable.encoding as u8 {
                continue;
            }

            let piece = Piece::from_char(movetable.piece).expect("piece");
            let from_square = find_piece(position, piece, movetable.num)?;
            eprintln!("piece:{:?} from_square:{}", piece, from_square);

            let mut from_row = from_square / 8;
            let mut from_col = from_square % 8;

            let mut to_row = (from_row + 8 + movetable.forward) % 8;
            let mut to_col = (from_col + 8 + movetable.right) % 8;
            let to_square = to_row * 8 + to_col;

            // output the move
            if invert {
                from_row = 7 - from_row;
                to_row = 7 - to_row;
            }
            if mirror {
                from_col = 7 - from_col;
                to_col = 7 - to_col;
            }

            let mut uci = format!(
                "{}{}{}{}",
                (b'a' + from_col as u8) as char,
                from_row + 1,
                (b'a' + to_col as u8) as char,
                to_row + 1,
            );
            eprint!(
                "uci:{} from:{} to:{} with position: ",
                uci, from_square, to_square
            );
            print_board(&position);

            /*
             * Check for promotion.
             * Note: CTG does not support underpromotion.
             */
            if movetable.piece == 'P' && (to_row == 0 || to_row == 7) {
                uci.push('q');
            }

            let nags = annotation & 31; /* NAGs */

            let nags = match nags {
                0x00 => None,
                0x01 => Some("!".to_string()),
                0x02 => Some("?".to_string()),
                0x03 => Some("!!".to_string()),
                0x04 => Some("??".to_string()),
                0x05 => Some("!?".to_string()),
                0x06 => Some("?!".to_string()),
                0x08 => Some("□".to_string()),
                0x16 => Some("⊙".to_string()),
                _ => Some(format!("${}", nags)),
            };

            let mut entry = CtgEntry {
                uci,
                win: 0,
                draw: 0,
                loss: 0,
                nags,
                comment: None,
                recommendation: 0,
                avg_rating_games: 0,
                avg_rating_score: 0,
                perf_rating_games: 0,
                perf_rating_score: 0,
            };

            let from_square = Square::new(from_square as u32);
            let to_square = Square::new(to_square as u32);
            let mut position = match execute_move(position, from_square, to_square) {
                Ok(position) => position,
                Err(err) => {
                    let epd = format!(
                        "{}",
                        Epd::from_position(position.clone(), EnPassantMode::Always)
                    );
                    eprintln!(
                        "Error making move {}->{}, uci:`{}', with piece `{}' in position `{}': {}",
                        from_square, to_square, entry.uci, movetable.piece, epd, err
                    );
                    continue;
                }
            };

            eprint!("bare: ");
            print_board(&position);
            let castling_rights = position.castles().castling_rights();

            let (invert, _mirror) = rotate_board(&mut position).map_err(|err| {
                let epd = format!(
                    "{}",
                    Epd::from_position(position.clone(), EnPassantMode::Always)
                );
                Error::new(
                    ErrorKind::InvalidData,
                    format!("Error during rotating board for epd:`{}': {}", epd, err),
                )
            })?;

            eprint!("rotate: ");
            print_board(&position);
            self.encode_position(&position, !invert, castling_rights);
            let mut result = [0; 256];
            if !self.lookup_position(&mut result)? {
                eprintln!("OOPS: position:{:?} result:{:?}", self.position, result);
                std::process::exit(1);
            }

            let mut offset = result[0] as usize + 3;
            let win_offset = if invert { offset + 3 } else { offset };
            let loss_offset = if invert { offset } else { offset + 3 };

            entry.draw = ((result[offset + 6] as u32) << 16)
                | ((result[offset + 7] as u32) << 8)
                | result[offset + 8] as u32;
            let win = ((result[win_offset] as u32) << 16)
                | (result[win_offset + 1] as u32) << 8
                | result[win_offset + 2] as u32;
            let loss = ((result[loss_offset] as u32) << 16)
                | ((result[loss_offset + 1] as u32) << 8)
                | result[loss_offset + 2] as u32;
            entry.win = if invert { loss } else { win };
            entry.loss = if invert { win } else { loss };

            offset += 9; /* win, draw, loss */
            offset += 4; /* 4 bytes of unknown data */

            entry.avg_rating_games = ((result[offset] as u32) << 16)
                | ((result[offset + 1] as u32) << 8)
                | result[offset + 2] as u32;
            offset += 3;

            entry.avg_rating_score = ((result[offset] as u32) << 24)
                | ((result[offset + 1] as u32) << 16)
                | ((result[offset + 2] as u32) << 8)
                | result[offset + 3] as u32;
            offset += 4;

            entry.perf_rating_games = ((result[offset] as u32) << 16)
                | ((result[offset + 1] as u32) << 8)
                | result[offset + 2] as u32;
            offset += 3;

            entry.perf_rating_score = ((result[offset] as u32) << 24)
                | ((result[offset + 1] as u32) << 16)
                | ((result[offset + 2] as u32) << 8)
                | result[offset + 3] as u32;
            offset += 4;

            entry.recommendation = result[offset];
            offset += 1;

            offset += 1; /* another unknown byte */
            entry.comment = match result[offset] {
                0 => None,
                n => Some(char::from(n).to_string()),
            };

            return Ok(Some(entry));
        }
        Ok(None)
    }
}

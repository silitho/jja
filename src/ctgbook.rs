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
use std::collections::{BTreeMap, HashSet};
use std::io::{Error, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;

use shakmaty::fen::Epd;
use shakmaty::san::San;
use shakmaty::uci::Uci;
use shakmaty::{CastlingMode, Chess, EnPassantMode, Move, Position};

use console::style;
use indicatif::ProgressBar;

use termtree::Tree;

use crate::ctg::*;
use crate::hash::{zobrist_hash, ZobristHashSet, ZobristHasherBuilder};
use crate::tr;

/// A structure representing a ChessBase CTG entry with data on the move and game statistics.
#[derive(Debug)]
pub struct CtgEntry {
    /// The move in UCI notation.
    pub uci: String,
    /// The number of games won.
    pub win: u32,
    /// The number of games drawn.
    pub draw: u32,
    /// The number of games lost.
    pub loss: u32,
    /// NAGs (Numeric Annotation Glyphs) for the move, if available.
    pub nags: Option<String>,
    /// A comment for the move, if available.
    pub comment: Option<String>,
    /// The recommendation value for the move.
    pub recommendation: u8,
    /// The number of games used to calculate the average rating.
    pub avg_rating_games: u32,
    /// The total score used to calculate the average rating.
    pub avg_rating_score: u32,
    /// The number of games used to calculate the performance rating.
    pub perf_rating_games: u32,
    /// The total score used to calculate the performance rating.
    pub perf_rating_score: u32,
}

/// A structure representing a ChessBase CTG opening book with associated files and metadata.
pub struct CtgBook {
    /* ctg */
    path: Box<Path>,
    ctg_file: Option<std::fs::File>,
    cto_file: Option<std::fs::File>,
    ctb_file: Option<std::fs::File>,
    page_bounds: PageBounds,
    /* position encoder */
    position: [i8; 32],
    pos_len: u8,
    bits_left: u8,
    tree: BTreeMap<u64, String>,
    /// Progress bar to update
    pub progress_bar: Option<ProgressBar>,
}

impl CtgEntry {
    /// Calculate the average rating for the move.
    ///
    /// Returns a f64 representing the average rating, or 0.0 if there are no games.
    pub fn avg(&self) -> f64 {
        if self.avg_rating_games == 0 {
            0.0
        } else {
            self.avg_rating_score as f64 / self.avg_rating_games as f64
        }
    }

    /// Calculate the performance rating for the move.
    ///
    /// Returns a f64 representing the performance rating, or 0.0 if there are no games.
    pub fn perf(&self) -> f64 {
        if self.perf_rating_games == 0 {
            0.0
        } else {
            self.perf_rating_score as f64 / self.perf_rating_games as f64
        }
    }
}

/// Generate a display string for the move including annotations and colored recommendations.
///
/// position: A reference to the current Chess position.
/// entry: A reference to the CtgEntry with move information.
/// move_: A reference to the Move being displayed.
///
/// Returns a String with the move in SAN notation, including NAGs and colored recommendations.
pub fn display_move(position: &Chess, entry: &CtgEntry, move_: &Move) -> String {
    let mut san = San::from_move(position, move_).to_string();
    if let Some(nags) = &entry.nags {
        san.push_str(nags);
    }

    let is_question_mark = entry.nags.as_ref().map_or(false, |s| s.contains('?'));
    match entry.recommendation {
        0xa4 => style(san).green().to_string(),
        0x80 => {
            if is_question_mark {
                style(san).blue().to_string()
            } else {
                style(san).green().to_string()
            }
        }
        0x40 => style(san).red().to_string(),
        _ => san,
    }
}

/// Sorts a list of CtgEntry moves according to the following criteria:
///
/// 1. Moves with NAG "!!" are prioritized.
/// 2. Moves with recommendation 0xa4 or 0x80 (without "?") are prioritized.
/// 3. Moves with recommendation 0x80 are prioritized.
/// 4. If no NAGs, no colors, and points are equal, prioritize moves with higher performance.
///    Points are calculated as (2*wins)+draws.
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

        let a_points = 2 * a.win + a.draw;
        let b_points = 2 * b.win + b.draw;

        let a_priority = (
            a_color,
            a.nags.as_deref().unwrap_or("").contains("!!"),
            a_points,
            a.perf(),
        );
        let b_priority = (
            b_color,
            b.nags.as_deref().unwrap_or("").contains("!!"),
            b_points,
            b.perf(),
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
            tree: BTreeMap::new(),
            progress_bar: None,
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

    /// Returns the total number of pages in the CTG opening book.
    pub fn total_pages(self) -> i32 {
        self.page_bounds.high - self.page_bounds.low + 1
    }

    /// Returns the total number of entries in the CTG opening book.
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
    pub fn extract_all(
        &mut self,
        epd: &str,
    ) -> Result<&BTreeMap<u64, String>, Box<dyn std::error::Error>> {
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
    ) -> Result<&BTreeMap<u64, String>, Box<dyn std::error::Error>> {
        let mut stack: Vec<Chess> = Vec::new();
        let mut visited: ZobristHashSet = HashSet::with_hasher(ZobristHasherBuilder::default());

        stack.push(root.clone());

        let hash = zobrist_hash(&root);
        visited.insert(hash);

        self.tree.clear();

        while !stack.is_empty() {
            let pos = stack.pop().unwrap();

            let epd = format!("{}", Epd::from_position(pos.clone(), EnPassantMode::Legal));
            match self.lookup_moves(&epd) {
                Err(ref e) if e.kind() == ErrorKind::UnexpectedEof => {}
                Err(e) => return Err(Box::new(e)),
                Ok(None) => {}
                Ok(Some(moves)) => {
                    let hash = zobrist_hash(&pos);
                    self.tree.insert(hash, epd.clone());
                    if let Some(progress_bar) = &self.progress_bar {
                        progress_bar.inc(1);
                    }

                    for entry in moves.iter() {
                        let mut child_pos = pos.clone();
                        let uci = match Uci::from_ascii(entry.uci.as_bytes()) {
                            Ok(uci) => uci,
                            Err(err) => {
                                if let Some(progress_bar) = &self.progress_bar {
                                    progress_bar.println(tr!(
                                        "Skipping invalid move with fen:{} uci:{} err:{}",
                                        style(epd.to_string()).bold().green(),
                                        style(entry.uci.to_string()).bold().magenta(),
                                        style(err).bold().red()
                                    ));
                                } else {
                                    eprintln!(
                                        "{}",
                                        tr!(
                                            "Skipping invalid move with fen:{} uci:{} err:{:?}",
                                            epd,
                                            entry.uci,
                                            err
                                        )
                                    );
                                }
                                continue;
                            }
                        };
                        let mov = match uci.to_move(&child_pos) {
                            Ok(mov) => mov,
                            Err(err) => {
                                if let Some(progress_bar) = &self.progress_bar {
                                    progress_bar.println(tr!(
                                        "Skipping illegal move with fen:{} uci:{} err:{}",
                                        style(epd.to_string()).bold().green(),
                                        style(entry.uci.to_string()).bold().magenta(),
                                        style(err).bold().red()
                                    ));
                                } else {
                                    eprintln!(
                                        "{}",
                                        tr!(
                                            "Skipping illegal move with fen:{} uci:{} err:{:?}",
                                            epd,
                                            entry.uci,
                                            err
                                        )
                                    );
                                }
                                continue;
                            }
                        };
                        child_pos.play_unchecked(&mov);

                        let hash = zobrist_hash(&child_pos);
                        if visited.insert(hash) {
                            stack.push(child_pos.clone());
                        }
                    }
                }
            };
        }

        Ok(&self.tree)
    }

    /// Recursively build a tree of chess moves from the given position up to the maximum ply.
    ///
    /// position: A reference to the current Chess position.
    /// max_ply: The maximum ply depth for the tree.
    ///
    /// Returns a Result containing a Tree<String> of moves and variations, or an Error if the
    /// operation fails.
    pub fn tree(
        &mut self,
        position: &Chess,
        max_ply: u16,
    ) -> Result<Tree<String>, Box<dyn std::error::Error>> {
        fn build_tree(
            book: &mut CtgBook,
            position: &Chess,
            parent: &mut Tree<String>,
            ply: u16,
            max_ply: u16,
            visited_keys: &mut HashSet<u64>,
        ) {
            if ply >= max_ply {
                return;
            }

            let epd = format!(
                "{}",
                Epd::from_position(position.clone(), EnPassantMode::Legal)
            );
            let moves = match book.lookup_moves(&epd) {
                Ok(moves) => moves,
                Err(_) => return,
            };

            if let Some(mut book_entries) = moves {
                sort_ctg_moves(book_entries.as_mut_slice());
                for entry in book_entries {
                    //TODO: Better error handling, too many unwrap.
                    let m = Uci::from_ascii(entry.uci.as_bytes())
                        .unwrap()
                        .to_move(position)
                        .unwrap();
                    let mut new_position = position.clone();
                    new_position.play_unchecked(&m);

                    let key = zobrist_hash(&new_position);
                    if visited_keys.contains(&key) {
                        continue;
                    }
                    visited_keys.insert(key);

                    let mut new_tree = Tree::new(display_move(position, &entry, &m));
                    build_tree(
                        book,
                        &new_position,
                        &mut new_tree,
                        ply + 1,
                        max_ply,
                        visited_keys,
                    );

                    //visited_keys.remove(&key);
                    parent.push(new_tree);
                }
            }
        }

        let epd = format!(
            "{}",
            Epd::from_position(position.clone(), EnPassantMode::Legal)
        );
        let mut root_tree = Tree::new(epd);

        let key = zobrist_hash(position);
        let mut visited_keys = HashSet::new();
        visited_keys.insert(key);

        build_tree(
            self,
            position,
            &mut root_tree,
            0,
            max_ply,
            &mut visited_keys,
        );

        Ok(root_tree)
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

    /// Encodes the position into a CTG format.
    ///
    /// This method encodes a chess position into the CTG format used by the
    /// ChessBase game database. The position is represented using a `Board` object,
    /// and additional information such as castling rights and en passant column
    /// is provided through separate arguments.
    ///
    /// # Arguments
    ///
    /// * `board` - A reference to a `Board` object representing the chess position.
    /// * `invert` - A boolean value indicating whether the position should be inverted.
    /// * `castling_rights` - A string representing the castling rights.
    /// * `ep_column` - A byte slice representing the en passant column.
    fn encode_position(
        &mut self,
        board: &ByteBoard,
        invert: bool,
        castling_rights: &str,
        ep_column: &[u8],
    ) {
        // clear out
        self.position = [0; 32];

        // leave some room for the header byte, which will be filled last
        self.pos_len = 1;
        self.bits_left = 8;

        let board_bytes = board.as_bytes();

        // slightly unusual ordering
        for x in 0..8 {
            for y in 0..8 {
                match board_bytes[(7 - y) * 8 + x] {
                    b' ' => self.put_bit(false),
                    b'p' => {
                        self.put_bit(true);
                        self.put_bit(true);
                        self.put_bit(true);
                    }
                    b'P' => {
                        self.put_bit(true);
                        self.put_bit(true);
                        self.put_bit(false);
                    }
                    b'r' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(true);
                        self.put_bit(true);
                    }
                    b'R' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(true);
                        self.put_bit(false);
                    }
                    b'b' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(true);
                    }
                    b'B' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                    }
                    b'n' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(true);
                    }
                    b'N' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(false);
                    }
                    b'q' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(true);
                    }
                    b'Q' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(true);
                        self.put_bit(false);
                    }
                    b'k' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(true);
                    }
                    b'K' => {
                        self.put_bit(true);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                        self.put_bit(false);
                    }
                    _ => todo!(),
                };
            }
        }

        // en passant
        let mut ep_any = false;
        if !ep_column.is_empty() && ep_column != b"-" {
            let epcn: usize = (ep_column[0] - b'a') as usize;
            ep_any = (epcn > 0 && board_bytes[3 * 8 + epcn - 1] == b'P')
                || (epcn < 7 && board_bytes[3 * 8 + epcn + 1] == b'P');
        }

        // really odd padding
        // find the right number of bits
        let mut right = if ep_any { 3 } else { 8 };

        // castling needs four more
        if castling_rights != "-" {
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

        if self.bits_left == 8 && castling_rights == "-" && !ep_any {
            nb = 8;
        }

        for _ in 0..nb {
            self.put_bit(false);
        }
        ///////////////////////

        // en passant
        if ep_any {
            let epcn = ep_column[0] - b'a';
            self.put_bit(epcn & 0x04 != 0);
            self.put_bit(epcn & 0x02 != 0);
            self.put_bit(epcn & 0x01 != 0);
        }

        // castling rights
        if castling_rights != "-" {
            if invert {
                self.put_bit(castling_rights.contains('K'));
                self.put_bit(castling_rights.contains('Q'));
                self.put_bit(castling_rights.contains('k'));
                self.put_bit(castling_rights.contains('q'));
            } else {
                self.put_bit(castling_rights.contains('k'));
                self.put_bit(castling_rights.contains('q'));
                self.put_bit(castling_rights.contains('K'));
                self.put_bit(castling_rights.contains('Q'));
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

        if castling_rights != "-" {
            self.position[0] |= 0x40;
        }
        if ep_any {
            self.position[0] |= 0x20;
        }
    }

    /// Executes a move on the board.
    ///
    /// # Arguments
    ///
    /// * `board` - A string representing the board position.
    /// * `castling_rights` - A string representing the castling rights.
    /// * `inverted` - A boolean value indicating whether the position is inverted.
    /// * `from_square` - A usize value representing the from square index.
    /// * `to_square` - A usize value representing the to square index.
    ///
    /// # Returns
    ///
    /// A tuple containing the new board position, castling rights, and en passant square.
    fn execute_move(
        &mut self,
        board: &ByteBoard,
        castling_rights: &str,
        inverted: bool,
        from_square: usize,
        to_square: usize,
    ) -> (ByteBoard, String, Vec<u8>) {
        // fudge
        let from_square = (7 - (from_square / 8)) * 8 + (from_square % 8);
        let to_square = (7 - (to_square / 8)) * 8 + (to_square % 8);

        // compute the new castling rights
        let mut black_ks = castling_rights.contains('k');
        let mut black_qs = castling_rights.contains('q');
        let mut white_ks = castling_rights.contains('K');
        let mut white_qs = castling_rights.contains('Q');

        let mut board = board.bytes;
        if board[from_square] == b'K' {
            if inverted {
                black_ks = false;
                black_qs = false;
            } else {
                white_ks = false;
                white_qs = false;
            }
        }
        if board[from_square] == b'R' {
            if inverted {
                if from_square == 56 {
                    // h1
                    black_qs = false;
                } else if from_square == 63 {
                    // h8
                    black_ks = false;
                }
            } else if from_square == 56 {
                // a1
                white_qs = false;
            } else if from_square == 63 {
                // a8
                white_ks = false;
            }
        }
        if board[to_square] == b'r' {
            if inverted {
                if to_square == 0 {
                    // h1
                    white_qs = false;
                } else if to_square == 7 {
                    // h8
                    white_ks = false;
                }
            } else if to_square == 0 {
                // a1
                black_qs = false;
            } else if to_square == 7 {
                // a8
                black_ks = false;
            }
        }

        let castling_rights = if !(black_ks || black_qs || white_ks || white_qs) {
            "-".to_string()
        } else {
            let mut new_rights = String::new();
            if white_ks {
                new_rights.push('K');
            }
            if white_qs {
                new_rights.push('Q');
            }
            if black_ks {
                new_rights.push('k');
            }
            if black_qs {
                new_rights.push('q');
            }
            new_rights
        };

        // now the ep square
        let ep_square =
            if board[from_square] == b'P' && to_square as isize - from_square as isize == -16 {
                vec![b"abcdefgh"[from_square % 8], (from_square / 8) as u8 + b'0']
            } else {
                vec![b'-']
            };

        // is this move an en passant capture?
        if board[from_square] == b'P'
            && board[to_square] == b' '
            && (to_square as isize - from_square as isize == -9
                || to_square as isize - from_square as isize == -7)
        {
            board[to_square + 8] = b' ';
        }

        // make the move
        board[to_square] = board[from_square];
        board[from_square] = b' ';

        // promotion
        if board[to_square] == b'P' && to_square < 8 {
            board[to_square] = b'Q';
        }

        if board[to_square] == b'K' && to_square.saturating_sub(from_square) == 2 {
            // short castling
            board[to_square - 1] = b'R';
            board[to_square + 1] = b' ';
        } else if board[to_square] == b'K' && to_square as isize - from_square as isize == -2 {
            // long castling
            board[to_square + 1] = b'R';
            board[to_square - 2] = b' ';
        }

        (ByteBoard::from_bytes(&board), castling_rights, ep_square)
    }

    /// `lookup_moves` takes a mutable reference to `CtgBook`, an EPD (Extended Position Description)
    /// string, and returns a `Result` type containing an `Option` of a vector of `CtgEntry` structures
    /// or an `Error`. This function is responsible for encoding the position, processing the moves, and
    /// returning a vector of `CtgEntry` structures corresponding to the available moves in the position.
    pub fn lookup_moves(&mut self, epd: &str) -> Result<Option<Vec<CtgEntry>>, Error> {
        // encode the position
        let mut board = ByteBoard::from_fen(epd.as_bytes())?;
        let mut result = [0; 256];
        let mut invert = false;

        let parts = epd.split_whitespace().collect::<Vec<&str>>();
        let turn = parts[1];
        let castling_rights = parts[2];
        let ep_column = String::from(parts[3]);

        // always from white's position
        if turn == "b" {
            invert = true;
            board.invert();
        }

        // and the white king is always in the right half
        let flip = board.needs_flipping(castling_rights.as_bytes());
        let ep_square = if flip {
            board.flip(ep_column.as_bytes())
        } else {
            ep_column.as_bytes().to_vec()
        };

        self.encode_position(&board, invert, castling_rights, &ep_square);
        let found = self.lookup_position(&mut result)?;
        if !found {
            //eprintln!("Not found in book.");
            return Ok(None);
        }

        let mut book = Vec::new();
        let book_moves = (result[0] >> 1) as usize;

        for i in 0..book_moves {
            if let Some(entry) = self.process_move(
                &board,
                castling_rights,
                invert,
                flip,
                result[i * 2 + 1],
                result[i * 2 + 2],
            )? {
                book.push(entry);
            }
        }

        Ok(Some(book))
    }

    /// `process_move` takes a mutable reference to `CtgBook`, a `ByteBoard`, castling rights string,
    /// two booleans representing whether the board should be inverted or flipped, and two u8 values for
    /// the move and annotation. It returns a `Result` type containing an `Option` of a `CtgEntry` structure
    /// or an `Error`. This function is responsible for processing the move and creating a `CtgEntry` based
    /// on the given parameters.
    pub fn process_move(
        &mut self,
        board: &ByteBoard,
        castling_rights: &str,
        invert: bool,
        flip: bool,
        move_: u8,
        annotation: u8,
    ) -> Result<Option<CtgEntry>, Error> {
        for movetable in MOVETABLE.iter().take(MOVETABLE_MAX) {
            if move_ != movetable.encoding as u8 {
                continue;
            }

            let from_square = board.find_piece(movetable.piece, movetable.num)?;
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
            if flip {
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

            /*
             * Check for promotion.
             * Note: CTG does not support underpromotion.
             */
            if movetable.piece == 'P' && (to_row == 0 || to_row == 7) {
                uci.push('q');
            };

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

            // do the move, and look up the new position
            let mut result = [0; 256];
            let (mut newboard, newcastling_rights, mut new_epsquare) = self.execute_move(
                board,
                castling_rights,
                invert,
                from_square as usize,
                to_square as usize,
            );
            newboard.invert();
            if newboard.needs_flipping(newcastling_rights.as_bytes()) {
                new_epsquare = newboard.flip(&new_epsquare);
                // flip = !flip;
            }
            self.encode_position(&newboard, !invert, &newcastling_rights, &new_epsquare);
            self.lookup_position(&mut result)?;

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

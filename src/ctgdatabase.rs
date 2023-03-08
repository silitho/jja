//
// jja: swiss army knife for chess file formats
// src/ctg.rs: CTG book file interface
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon remoteglot which is:
//     Copyright 2007 Steinar H. Gunderson <steinar+remoteglot@gunderson.no>
//     Licensed under the GNU General Public License, version 2.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::{Error, Read, Seek, SeekFrom, Write};
use std::path::Path;

use crate::ctg::*;

pub struct CtgDatabase {
    /* ctg */
    filename: String,
    ctg_file: Option<std::fs::File>,
    cto_file: Option<std::fs::File>,
    ctb_file: Option<std::fs::File>,
    page_bounds: PageBounds,
    /* position encoder */
    position: [u8; 32],
    pos_len: u8,
    bits_left: u8,
}

impl CtgDatabase {
    /*
     * Database Interface Implementation
     */
    pub fn open(filename: &str) -> Result<CtgDatabase, Error> {
        let mut db = CtgDatabase {
            filename: String::new(),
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

        db.filename = filename.to_string();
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

    fn open_file(&mut self, _read_only: bool) -> Result<(), Error> {
        let fi = Path::new(&self.filename);
        let filename_cto = fi.with_extension("cto");
        let filename_ctb = fi.with_extension("ctb");

        let file = std::fs::File::open(&self.filename)?;
        let file_cto = std::fs::File::open(filename_cto)?;
        let file_ctb = std::fs::File::open(filename_ctb)?;

        self.ctg_file = Some(file);
        self.cto_file = Some(file_cto);
        self.ctb_file = Some(file_ctb);

        Ok(())
    }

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

        while pos < page_end {
            if pagebuf[pos] != result[0] || &pagebuf[pos..pos + self.pos_len as usize] != result {
                pos += (pagebuf[pos] & 0x1f) as usize;
                pos += pagebuf[pos] as usize;
                pos += 33;
                continue;
            }
            pos += (pagebuf[pos] & 0x1f) as usize;
            result.copy_from_slice(&pagebuf[pos..pos + pagebuf[pos] as usize + 33]);
            return Ok(true);
        }

        Ok(false)
    }

    fn lookup_position(&mut self, pos: &[u8], result: &mut [u8]) -> Result<bool, Error> {
        /* SAFETY: pos is ASCII only. */
        let ptr = unsafe { std::mem::transmute::<&[u8], &[i8]>(pos) };
        let hash = gen_hash(&ptr, self.pos_len as usize);
        let mut key = 0u32;

        let mut mask = 1;
        while key <= self.page_bounds.high as u32 {
            key = (hash as u32 & mask) + mask;
            if key >= self.page_bounds.low as u32 {
                if self.search_position(key, result)? {
                    return Ok(true);
                }
            }
            mask = (mask << 1) + 1;
        }

        Ok(false)
    }

    fn put_bit(&mut self, x: bool) {
        self.position[self.pos_len as usize - 1] <<= 1;
        if x {
            self.position[self.pos_len as usize - 1] |= 1;
        }

        if self.bits_left == 1 {
            self.pos_len += 1;
            self.bits_left = 8;
        } else {
            self.bits_left -= 1;
        }
    }

    fn encode_position(
        &mut self,
        board: &str,
        invert: bool,
        castling_rights: &str,
        ep_column: &str,
    ) {
        // clear out
        self.position = [0; 32];

        // leave some room for the header byte, which will be filled last
        self.pos_len = 1;
        self.bits_left = 8;

        // slightly unusual ordering
        for x in 0..8 {
            for y in 0..8 {
                match board.chars().nth((7 - y) * 8 + x).unwrap() {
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
                    _ => todo!(),
                };
            }
        }

        // en passant
        let mut ep_any = false;
        let board = board.as_bytes();
        if ep_column != "-" {
            let epcn: usize = (ep_column.chars().next().unwrap() as u8 - b'a') as usize;
            ep_any = (epcn > 0 && board[3 * 8 + epcn - 1] == b'P')
                || (epcn < 7 && board[3 * 8 + epcn + 1] == b'P');
        }

        // really odd padding
        /////////////////////
        let mut nb = 0;

        // find the right number of bits
        let mut right = if ep_any { 3 } else { 8 };

        // castling needs four more
        if castling_rights != "-" {
            right += 4;
            if right > 8 {
                right %= 8;
            }
        }

        if self.bits_left > right {
            nb = self.bits_left - right;
        } else if self.bits_left < right {
            nb = self.bits_left + 8 - right;
        }

        if self.bits_left == 8 && castling_rights == "-" && !ep_any {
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
        self.position[0] = self.pos_len;

        if castling_rights != "-" {
            self.position[0] |= 0x40;
        }
        if ep_any {
            self.position[0] |= 0x20;
        }
    }

    fn execute_move(&mut self, board: &mut str, castling_rights: &str, inverted: bool, from_square: usize, to_square: usize) {
        let mut black_ks = castling_rights.contains('k');
        let mut black_qs = castling_rights.contains('q');
        let mut white_ks = castling_rights.contains('K');
        let mut white_qs = castling_rights.contains('Q');

        // fudge
        let from_square = (7 - (from_square / 8)) * 8 + (from_square % 8);
        let to_square = (7 - (to_square / 8)) * 8 + (to_square % 8);

        /* SAFETY: board is FEN which is ASCII only. */
        let board = unsafe { board.as_bytes_mut() };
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
                    black_qs = false;
                } else if from_square == 63 {
                    black_ks = false;
                }
            } else {
                if from_square == 56 {
                    white_qs = false;
                } else if from_square == 63 {
                    white_ks = false;
                }
            }
        }
        if board[to_square] == b'r' {
            if inverted {
                if to_square == 0 {
                    white_qs = false;
                } else if to_square == 7 {
                    white_ks = false;
                }
            } else {
                if to_square == 0 {
                    black_qs = false;
                } else if to_square == 7 {
                    black_ks = false;
                }
            }
        }

        if !(black_ks || black_qs || white_ks || white_qs) {
            //castling_rights = "-";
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
            //castling_rights = &new_rights;
        }

        // now the ep square
        let ep_square = if board[from_square] == b'P' && to_square as isize - from_square as isize == -16 {
            format!("{}{}", "abcdefgh".chars().nth(from_square % 8).unwrap(), from_square / 8);
        } else {
            "-".to_string();
        };

        // is this move an en passant capture?
        if board[from_square] == b'P' && board[to_square] == b' ' &&
            (to_square as isize - from_square as isize == -9 || to_square as isize - from_square as isize == -7) {
            board[to_square + 8] = b' ';
        }

        // make the move
        board[to_square] = board[from_square];
        board[from_square] = b' ';

        // promotion
        if board[to_square] == b'P' && to_square < 8 {
            board[to_square] = b'Q';
        }

        if board[to_square] == b'K' && to_square - from_square == 2 {
            // short castling
            board[to_square - 1] = b'R';
            board[to_square + 1] = b' ';
        } else if board[to_square] == b'K' && (to_square - from_square) as isize == -2 {
            // long castling
            board[to_square + 1] = b'R';
            board[to_square - 2] = b' ';
        }
    }

    /*
    fn dump_info(&mut self, board: &str, castling_rights: &str, ep_col: &str, invert: bool, flip: bool, result: &mut [u8]) -> Result<(), String> {
        let book_moves = result[0] >> 1;
        let mut ret = Ok(());

        //output_stats(result, !invert);

        for i in 0..book_moves {
            if let Some(error) = self.dump_move(board, castling_rights, ep_col, invert, flip, result[i as usize * 2 + 1], result[i as usize * 2 + 2]) {
                ret = Err(error);
                if i == 0 {
                    break;
                }
            }
        }

        ret
    }
    */

    /*
    fn dump_board(&mut self, fen: &str) -> Result<(), String> {
        // encode the position
        let mut board = [' '; 64];
        let mut result = [0; 256];
        let mut invert = false;
        let mut flip = false;
        let mut ret;

        // FEN parts without move counters.
        let mut part = [[0; FEN_MAX]; 4];

        let mut parts_iter = fen.split(' ');
        for i in 0..4 {
            if let Some(part_str) = parts_iter.next() {
                if part_str.len() > FEN_MAX - 1 {
                    return Err(format!("Invalid FEN `{}`", fen));
                }
                part[i].copy_from_slice(part_str.as_bytes());
            } else {
                return Err(format!("Invalid FEN `{}`", fen));
            }
        }

        decode_fen_board(&part[0], &mut board);

        // always from white's position
        if part[1][0] == b'b' {
            invert = true;
            invert_board(&mut board);
        }

        // and the white king is always in the right half
        flip = needs_flipping(&board, &part[2]);
        if flip {
            flip_board(&mut board, &part[3]);
        }

        encode_position(&board, invert, &part[2], &part[3], &mut self.position)?;
        ret = self.lookup_position(&mut result);
        if ret == 0 {
            //eprintln!("Not found in book.");
            return Ok(());
        }

        //self.dump_info(&mut board, &mut part[2], &mut part[3], invert, flip, &mut result)?;

        Ok(())
    }
    */
}



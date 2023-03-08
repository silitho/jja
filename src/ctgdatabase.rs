//
// jja: swiss army knife for chess file formats
// src/ctg.rs: CTG book file interface
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon ChessX's src/database/ctgdatabase.cpp, which is:
//     Copyright (C) 2017 by Jens Nissen jens-chessx@gmx.net
//     Some code taken from Daydreamer.
//     The huffman codes and ctg move decoding are
//     based on Stephan Vermeire's ctg code for Brutus.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::{Error, ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::Path;

use shakmaty::uci::Uci;
use shakmaty::{
    CastlingSide, Chess, Color, EnPassantMode, File, Move, Piece, Position, Rank, Role, Square,
};

use crate::chess::{square_mirror_file, square_mirror_rank};
use crate::ctg::*;

pub struct CtgDatabase {
    filename: String,
    ctg_file: Option<std::fs::File>,
    cto_file: Option<std::fs::File>,
    ctb_file: Option<std::fs::File>,
    #[allow(dead_code)] /*TODO:Implement!*/ count: u64,
    page_bounds: PageBounds,
}

impl CtgDatabase {
    pub fn new() -> CtgDatabase {
        CtgDatabase {
            filename: String::new(),
            ctg_file: None,
            cto_file: None,
            ctb_file: None,
            count: 0,
            page_bounds: PageBounds {
                pad: 0,
                low: 0,
                high: 0,
            },
        }
    }

    /*
     * Database Interface Implementation
     */
    pub fn open(&mut self, filename: &str, _readonly: bool) -> Result<(), Error> {
        if self.ctg_file.is_some() {
            return Err(Error::new(ErrorKind::Other, "Database is already open"));
        }

        self.filename = filename.to_string();
        self.open_file(true)?;

        let mut buf = [0; 12];
        let ctb_file = self.ctb_file.as_mut().unwrap();
        ctb_file.read_exact(&mut buf)?;

        // Read out upper and lower page limits.
        self.page_bounds.low = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]);
        self.page_bounds.high = u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]);
        // Actually, closing ctb here would be ok

        Ok(())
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

    /*
     * CTG implementation - CTG only code
     */
    fn append_bits_reverse(
        &self,
        sig: &mut CtgSignature,
        bits: u8,
        bit_position: usize,
        num_bits: usize,
    ) {
        let sig_byte = &mut sig.buf[bit_position / 8];
        let offset = bit_position % 8;

        for i in offset..(num_bits + offset) {
            let bit = (bits >> (i - offset)) & 1;
            let byte_pos = (i - offset) / 8;

            if bit == 1 {
                *sig_byte |= 1 << (7 - byte_pos);
            }

            if i % 8 == 7 {
                *(&mut (*sig_byte + 1)) = 0;
            }
        }
    }

    fn ctg_signature_to_hash(&self, sig: &CtgSignature) -> i32 {
        const HASH_BITS: [u32; 64] = [
            0x3100d2bf, 0x3118e3de, 0x34ab1372, 0x2807a847, 0x1633f566, 0x2143b359, 0x26d56488,
            0x3b9e6f59, 0x37755656, 0x3089ca7b, 0x18e92d85, 0x0cd0e9d8, 0x1a9e3b54, 0x3eaa902f,
            0x0d9bfaae, 0x2f32b45b, 0x31ed6102, 0x3d3c8398, 0x146660e3, 0x0f8d4b76, 0x02c77a5f,
            0x146c8799, 0x1c47f51f, 0x249f8f36, 0x24772043, 0x1fbc1e4d, 0x1e86b3fa, 0x37df36a6,
            0x16ed30e4, 0x02c3148e, 0x216e5929, 0x0636b34e, 0x317f9f56, 0x15f09d70, 0x131026fb,
            0x38c784b1, 0x29ac3305, 0x2b485dc5, 0x3c049ddc, 0x35a9fbcd, 0x31d5373b, 0x2b246799,
            0x0a2923d3, 0x08a96e9d, 0x30031a9f, 0x08f525b5, 0x33611c06, 0x2409db98, 0x0ca4feb2,
            0x1000b71e, 0x30566e32, 0x39447d31, 0x194e3752, 0x08233a95, 0x0f38fe36, 0x29c7cd57,
            0x0f7b3a39, 0x328e8a16, 0x1e7d1388, 0x0fba78f5, 0x274c7e7c, 0x1e8be65c, 0x2fa0b0bb,
            0x1eb6c371,
        ];

        let mut hash = 0;
        let mut tmp = 0;
        for i in 0..sig.buf_len {
            let byte = sig.buf[i] as u8;
            tmp += ((0x0f - (byte & 0x0f)) << 2) + 1;
            hash += HASH_BITS[(tmp & 0x3f) as usize];
            tmp += ((0xf0 - (byte & 0xf0)) >> 2) + 1;
            hash += HASH_BITS[(tmp & 0x3f) as usize];
        }
        hash as i32
    }

    fn ctg_get_page_index(&self, hash: i32) -> Option<i32> {
        let mut key; /* = 0u32; */
        for mask in 1..=0x7fffffffu32 {
            key = (hash & mask as i32) as u32 + mask;
            if key > self.page_bounds.high {
                break;
            }
            if key >= self.page_bounds.low {
                let mut cto = self.cto_file.as_ref().expect("open cto file");
                cto.seek(SeekFrom::Start((16 + key * 4) as u64)).unwrap();
                let mut buf = [0; 4];
                cto.read_exact(&mut buf).unwrap();
                let n = i32::from_be_bytes(buf);
                if n >= 0 {
                    return Some(n);
                }
            }
        }
        None
    }

    fn ctg_lookup_entry(
        &self,
        page_index: u64,
        sig: &CtgSignature,
    ) -> Result<Option<CtgEntry>, Box<dyn std::error::Error>> {
        let mut entry: CtgEntry = CtgEntry {
            num_moves: 0,
            moves: [0; MAX_MOVES],
            total: 0,
            wins: 0,
            losses: 0,
            draws: 0,
            unknown1: 0,
            avg_rating_games: 0,
            avg_rating_score: 0,
            perf_rating_games: 0,
            perf_rating_score: 0,
            recommendation: 0,
            unknown2: 0,
            comment: 0,
        };
        let mut buf: [u8; 4096] = [0; 4096];

        let mut ctg = self.ctg_file.as_ref().expect("open ctg file");

        ctg.seek(SeekFrom::Start(4096 * (page_index + 1)))
            .and_then(|_| {
                ctg.read_exact(&mut buf)?;
                let num_positions = ((buf[0] as u16) << 8) + buf[1] as u16;
                let mut pos = 4;
                for _ in 0..num_positions {
                    let mut entry_size: usize = (buf[pos] % 32) as usize;
                    let mut equal = true;
                    if sig.buf_len != entry_size as usize {
                        equal = false;
                    } else {
                        for j in 0..sig.buf_len {
                            if buf[pos + j] != sig.buf[j] {
                                equal = false;
                                break;
                            }
                        }
                    }
                    if !equal {
                        pos += (entry_size + buf[pos + entry_size] as usize + 33) as usize;
                        continue;
                    }
                    pos += entry_size as usize;
                    entry_size = buf[pos] as usize;
                    for j in 1..entry_size {
                        entry.moves[j - 1] = buf[pos + j];
                    }
                    entry.num_moves = ((entry_size - 1) / 2) as i32;
                    pos += entry_size;
                    entry.total = read_24(&buf, pos) as u32;
                    pos += 3;
                    entry.losses = read_24(&buf, pos) as u32;
                    pos += 3;
                    entry.wins = read_24(&buf, pos) as u32;
                    pos += 3;
                    entry.draws = read_24(&buf, pos) as u32;
                    pos += 3;
                    entry.unknown1 = read_32(&buf, pos);
                    pos += 4;
                    entry.avg_rating_games = read_24(&buf, pos);
                    pos += 3;
                    entry.avg_rating_score = read_32(&buf, pos);
                    pos += 4;
                    entry.perf_rating_games = read_24(&buf, pos);
                    pos += 3;
                    entry.perf_rating_score = read_32(&buf, pos);
                    pos += 4;
                    entry.recommendation = buf[pos] as i32;
                    pos += 1;
                    entry.unknown2 = buf[pos] as i32;
                    pos += 1;
                    entry.comment = buf[pos] as i32;
                    return Ok(Some(entry));
                }
                return Ok(None);
            })?;
        Ok(None)
    }

    fn ctg_get_entry(&self, position: &Chess) -> Option<CtgEntry> {
        let mut sig = CtgSignature {
            buf: [0; 64],
            buf_len: 0,
        };
        self.position_to_ctg_signature(position);

        let hash = self.ctg_signature_to_hash(&sig);
        let page_index = self.ctg_get_page_index(hash)?;

        self.ctg_lookup_entry(page_index as u64, &sig).ok()?
    }

    /*
     * Print out the huffman signature |sig|, as both bits and bytes.
     */
    fn dump_signature(&self, sig: &CtgSignature) {
        println!("Signature length: {}", sig.buf_len);
        let stdout = std::io::stdout();
        let mut handle = stdout.lock();

        // Print as chars.
        for (i, &byte) in sig.buf.iter().enumerate() {
            if i % 8 == 0 {
                writeln!(handle).unwrap();
            }
            write!(handle, "{:02X} ", byte).unwrap();
        }
        writeln!(handle).unwrap();
    }

    /*
     * CTG Implementation: Code which interfaces with Board
     */
    fn squares_to_move(&self, position: Chess, from: Square, to: Square) -> Move {
        /* FIXME: There must be a more efficient way to implement this. */
        let uci = position
            .legal_moves()
            .into_iter()
            .map(|m| Uci::from_standard(&m))
            .find(|m| match m {
                Uci::Normal { from: f, to: t, .. } => from == *f && to == *t,
                _ => false,
            })
            .unwrap();
        uci.to_move(&position).unwrap()
    }

    fn byte_to_move(&self, position: Chess, byte: u8) -> Move {
        let piece_code: &str = "PNxQPQPxQBKxPBRNxxBKPBxxPxQBxBxxxRBQPxBPQQNxxPBQNQBxNxNQQQBQBxxx\
                                xQQxKQxxxxPQNQxxRxRxBPxxxxxxPxxPxQPQxxBKxRBxxxRQxxBxQxxxxBRRPRQR\
                                QRPxxNRRxxNPKxQQxxQxQxPKRRQPxQxBQxQPxRxxxRxQxRQxQPBxxRxQxBxPQQKx\
                                xBBBRRQPPQBPBRxPxPNNxxxQRQNPxxPKNRxRxQPQRNxPPQQRQQxNRBxNQQQQxQQx";
        const piece_index: [i32; 256] = [
            5, 2, 9, 2, 2, 1, 4, 9, 2, 2, 1, 9, 1, 1, 2, 1, 9, 9, 1, 1, 8, 1, 9, 9, 7, 9, 2, 1, 9,
            2, 9, 9, 9, 2, 2, 2, 8, 9, 1, 3, 1, 1, 2, 9, 9, 6, 1, 1, 2, 1, 2, 9, 1, 9, 1, 1, 2, 1,
            1, 2, 1, 9, 9, 9, 9, 2, 1, 9, 1, 1, 9, 9, 9, 9, 8, 1, 2, 2, 9, 9, 1, 9, 1, 9, 2, 3, 9,
            9, 9, 9, 9, 9, 7, 9, 9, 5, 9, 1, 2, 2, 9, 9, 1, 1, 9, 2, 1, 0, 9, 9, 1, 2, 9, 9, 2, 9,
            1, 9, 9, 9, 9, 2, 1, 2, 3, 2, 1, 1, 1, 1, 6, 9, 9, 1, 1, 1, 9, 9, 1, 1, 1, 9, 2, 1, 9,
            9, 2, 9, 1, 9, 2, 1, 1, 1, 1, 3, 9, 1, 9, 2, 2, 9, 1, 8, 9, 2, 9, 9, 9, 2, 9, 2, 9, 2,
            2, 9, 2, 6, 1, 9, 9, 2, 9, 1, 9, 2, 9, 5, 2, 2, 1, 9, 9, 1, 2, 1, 2, 2, 2, 7, 7, 2, 2,
            6, 2, 1, 9, 4, 9, 2, 2, 2, 9, 9, 9, 1, 2, 1, 1, 1, 9, 9, 5, 1, 2, 1, 9, 2, 9, 1, 4, 1,
            1, 1, 9, 4, 1, 1, 2, 1, 2, 1, 9, 2, 2, 2, 0, 1, 2, 2, 2, 2, 9, 1, 2, 9,
        ];
        const forward: [i32; 256] = [
            1, -1, 9, 0, 1, 1, 1, 9, 0, 6, -1, 9, 1, 3, 0, -1, 9, 9, 7, 1, 1, 5, 9, 9, 1, 9, 6, 1,
            9, 7, 9, 9, 9, 0, 2, 6, 1, 9, 7, 1, 5, 0, -2, 9, 9, 1, 1, 0, -2, 0, 5, 9, 2, 9, 1, 4,
            4, 0, 6, 5, 5, 9, 9, 9, 9, 5, 7, 9, -1, 3, 9, 9, 9, 9, 2, 5, 2, 1, 9, 9, 6, 9, 0, 9, 1,
            1, 9, 9, 9, 9, 9, 9, 1, 9, 9, 2, 9, 6, 2, 7, 9, 9, 3, 1, 9, 7, 4, 0, 9, 9, 0, 7, 9, 9,
            7, 9, 0, 9, 9, 9, 9, 6, 3, 6, 1, 1, 3, 0, 6, 1, 1, 9, 9, 2, 0, 5, 9, 9, -2, 1, -1, 9,
            2, 0, 9, 9, 1, 9, 3, 9, 1, 0, 0, 4, 6, 2, 9, 2, 9, 4, 3, 9, 2, 1, 9, 5, 9, 9, 9, 0, 9,
            6, 9, 0, 3, 9, 4, 2, 6, 9, 9, 0, 9, 5, 9, 3, 9, 1, 0, 2, 0, 9, 9, 2, 2, 2, 0, 4, 5, 1,
            2, 7, 3, 1, 5, 0, 9, 1, 9, 1, 1, 1, 9, 9, 9, 1, 0, 2, -2, 2, 9, 9, 1, 1, -1, 7, 9, 3,
            9, 0, 2, 4, 2, -1, 9, 1, 1, 7, 1, 0, 0, 1, 9, 2, 2, 1, 0, 1, 0, 6, 0, 2, 9, 7, 3, 9,
        ];
        const left: [i32; 256] = [
            -1, 2, 9, -2, 0, 0, 1, 9, -4, -6, 0, 9, 1, -3, -3, 2, 9, 9, -7, 0, -1, -5, 9, 9, 0, 9,
            0, 1, 9, -7, 9, 9, 9, -7, 2, -6, 1, 9, 7, 1, -5, -6, -1, 9, 9, -1, -1, -1, 1, -3, -5,
            9, -1, 9, -2, 0, 4, -5, -6, 5, 5, 9, 9, 9, 9, -5, 7, 9, -1, -3, 9, 9, 9, 9, 0, 5, -1,
            0, 9, 9, 0, 9, -6, 9, 1, 0, 9, 9, 9, 9, 9, 9, -1, 9, 9, 0, 9, -6, 0, 7, 9, 9, 3, -1, 9,
            0, -4, 0, 9, 9, -5, -7, 9, 9, 7, 9, -2, 9, 9, 9, 9, 6, 0, 0, -1, 0, 3, -1, 6, 0, 1, 9,
            9, 1, -7, 0, 9, 9, -1, -1, 1, 9, 2, -7, 9, 9, -1, 9, 0, 9, -1, 1, -3, 0, 0, 0, 9, 0, 9,
            4, 0, 9, -2, 0, 9, 0, 9, 9, 9, -2, 9, 6, 9, -4, -3, 9, 0, 0, 6, 9, 9, -5, 9, 0, 9, -3,
            9, 0, -5, 0, -1, 9, 9, -2, -2, 2, -1, 0, 0, 1, 0, 0, 3, 0, 5, -2, 9, 0, 9, 1, -2, 2, 9,
            9, 9, 1, -6, 2, 1, 0, 9, 9, 1, 1, -2, 0, 9, 0, 9, -4, 0, -4, 0, -2, 9, -1, 0, -7, 1,
            -4, -7, -1, 9, 1, 0, -1, 0, 2, -1, 0, -3, -2, 9, 0, 3, 9,
        ];

        // Find the piece. Note: the board may be mirrored/flipped.
        let turn = position.turn();
        let flip_board = turn == Color::Black;

        let king_file = position
            .board()
            .by_piece(Piece {
                color: turn,
                role: Role::King,
            })
            .single_square()
            .unwrap()
            .file();
        let castling_rights = position.castles().castling_rights();
        let mirror_board = king_file < File::E && castling_rights.is_empty();

        let mut file_from: i32 = 0;
        #[allow(unused_assignments)] /*FIXME*/ let mut file_to: i32 = 0;
        let mut rank_from: i32 = 0;
        #[allow(unused_assignments)] /*FIXME*/ let mut rank_to: i32 = 0;

        // Handle castling.
        if byte == 107 {
            file_from = 4;
            file_to = 6;
            rank_from = if flip_board { 7 } else { 0 };
            rank_to = rank_from;
            return self.squares_to_move(
                position,
                Square::from_coords(File::new(file_from as u32), Rank::new(rank_from as u32)),
                Square::from_coords(File::new(file_to as u32), Rank::new(rank_to as u32)),
            );
        }
        if byte == 246 {
            file_from = 4;
            file_to = 2;
            rank_from = if flip_board { 7 } else { 0 };
            rank_to = rank_from;
            return self.squares_to_move(
                position,
                Square::from_coords(File::new(file_from as u32), Rank::new(rank_from as u32)),
                Square::from_coords(File::new(file_to as u32), Rank::new(rank_to as u32)),
            );
        }

        // Look up piece type. Note: positions are always white to move.
        let pc = match piece_code.chars().nth(byte as usize) {
            Some(x) => Piece::from_char(x),
            None => None,
        };

        // Find the piece.
        let nth_piece = piece_index[byte as usize];
        let mut piece_count = 0;
        let mut found = false;
        for file in 0..8 {
            for rank in 0..8 {
                let file = File::new(file);
                let rank = Rank::new(rank);
                let mut sq = Square::from_coords(file, rank);
                if flip_board {
                    sq = square_mirror_rank(sq);
                }
                if mirror_board {
                    sq = square_mirror_file(sq);
                }

                let piece = if let Some(mut piece) = position.board().piece_at(sq) {
                    if flip_board {
                        piece.color = piece.color.other();
                    }
                    Some(piece)
                } else {
                    None
                };

                if piece.is_some() && piece == pc {
                    piece_count += 1;
                    if piece_count == nth_piece {
                        file_from = file as i32;
                        rank_from = rank as i32;
                        found = true;
                        break;
                    }
                }
            }
            if found {
                break;
            }
        }

        // Normalize rank and file values.
        file_to = file_from - left[byte as usize];
        file_to = (file_to + 8) % 8;
        rank_to = rank_from + forward[byte as usize];
        rank_to = (rank_to + 8) % 8;
        if flip_board {
            rank_from = 7 - rank_from;
            rank_to = 7 - rank_to;
        }
        if mirror_board {
            file_from = 7 - file_from;
            file_to = 7 - file_to;
        }
        self.squares_to_move(
            position,
            Square::from_coords(File::new(file_from as u32), Rank::new(rank_from as u32)),
            Square::from_coords(File::new(file_to as u32), Rank::new(rank_to as u32)),
        )
    }

    fn position_to_ctg_signature(&self, position: &Chess) {
        let mut sig = CtgSignature {
            buf: [0; 64],
            buf_len: 0,
        };
        let mut bit_position = 8;
        let mut bits = 0u8;
        let mut num_bits = 0;

        // The board is flipped if it's black's turn, and mirrored if the king is
        // on the queenside with no castling rights for either side.
        let board = position.board();
        let turn = position.turn();
        let flip_board = turn == Color::Black;
        let king_file = board
            .by_piece(Piece {
                color: turn,
                role: Role::King,
            })
            .single_square()
            .unwrap()
            .file();
        let castling_rights = position.castles().castling_rights();
        let mirror_board = king_file < File::E && castling_rights.is_empty();

        // For each board square, append the huffman bit sequence for its contents.
        for file in 0..8 {
            for rank in 0..8 {
                let file = File::new(file);
                let rank = Rank::new(rank);
                let mut sq = Square::from_coords(file, rank);
                if flip_board {
                    sq = square_mirror_rank(sq);
                }
                if mirror_board {
                    sq = square_mirror_file(sq);
                }

                let piece = if let Some(mut piece) = position.board().piece_at(sq) {
                    if flip_board {
                        piece.color = piece.color.other();
                    }
                    Some(piece)
                } else {
                    None
                };

                match piece {
                    Some(Piece {
                        color: Color::White,
                        role: Role::Pawn,
                    }) => {
                        bits = 0x3;
                        num_bits = 3;
                    }
                    Some(Piece {
                        color: Color::Black,
                        role: Role::Pawn,
                    }) => {
                        bits = 0x7;
                        num_bits = 3;
                    }
                    Some(Piece {
                        color: Color::White,
                        role: Role::Knight,
                    }) => {
                        bits = 0x9;
                        num_bits = 5;
                    }
                    Some(Piece {
                        color: Color::Black,
                        role: Role::Knight,
                    }) => {
                        bits = 0x19;
                        num_bits = 5;
                    }
                    Some(Piece {
                        color: Color::White,
                        role: Role::Bishop,
                    }) => {
                        bits = 0x5;
                        num_bits = 5;
                    }
                    Some(Piece {
                        color: Color::Black,
                        role: Role::Bishop,
                    }) => {
                        bits = 0x15;
                        num_bits = 5;
                    }
                    Some(Piece {
                        color: Color::White,
                        role: Role::Rook,
                    }) => {
                        bits = 0xD;
                        num_bits = 5;
                    }
                    Some(Piece {
                        color: Color::Black,
                        role: Role::Rook,
                    }) => {
                        bits = 0x1D;
                        num_bits = 5;
                    }
                    Some(Piece {
                        color: Color::White,
                        role: Role::Queen,
                    }) => {
                        bits = 0x11;
                        num_bits = 6;
                    }
                    Some(Piece {
                        color: Color::Black,
                        role: Role::Queen,
                    }) => {
                        bits = 0x31;
                        num_bits = 6;
                    }
                    Some(Piece {
                        color: Color::White,
                        role: Role::King,
                    }) => {
                        bits = 0x1;
                        num_bits = 6;
                    }
                    Some(Piece {
                        color: Color::Black,
                        role: Role::King,
                    }) => {
                        bits = 0x21;
                        num_bits = 6;
                    }
                    _ => {
                        bits = 0x0;
                        num_bits = 1;
                    }
                }
                self.append_bits_reverse(&mut sig, bits, bit_position, num_bits);
                bit_position += num_bits;
            }
        }

        // Encode castling and en passant rights. These must sit flush
        let ep = match position.ep_square(EnPassantMode::Legal) {
            Some(sq) => {
                let ep_file = sq.file() as u8;
                if mirror_board {
                    Some(7 - ep_file)
                } else {
                    Some(ep_file)
                }
            }
            None => None,
        };
        let mut flag_bit_length = 0;
        if let Some(ep_file) = ep {
            let mut epfound = false;
            for mv in position.legal_moves() {
                if let Move::EnPassant { from: _, to: _ } = mv {
                    epfound = true;
                    break;
                }
            }
            if epfound {
                flag_bit_length = 3;
            }
        }

        let castles = position.castles();
        let mut castle = 0;

        if castles.has(Color::White, CastlingSide::KingSide) {
            castle |= 1 << 3;
        }
        if castles.has(Color::White, CastlingSide::QueenSide) {
            castle |= 1 << 2;
        }
        if castles.has(Color::Black, CastlingSide::KingSide) {
            castle |= 1 << 1;
        }
        if castles.has(Color::Black, CastlingSide::QueenSide) {
            castle |= 1 << 0;
        }

        if castle != 0 {
            flag_bit_length += 4;
        }
        let flag_bits = if let Some(ep_file) = ep {
            (castle << 3)
                | ((ep_file & 0x04) << 2)
                | ((ep_file & 0x02) << 2)
                | ((ep_file & 0x01) << 2)
        } else {
            castle
        };

        //printf("\nflag bits: %d\n", flag_bits);
        //printf("bit_position: %d\n", bit_position%8);
        //printf("flag_bit_length: %d\n", flag_bit_length);

        // Insert padding so that flags fit at the end of the last byte.
        let mut pad_bits = 0;
        if 8 - (bit_position % 8) < flag_bit_length {
            //printf("padding byte\n");
            self.append_bits_reverse(&mut sig, 0, bit_position, pad_bits);
            bit_position += pad_bits;
        }

        pad_bits = 8 - (bit_position % 8) - flag_bit_length;
        if pad_bits < 0 {
            pad_bits += 8;
        }
        //printf("padding %d bits\n", pad_bits);
        self.append_bits_reverse(&mut sig, flag_bits, bit_position, flag_bit_length);
        bit_position += flag_bit_length;
        sig.buf_len = (bit_position + 7) / 8;

        // Write header byte
        let mut header_byte = sig.buf_len as u8;
        if ep.is_some() {
            header_byte |= 1 << 5;
        }
        if castle != 0 {
            header_byte |= 1 << 6;
        }
        sig.buf[0] = header_byte;
    }
}

//
// jja: swiss army knife for chess file formats
// src/ctg.rs: CTG constants
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon ChessX's src/database/ctg.h, which is:
//   Copyright (C) 2017 by Jens Nissen jens-chessx@gmx.net
//   Internal structure definitions of ctg
//   Code taken from Daydreamer.
//   The huffman codes and ctg move decoding are
//   based on Stephan Vermeire's ctg code for Brutus.
//
// SPDX-License-Identifier: GPL-3.0-or-later

#![allow(non_snake_case)]

use shakmaty::Square;

pub const MAX_MOVES: usize = 100;

#[derive(Debug)]
pub struct PageBounds {
    pub pad: i32,
    pub low: u32,
    pub high: u32,
}

#[derive(Debug)]
pub struct CtgSignature {
    pub buf: [u8; 64],
    pub buf_len: usize,
}

#[derive(Debug)]
pub struct CtgEntry {
    pub num_moves: i32,
    pub moves: [u8; MAX_MOVES],
    pub total: u32,
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
    pub unknown1: i32,
    pub avg_rating_games: i32,
    pub avg_rating_score: i32,
    pub perf_rating_games: i32,
    pub perf_rating_score: i32,
    pub recommendation: i32,
    pub unknown2: i32,
    pub comment: i32,
}

#[derive(Debug)]
pub struct CtgMove {
    pub file_from: i32,
    pub file_to: i32,
    pub rank_from: i32,
    pub rank_to: i32,
}

pub fn read_24(buf: &[u8], pos: usize) -> i32 {
    ((buf[pos] as i32) << 16) | ((buf[pos + 1] as i32) << 8) | buf[pos + 2] as i32
}

pub fn read_32(buf: &[u8], pos: usize) -> i32 {
    ((buf[pos] as i32) << 24) | ((buf[pos + 1] as i32) << 16) | ((buf[pos + 2] as i32) << 8) | buf[pos + 3] as i32
}

pub fn square_mirror_rank(s: Square) -> Square {
    Square::try_from(s as u8 ^ 0x38).expect("mirror rank square")
}

pub fn square_mirror_file(s: Square) -> Square {
    Square::try_from(s as u8 ^ 0x07).expect("mirror file square")
}

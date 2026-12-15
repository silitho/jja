//
// jja: swiss army knife for chess file formats
// src/cbh.rs: ChessBase database constants and utilities
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
// Based in part upon Scidb's src/db/cbh/* which is:
//     Copyright (C) 2009-2013 Gregor Cramer
//     Licensed under the GNU General Public License, version 2 or later.
// The move encoding tables of the encoding modes are from cbvault-format,
// which credits oschess-cb-bridge and cbh2pgn, all licensed under the MIT License.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::Deserialize;

use crate::game::GameDate;

/// Size of a record in the game index file (`.cbh`), including the header record.
pub const CBH_RECORD_SIZE: usize = 46;
/// Size of a record in the player file (`.cbp`).
pub const CBP_RECORD_SIZE: usize = 67;
/// Size of a record in the tournament file (`.cbt`).
pub const CBT_RECORD_SIZE: usize = 99;
/// Size of a record in the annotator file (`.cbc`).
pub const CBC_RECORD_SIZE: usize = 62;
/// Size of a record in the source file (`.cbs`).
pub const CBS_RECORD_SIZE: usize = 68;
/// Size of a record in the team file (`.cbe`).
pub const CBE_RECORD_SIZE: usize = 72;

/// Value of the first field of a deleted record in the name files.
pub const CB_DELETED_RECORD: i32 = -999;

/// Size of the setup position in the game file (`.cbg`).
pub const CBG_SETUP_SIZE: usize = 28;
/// Size of the Chess960 data following the setup position in the game file (`.cbg`): the
/// squares of the kings and of the castling rooks, and the number of the start position.
pub const CBG_CHESS960_SIZE: usize = 8;

/// Flag of the game record header: the record is a text, not a game.
pub const CBG_FLAG_TEXT: u32 = 0x8000_0000;
/// Flag of the game record header: the game starts from a setup position.
pub const CBG_FLAG_SETUP: u32 = 0x4000_0000;
/// Mask of the game record header for the move encoding mode, see `CbgEncoding`.
pub const CBG_MODE_MASK: u32 = 0x3f00_0000;
/// Mask of the game record header for the size of the game record.
pub const CBG_SIZE_MASK: u32 = 0x00ff_ffff;

/// Move number of an annotation which does not belong to any move.
pub const CBA_NO_MOVE: u32 = 0x00ff_ffff;
/// Annotation type: text after move.
pub const CBA_TEXT_AFTER: u8 = 0x02;
/// Annotation type: symbols (NAGs).
pub const CBA_SYMBOLS: u8 = 0x03;
/// Annotation type: coloured squares.
pub const CBA_SQUARES: u8 = 0x04;
/// Annotation type: coloured arrows.
pub const CBA_ARROWS: u8 = 0x05;
/// Annotation type: time spent on the move.
pub const CBA_TIME_SPENT: u8 = 0x07;
/// Annotation type: training question.
pub const CBA_TRAINING: u8 = 0x09;
/// Annotation type: win, draw and loss statistics of the move.
pub const CBA_STATISTICS: u8 = 0x0a;
/// Annotation type: quotation of a game.
pub const CBA_QUOTATION: u8 = 0x13;
/// Annotation type: clock of White.
pub const CBA_CLOCK_WHITE: u8 = 0x16;
/// Annotation type: clock of Black.
pub const CBA_CLOCK_BLACK: u8 = 0x17;
/// Annotation type: engine evaluation of the move.
pub const CBA_ENGINE_EVALUATION: u8 = 0x21;
/// Annotation type: medals.
pub const CBA_MEDAL: u8 = 0x22;
/// Annotation type: time control.
pub const CBA_TIME_CONTROL: u8 = 0x24;
/// Annotation type: engine evaluations of the main line.
pub const CBA_EVALUATIONS: u8 = 0x26;
/// Annotation type: text before move.
pub const CBA_TEXT_BEFORE: u8 = 0x82;

/// Token of the move stream: multiple byte move.
pub const CBG_TOKEN_MULTI_BYTE: u8 = 0xeb;
/// Token of the move stream: padding.
pub const CBG_TOKEN_PADDING: u8 = 0xec;
/// Token of the move stream: start of a variation.
pub const CBG_TOKEN_PUSH: u8 = 0xfe;
/// Token of the move stream: end of a variation.
pub const CBG_TOKEN_POP: u8 = 0xff;

/// The move encoding of a game record, selected by the encoding mode of its header.
///
/// Each byte of the move stream is translated with a table and the number of the moves decoded
/// so far: in mode 0 the number is subtracted from the byte before the lookup, in the other modes
/// from the result of the lookup.
#[derive(Copy, Clone, Debug)]
pub struct CbgEncoding {
    /// The translation table.
    pub table: &'static [u8; 256],
    /// True if the move number is subtracted before the lookup.
    pub pre: bool,
    /// True if the moves are stored as pairs of bytes with origin and target squares, rather
    /// than as piece numbers and offsets.
    pub simple: bool,
    /// True if the game is a Chess960 game.
    pub chess960: bool,
}

impl CbgEncoding {
    /// Returns the move encoding of the given mode, `None` if the mode is not supported.
    pub fn from_mode(mode: u8) -> Option<Self> {
        let (table, pre, simple, chess960) = match mode {
            0 => (&CBG_MODE_0, true, false, false),
            4 => (&CBG_MODE_4, false, false, false),
            5 => (&CBG_MODE_5, false, true, false),
            10 => (&CBG_MODE_10, false, false, true),
            _ => return None,
        };
        Some(Self {
            table,
            pre,
            simple,
            chess960,
        })
    }

    /// Translates a byte of the move stream, given the number of the moves decoded so far.
    pub fn translate(&self, byte: u8, count: u8) -> u8 {
        if self.pre {
            self.table[usize::from(byte.wrapping_sub(count))]
        } else {
            self.table[usize::from(byte)].wrapping_sub(count)
        }
    }
}

/// Translation table of the move encoding mode 0.
pub const CBG_MODE_0: [u8; 256] = [
    0xa2, 0x95, 0x43, 0xf5, 0xc1, 0x3d, 0x4a, 0x6c, 0x53, 0x83, 0xcc, 0x7c, 0xff, 0xae, 0x68, 0xad,
    0xd1, 0x92, 0x8b, 0x8d, 0x35, 0x81, 0x5e, 0x74, 0x26, 0x8e, 0xab, 0xca, 0xfd, 0x9a, 0xf3, 0xa0,
    0xa5, 0x15, 0xfc, 0xb1, 0x1e, 0xed, 0x30, 0xea, 0x22, 0xeb, 0xa7, 0xcd, 0x4e, 0x6f, 0x2e, 0x24,
    0x32, 0x94, 0x41, 0x8c, 0x6e, 0x58, 0x82, 0x50, 0xbb, 0x02, 0x8a, 0xd8, 0xfa, 0x60, 0xde, 0x52,
    0xba, 0x46, 0xac, 0x29, 0x9d, 0xd7, 0xdf, 0x08, 0x21, 0x01, 0x66, 0xa3, 0xf1, 0x19, 0x27, 0xb5,
    0x91, 0xd5, 0x42, 0x0e, 0xb4, 0x4c, 0xd9, 0x18, 0x5f, 0xbc, 0x25, 0xa6, 0x96, 0x04, 0x56, 0x6a,
    0xaa, 0x33, 0x1c, 0x2b, 0x73, 0xf0, 0xdd, 0xa4, 0x37, 0xd3, 0xc5, 0x10, 0xbf, 0x5a, 0x23, 0x34,
    0x75, 0x5b, 0xb8, 0x55, 0xd2, 0x6b, 0x09, 0x3a, 0x57, 0x12, 0xb3, 0x77, 0x48, 0x85, 0x9b, 0x0f,
    0x9e, 0xc7, 0xc8, 0xa1, 0x7f, 0x7a, 0xc0, 0xbd, 0x31, 0x6d, 0xf6, 0x3e, 0xc3, 0x11, 0x71, 0xce,
    0x7d, 0xda, 0xa8, 0x54, 0x90, 0x97, 0x1f, 0x44, 0x40, 0x16, 0xc9, 0xe3, 0x2c, 0xcb, 0x84, 0xec,
    0x9f, 0x3f, 0x5c, 0xe6, 0x76, 0x0b, 0x3c, 0x20, 0xb7, 0x36, 0x00, 0xdc, 0xe7, 0xf9, 0x4f, 0xf7,
    0xaf, 0x06, 0x07, 0xe0, 0x1a, 0x0a, 0xa9, 0x4b, 0x0c, 0xd6, 0x63, 0x87, 0x89, 0x1d, 0x13, 0x1b,
    0xe4, 0x70, 0x05, 0x47, 0x67, 0x7b, 0x2f, 0xee, 0xe2, 0xe8, 0x98, 0x0d, 0xef, 0xcf, 0xc4, 0xf4,
    0xfb, 0xb0, 0x17, 0x99, 0x64, 0xf2, 0xd4, 0x2a, 0x03, 0x4d, 0x78, 0xc6, 0xfe, 0x65, 0x86, 0x88,
    0x79, 0x45, 0x3b, 0xe5, 0x49, 0x8f, 0x2d, 0xb9, 0xbe, 0x62, 0x93, 0x14, 0xe9, 0xd0, 0x38, 0x9c,
    0xb2, 0xc2, 0x59, 0x5d, 0xb6, 0x72, 0x51, 0xf8, 0x28, 0x7e, 0x61, 0x39, 0xe1, 0xdb, 0x69, 0x80,
];

/// Translation table of the move encoding mode 4.
pub const CBG_MODE_4: [u8; 256] = [
    0x58, 0xa3, 0xee, 0x72, 0x47, 0xb9, 0x1f, 0xa0, 0x26, 0xfd, 0xdc, 0x6d, 0xf1, 0xe3, 0xcb, 0xc5,
    0xe2, 0xd0, 0x29, 0xe7, 0x89, 0xe1, 0xae, 0x7b, 0x34, 0x41, 0x35, 0x4b, 0xa5, 0x7c, 0xf6, 0xe5,
    0xdb, 0x8c, 0x5f, 0x37, 0x05, 0xbb, 0x32, 0x54, 0x4c, 0xef, 0x5d, 0x2a, 0x7f, 0xd3, 0x81, 0x86,
    0xdf, 0x18, 0xc3, 0x44, 0x16, 0xf7, 0x85, 0x0f, 0x4d, 0x30, 0x79, 0x14, 0x45, 0xaa, 0xa2, 0x6c,
    0x15, 0x92, 0xa6, 0x62, 0x48, 0x19, 0xe9, 0x3c, 0x38, 0x94, 0x28, 0xa8, 0x66, 0x09, 0x03, 0x63,
    0x20, 0x7d, 0x36, 0xd7, 0x2e, 0x98, 0xec, 0xda, 0x01, 0x13, 0x24, 0x73, 0xcd, 0x9e, 0xcf, 0xd9,
    0xd5, 0x68, 0x8b, 0xd2, 0xab, 0x5b, 0x69, 0xb0, 0x27, 0xfc, 0x31, 0x1b, 0x53, 0x7e, 0x65, 0x76,
    0x55, 0x75, 0xaf, 0x0a, 0xcc, 0xc7, 0xc4, 0xb2, 0xb5, 0x22, 0xe8, 0xa7, 0xbe, 0xf5, 0x00, 0x5a,
    0x21, 0xd1, 0x74, 0x8e, 0xde, 0x9c, 0xe4, 0x42, 0x2b, 0xb1, 0x9b, 0x93, 0xc1, 0x78, 0x70, 0xd6,
    0xb6, 0xad, 0x4e, 0x6a, 0x64, 0x7a, 0x57, 0x49, 0x11, 0x9d, 0x12, 0xc0, 0x3a, 0x2f, 0xe6, 0x84,
    0xc6, 0x07, 0xce, 0x08, 0x82, 0x04, 0x90, 0xb8, 0x87, 0xca, 0x6e, 0x1e, 0x40, 0x1a, 0x50, 0xb4,
    0x10, 0xbc, 0x43, 0x8a, 0x71, 0x0b, 0x8d, 0x5c, 0x3b, 0x3f, 0x88, 0xba, 0xf4, 0xf3, 0x61, 0x1d,
    0xf9, 0xfe, 0x25, 0x51, 0x0d, 0xeb, 0xc8, 0x59, 0x17, 0x46, 0xa4, 0xf2, 0x56, 0xb7, 0x02, 0x2d,
    0x33, 0x9f, 0xd8, 0x83, 0xfb, 0xbf, 0xea, 0xed, 0xac, 0x60, 0x67, 0x39, 0xdd, 0x96, 0x6b, 0xa9,
    0xc2, 0x77, 0x0c, 0x0e, 0x91, 0xfa, 0x99, 0x9a, 0xe0, 0xa1, 0xf0, 0x5e, 0xc9, 0x06, 0x4f, 0xbd,
    0x52, 0x80, 0xd4, 0xf8, 0x97, 0x23, 0x3e, 0x1c, 0x2c, 0x95, 0x4a, 0x8f, 0x3d, 0x6f, 0xff, 0xb3,
];

/// Translation table of the move encoding mode 5.
pub const CBG_MODE_5: [u8; 256] = [
    0xe0, 0x1b, 0x97, 0x86, 0xa2, 0x48, 0xf0, 0x23, 0x01, 0x37, 0xfa, 0xeb, 0x50, 0x76, 0x5d, 0xcd,
    0x80, 0x1a, 0x31, 0x5c, 0xff, 0xbc, 0x78, 0xda, 0xe5, 0xa3, 0x75, 0xb3, 0x71, 0xe1, 0xa1, 0x0e,
    0x56, 0x41, 0x3f, 0xe3, 0x0d, 0xc4, 0x25, 0xe6, 0x88, 0x89, 0x70, 0xdc, 0x99, 0xa6, 0x0b, 0x9a,
    0x14, 0x2c, 0x57, 0x9e, 0x69, 0x7a, 0xdf, 0x55, 0xad, 0x73, 0x7c, 0xc5, 0x03, 0x72, 0xf5, 0x45,
    0x62, 0x8e, 0xaf, 0x5f, 0xcc, 0xc0, 0x5e, 0xf3, 0x18, 0x13, 0xb5, 0x38, 0x09, 0x28, 0x3c, 0xbd,
    0x10, 0x8b, 0xe9, 0xdd, 0x8c, 0x94, 0x08, 0x81, 0xa7, 0xfe, 0x24, 0x79, 0x44, 0x2b, 0xc1, 0x36,
    0x32, 0x7f, 0x67, 0xe4, 0xfd, 0x49, 0x4b, 0x21, 0xa9, 0x5b, 0x77, 0x1f, 0x1c, 0xf6, 0x40, 0x65,
    0x3d, 0xf9, 0x5a, 0xf8, 0x47, 0x26, 0x53, 0xd4, 0x20, 0xd2, 0xd8, 0x4f, 0x27, 0xae, 0xfb, 0xb6,
    0x9b, 0x74, 0xb8, 0x42, 0xfc, 0x16, 0x6f, 0xd7, 0x9f, 0xb9, 0x7b, 0x60, 0xde, 0xc2, 0x46, 0x06,
    0x9c, 0xd3, 0x2a, 0xc7, 0x05, 0x85, 0x3e, 0xb1, 0x00, 0x15, 0xd1, 0x96, 0xce, 0x90, 0x95, 0x11,
    0x33, 0x8f, 0xc6, 0x82, 0x84, 0xb7, 0x39, 0xa0, 0xe8, 0x34, 0x1e, 0x7d, 0xa8, 0xd0, 0xea, 0xe2,
    0xef, 0x4c, 0xc3, 0x58, 0x4e, 0x02, 0x1d, 0xb2, 0x7e, 0x98, 0x2d, 0x07, 0xd5, 0xca, 0x68, 0xcb,
    0x30, 0xb4, 0xac, 0x83, 0x63, 0xec, 0x87, 0xee, 0x2e, 0xbe, 0xcf, 0x6d, 0x4d, 0x8a, 0xd6, 0x04,
    0xb0, 0x35, 0xc8, 0xc9, 0x12, 0x17, 0x61, 0x8d, 0x64, 0x0f, 0xa5, 0x54, 0x29, 0x3a, 0x4a, 0x6b,
    0xbb, 0x2f, 0xd9, 0x3b, 0x93, 0x6a, 0xaa, 0xa4, 0x22, 0xf4, 0x19, 0x43, 0x6e, 0xf1, 0xf7, 0xdb,
    0x92, 0xed, 0x66, 0x59, 0x0a, 0xbf, 0x6c, 0x51, 0x91, 0x52, 0xf2, 0x0c, 0x9d, 0xab, 0xba, 0xe7,
];

/// Translation table of the move encoding mode 10, used for Chess960 games.
pub const CBG_MODE_10: [u8; 256] = [
    0x38, 0x50, 0x64, 0xcc, 0x9f, 0x56, 0x6f, 0x73, 0x4d, 0x41, 0x66, 0xa2, 0xc6, 0xb9, 0x96, 0x47,
    0xee, 0xcf, 0xb1, 0x6d, 0x48, 0x4f, 0x44, 0x20, 0x15, 0xbe, 0x82, 0x09, 0x34, 0x99, 0xeb, 0x1a,
    0x33, 0x7c, 0xab, 0x59, 0x00, 0x22, 0x24, 0xb0, 0xb4, 0xfa, 0x85, 0xdd, 0x57, 0xf3, 0xd9, 0xd2,
    0x8a, 0x8d, 0x70, 0xb5, 0x6e, 0x43, 0xa7, 0x0b, 0x27, 0x08, 0xea, 0xb3, 0x94, 0x1c, 0x63, 0x1b,
    0x2b, 0xc5, 0x0c, 0xd4, 0x3f, 0x37, 0xe8, 0xde, 0xa6, 0x23, 0xef, 0x06, 0xfd, 0x3e, 0xc1, 0x40,
    0x32, 0xdf, 0x2d, 0xc8, 0xd0, 0x0f, 0xf1, 0xe2, 0x7a, 0x95, 0xec, 0x3c, 0xca, 0x49, 0x11, 0xe0,
    0x25, 0xd8, 0x30, 0xfe, 0x2e, 0xba, 0xdc, 0xaa, 0x53, 0x4c, 0xd1, 0x5e, 0x67, 0x8b, 0x0d, 0x9e,
    0xa9, 0xbf, 0x05, 0x78, 0x35, 0xc4, 0xb6, 0xa4, 0x4b, 0xd6, 0x04, 0x52, 0xa8, 0x76, 0x2c, 0xbd,
    0xae, 0x39, 0xb2, 0xe3, 0x03, 0x81, 0x17, 0x9a, 0x3d, 0x68, 0xc0, 0x65, 0x92, 0xc9, 0xf7, 0x77,
    0x16, 0xff, 0xf5, 0xe1, 0x1e, 0x36, 0xbb, 0x86, 0x8e, 0xf9, 0x9d, 0xd5, 0x6b, 0xf4, 0x74, 0x80,
    0x2f, 0x7b, 0x14, 0x97, 0x29, 0xe5, 0x4a, 0x02, 0x93, 0x5c, 0xcb, 0xa1, 0x58, 0x79, 0xf8, 0x5f,
    0x26, 0x28, 0x8f, 0x7e, 0xa5, 0xed, 0xd3, 0x89, 0xc7, 0x88, 0x9b, 0x54, 0x87, 0x60, 0xda, 0xf0,
    0x45, 0x3a, 0xc2, 0x84, 0x90, 0x21, 0xf6, 0xf2, 0x5a, 0x2a, 0x55, 0x18, 0x61, 0x01, 0xfb, 0xe6,
    0x8c, 0x6a, 0x12, 0xb8, 0x62, 0x83, 0x98, 0x10, 0x71, 0x5b, 0xe4, 0xad, 0xdb, 0x42, 0x0a, 0xcd,
    0x46, 0xd7, 0x72, 0x07, 0xce, 0x19, 0xb7, 0x3b, 0x31, 0x9c, 0x51, 0xc3, 0x69, 0xa3, 0x91, 0xe9,
    0x0e, 0x1f, 0xfc, 0x75, 0x6c, 0x1d, 0x7d, 0xe7, 0xaf, 0x5d, 0xa0, 0xbc, 0x13, 0x7f, 0xac, 0x4e,
];

/// `ChessBase` nation codes, indexed by the nation byte of tournament and team records.
///
/// Index zero means unknown.
pub const CB_NATIONS: [&str; 253] = [
    "", "AFG", "ALB", "ALG", "ANG", "AND", "ANT", "ARG", "ARM", "AUS", "AUT", "AZE", "BAH", "BHN",
    "BAN", "BAR", "BLR", "BEL", "BLZ", "BER", "BOL", "BIH", "BOT", "BRA", "IVB", "BRU", "BUL",
    "BUR", "CAN", "CHI", "CHN", "COL", "CRI", "CRO", "CUB", "CYP", "CZE", "DEN", "DJI", "DOM",
    "ECU", "EGY", "ENG", "ESP", "EST", "ETH", "FAI", "FIJ", "FIN", "FRA", "FRM", "GAM", "GEO",
    "GER", "GHA", "GRE", "GUA", "GCI", "GUY", "HAI", "HON", "HKG", "HUN", "ISL", "IND", "INA",
    "IRI", "IRQ", "ISR", "IRL", "ITA", "IVO", "JAM", "JPN", "JCI", "JOR", "KAZ", "KEN", "KOR",
    "KGZ", "KUW", "LAT", "LBN", "LBY", "LIE", "LTU", "LUX", "MAC", "MAD", "MAS", "MLI", "MLT",
    "MAU", "MRI", "MEX", "MDA", "MNC", "MGL", "MAR", "MOZ", "MYA", "NAM", "NEP", "NED", "AHO",
    "NZL", "NCA", "NGR", "NOR", "PAK", "PLE", "PAN", "PNG", "PAR", "PER", "PHI", "POL", "POR",
    "PUR", "QAT", "ROM", "RUS", "ESA", "SMR", "SCO", "SEN", "SEY", "SIN", "SVK", "SLO", "RSA",
    "SRI", "SUD", "SUR", "SWE", "SUI", "SYR", "TJK", "TAN", "THA", "TRI", "TUN", "TUR", "TKM",
    "UGA", "UKR", "UAE", "USA", "URU", "URS", "UZB", "VEN", "VIE", "ISV", "WLS", "YEM", "YUG",
    "ZAM", "ZIM", "ZRE", "DDR", "CSR", "CAM", "CHD", "KAP", "KBA", "COM", "CON", "NKO", "LAO",
    "LES", "MWI", "MDV", "MSH", "OMN", "NAU", "MIC", "NIG", "SAU", "TOG", "TON", "VAN", "VAT",
    "TUV", "SWA", "SIE", "SLU", "PAP", "SVI", "SAM", "SKI", "SAL", "GE2", "ZAR", "RWA", "LBR",
    "NET", "TWN", "ASU", "AGG", "BNN", "BTN", "BRI", "CMB", "CAY", "CAR", "CIB", "CIA", "COA",
    "CIN", "ELG", "ERI", "FGB", "FRG", "FRP", "GAB", "GGB", "GRA", "GRL", "FGA", "GMA", "GUI",
    "GUB", "IOM", "JMY", "MFR", "MYF", "MSG", "NCF", "NNN", "NNA", "NMI", "OTM", "PAL", "PIG",
    "RUF", "SAO", "SOM", "SVN", "HGB", "PGB", "TKI", "TCI", "WFR", "NIR", "ISS", "GBR", "SAA",
    "MNT", "SER", "CAT", "BAS", "KOS",
];

/// PGN `EventType` values, indexed by the lower four bits of the tournament type byte.
pub const CB_EVENT_TYPES: [&str; 9] = [
    "", "game", "match", "tourn", "swiss", "team", "k.o.", "simul", "schev",
];

/// Returns the `ChessBase` nation code for the given nation byte, `None` if unknown.
pub fn cb_nation(nation: u8) -> Option<&'static str> {
    match CB_NATIONS.get(usize::from(nation)) {
        Some(&"") | None => None,
        Some(code) => Some(code),
    }
}

/// Decodes a `ChessBase` date, which is stored as `year << 9 | month << 5 | day`.
pub fn cb_date(value: u32) -> GameDate {
    let year = ((value >> 9) & 4095) as u16;
    let month = ((value >> 5) & 15) as u8;
    let day = (value & 31) as u8;
    GameDate {
        year,
        month: if month <= 12 { month } else { 0 },
        day,
    }
}

/// Decodes a `ChessBase` ECO field into an ECO code such as `B33`, empty if unknown.
pub fn cb_eco(value: u16) -> String {
    // Sometimes the ECO code is invalid, Scidb treats these as unknown.
    let code = (value >> 7) & 0x1ff;
    if code == 0 || code > 500 {
        return String::new();
    }
    let code = code - 1;
    format!("{}{:02}", char::from(b'A' + (code / 100) as u8), code % 100)
}

/// Decodes a string from the Windows-1252 encoding used by `ChessBase` into UTF-8.
pub fn decode_cp1252(bytes: &[u8]) -> String {
    const HIGH: [char; 32] = [
        '\u{20ac}', '\u{81}', '\u{201a}', '\u{192}', '\u{201e}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{2c6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8d}', '\u{17d}',
        '\u{8f}', '\u{90}', '\u{2018}', '\u{2019}', '\u{201c}', '\u{201d}', '\u{2022}', '\u{2013}',
        '\u{2014}', '\u{2dc}', '\u{2122}', '\u{161}', '\u{203a}', '\u{153}', '\u{9d}', '\u{17e}',
        '\u{178}',
    ];
    bytes
        .iter()
        .map(|&b| match b {
            0x80..=0x9f => HIGH[usize::from(b - 0x80)],
            _ => char::from(b),
        })
        .collect()
}

/// Returns the text if it is valid UTF-8 and not plain ASCII.
///
/// `ChessBase` stores texts in Windows-1252, but some texts are stored in UTF-8. A text with
/// characters outside ASCII in Windows-1252 is practically never valid UTF-8.
pub fn cb_utf8(bytes: &[u8]) -> Option<&str> {
    if bytes.is_ascii() {
        return None;
    }
    std::str::from_utf8(bytes).ok()
}

/// Maps the figurine bytes `ChessBase` uses in names and comments to piece letters.
pub fn cb_figurine(byte: u8) -> Option<char> {
    match byte {
        0xa2 => Some('K'),
        0xa3 => Some('Q'),
        0xa4 => Some('N'),
        0xa5 => Some('B'),
        0xa6 => Some('R'),
        0xa7 => Some('P'),
        _ => None,
    }
}

/// Decodes a fixed size, NUL padded name field of a `ChessBase` record.
///
/// The name is cut at the first NUL byte and trailing whitespace is removed. A name in UTF-8
/// is taken as it is, otherwise figurines are mapped to piece letters and the rest is decoded
/// from Windows-1252.
pub fn cb_name(field: &[u8]) -> String {
    let len = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    let mut field = &field[..len];
    while let Some((last, rest)) = field.split_last() {
        if last.is_ascii_whitespace() {
            field = rest;
        } else {
            break;
        }
    }
    if let Some(name) = cb_utf8(field) {
        return name.to_string();
    }
    let mapped: Vec<u8> = field
        .iter()
        .map(|&b| cb_figurine(b).map_or(b, |c| c as u8))
        .collect();
    decode_cp1252(&mapped)
}

/// Returns the text of a symbol `ChessBase` embeds in comment text, `None` if `byte` is not one.
pub fn cb_comment_symbol(byte: u8) -> Option<&'static str> {
    Some(match byte {
        0x82 => "->",
        0x83 => "|^",
        0x84 => "<=>",
        0x85 => "/\\",
        0x86 => "()",
        0x87 => "(.)",
        0x90 => "@",
        0x91 => "<->",
        0x92 => "/^",
        0x93 => "(+)",
        0x94 => "[+]",
        0x99 => "[]",
        0xa9 | 0xb0 => "~/=",
        0xaa => "|_",
        0xab => "<<",
        0xac => "_|_",
        0xad => "^^",
        0xae => "^_",
        0xaf => "^=",
        0xb1 => "+-",
        0xb2 => "+=",
        0xb3 => "=+",
        0xb5 => "-+",
        0xb9 => ">=",
        0xba => "_|",
        0xbb => ">>",
        0xd7 => "><",
        0xf7 => "~~",
        0xfe => "o^",
        _ => return None,
    })
}

/// Byte of a comment text which denotes a diagram.
pub const CB_COMMENT_DIAGRAM: u8 = 0x9e;

/// Maps the first byte of a `ChessBase` symbol annotation (move assessment) to a NAG.
pub fn cb_move_nag(byte: u8, white: bool) -> Option<u8> {
    Some(match byte {
        0x01 => 1,
        0x02 => 2,
        0x03 => 3,
        0x04 => 4,
        0x05 => 5,
        0x06 => 6,
        0x08 => 8,
        0x16 if white => 22,
        0x16 => 23,
        _ => return None,
    })
}

/// Maps the second byte of a `ChessBase` symbol annotation (position evaluation) to a NAG.
///
/// `white` is true if the annotated move was played by white.
pub fn cb_eval_nag(byte: u8, white: bool) -> Option<u8> {
    let side = |w: u8| if white { w } else { w + 1 };
    Some(match byte {
        0x0b => 10,
        0x0d => 13,
        0x0e => 14,
        0x0f => 15,
        0x10 => 16,
        0x11 => 17,
        0x12 => 18,
        0x13 => 19,
        0x20 => side(32),
        0x24 => side(36),
        0x28 => side(40),
        0x2c => side(44),
        0x84 => side(132),
        0x8a => 136,
        0x92 => 146,
        _ => return None,
    })
}

/// Maps the third byte of a `ChessBase` symbol annotation (prefix) to a NAG.
pub fn cb_prefix_nag(byte: u8) -> Option<u8> {
    Some(match byte {
        0x8c => 140,
        0x8d => 141,
        0x8e => 142,
        0x8f => 143,
        0x90 => 144,
        0x91 => 145,
        _ => return None,
    })
}

/// Formats the engine evaluations of the main line as a `[%evp]` command, as `ChessBase` writes
/// it: the first entry with a value and the last entry, followed by the values from White's point
/// of view, a mate in `n` plies as `30000 - n` and no value as `32767`.
///
/// `classic` selects the layout of a `ChessBase` annotation over a `ChessBase` 2 annotation.
/// Returns `None` if the data is not valid.
pub fn cb_evaluations(data: &[u8], classic: bool) -> Option<String> {
    let (count, entries) = if classic {
        let count = usize::from(u16::from_be_bytes([*data.first()?, *data.get(1)?]));
        (count, data.get(2..)?)
    } else {
        let size = u32::from_le_bytes(data.get(1..5)?.try_into().ok()?) as usize;
        let count = usize::from(u16::from_le_bytes(data.get(5..7)?.try_into().ok()?));
        if data[0] != 1 || size != 2 + 4 * count {
            return None;
        }
        (count, data.get(7..)?)
    };
    if count == 0 || entries.len() != 4 * count {
        return None;
    }

    let entries: Vec<(i32, u8)> = entries
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&entry| {
            let [lo, hi, _depth, flag] = if classic {
                [entry[3], entry[2], entry[1], entry[0]]
            } else {
                entry
            };
            (i32::from(i16::from_le_bytes([lo, hi])), flag)
        })
        .collect();
    let first = entries
        .iter()
        .position(|&(_, flag)| flag != 0xff)
        .unwrap_or(0);
    let mut evp = format!("[%evp {},{}", first, count - 1);
    for &(value, flag) in &entries[first..] {
        let value = match flag {
            0xff => i32::from(i16::MAX),
            1 if value > 0 => 30000 - value,
            1 => -30000 - value,
            2 if value > 0 => 28000 - value,
            2 => -28000 - value,
            _ => value,
        };
        evp.push_str(&format!(",{}", value));
    }
    evp.push(']');
    Some(evp)
}

/// Formats the time spent on a move as a `[%emt]` command, `None` if the data is not valid.
pub fn cb_time_spent(data: &[u8], classic: bool) -> Option<String> {
    let [a, b, c, d]: [u8; 4] = data.try_into().ok()?;
    let (hours, minutes, seconds, hundredths) = if classic { (a, b, c, d) } else { (d, c, b, a) };
    if minutes >= 60 || seconds >= 60 {
        return None;
    }
    let mut emt = format!("[%emt {}:{:02}:{:02}", hours, minutes, seconds);
    if hundredths != 0 {
        emt.push_str(&format!(".{:02}", hundredths));
    }
    emt.push(']');
    Some(emt)
}

/// Formats the engine evaluation of a move as a `[%eval centipawns,depth]` command, as
/// `ChessBase` writes it, a mate in `n` plies as `32767 - n`.
///
/// Returns `None` if the data is not valid.
pub fn cb_engine_evaluation(data: &[u8]) -> Option<String> {
    let data: &[u8; 6] = data.try_into().ok()?;
    let value = i32::from(i16::from_le_bytes([data[0], data[1]]));
    let kind = i16::from_le_bytes([data[2], data[3]]);
    let depth = i16::from_le_bytes([data[4], data[5]]);
    let score = match kind {
        1 if value > 0 => i32::from(i16::MAX) - value,
        1 => -i32::from(i16::MAX) - value,
        _ => value,
    };
    Some(format!("[%eval {},{}]", score, depth))
}

/// Formats the medals of a move as a `[%mdl bits]` command, `None` if the data is not valid.
pub fn cb_medal(data: &[u8], classic: bool) -> Option<String> {
    let data: [u8; 4] = data.try_into().ok()?;
    let bits = if classic {
        u32::from_be_bytes(data)
    } else {
        u32::from_le_bytes(data)
    };
    Some(format!("[%mdl {}]", bits))
}

/// Formats a clock annotation as `h:mm:ss`, `None` if the data is not valid.
pub fn cb_clock(data: &[u8], classic: bool) -> Option<String> {
    let data: [u8; 4] = data.try_into().ok()?;
    let centiseconds = if classic {
        u32::from_be_bytes(data)
    } else {
        u32::from_le_bytes(data)
    };
    let seconds = centiseconds / 100;
    Some(format!(
        "{}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    ))
}

/// Formats the win, draw and loss statistics of a move, stored as JSON such as
/// `{ "d": 991, "l": 4, "w": 5 }`, as a `[%wdl win,draw,loss]` command.
///
/// Returns `None` if the data is not valid.
pub fn cb_statistics(data: &[u8]) -> Option<String> {
    #[derive(Deserialize)]
    struct Statistics {
        w: u32,
        d: u32,
        l: u32,
    }
    let Statistics { w, d, l } = serde_json::from_slice(data).ok()?;
    Some(format!("[%wdl {},{},{}]", w, d, l))
}

/// A stage of a time control annotation.
struct CbTimeStage {
    /// Initial time in centiseconds.
    initial: i32,
    /// Increment in centiseconds.
    increment: i32,
    /// Number of moves of the stage.
    moves: u16,
    /// Kind of the stage: 1 for a number of moves, 5 for an unused stage.
    kind: u8,
}

impl CbTimeStage {
    /// Parses a stage of a time control annotation.
    fn parse(data: &[u8], classic: bool) -> Self {
        let i32_at = |at: usize| {
            let bytes = [data[at], data[at + 1], data[at + 2], data[at + 3]];
            if classic {
                i32::from_be_bytes(bytes)
            } else {
                i32::from_le_bytes(bytes)
            }
        };
        let moves = [data[8], data[9]];
        Self {
            initial: i32_at(0),
            increment: i32_at(4),
            moves: if classic {
                u16::from_be_bytes(moves)
            } else {
                u16::from_le_bytes(moves)
            },
            kind: data[10],
        }
    }

    /// Returns true if the stage limits the time or the moves.
    fn is_active(&self) -> bool {
        self.kind != 5
            && (self.initial > 0 || self.increment > 0 || (self.moves > 0 && self.moves != 1000))
    }
}

/// Formats a time control annotation as the value of a PGN `TimeControl` tag, e.g.
/// `40/7200:3600+30`, as `ChessBase` writes it.
///
/// Returns `None` if the data is not valid or there is no time control.
pub fn cb_time_control(data: &[u8], classic: bool) -> Option<String> {
    let stages = if classic {
        <&[u8; 33]>::try_from(data).ok()?.as_slice()
    } else {
        let data: &[u8; 38] = data.try_into().ok()?;
        if data[0] != 1 || data[34..] != [0; 4] {
            return None;
        }
        &data[1..34]
    };
    let stages: Vec<CbTimeStage> = stages
        .chunks(11)
        .map(|stage| CbTimeStage::parse(stage, classic))
        .collect();
    if stages
        .iter()
        .any(|stage| stage.initial < 0 || stage.increment < 0)
    {
        return None;
    }

    // A last stage for the rest of the game follows two stages of moves.
    let count = match stages.iter().take_while(|stage| stage.is_active()).count() {
        0 => return None,
        2 if stages[1].kind == 1 && stages[2].kind == 0 => 3,
        count => count,
    };
    let mut control = String::new();
    for (index, stage) in stages[..count].iter().enumerate() {
        if index > 0 {
            control.push(':');
        }
        if stage.kind == 1 && stage.moves > 0 && stage.moves != 1000 {
            control.push_str(&format!("{}/", stage.moves));
        }
        control.push_str(&(stage.initial / 100).to_string());
        if stage.increment >= 100 {
            control.push_str(&format!("+{}", stage.increment / 100));
        }
    }
    Some(control)
}

/// A game quoted in an annotation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CbQuotation {
    /// Last name of the white player.
    pub white_last: String,
    /// First name of the white player.
    pub white_first: String,
    /// Elo rating of the white player, zero if unknown.
    pub white_elo: u16,
    /// Last name of the black player.
    pub black_last: String,
    /// First name of the black player.
    pub black_first: String,
    /// Elo rating of the black player, zero if unknown.
    pub black_elo: u16,
    /// Event of the game.
    pub event: String,
    /// Site of the game.
    pub site: String,
    /// Date of the game, see `cb_date`.
    pub date: u32,
    /// Type of the event: bit `0x20` for blitz and bit `0x40` for rapid.
    pub kind: u8,
    /// Round, zero if unknown.
    pub round: u8,
    /// Subround, zero if unknown.
    pub subround: i8,
    /// Result: 0 if Black won, 1 for a draw, 2 if White won.
    pub result: u8,
}

impl CbQuotation {
    /// Parses the quotation of a `ChessBase` annotation, `None` if the data is not valid.
    pub fn parse(data: &[u8]) -> Option<Self> {
        let mut data = data.get(6..)?; // size, mode and unknown
        let white = cb_string(&mut data)?;
        let black = cb_string(&mut data)?;
        let white_elo = u16::from_be_bytes(take(&mut data, 2)?.try_into().ok()?);
        let black_elo = u16::from_be_bytes(take(&mut data, 2)?.try_into().ok()?);
        take(&mut data, 2)?; // ECO
        let event = cb_string(&mut data)?;
        let site = cb_string(&mut data)?;
        let date = u32::from_be_bytes(take(&mut data, 4)?.try_into().ok()?);
        let kind = take(&mut data, 2)?[1];
        take(&mut data, 2 + 4)?; // nation, unknown and rounds
        let [subround, round, result] = take(&mut data, 3)?.try_into().ok()?;
        let split = |name: String| match name.split_once(',') {
            Some((last, first)) => (last.to_string(), first.to_string()),
            None => (name, String::new()),
        };
        let (white_last, white_first) = split(white);
        let (black_last, black_first) = split(black);
        Some(Self {
            white_last,
            white_first,
            white_elo,
            black_last,
            black_first,
            black_elo,
            event,
            site,
            date,
            kind,
            round,
            subround: subround as i8,
            result,
        })
    }

    /// Formats the quotation as `ChessBase` writes it, e.g.
    /// `0-1 Alapin,S-Caro,H Berlin 1897 (3)`.
    pub fn text(&self) -> String {
        let mut text = String::new();
        match self.result {
            0 => text.push_str("0-1 "),
            1 => text.push_str("\u{bd}-\u{bd} "),
            2 => text.push_str("1-0 "),
            _ => {}
        }
        for (index, (last, first, elo)) in [
            (&self.white_last, &self.white_first, self.white_elo),
            (&self.black_last, &self.black_first, self.black_elo),
        ]
        .into_iter()
        .enumerate()
        {
            if index > 0 {
                text.push('-');
            }
            text.push_str(last.trim());
            if let Some(initial) = first.trim().chars().next() {
                text.push(',');
                text.push(initial);
            }
            if elo > 0 {
                text.push_str(&format!(" ({})", elo));
            }
        }

        let title = text.len();
        let event = self.event.as_str();
        if !event.is_empty() {
            text.push(' ');
            text.push_str(event);
        }
        let site = self.site.trim();
        if !site.is_empty() && !event.contains(self.site.as_str()) {
            text.push(' ');
            text.push_str(&self.site);
        }
        for (bit, speed) in [(0x20, "blitz"), (0x40, "rapid")] {
            if self.kind & bit != 0 && !event.to_ascii_lowercase().contains(speed) {
                text.push(' ');
                text.push_str(speed);
            }
        }
        let year = cb_date(self.date).year;
        if year > 0 && !text[title..].contains(&year.to_string()) {
            if text.len() == title {
                text.push(' ');
            }
            text.push_str(&format!(" {}", year));
        }
        match (self.round, i16::from(self.subround) as u16) {
            (0, 0) => {}
            (0, subround) => text.push_str(&format!(" [{}]", subround)),
            (round, 0) => text.push_str(&format!(" ({})", round)),
            (round, subround) => text.push_str(&format!(" ({}.{})", round, subround)),
        }
        text
    }
}

/// Takes the given number of bytes from the start of the data.
pub(crate) fn take<'a>(data: &mut &'a [u8], size: usize) -> Option<&'a [u8]> {
    let (bytes, rest) = data.split_at_checked(size)?;
    *data = rest;
    Some(bytes)
}

/// Takes a string preceded by its length and followed by a zero from the start of the data.
fn cb_string(data: &mut &[u8]) -> Option<String> {
    let size = usize::from(take(data, 1)?[0]);
    let text = take(data, size)?;
    take(data, 1)?;
    Some(cb_text(text))
}

/// Decodes a text which is either UTF-8 or Windows-1252.
pub fn cb_text(text: &[u8]) -> String {
    match std::str::from_utf8(text) {
        Ok(text) => text.to_string(),
        Err(_) => decode_cp1252(text),
    }
}

/// Returns the PGN colour letter of a `ChessBase` square or arrow colour, `None` if unknown.
pub fn cb_mark_color(color: u8) -> Option<char> {
    match color {
        2 => Some('G'),
        3 => Some('Y'),
        4 => Some('R'),
        7 => Some('B'),
        8 => Some('C'),
        9 => Some('O'),
        _ => None,
    }
}

/// Maps a `ChessBase` square index (`file * 8 + rank`) to a standard square index
/// (`rank * 8 + file`).
pub fn cb_square(sq: u8) -> u8 {
    ((sq & 7) << 3) | ((sq >> 3) & 7)
}

/// Formats a positive number as a roman numeral, e.g. `14` as `XIV`.
pub fn roman_numeral(mut number: u32) -> String {
    const NUMERALS: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut result = String::new();
    for &(value, numeral) in &NUMERALS {
        while number >= value {
            result.push_str(numeral);
            number -= value;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cb_square() {
        // CB a1 = 0, a2 = 1, b1 = 8; standard a1 = 0, a2 = 8, b1 = 1.
        assert_eq!(cb_square(0), 0);
        assert_eq!(cb_square(1), 8);
        assert_eq!(cb_square(8), 1);
        assert_eq!(cb_square(63), 63);
    }

    #[test]
    fn test_cb_eco() {
        assert_eq!(cb_eco(0), "");
        assert_eq!(cb_eco(1 << 7), "A00");
        assert_eq!(cb_eco(234 << 7), "C33");
        assert_eq!(cb_eco(500 << 7), "E99");
        assert_eq!(cb_eco(501 << 7), "");
    }

    #[test]
    fn test_cb_name() {
        assert_eq!(cb_name(b"Kasparov  \0garbage"), "Kasparov");
        assert_eq!(cb_name(b"G\xfcnther"), "G\u{fc}nther");
        assert_eq!(cb_name(b"\x80"), "\u{20ac}");
        assert_eq!(cb_name("Gro\u{df}meister".as_bytes()), "Gro\u{df}meister");
    }

    #[test]
    fn test_cb_evaluations() {
        // A position without a value, 25 centipawns and a mate in 3 plies for Black.
        let entries: [(i16, u8); 3] = [(0, 0xff), (25, 0), (-3, 1)];
        let mut classic = 3u16.to_be_bytes().to_vec();
        let mut cb2 = vec![1];
        cb2.extend(14u32.to_le_bytes());
        cb2.extend(3u16.to_le_bytes());
        for (value, flag) in entries {
            let [lo, hi] = value.to_le_bytes();
            classic.extend([flag, 9, hi, lo]);
            cb2.extend([lo, hi, 9, flag]);
        }
        let evp = Some("[%evp 1,2,25,-29997]".to_string());
        assert_eq!(cb_evaluations(&classic, true), evp);
        assert_eq!(cb_evaluations(&cb2, false), evp);
        assert_eq!(cb_evaluations(&classic[..5], true), None);
        assert_eq!(cb_evaluations(&cb2[1..], false), None);
    }

    #[test]
    fn test_cb_move_annotations() {
        let some = |text: &str| Some(text.to_string());
        assert_eq!(cb_time_spent(&[0, 32, 14, 0], true), some("[%emt 0:32:14]"));
        assert_eq!(
            cb_time_spent(&[0, 14, 32, 0], false),
            some("[%emt 0:32:14]")
        );
        assert_eq!(
            cb_time_spent(&[0, 0, 2, 96], true),
            some("[%emt 0:00:02.96]")
        );
        assert_eq!(cb_time_spent(&[0, 60, 0, 0], true), None);
        assert_eq!(
            cb_engine_evaluation(&[0xc8, 1, 0, 0, 0, 0]),
            some("[%eval 456,0]")
        );
        assert_eq!(
            cb_engine_evaluation(&[0xeb, 0xff, 0, 0, 16, 0]),
            some("[%eval -21,16]")
        );
        assert_eq!(
            cb_engine_evaluation(&[3, 0, 1, 0, 0, 0]),
            some("[%eval 32764,0]")
        );
        assert_eq!(cb_engine_evaluation(&[0; 5]), None);
        assert_eq!(cb_medal(&[0, 0, 0, 32], true), some("[%mdl 32]"));
        assert_eq!(cb_medal(&[4, 0, 0, 0], false), some("[%mdl 4]"));
        assert_eq!(cb_clock(&[0x01, 0x12, 0xa8, 0x80], true), some("50:00:00"));
        assert_eq!(cb_clock(&[0xa0, 0xbb, 0x0d, 0x00], false), some("2:30:00"));
        assert_eq!(
            cb_statistics(b"{ \"d\": 991,\r\n \"l\": 4,\r\n \"w\": 5\r\n }"),
            some("[%wdl 5,991,4]")
        );
        assert_eq!(cb_statistics(b"{ \"d\": 991 }"), None);
    }

    #[test]
    fn test_cb_time_control() {
        // 38 moves in 2.5 hours, 20 moves in an hour, then the rest of the game.
        let classic = [
            0x00, 0x0d, 0xbb, 0xa0, 0, 0, 0, 0, 0x00, 0x26, 0x01, 0x00, 0x05, 0x7e, 0x40, 0, 0, 0,
            0, 0x00, 0x14, 0x01, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let mut cb2 = vec![1];
        for stage in classic.chunks(11) {
            cb2.extend(stage[..4].iter().rev());
            cb2.extend(stage[4..8].iter().rev());
            cb2.extend([stage[9], stage[8], stage[10]]);
        }
        cb2.extend([0; 4]);
        let control = Some("38/9000:20/3600:0".to_string());
        assert_eq!(cb_time_control(&classic, true), control);
        assert_eq!(cb_time_control(&cb2, false), control);
        assert_eq!(cb_time_control(&[0; 33], true), None);
    }

    #[test]
    fn test_cb_quotation() {
        let mut quotation = CbQuotation {
            white_last: "Spassky".to_string(),
            white_first: "Boris".to_string(),
            white_elo: 2660,
            black_last: "Fischer".to_string(),
            black_first: "Robert James".to_string(),
            black_elo: 2785,
            event: "Wch28".to_string(),
            site: "Reykjavik".to_string(),
            date: 1972 << 9,
            round: 5,
            ..CbQuotation::default()
        };
        assert_eq!(
            quotation.text(),
            "0-1 Spassky,B (2660)-Fischer,R (2785) Wch28 Reykjavik 1972 (5)"
        );
        quotation.kind = 0x20;
        quotation.result = 1;
        quotation.subround = 2;
        assert_eq!(
            quotation.text(),
            "\u{bd}-\u{bd} Spassky,B (2660)-Fischer,R (2785) Wch28 Reykjavik blitz 1972 (5.2)"
        );

        let mut data = vec![0; 6];
        for name in ["Alapin,Simon", "Caro,Horatio"] {
            data.push(name.len() as u8);
            data.extend(name.as_bytes());
            data.push(0);
        }
        data.extend([0; 6]); // ratings and ECO
        for name in ["Berlin", "Berlin"] {
            data.push(name.len() as u8);
            data.extend(name.as_bytes());
            data.push(0);
        }
        data.extend((1897u32 << 9).to_be_bytes());
        data.extend([0; 8]);
        data.extend([0, 3, 0]); // subround, round and result
        let quotation = CbQuotation::parse(&data).expect("valid quotation");
        assert_eq!(quotation.text(), "0-1 Alapin,S-Caro,H Berlin 1897 (3)");
        assert_eq!(CbQuotation::parse(&data[..data.len() - 1]), None);
    }

    #[test]
    fn test_roman_numeral() {
        assert_eq!(roman_numeral(1), "I");
        assert_eq!(roman_numeral(14), "XIV");
        assert_eq!(roman_numeral(1999), "MCMXCIX");
    }
}

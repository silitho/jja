//
// jja: swiss army knife for chess file formats
// src/si5.rs: Scid version 5 database constants and utilities
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
// Based in part upon Scid's src/codec_scid5.h, src/game.cpp and src/stored.cpp which are:
//     Copyright (C) 2014-2022 Fulvio Benini
//     Copyright (C) 1999-2004 Shane Hudson
//     Licensed under the GNU General Public License, version 2.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt::{self, Display, Formatter};

use shakmaty::{
    fen::Fen, CastlingMode, CastlingSide, Chess, Color, EnPassantMode, File, Move, Position,
    PositionError, Rank, Role, Square,
};

use crate::{
    game::{Game, GameDate, GameLine, GameNode, GameResult},
    tr,
};

/// Size of an index entry (`.si5`) in bytes.
pub const SI5_INDEX_ENTRY_SIZE: usize = 56;

/// Games are stored in blocks of this size in the game file (`.sg5`), a game must be smaller.
pub const SI5_LIMIT_GAMELEN: u64 = 1 << 17;
/// Maximum offset of a game in the game file (`.sg5`).
pub const SI5_LIMIT_GAMEOFFSET: u64 = 1 << 47;
/// Maximum number of games.
pub const SI5_LIMIT_NUMGAMES: u64 = (1 << 32) - 2;

/// Name types of the name file (`.sn5`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum NameType {
    /// Player names.
    Player = 0,
    /// Event names.
    Event = 1,
    /// Site names.
    Site = 2,
    /// Round names.
    Round = 3,
}

impl NameType {
    /// All name types, in the order of their numeric values.
    pub const ALL: [NameType; 4] = [
        NameType::Player,
        NameType::Event,
        NameType::Site,
        NameType::Round,
    ];

    /// Returns the maximum number of unique names of this type.
    pub fn limit(self) -> u64 {
        match self {
            NameType::Player | NameType::Event => 1 << 28,
            NameType::Site => 1 << 32,
            NameType::Round => 1 << 31,
        }
    }
}

impl Display for NameType {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(&match self {
            NameType::Player => tr!("player"),
            NameType::Event => tr!("event"),
            NameType::Site => tr!("site"),
            NameType::Round => tr!("round"),
        })
    }
}

/// Name type of the database information entries of the name file (`.sn5`).
pub const SI5_NAME_INFO: u8 = 4;

/// Errors which may occur while encoding or storing a game in Scid format.
#[derive(Debug)]
pub enum Si5Error {
    /// The encoded game is too long.
    GameTooLong,
    /// The game can not be encoded.
    Encoding(&'static str),
    /// The game data is corrupt and can not be decoded.
    Decoding(&'static str),
    /// The limit of unique names of the given type is reached.
    NameLimit(NameType),
    /// The limit of the game file size is reached.
    OffsetLimit,
    /// The limit of the number of games is reached.
    GameLimit,
    /// An I/O error occurred.
    Io(std::io::Error),
}

impl Display for Si5Error {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Si5Error::GameTooLong => write!(f, "{}", tr!("game is too long")),
            Si5Error::Encoding(reason) => {
                write!(f, "{}", tr!("game can not be encoded: {}", reason))
            }
            Si5Error::Decoding(reason) => {
                write!(f, "{}", tr!("game can not be decoded: {}", reason))
            }
            Si5Error::NameLimit(kind) => {
                write!(f, "{}", tr!("too many unique {} names", kind))
            }
            Si5Error::OffsetLimit => write!(f, "{}", tr!("game file is too large")),
            Si5Error::GameLimit => write!(f, "{}", tr!("too many games")),
            Si5Error::Io(err) => write!(f, "{}", err),
        }
    }
}

impl std::error::Error for Si5Error {}

impl From<std::io::Error> for Si5Error {
    fn from(err: std::io::Error) -> Self {
        Si5Error::Io(err)
    }
}

/// Index entry flag: the game has its own start position.
pub const SI5_FLAG_START: u32 = 1 << 0;
/// Index entry flag: the game contains promotions.
pub const SI5_FLAG_PROMO: u32 = 1 << 1;
/// Index entry flag: the game contains under-promotions.
pub const SI5_FLAG_UPROMO: u32 = 1 << 2;

/// Returns the index entry flag mask of a Scid flag character, zero if unknown.
pub fn scid_flag(flag: char) -> u32 {
    let bit = match flag {
        'D' => 3,
        'W' => 4,
        'B' => 5,
        'M' => 6,
        'E' => 7,
        'N' => 8,
        'P' => 9,
        'T' => 10,
        'K' => 11,
        'Q' => 12,
        '!' => 13,
        '?' => 14,
        'U' => 15,
        '1'..='6' => 16 + (flag as u32 - '1' as u32),
        _ => return 0,
    };
    1 << bit
}

/// Encodes a date into the 20-bit Scid date format, years after 2047 are unknown.
pub fn scid_date(date: GameDate) -> u32 {
    let year = if date.year > 2047 {
        0
    } else {
        u32::from(date.year)
    };
    let month = if date.month > 12 {
        0
    } else {
        u32::from(date.month)
    };
    let day = if date.day > 31 {
        0
    } else {
        u32::from(date.day)
    };
    (year << 9) | (month << 5) | day
}

/// Encodes an ECO code such as `B33` or `B33a1` into the Scid ECO format, zero if invalid.
pub fn scid_eco(eco: &str) -> u16 {
    let eco = eco.as_bytes();
    let mut code: u32 = match eco.first() {
        Some(c @ b'A'..=b'E') => u32::from(c - b'A') * 13100,
        Some(c @ b'a'..=b'e') => u32::from(c - b'a') * 13100,
        _ => return 0,
    };
    for (i, weight) in [(1, 1310), (2, 131)] {
        match eco.get(i) {
            None => return (code + 1) as u16,
            Some(c @ b'0'..=b'9') => code += u32::from(c - b'0') * weight,
            Some(_) => return 0,
        }
    }
    if let Some(c @ b'a'..=b'z') = eco.get(3) {
        code += 1 + u32::from(c - b'a') * 5;
        if let Some(c @ b'1'..=b'4') = eco.get(4) {
            code += u32::from(c - b'0');
        }
    }
    (code + 1) as u16
}

/// Encodes a count of comments, variations or NAGs into four bits.
pub fn scid_count(count: u32) -> u32 {
    match count {
        0..=10 => count,
        11..=12 => 10,
        13..=17 => 11,
        18..=24 => 12,
        25..=34 => 13,
        35..=44 => 14,
        _ => 15,
    }
}

/// An index entry (`.si5`) of a Scid database.
#[derive(Clone, Debug, Default)]
pub struct IndexEntry {
    /// White player name ID.
    pub white: u32,
    /// Black player name ID.
    pub black: u32,
    /// Event name ID.
    pub event: u32,
    /// Site name ID.
    pub site: u32,
    /// Round name ID.
    pub round: u32,
    /// Encoded comment count, see `scid_count`.
    pub comments: u32,
    /// Encoded variation count, see `scid_count`.
    pub variations: u32,
    /// Encoded NAG count, see `scid_count`.
    pub nags: u32,
    /// True if the game is a Chess960 game.
    pub chess960: bool,
    /// Elo rating of the white player.
    pub white_elo: u32,
    /// Elo rating of the black player.
    pub black_elo: u32,
    /// Date of the game, see `scid_date`.
    pub date: u32,
    /// Date of the event, see `scid_date`.
    pub event_date: u32,
    /// Number of half moves of the main line.
    pub half_moves: u32,
    /// Flags of the game.
    pub flags: u32,
    /// Size of the game data.
    pub length: u32,
    /// Offset of the game data in the game file.
    pub offset: u64,
    /// Stored line code of the main line.
    pub stored_line: u8,
    /// Material signature of the final position of the main line.
    pub final_material: u32,
    /// Rating type of the white player.
    pub white_rating_type: u32,
    /// Rating type of the black player.
    pub black_rating_type: u32,
    /// Result of the game: 0 none, 1 white wins, 2 black wins, 3 draw.
    pub result: u32,
    /// ECO code, see `scid_eco`.
    pub eco: u16,
    /// Number of home pawn moves stored in `home_pawns`.
    pub home_pawn_count: u8,
    /// Home pawn data, the indexes of the home pawns in the order they moved.
    pub home_pawns: [u8; 8],
}

impl IndexEntry {
    /// Encodes the index entry into its 56 byte on-disk representation.
    pub fn encode(&self) -> [u8; SI5_INDEX_ENTRY_SIZE] {
        fn pack(a: u32, a_bits: u32, b: u32) -> u32 {
            debug_assert!(u64::from(a) < (1u64 << a_bits));
            debug_assert!(u64::from(b) < (1u64 << (32 - a_bits)));
            (a << (32 - a_bits)) | b
        }

        let result = (self.white_rating_type << 5) | (self.black_rating_type << 2) | self.result;
        let words = [
            pack(self.comments, 4, self.white),
            pack(self.variations, 4, self.black),
            pack(self.nags, 4, self.event),
            self.site,
            pack(u32::from(self.chess960), 1, self.round),
            pack(self.white_elo, 12, self.date),
            pack(self.black_elo, 12, self.event_date),
            pack(self.half_moves, 10, self.flags),
            pack(self.length, 17, (self.offset >> 32) as u32),
            self.offset as u32,
            pack(u32::from(self.stored_line), 8, self.final_material),
            pack(
                (u32::from(self.home_pawn_count) << 8) | result,
                16,
                u32::from(self.eco),
            ),
        ];

        let mut buf = [0u8; SI5_INDEX_ENTRY_SIZE];
        for (i, word) in words.iter().enumerate() {
            buf[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        buf[48..56].copy_from_slice(&self.home_pawns);
        buf
    }
}

/// A game encoded in Scid format, ready to be stored in a database.
#[derive(Clone, Debug)]
pub struct EncodedGame {
    /// The index entry, the name IDs, the offset and the length are filled when storing.
    pub entry: IndexEntry,
    /// Names of the game: white, black, event, site and round.
    pub names: [String; 5],
    /// The game data.
    pub data: Vec<u8>,
}

/// Tags which are encoded with a single byte, starting with the value 241.
const COMMON_TAGS: [&str; 10] = [
    "WhiteCountry",
    "BlackCountry",
    "Annotator",
    "PlyCount",
    "EventDate",
    "Opening",
    "Variation",
    "Setup",
    "Source",
    "SetUp",
];

/// Tags which are stored in the index entry or the name file.
const INDEX_TAGS: [&str; 11] = [
    "Event",
    "Site",
    "Date",
    "Round",
    "White",
    "Black",
    "Result",
    "WhiteElo",
    "BlackElo",
    "ECO",
    "EventDate",
];

/// Maximum length of a tag name.
const MAX_TAG_LEN: usize = 240;
/// Maximum number of NAGs of a move.
const MAX_NAGS: usize = 8;

/// Move encoding tokens with special meanings.
const ENCODE_NAG: u8 = 11;
const ENCODE_COMMENT: u8 = 12;
const ENCODE_START_MARKER: u8 = 13;
const ENCODE_END_MARKER: u8 = 14;
const ENCODE_END_GAME: u8 = 15;

/// Removes NUL characters and truncates a string to at most `max` bytes on a char boundary.
fn clean(s: &str, max: usize) -> String {
    let mut s: String = s.chars().filter(|&c| c != '\0').collect();
    if s.len() > max {
        let mut end = max;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        s.truncate(end);
    }
    s
}

/// The piece lists Scid uses to encode moves.
///
/// Scid encodes a move with the index of the moving piece in the piece list of its side. The
/// king always has index zero; a captured piece is replaced with the last piece of the list.
#[derive(Clone)]
struct PieceList {
    list: [[u8; 16]; 2],
    list_pos: [u8; 64],
    count: [u8; 2],
}

impl PieceList {
    /// Piece lists of the standard starting position, see `Position::getStdStart`.
    fn standard() -> Self {
        let mut pl = Self {
            list: [[0; 16]; 2],
            list_pos: [0; 64],
            count: [16, 16],
        };
        const ORDER: [u8; 8] = [4, 0, 1, 2, 3, 5, 6, 7]; // e, a, b, c, d, f, g, h
        for (index, &file) in ORDER.iter().enumerate() {
            for (side, rank) in [(0, 0u8), (1, 56)] {
                pl.list[side][index] = rank + file;
                pl.list_pos[usize::from(rank + file)] = index as u8;
            }
        }
        for file in 0..8u8 {
            for (side, rank) in [(0, 8u8), (1, 48)] {
                pl.list[side][usize::from(8 + file)] = rank + file;
                pl.list_pos[usize::from(rank + file)] = 8 + file;
            }
        }
        pl
    }

    /// Piece lists of a position set up from a FEN, see `Position::ReadFromFEN`.
    fn from_position<P: Position>(pos: &P) -> Result<Self, Si5Error> {
        let mut pl = Self {
            list: [[0; 16]; 2],
            list_pos: [0; 64],
            count: [0, 0],
        };
        for rank in (0..8u8).rev() {
            for file in 0..8u8 {
                let sq = rank * 8 + file;
                let piece = match pos.board().piece_at(Square::new(u32::from(sq))) {
                    Some(piece) => piece,
                    None => continue,
                };
                let side = usize::from(piece.color.is_black());
                let count = pl.count[side];
                if count > 15 {
                    return Err(Si5Error::Encoding("too many pieces"));
                }
                if piece.role == Role::King {
                    if count > 0 {
                        let old = pl.list[side][0];
                        pl.list[side][usize::from(count)] = old;
                        pl.list_pos[usize::from(old)] = count;
                    }
                    pl.list[side][0] = sq;
                    pl.list_pos[usize::from(sq)] = 0;
                } else {
                    pl.list[side][usize::from(count)] = sq;
                    pl.list_pos[usize::from(sq)] = count;
                }
                pl.count[side] += 1;
            }
        }
        Ok(pl)
    }

    /// Updates the piece lists for a move, see `Position::DoSimpleMove`.
    fn play(&mut self, turn: Color, m: &Move) {
        let side = usize::from(turn.is_black());
        let enemy = 1 - side;
        let set = |pl: &mut Self, index: u8, sq: u8| {
            pl.list[side][usize::from(index)] = sq;
            pl.list_pos[usize::from(sq)] = index;
        };
        match *m {
            Move::Castle { king, rook } => {
                let (king, rook) = (king as u8, rook as u8);
                let rank = king & !7;
                let (king_to, rook_to) = if rook > king {
                    (rank | 6, rank | 5)
                } else {
                    (rank | 2, rank | 3)
                };
                let rook_index = self.list_pos[usize::from(rook)];
                set(self, 0, king_to);
                set(self, rook_index, rook_to);
            }
            _ => {
                let from = m.from().expect("no drops in standard chess") as u8;
                let to = m.to() as u8;
                let captured = match *m {
                    Move::EnPassant { .. } => Some((from & !7) | (to & 7)),
                    _ if m.is_capture() => Some(to),
                    _ => None,
                };
                if let Some(sq) = captured {
                    let captured_index = self.list_pos[usize::from(sq)];
                    self.count[enemy] -= 1;
                    let last = self.list[enemy][usize::from(self.count[enemy])];
                    self.list_pos[usize::from(last)] = captured_index;
                    self.list[enemy][usize::from(captured_index)] = last;
                }
                let index = self.list_pos[usize::from(from)];
                set(self, index, to);
            }
        }
    }
}

/// Encodes a move into one or two bytes, see `encodeMove` in Scid.
///
/// The upper four bits are the index of the moving piece in the piece list, the lower four
/// bits encode the target square depending on the kind of the piece.
fn encode_move(pl: &PieceList, m: Option<&Move>, dest: &mut Vec<u8>) {
    let rank = |sq: u8| sq >> 3;
    let file = |sq: u8| sq & 7;
    let king_value = |diff: i32| -> u8 {
        const VALUES: [u8; 19] = [1, 2, 3, 0, 0, 0, 0, 9, 4, 0, 5, 10, 0, 0, 0, 0, 6, 7, 8];
        VALUES[(diff + 9) as usize]
    };

    let (from, value, extra) = match m {
        // Null moves are encoded as a king move to its own square.
        None => (None, 0, None),
        Some(&Move::Castle { king, rook }) => {
            let diff = if rook > king { 2 } else { -2 };
            (Some(king as u8), king_value(diff), None)
        }
        Some(&Move::EnPassant { from, to }) => {
            let (from, to) = (from as u8, to as u8);
            (Some(from), pawn_value(from, to, None), None)
        }
        Some(&Move::Normal {
            role,
            from,
            to,
            promotion,
            ..
        }) => {
            let (from, to) = (from as u8, to as u8);
            match role {
                Role::King => (
                    Some(from),
                    king_value(i32::from(to) - i32::from(from)),
                    None,
                ),
                Role::Queen if rank(from) == rank(to) => (Some(from), file(to), None),
                Role::Queen if file(from) == file(to) => (Some(from), 8 + rank(to), None),
                // Diagonal queen moves are stored as a rook move to the origin square,
                // followed by the target square plus 64.
                Role::Queen => (Some(from), file(from), Some(to + 64)),
                Role::Rook if rank(from) == rank(to) => (Some(from), file(to), None),
                Role::Rook => (Some(from), 8 + rank(to), None),
                Role::Bishop => {
                    let rank_diff = i32::from(rank(to)) - i32::from(rank(from));
                    let file_diff = i32::from(file(to)) - i32::from(file(from));
                    if rank_diff * file_diff < 0 {
                        (Some(from), file(to) + 8, None)
                    } else {
                        (Some(from), file(to), None)
                    }
                }
                Role::Knight => {
                    const VALUES: [u8; 35] = [
                        1, 0, 2, 0, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0,
                        0, 0, 6, 0, 0, 0, 0, 7, 0, 8,
                    ];
                    let diff = i32::from(to) - i32::from(from);
                    (Some(from), VALUES[(diff + 17) as usize], None)
                }
                Role::Pawn => (Some(from), pawn_value(from, to, promotion), None),
            }
        }
        Some(Move::Put { .. }) => unreachable!("no drops in standard chess"),
    };

    // The king always has index zero.
    let index = from.map_or(0, |sq| pl.list_pos[usize::from(sq)]);
    dest.push(value | (index << 4));
    if let Some(extra) = extra {
        dest.push(extra);
    }
}

fn pawn_value(from: u8, to: u8, promotion: Option<Role>) -> u8 {
    let diff = (i32::from(to) - i32::from(from)).abs();
    if diff == 16 {
        return 15;
    }
    let value = match diff {
        7 => 0,
        8 => 1,
        _ => 2,
    };
    value
        + match promotion {
            Some(Role::Queen) => 3,
            Some(Role::Rook) => 6,
            Some(Role::Bishop) => 9,
            Some(Role::Knight) => 12,
            _ => 0,
        }
}

/// Returns the home pawn signature of a position, see `Position::GetHPSig`.
fn home_pawn_signature<P: Position>(pos: &P) -> u32 {
    let board = pos.board();
    let white = board.pawns() & board.white();
    let black = board.pawns() & board.black();
    let mut sig = 0;
    for file in 0..8u32 {
        if white.contains(Square::new(8 + file)) {
            sig |= 0x8000 >> file;
        }
        if black.contains(Square::new(48 + file)) {
            sig |= 0x80 >> file;
        }
    }
    sig
}

/// Returns true if the castling rights of a position need Chess960 castling, see
/// `Position::setCastling` in Scid: the king is not on the e-file or the rook is not in the
/// corner.
fn is_chess960(pos: &Chess) -> bool {
    pos.castles().castling_rights().into_iter().any(|rook| {
        let rank = rook.rank();
        let king = Square::from_coords(File::E, rank);
        pos.board().king_of(Color::from_white(rank == Rank::First)) != Some(king)
            || !(rook.file() == File::A || rook.file() == File::H)
    })
}

/// Returns the material signature of a position, see `matsig_Make`.
fn material_signature<P: Position>(pos: &P) -> u32 {
    let board = pos.board();
    let count = |color: Color, role: Role, max: u32| -> u32 {
        (board.by_color(color) & board.by_role(role))
            .count()
            .min(max as usize) as u32
    };
    (count(Color::White, Role::Queen, 3) << 22)
        | (count(Color::White, Role::Rook, 3) << 20)
        | (count(Color::White, Role::Bishop, 3) << 18)
        | (count(Color::White, Role::Knight, 3) << 16)
        | (count(Color::White, Role::Pawn, 15) << 12)
        | (count(Color::Black, Role::Queen, 3) << 10)
        | (count(Color::Black, Role::Rook, 3) << 8)
        | (count(Color::Black, Role::Bishop, 3) << 6)
        | (count(Color::Black, Role::Knight, 3) << 4)
        | count(Color::Black, Role::Pawn, 15)
}

/// Returns the code of the longest stored line the given main line starts with, see
/// `StoredLine::classify`.
fn stored_line_code(moves: &[Option<Move>]) -> u8 {
    let mut code = 0;
    let mut longest = 0;
    for line in 1..STORED_LINE_OFFSETS.len() - 1 {
        let begin = usize::from(STORED_LINE_OFFSETS[line]);
        let end = usize::from(STORED_LINE_OFFSETS[line + 1]);
        let length = end - begin;
        if length <= longest || length > moves.len() {
            continue;
        }
        let matches = STORED_LINE_MOVES[begin..end]
            .iter()
            .zip(moves.iter())
            .all(|(&stored, m)| {
                let to = stored & 63;
                let from = (stored >> 6) & 63;
                let castle = stored & (1 << 12) != 0;
                match m {
                    Some(Move::Castle { king, rook }) => {
                        castle && ((to > from) == ((*rook as u16) > (*king as u16)))
                    }
                    Some(m) => {
                        !castle && m.from().map(|sq| sq as u16) == Some(from) && m.to() as u16 == to
                    }
                    None => false,
                }
            });
        if matches {
            code = line as u8;
            longest = length;
        }
    }
    code
}

/// Counters of the encoded move list.
#[derive(Default)]
struct Counters {
    comments: u32,
    variations: u32,
    nags: u32,
}

/// Adds a comment marker to the move list and the comment to the comment list.
fn push_comment(text: &str, moves: &mut Vec<u8>, comments: &mut Vec<u8>, counters: &mut Counters) {
    let text = clean(text, usize::MAX);
    if !text.is_empty() {
        moves.push(ENCODE_COMMENT);
        comments.extend_from_slice(text.as_bytes());
        comments.push(0);
        counters.comments += 1;
    }
}

/// Encodes a line of moves together with its variations in PGN order, see `encodeMovelist`.
fn encode_line(
    line: &GameLine,
    mut pos: Chess,
    mut pl: PieceList,
    moves: &mut Vec<u8>,
    comments: &mut Vec<u8>,
    counters: &mut Counters,
) -> Result<(), Si5Error> {
    push_comment(&line.comment, moves, comments, counters);
    for node in &line.nodes {
        let turn = pos.turn();
        encode_move(&pl, node.mov.as_ref(), moves);

        let mut nags = 0;
        for &nag in &node.nags {
            if nag != 0 && nags < MAX_NAGS {
                moves.push(ENCODE_NAG);
                moves.push(nag);
                nags += 1;
            }
        }
        counters.nags += nags as u32;
        push_comment(&node.comment, moves, comments, counters);

        for variation in &node.variations {
            // A variation with a comment only, e.g. the moves of a broken variation, is
            // kept.
            if variation.nodes.is_empty() && variation.comment.trim().is_empty() {
                continue;
            }
            counters.variations += 1;
            moves.push(ENCODE_START_MARKER);
            encode_line(
                variation,
                pos.clone(),
                pl.clone(),
                moves,
                comments,
                counters,
            )?;
            moves.push(ENCODE_END_MARKER);
        }

        match &node.mov {
            Some(m) => {
                pl.play(turn, m);
                pos.play_unchecked(*m);
            }
            None => {
                pos = pos
                    .swap_turn()
                    .map_err(|_| Si5Error::Encoding("null move in check"))?;
            }
        }
    }
    Ok(())
}

/// Encodes a game into Scid format, see `Game::Encode` in Scid.
pub fn encode_game(game: &Game) -> Result<EncodedGame, Si5Error> {
    let mut entry = IndexEntry {
        white_elo: u32::from(game.white_elo.min(4000)),
        black_elo: u32::from(game.black_elo.min(4000)),
        date: scid_date(game.date),
        event_date: scid_date(game.event_date),
        result: match game.result {
            GameResult::Unknown => 0,
            GameResult::WhiteWins => 1,
            GameResult::BlackWins => 2,
            GameResult::Draw => 3,
        },
        eco: scid_eco(&game.eco),
        flags: game.flags.chars().map(scid_flag).fold(0, |acc, f| acc | f),
        ..IndexEntry::default()
    };

    let start = game.setup.clone().unwrap_or_default();
    let pl = match game.setup {
        Some(ref pos) => {
            entry.flags |= SI5_FLAG_START;
            entry.chess960 = pos.castles().mode() == CastlingMode::Chess960 || is_chess960(pos);
            PieceList::from_position(pos)?
        }
        None => PieceList::standard(),
    };

    // Main line information: promotions, home pawns, material and stored line.
    let mut pos = start.clone();
    let mut promotion = false;
    let mut under_promotion = false;
    let mut half_moves = 0u32;
    let mut home_pawns = 0xffffu32;
    let mut main_line = Vec::with_capacity(game.line.nodes.len());
    for node in &game.line.nodes {
        half_moves += 1;
        match &node.mov {
            Some(m) => {
                if let Some(role) = m.promotion() {
                    promotion = true;
                    if role != Role::Queen {
                        under_promotion = true;
                    }
                }
                pos.play_unchecked(*m);
            }
            None => {
                pos = pos
                    .swap_turn()
                    .map_err(|_| Si5Error::Encoding("null move in check"))?;
            }
        }
        if game.setup.is_none() {
            let signature = home_pawn_signature(&pos);
            let changed = home_pawns.wrapping_sub(signature);
            if changed != 0 {
                home_pawns = signature;
                let index = (31 - changed.leading_zeros()) as u8;
                if index <= 15 && entry.home_pawn_count < 16 {
                    let count = entry.home_pawn_count;
                    entry.home_pawns[usize::from(count / 2)] |=
                        if count % 2 == 0 { index << 4 } else { index };
                    entry.home_pawn_count += 1;
                }
            }
        }
        main_line.push(node.mov.clone());
    }
    if promotion {
        entry.flags |= SI5_FLAG_PROMO;
    }
    if under_promotion {
        entry.flags |= SI5_FLAG_UPROMO;
    }
    entry.half_moves = half_moves.min(1023);
    entry.final_material = material_signature(&pos);
    if game.setup.is_none() {
        entry.stored_line = stored_line_code(&main_line);
    }

    // Extra tags, i.e. tags not stored in the index entry or the name file.
    let mut data = Vec::with_capacity(256);
    for (name, value) in &game.tags {
        let name = clean(name, MAX_TAG_LEN);
        if name.is_empty() || INDEX_TAGS.contains(&name.as_str()) {
            continue;
        }
        if let Some(i) = COMMON_TAGS.iter().position(|&tag| tag == name) {
            data.push((MAX_TAG_LEN + 1 + i) as u8);
        } else {
            data.push(name.len() as u8);
            data.extend_from_slice(name.as_bytes());
        }
        let value = clean(value, 255);
        data.push(value.len() as u8);
        data.extend_from_slice(value.as_bytes());
    }
    data.push(0);

    // Start board flags and the optional FEN of the start position.
    data.push(
        u8::from(game.setup.is_some())
            | (u8::from(promotion) << 1)
            | (u8::from(under_promotion) << 2),
    );
    if let Some(ref setup) = game.setup {
        let fen = Fen::from_position(setup, EnPassantMode::Legal).to_string();
        data.extend_from_slice(fen.as_bytes());
        data.push(0);
    }

    // The move list followed by the comments.
    let mut comments = Vec::new();
    let mut counters = Counters::default();
    encode_line(
        &game.line,
        start,
        pl,
        &mut data,
        &mut comments,
        &mut counters,
    )?;
    data.push(ENCODE_END_GAME);
    data.extend_from_slice(&comments);

    if data.len() as u64 >= SI5_LIMIT_GAMELEN {
        return Err(Si5Error::GameTooLong);
    }

    entry.comments = scid_count(counters.comments);
    entry.variations = scid_count(counters.variations);
    entry.nags = scid_count(counters.nags);

    Ok(EncodedGame {
        entry,
        names: [
            clean(&game.white, usize::MAX),
            clean(&game.black, usize::MAX),
            clean(&game.event, usize::MAX),
            clean(&game.site, usize::MAX),
            clean(&game.round, usize::MAX),
        ],
        data,
    })
}

/// Names of the rating types of the index entry, see `ratingTypeNames` in Scid.
const RATING_TYPES: [&str; 7] = ["Elo", "Rating", "Rapid", "ICCF", "USCF", "DWZ", "ECF"];

/// Flag characters of the index entry flags starting with bit 3, see `scid_flag`.
const FLAG_CHARS: [char; 19] = [
    'D', 'W', 'B', 'M', 'E', 'N', 'P', 'T', 'K', 'Q', '!', '?', 'U', '1', '2', '3', '4', '5', '6',
];

/// Decodes a 20-bit Scid date, see `scid_date`.
pub fn decode_scid_date(date: u32) -> GameDate {
    GameDate {
        year: ((date >> 9) & 0x7ff) as u16,
        month: ((date >> 5) & 15) as u8,
        day: (date & 31) as u8,
    }
}

/// Decodes a Scid ECO code into its extended string form, e.g. `B33` or `B33a1`, see
/// `scid_eco`. Returns an empty string for zero.
pub fn decode_scid_eco(eco: u16) -> String {
    if eco == 0 {
        return String::new();
    }
    let code = u32::from(eco) - 1;
    let letter = code / 13100;
    if letter > 4 {
        return String::new();
    }
    let rest = code % 13100;
    let mut s = String::with_capacity(5);
    s.push(char::from(b'A' + letter as u8));
    s.push(char::from(b'0' + (rest / 1310) as u8));
    s.push(char::from(b'0' + (rest % 1310 / 131) as u8));
    let ext = rest % 131;
    if ext > 0 {
        let ext = ext - 1;
        s.push(char::from(b'a' + (ext / 5) as u8));
        if ext % 5 > 0 {
            s.push(char::from(b'0' + (ext % 5) as u8));
        }
    }
    s
}

impl IndexEntry {
    /// Decodes an index entry from its 56 byte on-disk representation, see
    /// `CodecSCID5::decode_IndexEntry` in Scid.
    pub fn decode(buf: &[u8]) -> Self {
        let word = |i: usize| {
            u32::from_le_bytes([buf[i * 4], buf[i * 4 + 1], buf[i * 4 + 2], buf[i * 4 + 3]])
        };
        let unpack = |val: u32, bits: u32| (val >> (32 - bits), (val << bits) >> bits);

        let (comments, white) = unpack(word(0), 4);
        let (variations, black) = unpack(word(1), 4);
        let (nags, event) = unpack(word(2), 4);
        let (chess960, round) = unpack(word(4), 1);
        let (white_elo, date) = unpack(word(5), 12);
        let (black_elo, event_date) = unpack(word(6), 12);
        let (half_moves, flags) = unpack(word(7), 10);
        let (length, offset_high) = unpack(word(8), 17);
        let (stored_line, final_material) = unpack(word(10), 8);
        let (misc, eco) = unpack(word(11), 16);
        let mut home_pawns = [0u8; 8];
        home_pawns.copy_from_slice(&buf[48..56]);

        Self {
            white,
            black,
            event,
            site: word(3),
            round,
            comments,
            variations,
            nags,
            chess960: chess960 != 0,
            white_elo,
            black_elo,
            date,
            event_date,
            half_moves,
            flags,
            length,
            offset: (u64::from(offset_high) << 32) | u64::from(word(9)),
            stored_line: stored_line as u8,
            final_material,
            white_rating_type: (misc >> 5) & 7,
            black_rating_type: (misc >> 2) & 7,
            result: misc & 3,
            eco: eco as u16,
            home_pawn_count: (misc >> 8) as u8,
            home_pawns,
        }
    }
}

/// A move decoded from its Scid encoding, see `ByteBuffer::decodeMove` in Scid.
enum DecodedMove {
    /// A null move.
    Null,
    /// A castling move.
    Castle(CastlingSide),
    /// A move to the given square, optionally promoting.
    To(u8, Option<Role>),
}

/// Decodes a move from a byte, reading the second byte of diagonal queen moves from `data`.
fn decode_move(pos: &Chess, pl: &PieceList, value: u8, data: &mut &[u8]) -> Result<Move, Si5Error> {
    let turn = pos.turn();
    let side = usize::from(turn.is_black());
    let index = usize::from(value >> 4);
    if index >= usize::from(pl.count[side]) {
        return Err(Si5Error::Decoding("bad piece index"));
    }
    let from = pl.list[side][index];
    let from_sq = Square::new(u32::from(from));
    let role = match pos.board().piece_at(from_sq) {
        Some(piece) if piece.color == turn => piece.role,
        _ => return Err(Si5Error::Decoding("bad piece list")),
    };
    let code = value & 15;
    let (rank, file) = (i32::from(from >> 3), i32::from(from & 7));
    let target = |to: i32| -> Result<u8, Si5Error> {
        if (0..64).contains(&to) {
            Ok(to as u8)
        } else {
            Err(Si5Error::Decoding("bad target square"))
        }
    };

    let decoded = match role {
        Role::Pawn => {
            const DIFF: [i32; 16] = [7, 8, 9, 7, 8, 9, 7, 8, 9, 7, 8, 9, 7, 8, 9, 16];
            const PROMOTION: [Option<Role>; 16] = [
                None,
                None,
                None,
                Some(Role::Queen),
                Some(Role::Queen),
                Some(Role::Queen),
                Some(Role::Rook),
                Some(Role::Rook),
                Some(Role::Rook),
                Some(Role::Bishop),
                Some(Role::Bishop),
                Some(Role::Bishop),
                Some(Role::Knight),
                Some(Role::Knight),
                Some(Role::Knight),
                None,
            ];
            let diff = DIFF[usize::from(code)];
            let to = if turn.is_white() {
                i32::from(from) + diff
            } else {
                i32::from(from) - diff
            };
            DecodedMove::To(target(to)?, PROMOTION[usize::from(code)])
        }
        Role::Bishop => {
            let file_diff = i32::from(code & 7) - file;
            let to = if code >= 8 {
                i32::from(from) - 7 * file_diff
            } else {
                i32::from(from) + 9 * file_diff
            };
            DecodedMove::To(target(to)?, None)
        }
        Role::Knight => {
            const DIFF: [i32; 16] = [0, -17, -15, -10, -6, 6, 10, 15, 17, 0, 0, 0, 0, 0, 0, 0];
            DecodedMove::To(target(i32::from(from) + DIFF[usize::from(code)])?, None)
        }
        Role::Queen if i32::from(code) == file => {
            // Diagonal queen moves are stored using two bytes.
            let (&second, rest) = data
                .split_first()
                .ok_or(Si5Error::Decoding("missing queen move"))?;
            *data = rest;
            DecodedMove::To(target(i32::from(second) - 64)?, None)
        }
        Role::Queen | Role::Rook => {
            let to = if code >= 8 {
                (i32::from(code) - 8) * 8 + file
            } else {
                rank * 8 + i32::from(code)
            };
            DecodedMove::To(target(to)?, None)
        }
        Role::King => match code {
            0 => DecodedMove::Null,
            1..=8 => {
                const DIFF: [i32; 9] = [0, -9, -8, -7, -1, 1, 7, 8, 9];
                DecodedMove::To(target(i32::from(from) + DIFF[usize::from(code)])?, None)
            }
            9 => DecodedMove::Castle(CastlingSide::QueenSide),
            10 => DecodedMove::Castle(CastlingSide::KingSide),
            _ => return Err(Si5Error::Decoding("bad king move")),
        },
    };

    let m = match decoded {
        DecodedMove::Null => return Err(Si5Error::Decoding("null move")),
        DecodedMove::Castle(side) => {
            let rook = pos
                .castles()
                .rook(turn, side)
                .ok_or(Si5Error::Decoding("illegal castling"))?;
            Move::Castle {
                king: from_sq,
                rook,
            }
        }
        DecodedMove::To(to, promotion) => {
            let to = Square::new(u32::from(to));
            if role == Role::Pawn
                && to.file() != from_sq.file()
                && pos.board().piece_at(to).is_none()
            {
                Move::EnPassant { from: from_sq, to }
            } else {
                Move::Normal {
                    role,
                    from: from_sq,
                    capture: pos.board().role_at(to),
                    to,
                    promotion,
                }
            }
        }
    };
    if !pos.is_legal(m) {
        return Err(Si5Error::Decoding("illegal move"));
    }
    Ok(m)
}

/// A line being decoded together with the position at its end.
struct DecodeFrame {
    line: GameLine,
    pos: Chess,
    pl: PieceList,
    /// The position and piece lists before the last move of the line.
    prev: Option<(Chess, PieceList)>,
    /// Comment slot of the last move, or of the start of the line.
    slot: usize,
}

/// Collects the comment slots of a line in PGN order, see `nextMoveInPGN` in Scid.
fn comment_slots<'a>(line: &'a mut GameLine, slots: &mut Vec<&'a mut String>) {
    let GameLine { comment, nodes } = line;
    slots.push(comment);
    for node in nodes {
        let GameNode {
            comment,
            variations,
            ..
        } = node;
        slots.push(comment);
        for variation in variations {
            comment_slots(variation, slots);
        }
    }
}

/// Reads a NUL terminated string, returns `None` at the end of the data.
fn terminated_string<'a>(data: &mut &'a [u8]) -> Option<&'a [u8]> {
    let end = data.iter().position(|&b| b == 0)?;
    let s = &data[..end];
    *data = &data[end + 1..];
    Some(s)
}

/// Decodes a game stored in Scid format, see `Game::Decode` in Scid.
///
/// Errors do not fail decoding, they are stored in `Game::errors`: a game whose moves can
/// not be decoded completely is kept up to the error, and a game whose data is corrupt is
/// kept with the information of its index entry. The error is noted in a comment.
///
/// # Arguments
///
/// * `entry` - The index entry of the game.
/// * `names` - The white, black, event, site and round names of the game.
/// * `data` - The game data.
pub fn decode_game(entry: &IndexEntry, names: [&str; 5], data: &[u8]) -> Game {
    let mut game = decode_header(entry, names);
    if let Err(err) = decode_data(entry, &mut game, data) {
        game.moves_error(err.to_string());
    }
    game
}

/// Decodes the information of a game stored in the index entry and the name file.
///
/// # Arguments
///
/// * `entry` - The index entry of the game.
/// * `names` - The white, black, event, site and round names of the game.
pub fn decode_header(entry: &IndexEntry, names: [&str; 5]) -> Game {
    let name = |s: &str| {
        if s.is_empty() {
            "?".to_string()
        } else {
            s.to_string()
        }
    };
    let mut game = Game {
        white: name(names[0]),
        black: name(names[1]),
        event: name(names[2]),
        site: name(names[3]),
        round: name(names[4]),
        date: decode_scid_date(entry.date),
        event_date: decode_scid_date(entry.event_date),
        result: match entry.result {
            1 => GameResult::WhiteWins,
            2 => GameResult::BlackWins,
            3 => GameResult::Draw,
            _ => GameResult::Unknown,
        },
        eco: decode_scid_eco(entry.eco),
        flags: FLAG_CHARS
            .iter()
            .enumerate()
            .filter(|(i, _)| entry.flags & (1 << (i + 3)) != 0)
            .map(|(_, &c)| c)
            .collect(),
        ..Game::default()
    };
    for (tag, elo, kind) in [
        ("White", entry.white_elo, entry.white_rating_type),
        ("Black", entry.black_elo, entry.black_rating_type),
    ] {
        if elo == 0 {
            continue;
        }
        match kind {
            0 => {
                if tag == "White" {
                    game.white_elo = elo as u16;
                } else {
                    game.black_elo = elo as u16;
                }
            }
            _ => {
                let kind = RATING_TYPES.get(kind as usize).unwrap_or(&"Rating");
                game.tags
                    .push((format!("{}{}", tag, kind), elo.to_string()));
            }
        }
    }

    game
}

/// Decodes the game data: the extra tags, the start position, the moves and the comments.
fn decode_data(entry: &IndexEntry, game: &mut Game, data: &[u8]) -> Result<(), Si5Error> {
    // Extra tags.
    let mut data = data;
    loop {
        let (&tag_len, rest) = data.split_first().ok_or(Si5Error::Decoding("bad tags"))?;
        data = rest;
        if tag_len == 0 {
            break;
        }
        let tag: String = if usize::from(tag_len) > MAX_TAG_LEN {
            match COMMON_TAGS.get(usize::from(tag_len) - MAX_TAG_LEN - 1) {
                Some(tag) => tag.to_string(),
                None => String::new(),
            }
        } else {
            let tag = data
                .get(..usize::from(tag_len))
                .ok_or(Si5Error::Decoding("bad tags"))?;
            data = &data[usize::from(tag_len)..];
            String::from_utf8_lossy(tag).into_owned()
        };
        // 255 was a special 3 bytes encoding of EventDate used in Scid 2.
        let value_len = if tag_len == 255 {
            3
        } else {
            let (&len, rest) = data.split_first().ok_or(Si5Error::Decoding("bad tags"))?;
            data = rest;
            usize::from(len)
        };
        let value = data
            .get(..value_len)
            .ok_or(Si5Error::Decoding("bad tags"))?;
        data = &data[value_len..];
        match tag.as_str() {
            "" => {}
            "Variant" if entry.chess960 => {}
            _ => game
                .tags
                .push((tag, String::from_utf8_lossy(value).into_owned())),
        }
    }

    // Start position.
    let (&flags, rest) = data
        .split_first()
        .ok_or(Si5Error::Decoding("missing start board"))?;
    data = rest;
    // The start position tags are written from the start position, they are kept as they
    // are only if there is no start position, e.g. for a game whose FEN is invalid.
    if flags & 1 != 0 {
        game.tags
            .retain(|(name, _)| !matches!(name.as_str(), "SetUp" | "Setup" | "FEN"));
    }
    let (start, pl) = if flags & 1 != 0 {
        let fen = terminated_string(&mut data).ok_or(Si5Error::Decoding("missing FEN"))?;
        let mode = if entry.chess960 {
            CastlingMode::Chess960
        } else {
            CastlingMode::Standard
        };
        let pos: Chess = Fen::from_ascii(fen)
            .map_err(|_| Si5Error::Decoding("invalid FEN"))?
            .into_position(mode)
            .or_else(PositionError::ignore_invalid_castling_rights)
            .or_else(PositionError::ignore_invalid_ep_square)
            .map_err(|_| Si5Error::Decoding("illegal start position"))?;
        let pl =
            PieceList::from_position(&pos).map_err(|_| Si5Error::Decoding("too many pieces"))?;
        game.setup = Some(pos.clone());
        (pos, pl)
    } else {
        (Chess::default(), PieceList::standard())
    };

    // Moves, NAGs, comment marks and variations.
    let mut stack = vec![DecodeFrame {
        line: GameLine::default(),
        pos: start,
        pl,
        prev: None,
        slot: 0,
    }];
    let mut next_slot = 1;
    let mut marks = Vec::new();
    let decoded = (|| -> Result<(), Si5Error> {
        loop {
            let (&value, rest) = data
                .split_first()
                .ok_or(Si5Error::Decoding("missing end of game"))?;
            data = rest;
            let top = stack.last_mut().expect("decode stack is never empty");
            match value {
                ENCODE_NAG => {
                    let (&nag, rest) = data
                        .split_first()
                        .ok_or(Si5Error::Decoding("missing NAG"))?;
                    data = rest;
                    match top.line.nodes.last_mut() {
                        Some(node) => node.nags.push(nag),
                        None => return Err(Si5Error::Decoding("NAG before move")),
                    }
                }
                ENCODE_COMMENT => marks.push(top.slot),
                ENCODE_START_MARKER => {
                    let (pos, pl) = top
                        .prev
                        .clone()
                        .ok_or(Si5Error::Decoding("variation before move"))?;
                    stack.push(DecodeFrame {
                        line: GameLine::default(),
                        pos,
                        pl,
                        prev: None,
                        slot: next_slot,
                    });
                    next_slot += 1;
                }
                ENCODE_END_MARKER => {
                    if stack.len() < 2 {
                        return Err(Si5Error::Decoding("end marker in main line"));
                    }
                    let frame = stack.pop().expect("decode stack has a variation");
                    let parent = stack.last_mut().expect("decode stack is never empty");
                    parent
                        .line
                        .nodes
                        .last_mut()
                        .expect("variation follows a move")
                        .variations
                        .push(frame.line);
                }
                ENCODE_END_GAME => {
                    if stack.len() != 1 {
                        return Err(Si5Error::Decoding("unexpected end of game"));
                    }
                    return Ok(());
                }
                _ => {
                    let turn = top.pos.turn();
                    top.prev = Some((top.pos.clone(), top.pl.clone()));
                    // Null moves are encoded as a king move to its own square, the king has
                    // always index zero.
                    let mov = if value == 0 {
                        top.pos = top
                            .pos
                            .clone()
                            .swap_turn()
                            .map_err(|_| Si5Error::Decoding("null move in check"))?;
                        None
                    } else {
                        let m = decode_move(&top.pos, &top.pl, value, &mut data)?;
                        top.pl.play(turn, &m);
                        top.pos.play_unchecked(m);
                        Some(m)
                    };
                    top.line.nodes.push(GameNode {
                        mov,
                        ..GameNode::default()
                    });
                    top.slot = next_slot;
                    next_slot += 1;
                }
            }
        }
    })();
    // A game which can not be decoded completely is kept up to the error, the comments can
    // not be assigned as the end of the move list is unknown.
    let broken = decoded.err().map(|err| {
        let slot = stack.last().expect("decode stack is never empty").slot;
        while stack.len() > 1 {
            let frame = stack.pop().expect("decode stack has a variation");
            let parent = stack.last_mut().expect("decode stack is never empty");
            parent
                .line
                .nodes
                .last_mut()
                .expect("variation follows a move")
                .variations
                .push(frame.line);
        }
        (err, slot)
    });
    let mut frame = stack.pop().expect("decode stack is never empty");

    let mut slots = Vec::with_capacity(next_slot);
    comment_slots(&mut frame.line, &mut slots);
    match broken {
        Some((err, slot)) => {
            let comment = &mut *slots[slot];
            if !comment.is_empty() {
                comment.push(' ');
            }
            comment.push_str(&tr!(
                "Error: {}, the rest of the game could not be decoded.",
                err
            ));
            game.errors.push(err.to_string());
        }
        None => {
            // Comments, assigned to the marked moves and then sequentially, see
            // `decodeComments`.
            // Errors in the comments are reported, the moves are kept.
            let mut next = 0;
            for slot in marks {
                match terminated_string(&mut data) {
                    Some(comment) => *slots[slot] = String::from_utf8_lossy(comment).into_owned(),
                    None => {
                        game.errors
                            .push(Si5Error::Decoding("missing comment").to_string());
                        break;
                    }
                }
                next = slot + 1;
            }
            while let Some(comment) = terminated_string(&mut data) {
                match slots.get_mut(next) {
                    Some(slot) => **slot = String::from_utf8_lossy(comment).into_owned(),
                    None => {
                        game.errors
                            .push(Si5Error::Decoding("too many comments").to_string());
                        break;
                    }
                }
                next += 1;
            }
        }
    }

    game.line = frame.line;
    Ok(())
}

// Stored opening lines, generated from Scid's src/stored.cpp.

/// Moves of the stored opening lines, encoded as `to | from << 6 | castle << 12`.
///
/// Castling moves are encoded as king to rook.
pub const STORED_LINE_MOVES: [u16; 1559] = [
    0x0251, 0x029a, 0x029a, 0x0ca2, 0x029a, 0x0ca2, 0x0195, 0x029a, 0x0d24, 0x029a, 0x0d24, 0x0052,
    0x029a, 0x0d24, 0x0052, 0x0fad, 0x029a, 0x0d2c, 0x029a, 0x0d2c, 0x0195, 0x029a, 0x0dae, 0x029a,
    0x0fad, 0x029a, 0x0fad, 0x0052, 0x029a, 0x0fad, 0x0052, 0x0d2c, 0x029a, 0x0fad, 0x0052, 0x0dae,
    0x02db, 0x02db, 0x0ce3, 0x02db, 0x0ce3, 0x029a, 0x02db, 0x0ce3, 0x029a, 0x0caa, 0x02db, 0x0ce3,
    0x029a, 0x0caa, 0x0052, 0x02db, 0x0ce3, 0x029a, 0x0caa, 0x0052, 0x0fad, 0x02db, 0x0ce3, 0x029a,
    0x0caa, 0x0052, 0x0fad, 0x0195, 0x02db, 0x0ce3, 0x029a, 0x0caa, 0x0195, 0x02db, 0x0ce3, 0x029a,
    0x0caa, 0x0195, 0x0fad, 0x02db, 0x0ce3, 0x029a, 0x0caa, 0x0195, 0x0fad, 0x0052, 0x02db, 0x0ce3,
    0x029a, 0x0caa, 0x0195, 0x0fad, 0x0052, 0x0d2c, 0x02db, 0x0ce3, 0x029a, 0x08da, 0x02db, 0x0ce3,
    0x029a, 0x08da, 0x0195, 0x02db, 0x0ce3, 0x029a, 0x08da, 0x0195, 0x0fad, 0x02db, 0x0ce3, 0x029a,
    0x0d2c, 0x02db, 0x0ce3, 0x029a, 0x0d2c, 0x0052, 0x02db, 0x0ce3, 0x029a, 0x0d2c, 0x0052, 0x0caa,
    0x02db, 0x0ce3, 0x029a, 0x0d2c, 0x0052, 0x0fad, 0x02db, 0x0ce3, 0x029a, 0x0d2c, 0x0195, 0x02db,
    0x0ce3, 0x0195, 0x02db, 0x0ce3, 0x0195, 0x0fad, 0x02db, 0x0ce3, 0x0195, 0x0fad, 0x029a, 0x02db,
    0x0ce3, 0x0195, 0x0fad, 0x029a, 0x0caa, 0x02db, 0x0ce3, 0x0195, 0x0fad, 0x029a, 0x0d2c, 0x02db,
    0x0ceb, 0x02db, 0x0ceb, 0x0195, 0x02db, 0x0d2c, 0x02db, 0x0d2c, 0x029a, 0x02db, 0x0d2c, 0x029a,
    0x0fad, 0x02db, 0x0d65, 0x02db, 0x0d65, 0x0396, 0x0fad, 0x014e, 0x02db, 0x0dae, 0x02db, 0x0dae,
    0x029a, 0x0f76, 0x02db, 0x0fad, 0x02db, 0x0fad, 0x00a6, 0x02db, 0x0fad, 0x00a6, 0x0b5c, 0x02db,
    0x0fad, 0x029a, 0x02db, 0x0fad, 0x029a, 0x0ca2, 0x02db, 0x0fad, 0x029a, 0x0ca2, 0x06e3, 0x02db,
    0x0fad, 0x029a, 0x0ca2, 0x06e3, 0x0c61, 0x02db, 0x0fad, 0x029a, 0x0ca2, 0x06e3, 0x0c61, 0x06a1,
    0x0c28, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0396, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0396, 0x0ce3,
    0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0052, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0052, 0x0f59, 0x02db,
    0x0fad, 0x029a, 0x0d2c, 0x0052, 0x0f59, 0x0314, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0052, 0x0f59,
    0x0314, 0x1f3f, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0052, 0x0f59, 0x00ca, 0x02db, 0x0fad, 0x029a,
    0x0d2c, 0x0052, 0x0f59, 0x00ca, 0x1f3f, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0052, 0x0f59, 0x00ca,
    0x1f3f, 0x0210, 0x0652, 0x0292, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0052, 0x0ce3, 0x02db, 0x0fad,
    0x029a, 0x0d2c, 0x0195, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0195, 0x0c69, 0x02db, 0x0fad, 0x029a,
    0x0d2c, 0x0195, 0x0c69, 0x0210, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0195, 0x0c69, 0x0396, 0x02db,
    0x0fad, 0x029a, 0x0d2c, 0x0195, 0x0c69, 0x0396, 0x0ea8, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0195,
    0x0f59, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0195, 0x0ce3, 0x02db, 0x0fad, 0x029a, 0x0d2c, 0x0195,
    0x0ce3, 0x0052, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0f76,
    0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0f76, 0x031c, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052,
    0x0f76, 0x031c, 0x0ceb, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0f76, 0x031c, 0x0ceb, 0x014c,
    0x1f3f, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0f76, 0x031c, 0x0ceb, 0x014c, 0x1f3f, 0x0195,
    0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0f76, 0x031c, 0x0ceb, 0x0355, 0x02db, 0x0fad, 0x029a,
    0x0dae, 0x0052, 0x0f76, 0x031c, 0x0ceb, 0x0355, 0x1f3f, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052,
    0x0f76, 0x031c, 0x0ceb, 0x0355, 0x1f3f, 0x0094, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0f76,
    0x031c, 0x0ceb, 0x0195, 0x1f3f, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0f76, 0x031c, 0x0ceb,
    0x0195, 0x1f3f, 0x014c, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0f76, 0x031c, 0x0ceb, 0x0195,
    0x1f3f, 0x014c, 0x0d24, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0f76, 0x031c, 0x0ceb, 0x0195,
    0x1f3f, 0x014c, 0x0d24, 0x1107, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0f76, 0x031c, 0x0ceb,
    0x0195, 0x1f3f, 0x014c, 0x0d24, 0x1107, 0x0e6a, 0x06e3, 0x0ab4, 0x02db, 0x0fad, 0x029a, 0x0dae,
    0x0052, 0x0ce3, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0ce3, 0x0195, 0x02db, 0x0fad, 0x029a,
    0x0dae, 0x0052, 0x0ce3, 0x06a3, 0x0b63, 0x02db, 0x0fad, 0x029a, 0x0dae, 0x0052, 0x0ce3, 0x06a3,
    0x0b63, 0x031c, 0x08d2, 0x0252, 0x0f76, 0x02db, 0x0fad, 0x0195, 0x02db, 0x0fad, 0x0195, 0x0ca2,
    0x02db, 0x0fad, 0x0195, 0x0ce3, 0x02db, 0x0fad, 0x0195, 0x0d2c, 0x02db, 0x0fad, 0x0195, 0x0d2c,
    0x00a6, 0x02db, 0x0fad, 0x0195, 0x0d2c, 0x029a, 0x02db, 0x0fad, 0x0195, 0x0dae, 0x02db, 0x0fad,
    0x0195, 0x0dae, 0x00a6, 0x02db, 0x0fad, 0x0195, 0x0dae, 0x029a, 0x02db, 0x0fad, 0x0195, 0x0dae,
    0x029a, 0x0f76, 0x02db, 0x0fad, 0x0195, 0x0dae, 0x029a, 0x0f76, 0x0052, 0x02db, 0x0fad, 0x0195,
    0x0dae, 0x029a, 0x0f76, 0x0052, 0x1f3f, 0x02db, 0x0fad, 0x0195, 0x0dae, 0x0396, 0x02db, 0x0fad,
    0x0195, 0x0dae, 0x0396, 0x0f76, 0x014e, 0x031c, 0x031c, 0x0ca2, 0x031c, 0x0ca2, 0x0292, 0x031c,
    0x0ca2, 0x0292, 0x0ce3, 0x0723, 0x0ee3, 0x02db, 0x031c, 0x0ca2, 0x0292, 0x0ce3, 0x0723, 0x0ee3,
    0x02db, 0x0fad, 0x031c, 0x0ca2, 0x0292, 0x0fad, 0x0724, 0x0b63, 0x031c, 0x0ca2, 0x0292, 0x0fad,
    0x0724, 0x0b63, 0x02db, 0x089b, 0x031c, 0x0ca2, 0x02db, 0x089b, 0x031c, 0x0ca2, 0x0052, 0x031c,
    0x0ca2, 0x0052, 0x0e6a, 0x031c, 0x0ca2, 0x0052, 0x0e6a, 0x0396, 0x031c, 0x0ca2, 0x0052, 0x0e6a,
    0x0396, 0x0dae, 0x031c, 0x0ca2, 0x0052, 0x0e6a, 0x0396, 0x0dae, 0x014e, 0x0f76, 0x031c, 0x0ca2,
    0x0052, 0x0e6a, 0x0396, 0x0dae, 0x014e, 0x0f76, 0x02d3, 0x031c, 0x0ca2, 0x0195, 0x031c, 0x0ca2,
    0x0195, 0x0ceb, 0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x0161, 0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db,
    0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b, 0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b,
    0x055b, 0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x031c, 0x0ca2, 0x0195,
    0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b,
    0x055b, 0x0fad, 0x0052, 0x0c28, 0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad,
    0x0052, 0x0c28, 0x015a, 0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052,
    0x0c28, 0x014c, 0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0c28,
    0x0094, 0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0c28, 0x00a6,
    0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0c28, 0x00a6, 0x0d2c,
    0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0dae, 0x031c, 0x0ca2,
    0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0dae, 0x0094, 0x0f76, 0x0355, 0x031c,
    0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0dae, 0x0094, 0x0f76, 0x0355,
    0x1f3f, 0x031c, 0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0e6a, 0x031c,
    0x0ca2, 0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0e6a, 0x00a6, 0x031c, 0x0ca2,
    0x0195, 0x0ceb, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0e6a, 0x00a6, 0x0d2c, 0x00cb, 0x031c,
    0x0ca2, 0x0195, 0x0d2c, 0x031c, 0x0ca2, 0x0195, 0x0d2c, 0x02d3, 0x031c, 0x0ca2, 0x0195, 0x0d2c,
    0x02db, 0x089b, 0x055b, 0x031c, 0x0ca2, 0x0195, 0x0d2c, 0x02db, 0x089b, 0x055b, 0x0c28, 0x031c,
    0x0ca2, 0x0195, 0x0d2c, 0x02db, 0x089b, 0x055b, 0x0c28, 0x0153, 0x031c, 0x0ca2, 0x0195, 0x0d2c,
    0x02db, 0x089b, 0x055b, 0x0e6a, 0x031c, 0x0ca2, 0x0195, 0x0d2c, 0x02db, 0x089b, 0x055b, 0x0e6a,
    0x0052, 0x031c, 0x0ca2, 0x0195, 0x0d2c, 0x02db, 0x089b, 0x055b, 0x0e6a, 0x0052, 0x0ef2, 0x031c,
    0x0ca2, 0x0195, 0x0d2c, 0x02db, 0x089b, 0x055b, 0x0fad, 0x031c, 0x0ca2, 0x0195, 0x0d2c, 0x02db,
    0x089b, 0x055b, 0x0fad, 0x0052, 0x031c, 0x0ca2, 0x0195, 0x0d2c, 0x02db, 0x089b, 0x055b, 0x0fad,
    0x0052, 0x0ceb, 0x031c, 0x0ca2, 0x0195, 0x0e6a, 0x031c, 0x0ca2, 0x0195, 0x0e6a, 0x0161, 0x031c,
    0x0ca2, 0x0195, 0x0e6a, 0x0161, 0x0dae, 0x031c, 0x0ca2, 0x0195, 0x0e6a, 0x02db, 0x089b, 0x055b,
    0x031c, 0x0ca2, 0x0195, 0x0e6a, 0x02db, 0x089b, 0x055b, 0x0d24, 0x031c, 0x0ca2, 0x0195, 0x0e6a,
    0x02db, 0x089b, 0x055b, 0x0dae, 0x031c, 0x0ca2, 0x0195, 0x0e6a, 0x02db, 0x089b, 0x055b, 0x0fad,
    0x0052, 0x031c, 0x0ca2, 0x0195, 0x0e6a, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0ceb, 0x031c,
    0x0ca2, 0x0195, 0x0e6a, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0ceb, 0x00a6, 0x031c, 0x0ca2,
    0x0195, 0x0e6a, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0d24, 0x031c, 0x0ca2, 0x0195, 0x0e6a,
    0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0d24, 0x06e1, 0x0ceb, 0x031c, 0x0ca2, 0x0195, 0x0e6a,
    0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0d24, 0x06e1, 0x0ceb, 0x00a6, 0x0c28, 0x031c, 0x0ca2,
    0x0195, 0x0e6a, 0x02db, 0x089b, 0x055b, 0x0fad, 0x0052, 0x0d24, 0x06e1, 0x0ceb, 0x00a6, 0x0c28,
    0x0850, 0x0c61, 0x031c, 0x0caa, 0x031c, 0x0caa, 0x02db, 0x0ce3, 0x031c, 0x0caa, 0x02db, 0x0ce3,
    0x0724, 0x031c, 0x0caa, 0x02db, 0x0ce3, 0x0724, 0x0ea5, 0x031c, 0x0caa, 0x02db, 0x0ce3, 0x0723,
    0x0aa3, 0x031c, 0x0caa, 0x02db, 0x0ce3, 0x0723, 0x0aa3, 0x029a, 0x0fad, 0x0052, 0x031c, 0x0caa,
    0x02db, 0x0ce3, 0x0052, 0x031c, 0x0caa, 0x02db, 0x0ce3, 0x0052, 0x08dc, 0x049c, 0x031c, 0x0caa,
    0x02db, 0x0ce3, 0x004b, 0x08dc, 0x02dc, 0x031c, 0x0ce3, 0x0723, 0x0fad, 0x031c, 0x0ce3, 0x0723,
    0x0ee3, 0x031c, 0x0ce3, 0x0723, 0x0ee3, 0x0052, 0x031c, 0x0ce3, 0x0723, 0x0ee3, 0x0052, 0x08e0,
    0x031c, 0x0ceb, 0x031c, 0x0ceb, 0x02db, 0x031c, 0x0ceb, 0x02db, 0x0fad, 0x031c, 0x0ceb, 0x02db,
    0x0fad, 0x0052, 0x031c, 0x0ceb, 0x02db, 0x0fad, 0x0052, 0x0dae, 0x031c, 0x0ceb, 0x02db, 0x0fad,
    0x0052, 0x0dae, 0x035d, 0x0f76, 0x0195, 0x031c, 0x0ceb, 0x02db, 0x0fad, 0x0052, 0x0dae, 0x0195,
    0x0f76, 0x031c, 0x0d24, 0x031c, 0x0d24, 0x035d, 0x031c, 0x0d24, 0x0052, 0x031c, 0x0d24, 0x0195,
    0x031c, 0x0d24, 0x0195, 0x0e6a, 0x031c, 0x0d24, 0x0195, 0x0e6a, 0x0161, 0x031c, 0x0d24, 0x0195,
    0x0e6a, 0x0161, 0x0c28, 0x031c, 0x0d24, 0x0195, 0x0e6a, 0x0161, 0x0c28, 0x0858, 0x031c, 0x0d24,
    0x0195, 0x0e6a, 0x0161, 0x0c28, 0x0858, 0x0fad, 0x031c, 0x0d24, 0x0195, 0x0e6a, 0x0161, 0x0c28,
    0x0858, 0x0fad, 0x1107, 0x031c, 0x0d24, 0x0195, 0x0e6a, 0x0161, 0x0c28, 0x0858, 0x0fad, 0x1107,
    0x0c61, 0x0611, 0x031c, 0x0d24, 0x0195, 0x0e6a, 0x0161, 0x0c28, 0x0858, 0x0fad, 0x1107, 0x0f74,
    0x031c, 0x0d24, 0x0195, 0x0e6a, 0x0161, 0x0c28, 0x0858, 0x0fad, 0x1107, 0x0f74, 0x0144, 0x0c61,
    0x0611, 0x0ceb, 0x031c, 0x0d24, 0x0195, 0x0e6a, 0x0161, 0x0c28, 0x0858, 0x0fad, 0x1107, 0x0f74,
    0x0144, 0x0c61, 0x0611, 0x0ceb, 0x0292, 0x1f3f, 0x031c, 0x0d24, 0x0195, 0x0e6a, 0x0161, 0x0c28,
    0x0858, 0x0fad, 0x1107, 0x0f74, 0x0144, 0x0c61, 0x0611, 0x0ceb, 0x0292, 0x1f3f, 0x03d7, 0x031c,
    0x0d24, 0x0195, 0x0e6a, 0x0161, 0x0c28, 0x0858, 0x0fad, 0x1107, 0x0f74, 0x0144, 0x0c61, 0x0611,
    0x0ceb, 0x0292, 0x1f3f, 0x03d7, 0x0aa0, 0x044a, 0x0ca2, 0x02db, 0x031c, 0x0d24, 0x0195, 0x0e6a,
    0x0161, 0x0c28, 0x0858, 0x0fad, 0x1107, 0x0f74, 0x0144, 0x0c61, 0x0611, 0x1f3f, 0x031c, 0x0d24,
    0x0195, 0x0e6a, 0x0161, 0x0fad, 0x031c, 0x0d24, 0x0195, 0x0e6a, 0x015a, 0x031c, 0x0d24, 0x0195,
    0x0e6a, 0x015a, 0x0fad, 0x031c, 0x0d24, 0x0195, 0x0e6a, 0x02db, 0x091b, 0x031c, 0x0d24, 0x0195,
    0x0e6a, 0x02db, 0x091b, 0x055b, 0x031c, 0x0d24, 0x0195, 0x0e6a, 0x0052, 0x031c, 0x0d24, 0x0195,
    0x0e6a, 0x0052, 0x0fad, 0x031c, 0x0d24, 0x0195, 0x0fad, 0x031c, 0x0d24, 0x0195, 0x0fad, 0x0564,
    0x0ceb, 0x031c, 0x0d2c, 0x031c, 0x0d2c, 0x02d3, 0x031c, 0x0d2c, 0x02db, 0x031c, 0x0d2c, 0x02db,
    0x0ce3, 0x031c, 0x0d2c, 0x02db, 0x0ce3, 0x0724, 0x0ca2, 0x031c, 0x0d2c, 0x02db, 0x0ce3, 0x0724,
    0x0ca2, 0x0292, 0x031c, 0x0d2c, 0x02db, 0x0ce3, 0x0052, 0x031c, 0x0d2c, 0x02db, 0x0ce3, 0x0052,
    0x0f59, 0x031c, 0x0d2c, 0x02db, 0x0ce3, 0x0052, 0x0f59, 0x0724, 0x031c, 0x0d2c, 0x02db, 0x0ce3,
    0x0052, 0x0f59, 0x0724, 0x0ca2, 0x031c, 0x0d2c, 0x02db, 0x0ce3, 0x0052, 0x0f59, 0x0724, 0x0ca2,
    0x0210, 0x0652, 0x0252, 0x031c, 0x0d2c, 0x02db, 0x0ce3, 0x0052, 0x0fad, 0x031c, 0x0d2c, 0x02db,
    0x0ce3, 0x0052, 0x0fad, 0x00a6, 0x031c, 0x0d2c, 0x02db, 0x0ce3, 0x004b, 0x031c, 0x0d2c, 0x02db,
    0x0ce3, 0x004b, 0x0ca2, 0x031c, 0x0d2c, 0x02db, 0x0ce3, 0x004b, 0x0fad, 0x031c, 0x0d2c, 0x02db,
    0x0ce3, 0x004b, 0x0fad, 0x0724, 0x0b73, 0x031c, 0x0d2c, 0x02db, 0x0ce3, 0x004b, 0x0fad, 0x0724,
    0x0b73, 0x0153, 0x0ca2, 0x0292, 0x0e6a, 0x018c, 0x031c, 0x0dae, 0x031c, 0x0dae, 0x02db, 0x031c,
    0x0dae, 0x02db, 0x0f76, 0x031c, 0x0dae, 0x02db, 0x0f76, 0x0052, 0x031c, 0x0dae, 0x02db, 0x0f76,
    0x0052, 0x0ceb, 0x031c, 0x0fad, 0x031c, 0x0fad, 0x0724, 0x0b63, 0x031c, 0x0fad, 0x0724, 0x0b63,
    0x02db, 0x0ceb, 0x031c, 0x0fad, 0x0724, 0x0b63, 0x02db, 0x0ceb, 0x0195, 0x035d, 0x0396, 0x0195,
    0x0195, 0x0ca2, 0x0195, 0x0ca2, 0x029a, 0x0195, 0x0ce3, 0x0195, 0x0ce3, 0x029a, 0x0195, 0x0ce3,
    0x02db, 0x0195, 0x0ce3, 0x0396, 0x0195, 0x0dae, 0x0195, 0x0fad, 0x0195, 0x0fad, 0x029a, 0x0195,
    0x0fad, 0x029a, 0x0ca2, 0x0195, 0x0fad, 0x029a, 0x0d2c, 0x0195, 0x0fad, 0x029a, 0x0dae, 0x0195,
    0x0fad, 0x029a, 0x0dae, 0x0052, 0x0195, 0x0fad, 0x0396, 0x0195, 0x0fad, 0x0396, 0x0dae,
];

/// Offsets of the stored opening lines in `STORED_LINE_MOVES`.
///
/// Line `n` spans `STORED_LINE_OFFSETS[n]..STORED_LINE_OFFSETS[n + 1]`, line zero is unused.
pub const STORED_LINE_OFFSETS: [u16; 256] = [
    0, 0, 1, 2, 4, 7, 9, 12, 16, 18, 21, 23, 25, 28, 32, 36, 37, 39, 42, 46, 51, 57, 64, 69, 75,
    82, 90, 94, 99, 105, 109, 114, 120, 126, 131, 134, 138, 143, 149, 155, 157, 160, 162, 165, 169,
    171, 176, 178, 182, 184, 187, 191, 194, 198, 203, 209, 217, 222, 228, 233, 239, 246, 254, 261,
    269, 280, 286, 291, 297, 304, 311, 319, 325, 331, 338, 342, 348, 355, 363, 373, 384, 393, 403,
    414, 424, 435, 447, 460, 476, 482, 489, 497, 509, 512, 516, 520, 524, 529, 534, 538, 543, 548,
    554, 561, 569, 574, 581, 582, 584, 587, 594, 602, 608, 616, 620, 623, 627, 632, 638, 646, 655,
    658, 662, 667, 672, 678, 685, 693, 702, 712, 723, 734, 745, 756, 768, 778, 791, 805, 815, 826,
    839, 843, 848, 855, 863, 872, 880, 889, 899, 907, 916, 926, 930, 935, 941, 948, 956, 964, 973,
    983, 994, 1004, 1016, 1030, 1046, 1048, 1052, 1057, 1063, 1069, 1078, 1083, 1090, 1097, 1101,
    1105, 1110, 1116, 1118, 1121, 1125, 1130, 1136, 1145, 1153, 1155, 1158, 1161, 1164, 1168, 1173,
    1179, 1186, 1194, 1203, 1214, 1224, 1238, 1254, 1271, 1292, 1306, 1312, 1317, 1323, 1329, 1336,
    1341, 1347, 1351, 1357, 1359, 1362, 1365, 1369, 1375, 1382, 1387, 1393, 1400, 1408, 1419, 1425,
    1432, 1437, 1443, 1449, 1457, 1470, 1472, 1475, 1479, 1484, 1490, 1492, 1496, 1502, 1509, 1510,
    1511, 1512, 1514, 1517, 1519, 1522, 1525, 1528, 1530, 1532, 1535, 1539, 1543, 1547, 1552, 1555,
    1559,
];

#[cfg(test)]
mod tests {
    use shakmaty::san::San;

    use super::*;
    use crate::game::GameNode;

    #[test]
    fn test_scid_eco() {
        assert_eq!(scid_eco(""), 0);
        assert_eq!(scid_eco("A00"), 1);
        assert_eq!(scid_eco("A01"), 132);
        assert_eq!(scid_eco("B33"), 13100 + 3 * 1310 + 3 * 131 + 1);
        assert_eq!(scid_eco("A00a"), 2);
        assert_eq!(scid_eco("X00"), 0);
    }

    #[test]
    fn test_scid_count() {
        assert_eq!(scid_count(0), 0);
        assert_eq!(scid_count(10), 10);
        assert_eq!(scid_count(16), 11);
        assert_eq!(scid_count(100), 15);
    }

    fn game_from_san(sans: &[&str]) -> Game {
        let mut pos = Chess::default();
        let mut game = Game::default();
        for san in sans {
            let m = san.parse::<San>().unwrap().to_move(&pos).unwrap();
            pos.play_unchecked(m);
            game.line.nodes.push(GameNode {
                mov: Some(m),
                ..GameNode::default()
            });
        }
        game
    }

    #[test]
    fn test_encode_moves() {
        // 1.e4 e5 2.Nf3 Nc6 3.Bb5 a6 4.O-O
        let game = game_from_san(&["e4", "e5", "Nf3", "Nc6", "Bb5", "a6", "O-O"]);
        let encoded = encode_game(&game).unwrap();
        // Tags terminator, start board flags, moves, end game.
        assert_eq!(
            encoded.data,
            vec![
                0,
                0,
                0xcf, // e2-e4: pawn index 12, two squares forward
                0xcf, // e7-e5
                0x67, // Ng1-f3: knight index 6, +15
                0x22, // Nb8-c6: knight index 2, -15
                0x59, // Bf1-b5: bishop index 5, file b, up-left
                0x81, // a7-a6: pawn index 8, forward
                0x0a, // O-O: king index 0, castle king side
                ENCODE_END_GAME,
            ]
        );
        assert_eq!(encoded.entry.half_moves, 7);
        // Home pawns: e2, e7, a7
        assert_eq!(encoded.entry.home_pawn_count, 3);
        assert_eq!(encoded.entry.home_pawns[0], (11 << 4) | 3);
        assert_eq!(encoded.entry.home_pawns[1], 7 << 4);
    }

    #[test]
    fn test_decode_roundtrip() {
        let mut game = game_from_san(&["e4", "e5", "Nf3", "Nc6", "Bb5", "a6", "O-O"]);
        game.white = "A".to_string();
        for name in [
            &mut game.black,
            &mut game.event,
            &mut game.site,
            &mut game.round,
        ] {
            *name = "?".to_string();
        }
        game.line.comment = "start".to_string();
        game.line.nodes[2].comment = "knight".to_string();
        game.line.nodes[2].nags.push(1);
        let mut variation = game_from_san(&["e4", "c5"]).line;
        variation.nodes.remove(0);
        game.line.nodes[1].variations.push(variation);
        let encoded = encode_game(&game).unwrap();
        let names = ["A", "?", "?", "?", "?"];
        let decoded = decode_game(&encoded.entry, names, &encoded.data);
        assert!(decoded.errors.is_empty());
        assert_eq!(decoded.to_pgn().unwrap(), game.to_pgn().unwrap());
    }

    #[test]
    fn test_decode_broken() {
        let game = game_from_san(&["e4", "e5", "Nf3", "Nc6", "Bb5", "a6", "O-O"]);
        let mut encoded = encode_game(&game).unwrap();
        // Replace Ng1-f3 with an illegal knight move.
        assert_eq!(encoded.data[4], 0x67);
        encoded.data[4] = 0x61;
        let names = ["?"; 5];
        let decoded = decode_game(&encoded.entry, names, &encoded.data);
        assert_eq!(decoded.errors.len(), 1);
        assert_eq!(decoded.line.nodes.len(), 2);
        assert!(decoded.line.nodes[1].comment.starts_with("Error: "));

        // Corrupt tags: the game is kept without moves.
        let decoded = decode_game(&encoded.entry, names, &[1]);
        assert_eq!(decoded.errors.len(), 1);
        assert!(decoded.line.nodes.is_empty());
        assert!(decoded.line.comment.starts_with("Error: "));
    }

    #[test]
    fn test_stored_line() {
        assert_eq!(stored_line_code(&[]), 0);
        let game = game_from_san(&["b3"]);
        let moves: Vec<_> = game.line.nodes.iter().map(|n| n.mov.clone()).collect();
        assert_eq!(stored_line_code(&moves), 1);
    }
}

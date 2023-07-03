//
// jja: swiss army knife for chess file formats
// src/ctg.rs: CTG constants and utilities
//
// Copyright (c) 2023 Ali Polatel <alip@chesswob.org>
// Based in part upon remoteglot which is:
//     Copyright 2007 Steinar H. Gunderson <steinar+remoteglot@gunderson.no>
//     Licensed under the GNU General Public License, version 2.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt::{self, Display, Formatter};
use std::io::{Error, ErrorKind};

use console::style;
use shakmaty::uci::Uci;
use shakmaty::{File, Position, Rank, Square};

/// A structure representing page boundaries.
#[derive(Debug)]
pub struct PageBounds {
    /// Padding
    pub pad: i32,
    /// Low page bound
    pub low: i32,
    /// High page bound
    pub high: i32,
}

/// A structure representing a chess board.
#[derive(Debug, Clone)]
pub struct ByteBoard {
    /// Chess board represented as a set of bytes.
    pub bytes: [u8; 64],
}

/// An enumeration representing Numeric Annotation Glyphs (NAGs)
#[derive(Debug, Eq, PartialEq, Copy, Clone)]
pub enum Nag {
    /// A good move, commonly known as "!"
    Good,
    /// A mistake, commonly known as "?"
    Mistake,
    /// A hard move, commonly known as "!!"
    Hard,
    /// A blunder, commonly known as "??"
    Blunder,
    /// An interesting move, commonly known as "!?"
    Interesting,
    /// A dubious move, commonly known as "?!"
    Dubious,
    /// A forced move, also known as "□"
    Forced,
    /// A singular move (no reasonable alternatives)
    Only,
    /// A zugzwang, also known as "⊙"
    Zugzwang,
}

impl From<u8> for Nag {
    fn from(num: u8) -> Self {
        match num {
            0x01 => Nag::Good,
            0x02 => Nag::Mistake,
            0x03 => Nag::Hard,
            0x04 => Nag::Blunder,
            0x05 => Nag::Interesting,
            0x06 => Nag::Dubious,
            0x07 => Nag::Forced,
            0x08 => Nag::Only,
            0x16 => Nag::Zugzwang,
            _ => panic!("Invalid CTG NAG value `{}', please file a bug report", num),
        }
    }
}

impl From<Nag> for u8 {
    fn from(nag: Nag) -> Self {
        match nag {
            Nag::Good => 0x01,
            Nag::Mistake => 0x02,
            Nag::Hard => 0x03,
            Nag::Blunder => 0x04,
            Nag::Interesting => 0x05,
            Nag::Dubious => 0x06,
            Nag::Forced => 0x07,
            Nag::Only => 0x08,
            Nag::Zugzwang => 0x16,
        }
    }
}

impl Display for Nag {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Nag::Hard => write!(f, "!!"),
            Nag::Good => write!(f, "!"),
            Nag::Mistake => write!(f, "?"),
            Nag::Blunder => write!(f, "??"),
            Nag::Interesting => write!(f, "!?"),
            Nag::Dubious => write!(f, "?!"),
            Nag::Forced | Nag::Only => write!(f, "□"),
            Nag::Zugzwang => write!(f, "⊙"),
        }
    }
}

impl Nag {
    /// Returns `true` if the Nag is `Interesting`, `Dubious`, `Mistake`, or `Blunder`, `false`
    /// otherwise.
    pub fn is_question_mark(&self) -> bool {
        matches!(
            self,
            Nag::Interesting | Nag::Dubious | Nag::Mistake | Nag::Blunder
        )
    }
}

impl ByteBoard {
    /// Creates a new empty chessboard.
    ///
    /// This method creates a new `Board` object representing an empty
    /// chessboard, with all squares set to the space character (`' '`).
    ///
    /// # Returns
    ///
    /// * `Board` - A new `Board` object representing an empty chessboard.
    pub fn new(board_str: &str) -> Self {
        let bytes: [u8; 64] = board_str.as_bytes().try_into().unwrap();
        Self { bytes }
    }

    /// Creates a new `ByteBoard` from the given byte slice.
    ///
    /// This method creates a new `ByteBoard` object using the given byte
    /// slice. The slice should have exactly 64 elements representing
    /// the pieces on the chessboard.
    ///
    /// # Arguments
    ///
    /// * `slice: &[u8; 64]` - A byte slice containing the board
    /// representation.
    ///
    /// # Returns
    ///
    /// * `ByteBoard` - A new `ByteBoard`
    pub fn from_bytes(slice: &[u8; 64]) -> Self {
        let mut bytes: [u8; 64] = [0; 64];
        bytes.copy_from_slice(slice);
        Self { bytes }
    }

    /// Creates a new `ByteBoard` from a `shakmaty` `Position` object.
    ///
    /// This method creates a new `ByteBoard` object from a given `shakmaty` `Position` object,
    /// where each byte in the internal array represents a piece or an empty square (with the space
    /// character, `' '`, for empty squares).
    ///
    /// # Arguments
    ///
    /// * `position` - A `shakmaty` `Position` object representing the chessboard position.
    ///
    /// # Returns
    ///
    /// * `ByteBoard` - A new `ByteBoard` object representing the chessboard.
    pub fn from_position(position: &dyn Position) -> Self {
        let board = position.board();
        let mut bytes: [u8; 64] = [b' '; 64];
        for y in 0..8 {
            for x in 0..8 {
                /* SAFETY: Loop bounds guarantee square file & rank range. */
                let square = unsafe {
                    Square::from_coords(File::new_unchecked(7 - y), Rank::new_unchecked(x))
                };
                if let Some(piece) = board.piece_at(square) {
                    bytes[(y * 8 + x) as usize] = piece.char() as u8;
                } else {
                    bytes[(y * 8 + x) as usize] = b' ';
                }
            }
        }
        Self { bytes }
    }

    /// Gets a byte slice representation of the chessboard.
    ///
    /// This method returns a reference to the internal byte array
    /// representing the chessboard. Each byte in the array corresponds to a
    /// piece or an empty square, where the space character (`' '`) represents
    /// an empty square.
    ///
    /// # Returns
    ///
    /// * `&[u8]` - A byte slice representing the chessboard.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Decodes a FEN (Forsyth-Edwards Notation) string into a `Board` object.
    ///
    /// This method converts a FEN string representing a chessboard position
    /// into a `Board` object, where each byte in the internal array represents
    /// a piece or an empty square (with the space character, `' '`, for empty squares).
    ///
    /// # Arguments
    ///
    /// * `fen` - A FEN string representing the chessboard position.
    ///
    /// # Returns
    ///
    /// * `Result<Board, Error>` - A `Board` object representing the chessboard if
    ///   the input FEN string is valid, or an `Error` if the input FEN string is invalid.
    pub fn from_fen(fen: &[u8]) -> Result<Self, Error> {
        // Create a new board array, initially filled with spaces
        let mut bytes = [b' '; 64];
        // Keep track of the current index on the board
        let mut i = 0;

        // Iterate over each character in the input FEN string
        for &ch in fen {
            match ch {
                // If we encounter a valid piece character, place it at the current index on the board
                b'r' | b'n' | b'b' | b'q' | b'k' | b'p' | b'R' | b'N' | b'B' | b'Q' | b'K'
                | b'P' => {
                    // Ensure we're not out of bounds on the array (which should never happen if the input is a valid FEN string)
                    if i < 64 {
                        bytes[i] = ch;
                        i += 1;
                    } else {
                        return Err(Error::from(ErrorKind::InvalidInput));
                    }
                }
                // If we encounter a digit, skip the appropriate number of spaces on the board
                b'1'..=b'8' => {
                    let spaces = ch - b'0'; // Convert the character to a number
                    i = (i + spaces as usize).min(64); // Increment the index by that number, but ensure we don't go out of bounds
                }
                // If we encounter a '/', we're moving to the next row
                b'/' => {
                    // Adjust index to next line start considering the empty spots at the end of the rank.
                    // We calculate the remainder when current index is divided by 8 (which is the board width)
                    // If remainder is not zero, it means that we haven't finished current row yet (we have empty spots at the end)
                    // So, we add (8 - remainder) to the index to move it to the start of the next row
                    let remainder = i % 8;
                    if remainder != 0 {
                        i += 8 - remainder;
                    }
                }
                // A space indicates the end of the board section of the FEN string
                b' ' => {
                    break;
                }
                // If we encounter an unexpected character, it's an error
                _ => {
                    return Err(Error::from(ErrorKind::InvalidInput));
                }
            }
        }

        // If we made it through the entire loop without returning an error, our board is good to go!
        Ok(Self { bytes })
    }

    /// Searches for a specific chess piece on the board and returns its position.
    ///
    /// This method searches for the given `piece` character in the `Board` object
    /// and returns the position of the `num`-th occurrence of the piece.
    /// Board positions are represented as i32 values (0 to 63).
    ///
    /// # Arguments
    ///
    /// * `piece` - The character representing the chess piece to search for.
    /// * `num` - The occurrence number of the piece to search for.
    ///
    /// # Returns
    ///
    /// * `Result<i32, Error>` - The position of the `num`-th occurrence of `piece` on the board,
    ///   or an `Error` if the piece is not found.
    pub fn find_piece(&self, piece: char, num: i32) -> Result<i32, Error> {
        let piece_byte = piece as u8;
        let mut occurrence = num;

        for x in 0..8 {
            for y in 0..8 {
                let index = (7 - y) * 8 + x;
                if self.bytes[index] != piece_byte {
                    continue;
                }
                if occurrence == 1 {
                    return Ok((y * 8 + x) as i32);
                }
                occurrence -= 1;
            }
        }

        Err(Error::from(ErrorKind::InvalidInput))
    }

    /// Inverts the colors of the pieces on the chessboard and flips the board vertically.
    ///
    /// This method inverts the colors of the pieces on the `Board` object by changing
    /// the case of each character, and flips the board vertically. The resulting board
    /// is stored in a new `Board` object.
    ///
    /// # Returns
    ///
    /// * `Board` - A new `Board` object representing the inverted and flipped chessboard.
    pub fn invert(&mut self) {
        for y in 0..4 {
            for x in 0..8 {
                let index1 = y * 8 + x;
                let index2 = (7 - y) * 8 + x;

                let inverted_char1 = invert_color(self.bytes[index1]);
                self.bytes[index1] = invert_color(self.bytes[index2]);
                self.bytes[index2] = inverted_char1;
            }
        }
    }

    /// Determines if a chessboard should be flipped based on the castling rights.
    ///
    /// This method checks if the given chessboard should be flipped based on the
    /// castling rights. A board is flipped when neither side can castle, and the
    /// white king is on the lower half of the board.
    ///
    /// # Arguments
    ///
    /// * `castling_rights` - A byte slice representing the castling rights.
    ///
    /// # Returns
    ///
    /// * `bool` - `true` if the board should be flipped, `false` otherwise.
    pub fn needs_flipping(&self, castling_rights: &[u8]) -> bool {
        // never flip if either side can castle
        if castling_rights != b"-" {
            return false;
        }

        for y in 0..8 {
            for x in 0..4 {
                if self.bytes[y * 8 + x] == b'K' {
                    return true;
                }
            }
        }

        false
    }

    /// Flips a chessboard horizontally and returns the flipped en passant square.
    ///
    /// This method takes a mutable reference to a `Board` object and an en passant
    /// square byte slice, flips the board horizontally, and returns the flipped
    /// en passant square as a byte vector.
    ///
    /// # Arguments
    ///
    /// * `eps` - A byte slice representing the en passant square.
    ///
    /// # Returns
    ///
    /// * `Vec<u8>` - A byte vector containing the flipped en passant square.
    pub fn flip(&mut self, eps: &[u8]) -> Vec<u8> {
        // flip the board horizontally
        for y in 0..4 {
            for x in 0..8 {
                let index1 = y * 8 + x;
                let index2 = (7 - y) * 8 + x;
                self.bytes.swap(index1, index2);
            }
        }

        let mut flipped_eps = vec![];

        if eps != b"-" {
            let epsc = eps[0] - b'a';
            let flipped_epsc = b'a' + (7 - epsc);
            flipped_eps.push(flipped_epsc);
        }

        flipped_eps
    }
}

impl std::fmt::Display for ByteBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", String::from_utf8_lossy(&self.bytes))
    }
}

/// Inverts the color of a chess piece character by switching its case.
///
/// This function takes a character representing a chess piece and returns the
/// corresponding character for the piece with the opposite color. If the input
/// character is not a valid chess piece character, it returns the input character
/// unchanged.
///
/// # Arguments
///
/// * `c` - A character representing a chess piece ("PNBRQK" or lowercase).
///
/// # Returns
///
/// * `char` - The character representing the chess piece with the opposite color.
#[inline]
fn invert_color(c: u8) -> u8 {
    if (c as char).is_ascii_alphabetic() {
        c ^ 0b0010_0000
    } else {
        c
    }
}

// A constant table of 64-bit values used in the `gen_hash` function.
const TBL2: [u32; 64] = [
    0x3100d2bf, 0x3118e3de, 0x34ab1372, 0x2807a847, 0x1633f566, 0x2143b359, 0x26d56488, 0x3b9e6f59,
    0x37755656, 0x3089ca7b, 0x18e92d85, 0x0cd0e9d8, 0x1a9e3b54, 0x3eaa902f, 0x0d9bfaae, 0x2f32b45b,
    0x31ed6102, 0x3d3c8398, 0x146660e3, 0x0f8d4b76, 0x02c77a5f, 0x146c8799, 0x1c47f51f, 0x249f8f36,
    0x24772043, 0x1fbc1e4d, 0x1e86b3fa, 0x37df36a6, 0x16ed30e4, 0x02c3148e, 0x216e5929, 0x0636b34e,
    0x317f9f56, 0x15f09d70, 0x131026fb, 0x38c784b1, 0x29ac3305, 0x2b485dc5, 0x3c049ddc, 0x35a9fbcd,
    0x31d5373b, 0x2b246799, 0x0a2923d3, 0x08a96e9d, 0x30031a9f, 0x08f525b5, 0x33611c06, 0x2409db98,
    0x0ca4feb2, 0x1000b71e, 0x30566e32, 0x39447d31, 0x194e3752, 0x08233a95, 0x0f38fe36, 0x29c7cd57,
    0x0f7b3a39, 0x328e8a16, 0x1e7d1388, 0x0fba78f5, 0x274c7e7c, 0x1e8be65c, 0x2fa0b0bb, 0x1eb6c371,
];

/// Returns a colored string representation of a UCI move according to the recommendation and NAGs.
///
/// This function takes a recommendation value, NAGs, and a UCI move as input.
/// If the recommendation ix 0xa4, the move will be colored green.
/// If the recommendation is 0x80, the move will be colored green, unless the NAGs
/// include the '?' character, in which case the move will be colored blue.
/// If the recommendation is 0x40, the move will be colored red.
/// For any other recommendation, the UCI move will not be colored.
///
/// # Arguments
///
/// * `uci` - A `shakmaty::uci::Uci` representing the UCI move.
/// * `nag` - An `Option<Nag>` containing the NAG for the move.
/// * `recommendation` - An unsigned 8-bit integer representing the recommendation value.
pub fn colored_uci(uci: &Uci, nag: &Option<Nag>, recommendation: u8) -> String {
    let is_question_mark = nag.map(|n| n.is_question_mark()).unwrap_or(false);

    match recommendation {
        0xa4 => style(uci.to_string()).green().to_string(),
        0x80 => {
            if is_question_mark {
                style(uci.to_string()).blue().to_string()
            } else {
                style(uci.to_string()).green().to_string()
            }
        }
        0x40 => style(uci.to_string()).red().to_string(),
        _ => uci.to_string(),
    }
}

/// Searches for a specific chess piece on the board and returns its position.
///
/// This function searches for the given `piece` character in the `board` string
/// and returns the position of the `num`-th occurrence of the piece.
/// Board positions are represented as i32 values (0 to 63).
///
/// # Arguments
///
/// * `board` - A string representing the chessboard, with each character
///   representing a piece or an empty square.
/// * `piece` - The character representing the chess piece to search for.
/// * `num` - The occurrence number of the piece to search for.
///
/// # Returns
///
/// * `Ok(i32)` - The position of the `num`-th occurrence of `piece` on the board.
/// * `Err(Error)` - An error if the piece is not found.
pub fn find_piece(board: &str, piece: char, num: i32) -> Result<i32, Error> {
    let mut occurrence = 0;

    // Use the rev() function to reverse the iterator, which effectively
    // starts iterating from the end of the board. This is beneficial because
    // we're interested in the most recently placed pieces.
    for (i, ch) in board.chars().rev().enumerate() {
        // Check if the current character matches the target piece
        if ch == piece {
            // If a match is found, increment the occurrence counter
            occurrence += 1;
            // If we have found the desired occurrence of the piece,
            // return its position, which we calculate as the total length
            // of the board minus the current index in the reversed iterator.
            // This gives us the position in the original, non-reversed board.
            if occurrence == num {
                return Ok((board.len() - 1 - i) as i32);
            }
        }
    }

    // If we reach this point, we have iterated through the entire board
    // without finding the desired occurrence of the piece. Therefore, we return an error.
    Err(Error::from(ErrorKind::InvalidInput))
}

/// Generates a hash value for the input slice of i8 integers.
///
/// This function takes a slice of i8 integers and generates a hash value
/// using a custom algorithm that incorporates the values in the `TBL2` constant.
///
/// # Arguments
///
/// * `ptr` - A slice of i8 integers to generate the hash value for.
/// * `len` - The length of the input slice.
///
/// # Returns
///
/// * `i32` - The generated hash value.
pub fn gen_hash(ptr: &[i8], len: usize) -> i32 {
    let mut hash: i32 = 0;
    let mut tmp: i16 = 0;

    for ch in ptr.iter().take(len) {
        let ch: i16 = *ch as i16;
        tmp += ((0x0f - (ch & 0x0f)) << 2) + 1;
        hash = hash.wrapping_add(TBL2[(tmp & 0x3f) as usize] as i32);
        tmp += ((0xf0 - (ch & 0xf0)) >> 2) + 1;
        hash = hash.wrapping_add(TBL2[(tmp & 0x3f) as usize] as i32);
    }

    hash
}

/// Decodes a FEN (Forsyth-Edwards Notation) string into a chessboard string.
///
/// This function converts a FEN string representing a chessboard position
/// into a simple 64-character string where each character represents a piece
/// or an empty square.
///
/// # Arguments
///
/// * `fen` - A FEN string representing the chessboard position.
///
/// # Returns
///
/// * `Ok(String)` - A 64-character string representing the chessboard.
/// * `Err(Error)` - An error if the input FEN string is invalid.
pub fn decode_fen_board(fen: &str) -> Result<String, Error> {
    let mut board = String::new();
    for ch in fen.chars() {
        match ch {
            'r' | 'n' | 'b' | 'q' | 'k' | 'p' | 'R' | 'N' | 'B' | 'Q' | 'K' | 'P' => {
                board.push(ch);
            }
            '8' => {
                board.push_str("        ");
            }
            '7' => {
                board.push_str("       ");
            }
            '6' => {
                board.push_str("      ");
            }
            '5' => {
                board.push_str("     ");
            }
            '4' => {
                board.push_str("    ");
            }
            '3' => {
                board.push_str("   ");
            }
            '2' => {
                board.push_str("  ");
            }
            '1' => {
                board.push(' ');
            }
            '/' => {
                // ignore
            }
            ' ' => {
                break;
            }
            _ => {
                return Err(Error::from(ErrorKind::InvalidInput));
            }
        }
    }

    Ok(board)
}

/// Inverts the colors of the pieces on the given chessboard.
///
/// This function takes a chessboard string and inverts the colors of the pieces
/// by changing the case of each character.
///
/// # Arguments
///
/// * `board` - A 64-character string representing the chessboard.
///
/// # Returns
///
/// * `String` - A new 64-character string representing the inverted chessboard.
pub fn invert_board(board: &str) -> String {
    let mut chars: Vec<char> = board.chars().collect();

    // flip the board and invert the colors in the same loop
    for y in 0..4 {
        for x in 0..8 {
            let index1 = y * 8 + x;
            let index2 = (7 - y) * 8 + x;

            let inverted_char1 = invert_color2(chars[index1]);
            chars[index1] = invert_color2(chars[index2]);
            chars[index2] = inverted_char1;
        }
    }

    chars.iter().collect()
}

/// Inverts the color of a chess piece character by switching its case.
///
/// This function takes a character representing a chess piece and returns the
/// corresponding character for the piece with the opposite color. If the input
/// character is not a valid chess piece character, it returns the input character
/// unchanged.
///
/// # Arguments
///
/// * `c` - A character representing a chess piece ("PNBRQK" or lowercase).
///
/// # Returns
///
/// * `char` - The character representing the chess piece with the opposite color.
fn invert_color2(c: char) -> char {
    if c.is_ascii_alphabetic() {
        (c as u8 ^ 0b0010_0000) as char
    } else {
        c
    }
}

/// Determines if a chessboard should be flipped based on the castling rights.
///
/// This function checks if the given chessboard should be flipped based on the
/// castling rights. A board is flipped when neither side can castle, and the
/// white king is on the lower half of the board.
///
/// # Arguments
///
/// * `board` - A 64-character string representing the chessboard.
/// * `castling_rights` - A string representing the castling rights.
///
/// # Returns
///
/// * `bool` - `true` if the board should be flipped, `false` otherwise.
pub fn needs_flipping(board: &str, castling_rights: &str) -> bool {
    // never flip if either side can castle
    if castling_rights != "-" {
        return false;
    }

    let board = board.as_bytes();

    for y in 0..8 {
        for x in 0..4 {
            if board[y * 8 + x] == b'K' {
                return true;
            }
        }
    }

    false
}

/// Flips a chessboard and en passant square.
///
/// This function takes a chessboard string and an en passant square string,
/// flips the board vertically, and returns a tuple containing the flipped
/// board and the flipped en passant square.
///
/// # Arguments
///
/// * `board` - A 64-character string representing the chessboard.
/// * `eps` - A string representing the en passant square.
///
/// # Returns
///
/// * `(String, String)` - A tuple containing the flipped board and the
///   flipped en passant square.
pub fn flip_board(board: &str, eps: &str) -> (String, String) {
    let mut chars: Vec<char> = board.chars().collect();

    // flip the board
    for y in 0..4 {
        for x in 0..8 {
            chars.swap(y * 8 + x, (7 - y) * 8 + x)
        }
    }

    let flipped_board = chars.iter().collect();
    let mut flipped_eps = String::new();

    if eps != "-" {
        let epsc = eps.chars().next().unwrap() as u8 - b'a';
        let flipped_epsc = b'a' + (7 - epsc);
        flipped_eps = std::str::from_utf8(&[flipped_epsc]).unwrap().to_owned();
    }

    (flipped_board, flipped_eps)
}

/// A struct representing an encoded chess move.
///
/// This struct is used to store information about a chess move, including the
/// move encoding, the piece involved, the number of moves, and the directions
/// of the move (forward and right).
pub struct MoveEnc {
    /// A `char` representing the move encoding.
    pub encoding: char,
    /// A `char` representing the chess piece involved in the move.
    pub piece: char,
    /// An `i32` representing the number of moves.
    pub num: i32,
    /// An `i32` representing the forward direction of the move.
    pub forward: i32,
    /// An `i32` representing the right direction of the move.
    pub right: i32,
}

/// A constant representing the maximum number of elements in the `MOVETABLE`.
pub const MOVETABLE_MAX: usize = 166;

/// A static array of `MoveEnc` structs representing a table of encoded chess moves.
///
/// This table is used to store information about encoded chess moves for use
/// in move generation and validation.
pub static MOVETABLE: [MoveEnc; MOVETABLE_MAX] = [
    MoveEnc {
        encoding: 0x00 as char,
        piece: 'P',
        num: 5,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x01 as char,
        piece: 'N',
        num: 2,
        forward: -1,
        right: -2,
    },
    MoveEnc {
        encoding: 0x03 as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 2,
    },
    MoveEnc {
        encoding: 0x04 as char,
        piece: 'P',
        num: 2,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x05 as char,
        piece: 'Q',
        num: 1,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x06 as char,
        piece: 'P',
        num: 4,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x08 as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 4,
    },
    MoveEnc {
        encoding: 0x09 as char,
        piece: 'B',
        num: 2,
        forward: 6,
        right: 6,
    },
    MoveEnc {
        encoding: 0x0a as char,
        piece: 'K',
        num: 1,
        forward: -1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x0c as char,
        piece: 'P',
        num: 1,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x0d as char,
        piece: 'B',
        num: 1,
        forward: 3,
        right: 3,
    },
    MoveEnc {
        encoding: 0x0e as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 3,
    },
    MoveEnc {
        encoding: 0x0f as char,
        piece: 'N',
        num: 1,
        forward: -1,
        right: -2,
    },
    MoveEnc {
        encoding: 0x12 as char,
        piece: 'B',
        num: 1,
        forward: 7,
        right: 7,
    },
    MoveEnc {
        encoding: 0x13 as char,
        piece: 'K',
        num: 1,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x14 as char,
        piece: 'P',
        num: 8,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x15 as char,
        piece: 'B',
        num: 1,
        forward: 5,
        right: 5,
    },
    MoveEnc {
        encoding: 0x18 as char,
        piece: 'P',
        num: 7,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x1a as char,
        piece: 'Q',
        num: 2,
        forward: 6,
        right: 0,
    },
    MoveEnc {
        encoding: 0x1b as char,
        piece: 'B',
        num: 1,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x1d as char,
        piece: 'B',
        num: 2,
        forward: 7,
        right: 7,
    },
    MoveEnc {
        encoding: 0x21 as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 7,
    },
    MoveEnc {
        encoding: 0x22 as char,
        piece: 'B',
        num: 2,
        forward: 2,
        right: -2,
    },
    MoveEnc {
        encoding: 0x23 as char,
        piece: 'Q',
        num: 2,
        forward: 6,
        right: 6,
    },
    MoveEnc {
        encoding: 0x24 as char,
        piece: 'P',
        num: 8,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x26 as char,
        piece: 'B',
        num: 1,
        forward: 7,
        right: -7,
    },
    MoveEnc {
        encoding: 0x27 as char,
        piece: 'P',
        num: 3,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x28 as char,
        piece: 'Q',
        num: 1,
        forward: 5,
        right: 5,
    },
    MoveEnc {
        encoding: 0x29 as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 6,
    },
    MoveEnc {
        encoding: 0x2a as char,
        piece: 'N',
        num: 2,
        forward: -2,
        right: 1,
    },
    MoveEnc {
        encoding: 0x2d as char,
        piece: 'P',
        num: 6,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x2e as char,
        piece: 'B',
        num: 1,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x2f as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 1,
    },
    MoveEnc {
        encoding: 0x30 as char,
        piece: 'N',
        num: 2,
        forward: -2,
        right: -1,
    },
    MoveEnc {
        encoding: 0x31 as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 3,
    },
    MoveEnc {
        encoding: 0x32 as char,
        piece: 'B',
        num: 2,
        forward: 5,
        right: 5,
    },
    MoveEnc {
        encoding: 0x34 as char,
        piece: 'N',
        num: 1,
        forward: 2,
        right: 1,
    },
    MoveEnc {
        encoding: 0x36 as char,
        piece: 'N',
        num: 1,
        forward: 1,
        right: 2,
    },
    MoveEnc {
        encoding: 0x37 as char,
        piece: 'Q',
        num: 1,
        forward: 4,
        right: 0,
    },
    MoveEnc {
        encoding: 0x38 as char,
        piece: 'Q',
        num: 2,
        forward: 4,
        right: -4,
    },
    MoveEnc {
        encoding: 0x39 as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 5,
    },
    MoveEnc {
        encoding: 0x3a as char,
        piece: 'B',
        num: 1,
        forward: 6,
        right: 6,
    },
    MoveEnc {
        encoding: 0x3b as char,
        piece: 'Q',
        num: 2,
        forward: 5,
        right: -5,
    },
    MoveEnc {
        encoding: 0x3c as char,
        piece: 'B',
        num: 1,
        forward: 5,
        right: -5,
    },
    MoveEnc {
        encoding: 0x41 as char,
        piece: 'Q',
        num: 2,
        forward: 5,
        right: 5,
    },
    MoveEnc {
        encoding: 0x42 as char,
        piece: 'Q',
        num: 1,
        forward: 7,
        right: -7,
    },
    MoveEnc {
        encoding: 0x44 as char,
        piece: 'K',
        num: 1,
        forward: -1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x45 as char,
        piece: 'Q',
        num: 1,
        forward: 3,
        right: 3,
    },
    MoveEnc {
        encoding: 0x4a as char,
        piece: 'P',
        num: 8,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0x4b as char,
        piece: 'Q',
        num: 1,
        forward: 5,
        right: -5,
    },
    MoveEnc {
        encoding: 0x4c as char,
        piece: 'N',
        num: 2,
        forward: 2,
        right: 1,
    },
    MoveEnc {
        encoding: 0x4d as char,
        piece: 'Q',
        num: 2,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x50 as char,
        piece: 'R',
        num: 1,
        forward: 6,
        right: 0,
    },
    MoveEnc {
        encoding: 0x52 as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 6,
    },
    MoveEnc {
        encoding: 0x54 as char,
        piece: 'B',
        num: 2,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x55 as char,
        piece: 'P',
        num: 3,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x5c as char,
        piece: 'P',
        num: 7,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x5f as char,
        piece: 'P',
        num: 5,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0x61 as char,
        piece: 'Q',
        num: 1,
        forward: 6,
        right: 6,
    },
    MoveEnc {
        encoding: 0x62 as char,
        piece: 'P',
        num: 2,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0x63 as char,
        piece: 'Q',
        num: 2,
        forward: 7,
        right: -7,
    },
    MoveEnc {
        encoding: 0x66 as char,
        piece: 'B',
        num: 1,
        forward: 3,
        right: -3,
    },
    MoveEnc {
        encoding: 0x67 as char,
        piece: 'K',
        num: 1,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x69 as char,
        piece: 'R',
        num: 2,
        forward: 7,
        right: 0,
    },
    MoveEnc {
        encoding: 0x6a as char,
        piece: 'B',
        num: 1,
        forward: 4,
        right: 4,
    },
    MoveEnc {
        /* short castling */
        encoding: 0x6b as char,
        piece: 'K',
        num: 1,
        forward: 0,
        right: 2,
    },
    MoveEnc {
        encoding: 0x6e as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 5,
    },
    MoveEnc {
        encoding: 0x6f as char,
        piece: 'Q',
        num: 2,
        forward: 7,
        right: 7,
    },
    MoveEnc {
        encoding: 0x72 as char,
        piece: 'B',
        num: 2,
        forward: 7,
        right: -7,
    },
    MoveEnc {
        encoding: 0x74 as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 2,
    },
    MoveEnc {
        encoding: 0x79 as char,
        piece: 'B',
        num: 2,
        forward: 6,
        right: -6,
    },
    MoveEnc {
        encoding: 0x7a as char,
        piece: 'R',
        num: 1,
        forward: 3,
        right: 0,
    },
    MoveEnc {
        encoding: 0x7b as char,
        piece: 'R',
        num: 2,
        forward: 6,
        right: 0,
    },
    MoveEnc {
        encoding: 0x7c as char,
        piece: 'P',
        num: 3,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x7d as char,
        piece: 'R',
        num: 2,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x7e as char,
        piece: 'Q',
        num: 1,
        forward: 3,
        right: -3,
    },
    MoveEnc {
        encoding: 0x7f as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 1,
    },
    MoveEnc {
        encoding: 0x80 as char,
        piece: 'Q',
        num: 1,
        forward: 6,
        right: -6,
    },
    MoveEnc {
        encoding: 0x81 as char,
        piece: 'R',
        num: 1,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0x82 as char,
        piece: 'P',
        num: 6,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x85 as char,
        piece: 'N',
        num: 1,
        forward: 2,
        right: -1,
    },
    MoveEnc {
        encoding: 0x86 as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 7,
    },
    MoveEnc {
        encoding: 0x87 as char,
        piece: 'R',
        num: 1,
        forward: 5,
        right: 0,
    },
    MoveEnc {
        encoding: 0x8a as char,
        piece: 'N',
        num: 1,
        forward: -2,
        right: 1,
    },
    MoveEnc {
        encoding: 0x8b as char,
        piece: 'P',
        num: 1,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x8c as char,
        piece: 'K',
        num: 1,
        forward: -1,
        right: -1,
    },
    MoveEnc {
        encoding: 0x8e as char,
        piece: 'Q',
        num: 2,
        forward: 2,
        right: -2,
    },
    MoveEnc {
        encoding: 0x8f as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 7,
    },
    MoveEnc {
        encoding: 0x92 as char,
        piece: 'Q',
        num: 2,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x94 as char,
        piece: 'Q',
        num: 1,
        forward: 3,
        right: 0,
    },
    MoveEnc {
        encoding: 0x96 as char,
        piece: 'P',
        num: 2,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0x97 as char,
        piece: 'K',
        num: 1,
        forward: 0,
        right: -1,
    },
    MoveEnc {
        encoding: 0x98 as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 3,
    },
    MoveEnc {
        encoding: 0x99 as char,
        piece: 'R',
        num: 1,
        forward: 4,
        right: 0,
    },
    MoveEnc {
        encoding: 0x9a as char,
        piece: 'Q',
        num: 1,
        forward: 6,
        right: 0,
    },
    MoveEnc {
        encoding: 0x9b as char,
        piece: 'P',
        num: 3,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0x9d as char,
        piece: 'Q',
        num: 1,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0x9f as char,
        piece: 'B',
        num: 2,
        forward: 4,
        right: -4,
    },
    MoveEnc {
        encoding: 0xa0 as char,
        piece: 'Q',
        num: 2,
        forward: 3,
        right: 0,
    },
    MoveEnc {
        encoding: 0xa2 as char,
        piece: 'Q',
        num: 1,
        forward: 2,
        right: 2,
    },
    MoveEnc {
        encoding: 0xa3 as char,
        piece: 'P',
        num: 8,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0xa5 as char,
        piece: 'R',
        num: 2,
        forward: 5,
        right: 0,
    },
    MoveEnc {
        encoding: 0xa9 as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 2,
    },
    MoveEnc {
        encoding: 0xab as char,
        piece: 'Q',
        num: 2,
        forward: 6,
        right: -6,
    },
    MoveEnc {
        encoding: 0xad as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 4,
    },
    MoveEnc {
        encoding: 0xae as char,
        piece: 'Q',
        num: 2,
        forward: 3,
        right: 3,
    },
    MoveEnc {
        encoding: 0xb0 as char,
        piece: 'Q',
        num: 2,
        forward: 4,
        right: 0,
    },
    MoveEnc {
        encoding: 0xb1 as char,
        piece: 'P',
        num: 6,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xb2 as char,
        piece: 'B',
        num: 1,
        forward: 6,
        right: -6,
    },
    MoveEnc {
        encoding: 0xb5 as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 5,
    },
    MoveEnc {
        encoding: 0xb7 as char,
        piece: 'Q',
        num: 1,
        forward: 5,
        right: 0,
    },
    MoveEnc {
        encoding: 0xb9 as char,
        piece: 'B',
        num: 2,
        forward: 3,
        right: 3,
    },
    MoveEnc {
        encoding: 0xbb as char,
        piece: 'P',
        num: 5,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0xbc as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 5,
    },
    MoveEnc {
        encoding: 0xbd as char,
        piece: 'Q',
        num: 2,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xbe as char,
        piece: 'K',
        num: 1,
        forward: 0,
        right: 1,
    },
    MoveEnc {
        encoding: 0xc1 as char,
        piece: 'B',
        num: 1,
        forward: 2,
        right: 2,
    },
    MoveEnc {
        encoding: 0xc2 as char,
        piece: 'B',
        num: 2,
        forward: 2,
        right: 2,
    },
    MoveEnc {
        encoding: 0xc3 as char,
        piece: 'B',
        num: 1,
        forward: 2,
        right: -2,
    },
    MoveEnc {
        encoding: 0xc4 as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 1,
    },
    MoveEnc {
        encoding: 0xc5 as char,
        piece: 'R',
        num: 2,
        forward: 4,
        right: 0,
    },
    MoveEnc {
        encoding: 0xc6 as char,
        piece: 'Q',
        num: 2,
        forward: 5,
        right: 0,
    },
    MoveEnc {
        encoding: 0xc7 as char,
        piece: 'P',
        num: 7,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xc8 as char,
        piece: 'P',
        num: 7,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xc9 as char,
        piece: 'Q',
        num: 2,
        forward: 7,
        right: 0,
    },
    MoveEnc {
        encoding: 0xca as char,
        piece: 'B',
        num: 2,
        forward: 3,
        right: -3,
    },
    MoveEnc {
        encoding: 0xcb as char,
        piece: 'P',
        num: 6,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0xcc as char,
        piece: 'B',
        num: 2,
        forward: 5,
        right: -5,
    },
    MoveEnc {
        encoding: 0xcd as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 2,
    },
    MoveEnc {
        encoding: 0xcf as char,
        piece: 'P',
        num: 4,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0xd1 as char,
        piece: 'P',
        num: 2,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xd2 as char,
        piece: 'N',
        num: 2,
        forward: 1,
        right: 2,
    },
    MoveEnc {
        encoding: 0xd3 as char,
        piece: 'N',
        num: 2,
        forward: 1,
        right: -2,
    },
    MoveEnc {
        encoding: 0xd7 as char,
        piece: 'Q',
        num: 1,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xd8 as char,
        piece: 'R',
        num: 2,
        forward: 0,
        right: 6,
    },
    MoveEnc {
        encoding: 0xd9 as char,
        piece: 'Q',
        num: 1,
        forward: 2,
        right: -2,
    },
    MoveEnc {
        encoding: 0xda as char,
        piece: 'N',
        num: 1,
        forward: -2,
        right: -1,
    },
    MoveEnc {
        encoding: 0xdb as char,
        piece: 'P',
        num: 1,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xde as char,
        piece: 'P',
        num: 5,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xdf as char,
        piece: 'K',
        num: 1,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xe0 as char,
        piece: 'N',
        num: 2,
        forward: -1,
        right: 2,
    },
    MoveEnc {
        encoding: 0xe1 as char,
        piece: 'R',
        num: 1,
        forward: 7,
        right: 0,
    },
    MoveEnc {
        encoding: 0xe3 as char,
        piece: 'R',
        num: 2,
        forward: 3,
        right: 0,
    },
    MoveEnc {
        encoding: 0xe5 as char,
        piece: 'Q',
        num: 1,
        forward: 0,
        right: 4,
    },
    MoveEnc {
        encoding: 0xe6 as char,
        piece: 'P',
        num: 4,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xe7 as char,
        piece: 'Q',
        num: 1,
        forward: 4,
        right: 4,
    },
    MoveEnc {
        encoding: 0xe8 as char,
        piece: 'R',
        num: 1,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xe9 as char,
        piece: 'N',
        num: 1,
        forward: -1,
        right: 2,
    },
    MoveEnc {
        encoding: 0xeb as char,
        piece: 'P',
        num: 4,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0xec as char,
        piece: 'P',
        num: 1,
        forward: 1,
        right: 0,
    },
    MoveEnc {
        encoding: 0xed as char,
        piece: 'Q',
        num: 1,
        forward: 7,
        right: 7,
    },
    MoveEnc {
        encoding: 0xee as char,
        piece: 'Q',
        num: 2,
        forward: 1,
        right: -1,
    },
    MoveEnc {
        encoding: 0xef as char,
        piece: 'R',
        num: 1,
        forward: 0,
        right: 4,
    },
    MoveEnc {
        encoding: 0xf0 as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 7,
    },
    MoveEnc {
        encoding: 0xf1 as char,
        piece: 'Q',
        num: 1,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        encoding: 0xf3 as char,
        piece: 'N',
        num: 2,
        forward: 2,
        right: -1,
    },
    MoveEnc {
        encoding: 0xf4 as char,
        piece: 'R',
        num: 2,
        forward: 2,
        right: 0,
    },
    MoveEnc {
        encoding: 0xf5 as char,
        piece: 'B',
        num: 2,
        forward: 1,
        right: 1,
    },
    MoveEnc {
        /* long castling */
        encoding: 0xf6 as char,
        piece: 'K',
        num: 1,
        forward: 0,
        right: -2,
    },
    MoveEnc {
        encoding: 0xf7 as char,
        piece: 'N',
        num: 1,
        forward: 1,
        right: -2,
    },
    MoveEnc {
        encoding: 0xf8 as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 1,
    },
    MoveEnc {
        encoding: 0xf9 as char,
        piece: 'Q',
        num: 2,
        forward: 6,
        right: 0,
    },
    MoveEnc {
        encoding: 0xfa as char,
        piece: 'Q',
        num: 2,
        forward: 0,
        right: 3,
    },
    MoveEnc {
        encoding: 0xfb as char,
        piece: 'Q',
        num: 2,
        forward: 2,
        right: 2,
    },
    MoveEnc {
        encoding: 0xfd as char,
        piece: 'Q',
        num: 1,
        forward: 7,
        right: 0,
    },
    MoveEnc {
        encoding: 0xfe as char,
        piece: 'Q',
        num: 2,
        forward: 3,
        right: -3,
    },
];

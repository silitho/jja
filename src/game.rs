//
// jja: swiss army knife for chess file formats
// src/game.rs: Chess game representation
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    error::Error,
    fmt::{self, Display, Formatter},
};

use shakmaty::{fen::Fen, san::SanPlus, CastlingMode, Chess, Color, EnPassantMode, Move, Position};

use crate::tr;

/// Maximum length of a movetext line in PGN export format.
const PGN_LINE_LENGTH: usize = 79;

/// A (possibly partial) calendar date of a game or an event.
///
/// Unknown components are zero, e.g. `1972.??.??` is `{ year: 1972, month: 0, day: 0 }`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct GameDate {
    /// Year, zero if unknown.
    pub year: u16,
    /// Month in range `1..=12`, zero if unknown.
    pub month: u8,
    /// Day in range `1..=31`, zero if unknown.
    pub day: u8,
}

impl GameDate {
    /// Returns true if no component of the date is known.
    pub fn is_unknown(&self) -> bool {
        self.year == 0 && self.month == 0 && self.day == 0
    }
}

impl Display for GameDate {
    /// Formats the date in PGN format, e.g. `1972.07.11` or `1972.??.??`.
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if self.year == 0 {
            write!(f, "????")?;
        } else {
            write!(f, "{:04}", self.year)?;
        }
        if self.month == 0 {
            write!(f, ".??")?;
        } else {
            write!(f, ".{:02}", self.month)?;
        }
        if self.day == 0 {
            write!(f, ".??")
        } else {
            write!(f, ".{:02}", self.day)
        }
    }
}

/// The result of a game.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum GameResult {
    /// Unknown or ongoing game, `*` in PGN.
    #[default]
    Unknown,
    /// White won, `1-0` in PGN.
    WhiteWins,
    /// Black won, `0-1` in PGN.
    BlackWins,
    /// The game was drawn, `1/2-1/2` in PGN.
    Draw,
}

impl Display for GameResult {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            GameResult::Unknown => "*",
            GameResult::WhiteWins => "1-0",
            GameResult::BlackWins => "0-1",
            GameResult::Draw => "1/2-1/2",
        })
    }
}

/// A move of a game together with its annotations.
#[derive(Clone, Debug, Default)]
pub struct GameNode {
    /// The move, `None` for a null move.
    pub mov: Option<Move>,
    /// Numeric Annotation Glyphs of the move.
    pub nags: Vec<u8>,
    /// Comment after the move, empty if there is none.
    pub comment: String,
    /// Alternatives to this move, in order.
    pub variations: Vec<GameLine>,
}

/// A sequence of moves, the main line or a variation.
#[derive(Clone, Debug, Default)]
pub struct GameLine {
    /// Comment before the first move of the line, empty if there is none.
    pub comment: String,
    /// Moves of the line.
    pub nodes: Vec<GameNode>,
}

impl GameLine {
    /// Returns true if the line has neither moves nor a comment.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty() && self.comment.is_empty()
    }
}

/// A chess game with its header and its move tree.
#[derive(Clone, Debug, Default)]
pub struct Game {
    /// Event tag.
    pub event: String,
    /// Site tag.
    pub site: String,
    /// Date tag.
    pub date: GameDate,
    /// Round tag.
    pub round: String,
    /// White tag.
    pub white: String,
    /// Black tag.
    pub black: String,
    /// Result tag.
    pub result: GameResult,
    /// Elo rating of the white player, zero if unknown.
    pub white_elo: u16,
    /// Elo rating of the black player, zero if unknown.
    pub black_elo: u16,
    /// ECO code, e.g. `B33`, empty if unknown.
    pub eco: String,
    /// `EventDate` tag.
    pub event_date: GameDate,
    /// Scid style flags of the game, see `ScidFlags` in the README.
    pub flags: String,
    /// Additional tag pairs in order.
    pub tags: Vec<(String, String)>,
    /// Start position, `None` for the standard starting position.
    pub setup: Option<Chess>,
    /// The main line of the game.
    pub line: GameLine,
    /// Errors detected while reading the game.
    ///
    /// A game with errors is kept up to the point of the error, the moves which could not
    /// be read are dropped or, if possible, kept in a comment.
    pub errors: Vec<String>,
}

/// An error which may occur when a game is converted to PGN.
#[derive(Debug)]
pub enum PgnError {
    /// A null move was played while the side to move is in check.
    NullMoveInCheck,
}

impl Display for PgnError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            PgnError::NullMoveInCheck => write!(f, "{}", tr!("null move in check")),
        }
    }
}

impl Error for PgnError {}

impl Game {
    /// Adds an error which prevents reading the start position and the moves of the game:
    /// the start position and the moves are dropped and the error is noted in the comment
    /// at the start of the game.
    pub fn moves_error(&mut self, err: String) {
        self.setup = None;
        self.line = GameLine {
            comment: tr!("Error: {}, the moves could not be read.", err),
            nodes: Vec::new(),
        };
        self.errors.push(err);
    }

    /// Converts the game into PGN export format.
    ///
    /// The tag pairs are written in the order of the Seven Tag Roster, followed by the
    /// optional standard tags, the additional tags, and the `SetUp`, `FEN` and, for Chess960
    /// games, `Variant` tags. The movetext is wrapped at 79 characters and includes the
    /// variations, comments and NAGs of the game. The result is terminated by an empty line.
    pub fn to_pgn(&self) -> Result<String, PgnError> {
        let mut pgn = String::new();

        write_tag(&mut pgn, "Event", &self.event);
        write_tag(&mut pgn, "Site", &self.site);
        write_tag(&mut pgn, "Date", &self.date.to_string());
        write_tag(&mut pgn, "Round", &self.round);
        write_tag(&mut pgn, "White", &self.white);
        write_tag(&mut pgn, "Black", &self.black);
        write_tag(&mut pgn, "Result", &self.result.to_string());
        if self.white_elo != 0 {
            write_tag(&mut pgn, "WhiteElo", &self.white_elo.to_string());
        }
        if self.black_elo != 0 {
            write_tag(&mut pgn, "BlackElo", &self.black_elo.to_string());
        }
        if !self.eco.is_empty() {
            write_tag(&mut pgn, "ECO", &self.eco);
        }
        if !self.event_date.is_unknown() {
            write_tag(&mut pgn, "EventDate", &self.event_date.to_string());
        }
        for (name, value) in &self.tags {
            write_tag(&mut pgn, name, value);
        }
        if let Some(ref setup) = self.setup {
            if setup.castles().mode() == CastlingMode::Chess960 {
                write_tag(&mut pgn, "Variant", "Chess960");
            }
            write_tag(&mut pgn, "SetUp", "1");
            write_tag(
                &mut pgn,
                "FEN",
                &Fen::from_position(setup, EnPassantMode::Legal).to_string(),
            );
        }
        pgn.push('\n');

        let start = self.setup.clone().unwrap_or_default();
        let ply = (start.fullmoves().get() - 1) * 2 + u32::from(start.turn() == Color::Black);
        let mut movetext = Movetext::default();
        movetext.line(&self.line, &start, ply)?;
        movetext.token(&self.result.to_string());
        pgn.push_str(&movetext.text);
        pgn.push_str("\n\n");

        Ok(pgn)
    }
}

/// Writes a tag pair, escaping the value as required by the PGN standard.
fn write_tag(pgn: &mut String, name: &str, value: &str) {
    pgn.push('[');
    pgn.push_str(name);
    pgn.push_str(" \"");
    for c in value.chars() {
        match c {
            '\\' | '"' => {
                pgn.push('\\');
                pgn.push(c);
            }
            c if c.is_control() => pgn.push(' '),
            c => pgn.push(c),
        }
    }
    pgn.push_str("\"]\n");
}

/// Movetext of a game, wrapped into lines.
#[derive(Default)]
struct Movetext {
    /// The movetext.
    text: String,
    /// Number of characters in the last line of the movetext.
    column: usize,
    /// Text to prepend to the next token.
    prefix: String,
    /// Number of open variations, whose closing parentheses may follow the next token.
    depth: usize,
}

impl Movetext {
    /// Appends a token, starting a new line if the token does not fit into the current one.
    ///
    /// Room is kept for the closing parentheses of the open variations, which are glued to
    /// the last token of a variation.
    fn token(&mut self, token: &str) {
        let prefix = std::mem::take(&mut self.prefix);
        let len = prefix.chars().count() + token.chars().count();
        if self.column > 0 {
            if self.column + 1 + len + self.depth > PGN_LINE_LENGTH {
                self.text.push('\n');
                self.column = 0;
                // A line starting with `%` is an escape line which PGN readers ignore, and a
                // line starting with `[` is mistaken for a tag pair by some readers. Such
                // words can only come from comments, where a leading space is harmless.
                if prefix.is_empty() && (token.starts_with('%') || token.starts_with('[')) {
                    self.text.push(' ');
                    self.column += 1;
                }
            } else {
                self.text.push(' ');
                self.column += 1;
            }
        }
        self.text.push_str(&prefix);
        self.text.push_str(token);
        self.column += len;
    }

    /// Appends a comment, unless it is empty.
    ///
    /// Comments can not contain a closing brace in PGN, so braces are replaced with
    /// parentheses. Runs of whitespace are collapsed so that the comment can be wrapped.
    fn comment(&mut self, comment: &str) {
        let mut words = comment.split_whitespace().peekable();
        let mut first = true;
        while let Some(word) = words.next() {
            let mut token = String::with_capacity(word.len() + 2);
            if first {
                token.push('{');
                first = false;
            }
            token.extend(word.chars().map(|c| match c {
                '{' => '(',
                '}' => ')',
                c => c,
            }));
            if words.peek().is_none() {
                token.push('}');
            }
            self.token(&token);
        }
    }

    /// Appends a line of moves which starts at `position` at the given ply.
    fn line(&mut self, line: &GameLine, position: &Chess, mut ply: u32) -> Result<(), PgnError> {
        self.comment(&line.comment);

        let mut position = position.clone();
        let mut number = true;
        for node in &line.nodes {
            let fullmove = ply / 2 + 1;
            if ply % 2 == 0 {
                self.token(&format!("{fullmove}."));
            } else if number {
                self.token(&format!("{fullmove}..."));
            }

            let before = position.clone();
            match node.mov {
                Some(m) => {
                    let san = SanPlus::from_move_and_play_unchecked(&mut position, m);
                    self.token(&san.to_string());
                }
                None => {
                    position = position
                        .swap_turn()
                        .map_err(|_| PgnError::NullMoveInCheck)?;
                    self.token("--");
                }
            }
            for nag in &node.nags {
                self.token(&format!("${nag}"));
            }
            self.comment(&node.comment);
            number = !node.comment.trim().is_empty();

            for variation in &node.variations {
                if variation.nodes.is_empty() && variation.comment.trim().is_empty() {
                    continue;
                }
                // Glue the parentheses to the first and the last token of the variation.
                self.prefix.push('(');
                self.depth += 1;
                self.line(variation, &before, ply)?;
                self.depth -= 1;
                self.prefix.clear();
                self.text.push(')');
                self.column += 1;
                number = true;
            }

            ply += 1;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use shakmaty::{fen::Fen, san::San, CastlingMode};

    use super::*;

    fn node(position: &mut Chess, san: &str, comment: &str) -> GameNode {
        let m = san.parse::<San>().unwrap().to_move(position).unwrap();
        position.play_unchecked(m);
        GameNode {
            mov: Some(m),
            comment: comment.to_string(),
            ..GameNode::default()
        }
    }

    #[test]
    fn test_pgn_movetext() {
        let mut position = Chess::default();
        let e4 = node(&mut position, "e4", "best by test");
        let mut alt = Chess::default();
        let d4 = node(&mut alt, "d4", "");
        let d5 = node(&mut alt, "d5", "");
        let mut e5 = node(&mut position, "e5", "");
        e5.nags.push(1);
        let mut e4 = e4;
        e4.variations.push(GameLine {
            comment: "or".to_string(),
            nodes: vec![d4, d5],
        });
        let nf3 = GameNode {
            mov: None,
            ..GameNode::default()
        };
        let game = Game {
            result: GameResult::Draw,
            white_elo: 2800,
            tags: vec![("Annotator".to_string(), "A \"B\" \\ C".to_string())],
            line: GameLine {
                comment: "start {x}".to_string(),
                nodes: vec![e4, e5, nf3],
            },
            ..Game::default()
        };

        assert_eq!(
            game.to_pgn().unwrap(),
            "[Event \"\"]\n[Site \"\"]\n[Date \"????.??.??\"]\n[Round \"\"]\n[White \"\"]\n\
             [Black \"\"]\n[Result \"1/2-1/2\"]\n[WhiteElo \"2800\"]\n\
             [Annotator \"A \\\"B\\\" \\\\ C\"]\n\n\
             {start (x)} 1. e4 {best by test} ({or} 1. d4 d5) 1... e5 $1 2. -- 1/2-1/2\n\n"
        );
    }

    #[test]
    fn test_pgn_setup() {
        let fen: Fen = "r1k4r/8/8/8/8/8/8/R1K4R b KQkq - 0 7".parse().unwrap();
        let setup: Chess = fen.into_position(CastlingMode::Chess960).unwrap();
        let mut position = setup.clone();
        let castle = node(&mut position, "O-O", "");
        let game = Game {
            setup: Some(setup),
            line: GameLine {
                comment: String::new(),
                nodes: vec![castle],
            },
            ..Game::default()
        };

        let pgn = game.to_pgn().unwrap();
        assert!(
            pgn.contains("[Variant \"Chess960\"]\n[SetUp \"1\"]\n[FEN \"r1k4r/8/8/8/8/8/8/R1K4R b")
        );
        assert!(pgn.ends_with("\n\n7... O-O *\n\n"));
    }

    #[test]
    fn test_pgn_wrap() {
        let mut position = Chess::default();
        let mut nodes = Vec::new();
        for san in ["Nf3", "Nf6", "Ng1", "Ng8"].iter().cycle().take(64) {
            nodes.push(node(&mut position, san, ""));
        }
        let game = Game {
            line: GameLine {
                comment: "word %escape [Tag ".repeat(20),
                nodes,
            },
            ..Game::default()
        };
        let pgn = game.to_pgn().unwrap();
        assert!(pgn.lines().all(|line| line.len() <= PGN_LINE_LENGTH));
        assert!(pgn
            .lines()
            .skip_while(|line| line.starts_with('['))
            .all(|line| !line.starts_with('%') && !line.starts_with('[')));
        assert!(pgn.replace('\n', " ").contains("32. Ng1 Ng8 *"));
    }
}

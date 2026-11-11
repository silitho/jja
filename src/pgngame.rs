//
// jja: swiss army knife for chess file formats
// src/pgngame.rs: Reading PGN games into the game representation
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    error::Error,
    fmt::{self, Display, Formatter},
    mem,
    ops::ControlFlow,
};

use pgn_reader::{KnownOutcome, Nag, Outcome, RawComment, RawTag, SanPlus, Skip, Visitor};
use shakmaty::{
    fen::Fen, san::San, CastlingMode, Chess, Color, EnPassantMode, Position, PositionError,
};

use crate::{
    game::{Game, GameDate, GameLine, GameNode, GameResult},
    tr,
};

/// A move of a PGN game which is not yet played on the board.
#[derive(Clone, Debug)]
pub struct PgnNode {
    /// The move in Standard Algebraic Notation.
    pub san: SanPlus,
    /// Numeric Annotation Glyphs of the move.
    pub nags: Vec<u8>,
    /// Comment after the move, empty if there is none.
    pub comment: String,
    /// Alternatives to this move, in order.
    pub variations: Vec<PgnLine>,
}

/// A line of moves of a PGN game, the main line or a variation.
#[derive(Clone, Debug, Default)]
pub struct PgnLine {
    /// Comment before the first move of the line, empty if there is none.
    pub comment: String,
    /// Moves of the line.
    pub nodes: Vec<PgnNode>,
}

/// A game as read from a PGN file, the moves are not yet validated.
///
/// Reading a game is cheap, the expensive part of validating the moves is done by
/// `PgnGame::into_game` which may be run in parallel.
#[derive(Clone, Debug, Default)]
pub struct PgnGame {
    /// Tag pairs in order.
    pub tags: Vec<(String, String)>,
    /// The main line of the game.
    pub line: PgnLine,
    /// The game termination marker of the movetext.
    pub outcome: Option<Outcome>,
}

/// An error which may occur when a PGN game is converted into a game.
#[derive(Debug)]
pub enum PgnGameError {
    /// The game is of an unsupported variant.
    UnsupportedVariant(String),
    /// The FEN tag is invalid.
    InvalidFen(String),
    /// A move is illegal.
    IllegalMove(String, String),
    /// A null move was played while the side to move is in check.
    NullMoveInCheck,
}

impl Display for PgnGameError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            PgnGameError::UnsupportedVariant(variant) => {
                write!(f, "{}", tr!("unsupported variant `{}'", variant))
            }
            PgnGameError::InvalidFen(fen) => write!(f, "{}", tr!("invalid FEN `{}'", fen)),
            PgnGameError::IllegalMove(san, fen) => {
                write!(f, "{}", tr!("illegal move `{}' in position `{}'", san, fen))
            }
            PgnGameError::NullMoveInCheck => write!(f, "{}", tr!("null move in check")),
        }
    }
}

impl Error for PgnGameError {}

/// Parses a PGN date such as `1972.07.11` or `1972.??.??`, unknown components are zero.
fn parse_date(value: &str) -> GameDate {
    let mut parts = value.trim().splitn(3, '.');
    let mut next = || {
        parts
            .next()
            .and_then(|part| part.parse::<u32>().ok())
            .unwrap_or(0)
    };
    let year = next();
    let month = next();
    let day = next();
    GameDate {
        year: if year > u32::from(u16::MAX) {
            0
        } else {
            year as u16
        },
        month: if month > 12 { 0 } else { month as u8 },
        day: if day > 31 { 0 } else { day as u8 },
    }
}

/// Decodes a tag value, `\\"` is a quote and `\\\\` is a backslash.
///
/// `RawTag::decode` of pgn-reader decodes an escaped backslash followed by an escaped
/// quote wrongly, hence the tag value is decoded here.
fn decode_tag(value: &[u8]) -> String {
    let mut decoded = Vec::with_capacity(value.len());
    let mut bytes = value.iter().copied().peekable();
    while let Some(b) = bytes.next() {
        if b == b'\\' {
            if let Some(next @ (b'\\' | b'"')) = bytes.peek().copied() {
                bytes.next();
                decoded.push(next);
                continue;
            }
        }
        decoded.push(b);
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

/// Parses a PGN result such as `1-0`.
fn parse_result(value: &str) -> Option<GameResult> {
    match value.trim() {
        "1-0" => Some(GameResult::WhiteWins),
        "0-1" => Some(GameResult::BlackWins),
        "1/2-1/2" => Some(GameResult::Draw),
        "*" => Some(GameResult::Unknown),
        _ => None,
    }
}

/// Returns `Some(true)` for Chess960, `Some(false)` for standard chess and `None` for other
/// variants.
fn parse_variant(value: &str) -> Option<bool> {
    let variant: String = value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    match variant.as_str() {
        "" | "standard" | "chess" | "normal" | "fromposition" => Some(false),
        "chess960" | "960" | "fischerandom" | "fischerrandom" | "frc" => Some(true),
        _ => None,
    }
}

/// Appends a comment to a comment, separated by a space.
///
/// Line breaks of PGN comments are not significant, all whitespace is collapsed into
/// single spaces.
fn append_comment(dest: &mut String, comment: &str) {
    for word in comment.split_whitespace() {
        if !dest.is_empty() {
            dest.push(' ');
        }
        dest.push_str(word);
    }
}

/// Writes moves which could not be played as PGN movetext, to be kept in a comment.
///
/// `ply` is the number of half moves played before the first move, counting from the
/// first move of the game.
fn write_moves(nodes: &[PgnNode], mut ply: u32, text: &mut String) {
    let mut number = true;
    for node in nodes {
        if !text.is_empty() {
            text.push(' ');
        }
        if ply % 2 == 0 {
            text.push_str(&format!("{}. ", ply / 2 + 1));
        } else if number {
            text.push_str(&format!("{}... ", ply / 2 + 1));
        }
        number = false;
        text.push_str(&node.san.to_string());
        for nag in &node.nags {
            text.push_str(&format!(" ${}", nag));
        }
        if !node.comment.is_empty() {
            text.push_str(" {");
            text.push_str(&node.comment);
            text.push('}');
            number = true;
        }
        for variation in &node.variations {
            text.push_str(" (");
            let mut inner = String::new();
            if !variation.comment.is_empty() {
                inner.push('{');
                inner.push_str(&variation.comment);
                inner.push('}');
            }
            write_moves(&variation.nodes, ply, &mut inner);
            text.push_str(&inner);
            text.push(')');
            number = true;
        }
        ply += 1;
    }
}

/// Plays a line of moves, converting it into a game line.
///
/// If a move can not be played, the error is added to `errors` and the line is cut at the
/// move: the moves from the move onwards are kept as PGN movetext in a comment, like
/// `pgn-extract --keepbroken` does.
fn play_line(line: PgnLine, mut pos: Chess, errors: &mut Vec<String>) -> GameLine {
    let mut result = GameLine {
        comment: line.comment,
        nodes: Vec::with_capacity(line.nodes.len()),
    };
    let mut nodes = line.nodes.into_iter();
    while let Some(node) = nodes.next() {
        let played = if node.san.san == San::Null {
            pos.clone()
                .swap_turn()
                .map(|next| (None, next))
                .map_err(|_| PgnGameError::NullMoveInCheck)
        } else {
            node.san
                .san
                .to_move(&pos)
                .map(|m| {
                    let mut next = pos.clone();
                    next.play_unchecked(m);
                    (Some(m), next)
                })
                .map_err(|_| {
                    PgnGameError::IllegalMove(
                        node.san.san.to_string(),
                        Fen::from_position(&pos, EnPassantMode::Legal).to_string(),
                    )
                })
        };
        let (mov, next) = match played {
            Ok(played) => played,
            Err(err) => {
                errors.push(err.to_string());
                let ply = (pos.fullmoves().get() - 1) * 2 + u32::from(pos.turn() == Color::Black);
                let mut rest = vec![node];
                rest.extend(nodes);
                let mut text = String::new();
                write_moves(&rest, ply, &mut text);
                let comment = match result.nodes.last_mut() {
                    Some(previous) => &mut previous.comment,
                    None => &mut result.comment,
                };
                append_comment(comment, &text);
                break;
            }
        };
        let variations = node
            .variations
            .into_iter()
            .map(|variation| play_line(variation, pos.clone(), errors))
            .collect();
        result.nodes.push(GameNode {
            mov,
            nags: node.nags,
            comment: node.comment,
            variations,
        });
        pos = next;
    }
    result
}

/// Parses a FEN, in Chess960 mode if `chess960` is true, otherwise in standard mode with
/// Chess960 as fallback. Invalid castling rights and en passant squares are ignored.
fn parse_fen(fen: &str, chess960: bool) -> Option<Chess> {
    let setup = Fen::from_ascii(fen.trim().as_bytes()).ok()?;
    let modes = if chess960 {
        &[CastlingMode::Chess960][..]
    } else {
        &[CastlingMode::Standard, CastlingMode::Chess960][..]
    };
    modes
        .iter()
        .find_map(|&mode| {
            setup
                .clone()
                .into_position(mode)
                .or_else(PositionError::ignore_invalid_ep_square)
                .ok()
        })
        .or_else(|| {
            setup
                .clone()
                .into_position(modes[0])
                .or_else(PositionError::ignore_invalid_castling_rights)
                .or_else(PositionError::ignore_invalid_ep_square)
                .ok()
        })
}

impl PgnGame {
    /// Validates the moves of the game and converts it into a game.
    ///
    /// Errors do not fail the conversion, they are stored in `Game::errors`: the game is kept
    /// up to an illegal move, see `play_line`. If the start position can not be set up,
    /// e.g. for an invalid FEN or an unsupported variant, the `SetUp`, `FEN` and `Variant`
    /// tags are kept as they are and all the moves are kept in a comment.
    ///
    /// The tags of the Seven Tag Roster, `WhiteElo`, `BlackElo`, `ECO` and `EventDate` are
    /// stored in their fields, `SetUp`, `FEN` and `Variant` determine the start position and
    /// all the other tags are kept in order.
    pub fn into_game(mut self) -> Game {
        let mut game = Game {
            event: "?".to_string(),
            site: "?".to_string(),
            round: "?".to_string(),
            white: "?".to_string(),
            black: "?".to_string(),
            ..Game::default()
        };
        let mut result = None;
        let mut fen = None;
        let mut chess960 = false;
        let mut error = None;
        // Tags describing the start position, kept as they are if it can not be set up.
        let mut setup_tags = Vec::new();
        for (name, value) in self.tags {
            match name.as_str() {
                "Event" => game.event = value,
                "Site" => game.site = value,
                "Date" => game.date = parse_date(&value),
                "Round" => game.round = value,
                "White" => game.white = value,
                "Black" => game.black = value,
                "Result" => result = parse_result(&value),
                "WhiteElo" => game.white_elo = value.trim().parse().unwrap_or(0),
                "BlackElo" => game.black_elo = value.trim().parse().unwrap_or(0),
                "ECO" => game.eco = value.trim().to_string(),
                "EventDate" => game.event_date = parse_date(&value),
                "SetUp" | "FEN" | "Variant" => {
                    if name == "FEN" {
                        fen = Some(value.clone());
                    } else if name == "Variant" {
                        match parse_variant(&value) {
                            Some(is_chess960) => chess960 = is_chess960,
                            None => error = Some(PgnGameError::UnsupportedVariant(value.clone())),
                        }
                    }
                    setup_tags.push((name, value));
                }
                _ => game.tags.push((name, value)),
            }
        }
        game.result = match (result, self.outcome) {
            (Some(result), _) if result != GameResult::Unknown => result,
            (_, Some(Outcome::Known(KnownOutcome::Decisive { winner }))) => match winner {
                Color::White => GameResult::WhiteWins,
                Color::Black => GameResult::BlackWins,
            },
            (_, Some(Outcome::Known(KnownOutcome::Draw))) => GameResult::Draw,
            _ => GameResult::Unknown,
        };

        let start = match (&error, fen) {
            (None, Some(fen)) => match parse_fen(&fen, chess960) {
                Some(pos) => {
                    let standard = Fen::from_position(&Chess::default(), EnPassantMode::Legal);
                    if pos.castles().mode() == CastlingMode::Standard
                        && Fen::from_position(&pos, EnPassantMode::Legal) == standard
                    {
                        None
                    } else {
                        Some(pos)
                    }
                }
                None => {
                    error = Some(PgnGameError::InvalidFen(fen));
                    None
                }
            },
            _ => None,
        };

        if let Some(err) = error {
            // The moves can not be played: keep the start position tags and the movetext in
            // a comment.
            game.errors.push(err.to_string());
            game.tags.extend(setup_tags);
            let mut text = std::mem::take(&mut self.line.comment);
            let mut moves = String::new();
            write_moves(&self.line.nodes, 0, &mut moves);
            append_comment(&mut text, &moves);
            game.line.comment = text;
            return game;
        }

        game.setup = start.clone();
        game.line = play_line(self.line, start.unwrap_or_default(), &mut game.errors);
        game
    }
}

/// The movetext state of `PgnGameReader`.
#[derive(Default)]
pub struct PgnMovetext {
    game: PgnGame,
    /// Lines being read: the main line and the open variations.
    stack: Vec<PgnLine>,
    /// Open variations, `false` for skipped ones.
    open: Vec<bool>,
    /// The beginning of a comment which exceeds the comment buffer of the reader.
    partial: Vec<u8>,
}

impl PgnMovetext {
    fn line(&mut self) -> &mut PgnLine {
        self.stack
            .last_mut()
            .expect("movetext stack is never empty")
    }

    /// Closes the innermost variation and adds it to its parent move.
    fn close(&mut self) {
        if self.stack.len() < 2 {
            return;
        }
        let line = self.stack.pop().expect("movetext stack has a variation");
        if let Some(node) = self.line().nodes.last_mut() {
            node.variations.push(line);
        }
    }
}

/// A `Visitor` which reads PGN games into `PgnGame`s.
#[derive(Default)]
pub struct PgnGameReader;

impl PgnGameReader {
    /// Creates a new `PgnGameReader`.
    pub fn new() -> Self {
        Self
    }
}

impl Visitor for PgnGameReader {
    type Tags = Vec<(String, String)>;
    type Movetext = PgnMovetext;
    type Output = PgnGame;

    fn begin_tags(&mut self) -> ControlFlow<Self::Output, Self::Tags> {
        ControlFlow::Continue(Vec::new())
    }

    fn tag(
        &mut self,
        tags: &mut Self::Tags,
        name: &[u8],
        value: RawTag<'_>,
    ) -> ControlFlow<Self::Output> {
        tags.push((
            String::from_utf8_lossy(name).into_owned(),
            decode_tag(value.as_bytes()),
        ));
        ControlFlow::Continue(())
    }

    fn begin_movetext(&mut self, tags: Self::Tags) -> ControlFlow<Self::Output, Self::Movetext> {
        ControlFlow::Continue(PgnMovetext {
            game: PgnGame {
                tags,
                ..PgnGame::default()
            },
            stack: vec![PgnLine::default()],
            open: Vec::new(),
            partial: Vec::new(),
        })
    }

    fn san(
        &mut self,
        movetext: &mut Self::Movetext,
        san_plus: SanPlus,
    ) -> ControlFlow<Self::Output> {
        movetext.line().nodes.push(PgnNode {
            san: san_plus,
            nags: Vec::new(),
            comment: String::new(),
            variations: Vec::new(),
        });
        ControlFlow::Continue(())
    }

    fn nag(&mut self, movetext: &mut Self::Movetext, nag: Nag) -> ControlFlow<Self::Output> {
        if let Some(node) = movetext.line().nodes.last_mut() {
            node.nags.push(nag.0);
        }
        ControlFlow::Continue(())
    }

    fn partial_comment(
        &mut self,
        movetext: &mut Self::Movetext,
        comment: RawComment<'_>,
    ) -> ControlFlow<Self::Output> {
        movetext.partial.extend_from_slice(comment.as_bytes());
        ControlFlow::Continue(())
    }

    fn comment(
        &mut self,
        movetext: &mut Self::Movetext,
        comment: RawComment<'_>,
    ) -> ControlFlow<Self::Output> {
        let mut bytes = mem::take(&mut movetext.partial);
        bytes.extend_from_slice(comment.as_bytes());
        let comment = String::from_utf8_lossy(&bytes);
        let line = movetext.line();
        // A comment after a variation is kept with the move, before the variations.
        match line.nodes.last_mut() {
            Some(node) => append_comment(&mut node.comment, &comment),
            None => append_comment(&mut line.comment, &comment),
        }
        ControlFlow::Continue(())
    }

    fn begin_variation(
        &mut self,
        movetext: &mut Self::Movetext,
    ) -> ControlFlow<Self::Output, Skip> {
        // A variation must be an alternative to a move.
        if movetext.line().nodes.is_empty() {
            movetext.open.push(false);
            return ControlFlow::Continue(Skip(true));
        }
        movetext.open.push(true);
        movetext.stack.push(PgnLine::default());
        ControlFlow::Continue(Skip(false))
    }

    fn end_variation(&mut self, movetext: &mut Self::Movetext) -> ControlFlow<Self::Output> {
        if let Some(true) = movetext.open.pop() {
            movetext.close();
        }
        ControlFlow::Continue(())
    }

    fn outcome(
        &mut self,
        movetext: &mut Self::Movetext,
        outcome: Outcome,
    ) -> ControlFlow<Self::Output> {
        movetext.game.outcome = Some(outcome);
        ControlFlow::Continue(())
    }

    fn end_game(&mut self, mut movetext: Self::Movetext) -> Self::Output {
        while movetext.stack.len() > 1 {
            movetext.close();
        }
        let mut game = mem::take(&mut movetext.game);
        game.line = movetext.stack.pop().unwrap_or_default();
        game
    }
}

#[cfg(test)]
mod tests {
    use pgn_reader::Reader;

    use super::*;

    fn read(pgn: &str) -> Vec<Game> {
        let mut reader = Reader::new(pgn.as_bytes());
        let mut visitor = PgnGameReader::new();
        let mut games = Vec::new();
        while let Some(game) = reader.read_game(&mut visitor).unwrap() {
            games.push(game.into_game());
        }
        games
    }

    #[test]
    fn test_pgn_roundtrip() {
        let pgn = "[Event \"Test\"]\n[Site \"?\"]\n[Date \"2026.11.??\"]\n[Round \"1\"]\n\
                   [White \"A\"]\n[Black \"B\"]\n[Result \"1-0\"]\n[WhiteElo \"2700\"]\n\
                   [ECO \"C20\"]\n[Annotator \"X\"]\n[FooBar \"baz\"]\n\n\
                   {Start} 1. e4 $1 {Best} (1. d4 d5 (1... Nf6 2. c4) 2. c4) 1... e5 \
                   2. Nf3 -- 3. Bc4 1-0\n\n";
        let games = read(pgn);
        assert_eq!(games.len(), 1);
        let game = &games[0];
        assert_eq!(game.white_elo, 2700);
        assert_eq!(game.result, GameResult::WhiteWins);
        assert_eq!(
            game.tags,
            vec![
                ("Annotator".to_string(), "X".to_string()),
                ("FooBar".to_string(), "baz".to_string())
            ]
        );
        let out = game.to_pgn().unwrap();
        assert!(out.contains("[FooBar \"baz\"]"));
        assert!(out.replace('\n', " ").contains(
            "{Start} 1. e4 $1 {Best} (1. d4 d5 (1... Nf6 2. c4) 2. c4) 1... e5 2. Nf3 -- 3. Bc4 1-0"
        ), "{}", out);
        let again = read(&out);
        assert_eq!(again[0].to_pgn().unwrap(), out);
    }

    #[test]
    fn test_pgn_tag_escape() {
        let game = Game {
            event: "a \\\" b \\ c \"".to_string(),
            ..Game::default()
        };
        let pgn = game.to_pgn().unwrap();
        assert_eq!(read(&pgn)[0].event, game.event);
    }

    #[test]
    fn test_pgn_long_comment() {
        let comment = "lady ".repeat(1000);
        let pgn = format!("1. e4 {{{}\n  end}} *\n\n", comment);
        let game = &read(&pgn)[0];
        assert_eq!(game.line.nodes[0].comment, format!("{}end", comment));
    }

    #[test]
    fn test_pgn_keep_broken() {
        let pgn = "1. e4 e5 (1... c5 2. Nf3 Qxh7 $2 {bad} 3. d4) 2. Nf3 Nc6 3. Bb5 Qxh2 \
                   {wrong} (3... a6) 4. O-O *\n\n";
        let game = &read(pgn)[0];
        assert_eq!(game.errors.len(), 2);
        assert_eq!(game.line.nodes.len(), 5);
        assert_eq!(
            game.line.nodes[4].comment,
            "3... Qxh2 {wrong} (3... a6) 4. O-O"
        );
        let variation = &game.line.nodes[1].variations[0];
        assert_eq!(variation.nodes.len(), 2);
        assert_eq!(variation.nodes[1].comment, "2... Qxh7 $2 {bad} 3. d4");
        let out = game.to_pgn().unwrap();
        assert!(
            out.replace('\n', " ")
                .contains("{3... Qxh2 (wrong) (3... a6) 4. O-O} *"),
            "{}",
            out
        );
    }

    #[test]
    fn test_pgn_chess960() {
        let pgn = "[Variant \"Chess960\"]\n\
                   [FEN \"rbknnqbr/pppppppp/8/8/8/8/PPPPPPPP/RBKNNQBR w KQkq - 0 1\"]\n\n\
                   1. e4 e5 *\n\n";
        let game = &read(pgn)[0];
        assert_eq!(
            game.setup.as_ref().unwrap().castles().mode(),
            CastlingMode::Chess960
        );
        assert!(game.tags.is_empty());
        let out = game.to_pgn().unwrap();
        assert_eq!(out.matches("[Variant \"Chess960\"]").count(), 1);
    }

    #[test]
    fn test_pgn_errors() {
        let mut reader = Reader::new(&b"1. e4 e4 *\n\n[Variant \"Atomic\"]\n\n1. e4 *\n\n"[..]);
        let mut visitor = PgnGameReader::new();
        let game = reader.read_game(&mut visitor).unwrap().unwrap();
        let game = game.into_game();
        assert_eq!(game.errors.len(), 1);
        assert_eq!(game.line.nodes.len(), 1);
        assert_eq!(game.line.nodes[0].comment, "1... e4");
        let game = reader.read_game(&mut visitor).unwrap().unwrap().into_game();
        assert_eq!(game.errors.len(), 1);
        assert!(game.line.nodes.is_empty());
        assert_eq!(game.line.comment, "1. e4");
        assert_eq!(
            game.tags,
            vec![("Variant".to_string(), "Atomic".to_string())]
        );
    }
}

//
// jja: swiss army knife for chess file formats
// src/cbh2file.rs: Interface to ChessBase 2 database files
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
// Based in part upon cbvault which is:
//     Copyright (c) 2026 the cbvault contributors
//     Copyright (c) 2026 the oschess-cb-bridge contributors
//     Licensed under the MIT License.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{borrow::Cow, io::Error, num::NonZeroU32, path::Path};

use memmap::Mmap;
use shakmaty::{
    Board, CastlingMode, CastlingSide, Chess, Color, FromSetup, Move, Piece, Position,
    PositionError, Role, Setup,
};

use crate::{
    cbh::*,
    cbh2::*,
    cbhfile::{
        add_evaluations, annotation_tag, apply_annotation, build_line, castling_rook, decode_text,
        invalid_data, map_file, sibling, CbhGameError, CbhSource, CbhTeam, CbhTournament, Node,
        MAX_VARIATION_DEPTH,
    },
    game::{Game, GameLine, GameResult},
    tr,
};

/// `Cbh2File` is a struct that represents a `ChessBase` 2 database (`.2cbh` and its companion
/// files), the database format of `ChessBase` 17 and later.
pub struct Cbh2File {
    /// Number of records in the game index, games, analyses and texts.
    pub num_records: u32,
    /// Players and annotators, indexed by entity number.
    pub players: Vec<Option<String>>,
    /// Tournaments, indexed by entity number.
    pub tournaments: Vec<Option<CbhTournament>>,
    /// Sources, indexed by entity number.
    pub sources: Vec<Option<CbhSource>>,
    /// Teams, indexed by entity number.
    pub teams: Vec<Option<CbhTeam>>,
    index: Mmap,
    record_size: usize,
    games: Mmap,
    annotations: Option<Mmap>,
}

/// An annotation of a `ChessBase` 2 game in the form of a `ChessBase` annotation, see
/// `apply_annotation`.
struct Annotation<'a> {
    position: i32,
    kind: u8,
    data: &'a [u8],
}

impl Cbh2File {
    /// Opens a `ChessBase` 2 database.
    ///
    /// # Arguments
    ///
    /// * `file_name` - The path to the `.2cbh` file, the companion files are looked up next to it.
    ///
    /// # Returns
    ///
    /// * `Result<Self, Error>` - Returns a `Result` containing a `Cbh2File` instance if
    ///   successful, or an error if there was an issue opening the database.
    pub fn open<P: AsRef<Path>>(file_name: P) -> Result<Self, Error> {
        let path = file_name.as_ref();

        let index = map_file(path)?.ok_or_else(|| invalid_data(tr!("empty game index")))?;
        if index.len() < CB2H_RECORD_SIZE {
            return Err(invalid_data(tr!("bad magic in game index")));
        }
        let record_size = le16(&index[0x0a..0x0c]) as usize;
        if record_size < CB2H_RECORD_SIZE || index.len() % record_size != 0 {
            return Err(invalid_data(tr!("bad magic in game index")));
        }
        let num_records = le32(&index[0x10..0x14]).saturating_sub(1);
        let available = (index.len() / record_size - 1) as u32;
        let num_records = num_records.min(available);

        let games = map_file(&sibling(path, "2cbg")?)?
            .ok_or_else(|| invalid_data(tr!("empty game file")))?;
        let annotations = match sibling(path, "2cba") {
            Ok(path) => map_file(&path)?,
            Err(_) => None,
        };

        let names = match sibling(path, "2lid") {
            Ok(path) => map_file(&path)?,
            Err(_) => None,
        };
        let names = match &names {
            Some(data) => Names::new(data)?,
            None => Names::default(),
        };

        let players = names.read(CB2L_PLAYER, |cursor| {
            let last = cursor.string()?;
            let first = cursor.string()?;
            Some(if first.is_empty() {
                last.into_owned()
            } else {
                format!("{}, {}", last, first)
            })
        });
        let tournaments = names.read(CB2L_TOURNAMENT, |cursor| {
            let place = cursor.string()?.into_owned();
            let title = cursor.string()?.into_owned();
            let date = cb_date(cursor.u32()?);
            let kind = cursor.u8().unwrap_or(0);
            cursor.u8(); // team tournament
            let nation = cursor.u8().unwrap_or(0);
            cursor.u8();
            let category = cursor.u8().unwrap_or(0);
            cursor.u8();
            let rounds = cursor.u16().unwrap_or(0);
            Some(CbhTournament {
                title,
                place,
                date,
                kind,
                nation,
                category,
                rounds,
            })
        });
        let sources = names.read(CB2L_SOURCE, |cursor| {
            let title = cursor.string()?.into_owned();
            cursor.string(); // publisher
            let date = cb_date(cursor.u32().unwrap_or(0));
            Some(CbhSource { title, date })
        });
        let teams = names.read(CB2L_TEAM, |cursor| {
            let mut title = cursor.string()?.into_owned();
            let number = cursor.u8().unwrap_or(0);
            let has_year = cursor.u8().unwrap_or(0) & 1 != 0;
            let year = cursor.u16().unwrap_or(0);
            let nation = cursor.u8().unwrap_or(0);
            if title.is_empty() {
                return None;
            }
            if number >= 2 {
                title.push(' ');
                title.push_str(&roman_numeral(u32::from(number)));
            }
            if has_year && year != 0 {
                title.push_str(&format!(" {}", year));
            }
            Some(CbhTeam { title, nation })
        });

        Ok(Self {
            num_records,
            players,
            tournaments,
            sources,
            teams,
            index,
            record_size,
            games,
            annotations,
        })
    }

    /// Returns the number of game and analysis records, excluding text and unused records.
    pub fn num_games(&self) -> u32 {
        (0..self.num_records)
            .filter(|&record| self.is_game(record))
            .count() as u32
    }

    /// Returns true if the given record is a game or an analysis rather than a text or an unused
    /// record.
    pub fn is_game(&self, record: u32) -> bool {
        let rec = self.index_record(record);
        (rec[2] == 1 && rec[0] & 0x2 == 0) || rec[2] == 2
    }

    /// Reads and decodes the game with the given record number.
    ///
    /// # Returns
    ///
    /// * `Ok(None)` if the record is neither a game nor an analysis.
    /// * `Ok(Some(Game))` if the game was decoded. Errors in the game are stored in
    ///   `Game::errors`: a game whose moves can not be decoded completely is kept up to the
    ///   error, and a game whose moves can not be decoded at all is kept without moves.
    pub fn read_game(&self, record: u32) -> Result<Option<Game>, CbhGameError> {
        if !self.is_game(record) {
            return Ok(None);
        }
        let rec = self.index_record(record);

        let mut game = self.read_header(rec);
        match self.decode(rec, &mut game) {
            Ok((line, errors)) => {
                game.line = line;
                game.errors = errors;
            }
            Err(err) => game.moves_error(err.to_string()),
        }
        Ok(Some(game))
    }

    fn index_record(&self, record: u32) -> &[u8] {
        let offset = (record as usize + 1) * self.record_size;
        &self.index[offset..offset + self.record_size]
    }

    fn read_header(&self, rec: &[u8]) -> Game {
        let mut game = Game::default();

        // An analysis has neither players nor a tournament nor teams.
        let analysis = rec[2] == 2;
        let entity = |offset: usize| -> Option<usize> {
            if analysis && offset != 0x38 {
                return None;
            }
            usize::try_from(le64(&rec[offset..])).ok()
        };
        let player = |offset: usize| -> Option<&String> {
            match entity(offset).and_then(|id| self.players.get(id)) {
                Some(Some(name)) if !name.is_empty() => Some(name),
                _ => None,
            }
        };
        game.white = player(0x18).cloned().unwrap_or_else(|| "?".to_string());
        game.black = player(0x20).cloned().unwrap_or_else(|| "?".to_string());

        game.event = "?".to_string();
        game.site = "?".to_string();
        if let Some(Some(tournament)) = entity(0x28).and_then(|id| self.tournaments.get(id)) {
            if !tournament.title.is_empty() {
                game.event = tournament.title.clone();
            }
            if !tournament.place.is_empty() {
                game.site = tournament.place.clone();
            }
            game.event_date = tournament.date;
            if let Some(kind) = CB_EVENT_TYPES.get(usize::from(tournament.kind & 15)) {
                if !kind.is_empty() {
                    let kind = match (tournament.kind >> 5) & 7 {
                        1 => format!("{} (blitz)", kind),
                        2 => format!("{} (rapid)", kind),
                        4 => format!("{} (corr)", kind),
                        _ => kind.to_string(),
                    };
                    game.tags.push(("EventType".to_string(), kind));
                }
            }
            if let Some(nation) = cb_nation(tournament.nation) {
                game.tags
                    .push(("EventCountry".to_string(), nation.to_string()));
            }
            if tournament.category != 0 {
                game.tags
                    .push(("EventCategory".to_string(), tournament.category.to_string()));
            }
            if tournament.rounds != 0 {
                game.tags
                    .push(("EventRounds".to_string(), tournament.rounds.to_string()));
            }
        }

        if let Some(annotator) = player(0x30) {
            game.tags.push(("Annotator".to_string(), annotator.clone()));
        }
        if let Some(Some(source)) = entity(0x38).and_then(|id| self.sources.get(id)) {
            if !source.title.is_empty() {
                game.tags.push(("Source".to_string(), source.title.clone()));
                if !source.date.is_unknown() {
                    game.tags
                        .push(("SourceDate".to_string(), source.date.to_string()));
                }
            }
        }
        for (tag, offset) in [("WhiteTeam", 0x40), ("BlackTeam", 0x48)] {
            if let Some(Some(team)) = entity(offset).and_then(|id| self.teams.get(id)) {
                game.tags.push((tag.to_string(), team.title.clone()));
                if let Some(nation) = cb_nation(team.nation) {
                    game.tags
                        .push((format!("{}Country", tag), nation.to_string()));
                }
            }
        }

        game.date = cb_date(if analysis {
            le32(&rec[0x4c..0x50])
        } else {
            le32(&rec[0xbc..0xc0])
        });
        game.result = match rec[0x58] {
            _ if analysis => GameResult::Unknown,
            0 => GameResult::BlackWins,
            1 => GameResult::Draw,
            2 => GameResult::WhiteWins,
            _ => GameResult::Unknown,
        };
        let round = le16(&rec[0x5a..0x5c]) as i16;
        let subround = le16(&rec[0x5c..0x5e]) as i16;
        game.round = match (round, subround) {
            (..=0, _) => "?".to_string(),
            (round, ..=0) => round.to_string(),
            (round, subround) => format!("{}.{}", round, subround),
        };
        let elo = |value: u16| -> u16 {
            if value <= 4000 {
                value
            } else {
                0
            }
        };
        game.white_elo = elo(le16(&rec[0x60..0x62]));
        game.black_elo = elo(le16(&rec[0x70..0x72]));
        game.eco = cb_eco(le16(&rec[0x80..0x82]));
        if rec[0] & 0x80 != 0 {
            game.flags.push('D');
        }

        game
    }

    /// Decodes the start position, the moves and the annotations of a game.
    ///
    /// The start position of the game is stored in `game`.
    fn decode(&self, rec: &[u8], game: &mut Game) -> Result<(GameLine, Vec<String>), CbhGameError> {
        let (tag, data) = record_content(&self.games, le64(&rec[0x08..0x10]))
            .ok_or(CbhGameError::Corrupt("no game data"))?;
        if data.len() % 2 != 0 {
            return Err(CbhGameError::Corrupt("bad game size"));
        }
        let words: Vec<u16> = data
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&word| u16::from_le_bytes(word))
            .collect();

        let moves = words
            .iter()
            .position(|&word| word == CB2G_MOVES)
            .ok_or(CbhGameError::Corrupt("no moves in game data"))?;
        let board = match &words[..moves] {
            [] => Chess::default(),
            [CB2G_START_POSITION, setup @ ..] => {
                let board = setup_position(setup, tag & 0xff == CB2G_TAG_CHESS960)?;
                // A Chess960 game from the standard start position is a standard game.
                if board != Chess::default() {
                    game.setup = Some(board.clone());
                }
                board
            }
            _ => return Err(CbhGameError::Corrupt("no moves in game data")),
        };

        let mut errors = Vec::new();
        let annotations = match self.read_annotations(le64(&rec[0x10..0x18])) {
            Ok(annotations) => annotations,
            Err((annotations, err)) => {
                errors.push(err.to_string());
                annotations
            }
        };

        for annotation in annotations.iter().filter(|a| a.position < 0) {
            game.tags
                .extend(annotation_tag(annotation.kind, annotation.data, false));
        }

        let mut decoder = Decoder::new(board);
        decoder.decode(&words[moves + 1..]);
        decoder.annotate(&annotations, &mut errors);
        if let Some((err, node)) = decoder.broken.take() {
            // Keep the comment where the error occurred if the node is a move, otherwise at
            // the end of the main line which is always kept.
            let target = if decoder.nodes[node].is_move {
                node
            } else {
                decoder.main_line_end()
            };
            let text = tr!("Error: {}, the rest of the game could not be decoded.", err);
            let after = &mut decoder.nodes[target].after;
            if !after.is_empty() {
                after.push(' ');
            }
            after.push_str(&text);
            errors.push(err.to_string());
        }
        Ok((build_line(&mut decoder.nodes, 0), errors))
    }

    /// Reads the annotations of a game, sorted by position.
    ///
    /// The annotations which are not used by the conversion are skipped. In case of an error,
    /// the annotations read so far are returned together with the error.
    #[allow(
        clippy::type_complexity,
        reason = "the annotations read are kept with the error"
    )]
    fn read_annotations(
        &self,
        offset: u64,
    ) -> Result<Vec<Annotation<'_>>, (Vec<Annotation<'_>>, CbhGameError)> {
        let data = match &self.annotations {
            Some(data) if offset != 0 => data,
            _ => return Ok(Vec::new()),
        };
        let mut annotations = Vec::new();
        let data = match record_content(data, offset) {
            Some((_, data)) => data,
            None => return Err((annotations, CbhGameError::Corrupt("bad annotation offset"))),
        };

        let mut cursor = Cursor::new(data);
        loop {
            let position = match cursor.i32() {
                Some(CB2A_END) => break,
                Some(position) if position >= CB2A_GAME => position,
                _ => {
                    return Err((
                        annotations,
                        CbhGameError::Corrupt("bad annotation position"),
                    ))
                }
            };
            let count = cursor.u32().unwrap_or(0);
            for _ in 0..count {
                match read_annotation(&mut cursor) {
                    Some(Some((kind, data))) => annotations.push(Annotation {
                        position,
                        kind,
                        data,
                    }),
                    Some(None) => {}
                    None => {
                        return Err((annotations, CbhGameError::Corrupt("bad annotation")));
                    }
                }
            }
        }
        // Positions are stored in ascending order, sort stably in case they are not.
        annotations.sort_by_key(|annotation| annotation.position);
        Ok(annotations)
    }
}

/// Reads an annotation, returns its `ChessBase` annotation type and its data for the
/// annotations used by the conversion, `None` for the other annotations, and `None` as the
/// outer value if the annotation is not valid.
#[allow(
    clippy::option_option,
    reason = "an annotation may be invalid, skipped or used"
)]
fn read_annotation<'a>(cursor: &mut Cursor<'a>) -> Option<Option<(u8, &'a [u8])>> {
    let kind = cursor.u16()?;
    match kind {
        0x02 | 0x82 => {
            cursor.take(4)?; // zero and language
            let text = cursor.bytes()?;
            return Some(Some((kind as u8, text)));
        }
        0x03 => return Some(Some((CBA_SYMBOLS, cursor.take(3)?))),
        0x04 => return Some(Some((CBA_SQUARES, cursor.bytes()?))),
        0x05 => return Some(Some((CBA_ARROWS, cursor.bytes()?))),
        0x07 | 0x16 | 0x17 | 0x22 => {
            return Some(Some((kind as u8, cursor.take(4)?)));
        }
        0x21 => return Some(Some((kind as u8, cursor.take(6)?))),
        0x24 => return Some(Some((kind as u8, cursor.take(38)?))),
        0x0a => {
            let text = cursor.bytes()?;
            cursor.take(4)?;
            return Some(Some((kind as u8, text)));
        }
        0x09 => {
            let start = cursor.data;
            skip_training(cursor)?;
            let size = start.len() - cursor.data.len();
            return Some(Some((kind as u8, &start[..size])));
        }
        0x13 => {
            let start = cursor.data;
            quotation(cursor)?;
            let size = start.len() - cursor.data.len();
            return Some(Some((kind as u8, &start[..size])));
        }
        0x08 | 0x23 | 0x25 => {
            cursor.take(4)?;
        }
        0x27 => {
            cursor.take(2)?;
        }
        0x14 | 0x18 => {
            cursor.take(1)?;
        }
        0x15 => {
            cursor.bytes()?;
        }
        0x20 => {
            cursor.take(4)?;
            cursor.bytes()?;
        }
        0x26 => {
            let start = cursor.data;
            cursor.take(1)?;
            cursor.bytes()?;
            let size = start.len() - cursor.data.len();
            return Some(Some((CBA_EVALUATIONS, &start[..size])));
        }
        0x1c => {
            cursor.take(1)?;
            cursor.bytes()?; // url
            cursor.bytes()?; // description
        }
        _ => return None,
    }
    Some(None)
}

/// Reads a game quotation annotation, `None` if the annotation is not valid.
///
/// The header of a quotation in the layout without player names is not read, its players are
/// empty.
fn quotation(cursor: &mut Cursor<'_>) -> Option<CbQuotation> {
    if cursor.peek() != Some(1) {
        for _ in 0..6 {
            cursor.bytes()?;
        }
        cursor.take(35)?;
        for _ in 0..2 {
            cursor.bytes()?;
        }
        cursor.take(29 + 5)?;
        return Some(CbQuotation::default());
    }
    let mut quotation = Cursor { data: cursor.data };
    let header = match quotation_with_teams(&mut quotation) {
        Some(header) => header,
        None => {
            quotation = Cursor { data: cursor.data };
            quotation_without_teams(&mut quotation)?
        }
    };
    cursor.data = quotation.data;
    Some(header)
}

/// Parses the game header of a game quotation annotation, `None` if the annotation is not
/// valid or quotes no players.
pub(crate) fn cb2_quotation(data: &[u8]) -> Option<CbQuotation> {
    quotation(&mut Cursor { data })
        .filter(|quotation| !quotation.white_last.is_empty() || !quotation.black_last.is_empty())
}

/// Reads the players, the site, the event, the date and the type of the event of a game
/// quotation annotation.
fn quotation_names(cursor: &mut Cursor<'_>) -> Option<CbQuotation> {
    cursor.take(10)?;
    let mut names = [""; 6].map(|_| String::new());
    for name in &mut names {
        let size = usize::from(cursor.u8()?);
        let text = cursor.take(size)?;
        *name = cb_text(text.strip_suffix(b"\0").unwrap_or(text));
    }
    let [white_last, white_first, black_last, black_first, site, event] = names;
    let header = cursor.peek_bytes(5)?;
    Some(CbQuotation {
        white_last,
        white_first,
        black_last,
        black_first,
        site,
        event,
        date: le32(&header[..4]),
        kind: header[4],
        ..CbQuotation::default()
    })
}

/// Reads a game quotation annotation with teams, as in Mega Database 2027.
fn quotation_with_teams(cursor: &mut Cursor<'_>) -> Option<CbQuotation> {
    let mut quotation = quotation_names(cursor)?;
    // The source, the publisher and the annotator are terminated by a zero.
    let skip_string = |cursor: &mut Cursor<'_>| -> Option<()> {
        let size = usize::from(cursor.u8()?);
        (cursor.take(size)?.last() == Some(&0)).then_some(())
    };
    cursor.take(12)?;
    skip_string(cursor)?;
    skip_string(cursor)?;
    cursor.take(10)?;
    skip_string(cursor)?;
    let header = cursor.take(25)?;
    quotation.white_elo = le16(&header[0..2]);
    quotation.black_elo = le16(&header[2..4]);
    quotation.result = header[6];
    quotation.round = header[15];
    quotation.subround = header[16] as i8;
    cursor.bytes()?; // teams
    skip_quotation_moves(cursor)?;
    Some(quotation)
}

/// Reads a game quotation annotation without teams.
fn quotation_without_teams(cursor: &mut Cursor<'_>) -> Option<CbQuotation> {
    let mut quotation = quotation_names(cursor)?;
    let header = cursor.take(53 + 8 + 18 + 5)?;
    quotation.white_elo = le16(&header[28..30]);
    quotation.black_elo = le16(&header[30..32]);
    quotation.result = header[34];
    quotation.round = header[43];
    quotation.subround = header[44] as i8;
    cursor.bytes()?;
    cursor.take(5)?;
    cursor.bytes()?;
    cursor.take(18)?;
    cursor.bytes()?;
    skip_quotation_moves(cursor)?;
    Some(quotation)
}

/// Skips the position and the moves of a game quotation annotation.
fn skip_quotation_moves(cursor: &mut Cursor<'_>) -> Option<()> {
    match cursor.u8()? {
        0x00 => {
            cursor.take(64 + 13)?;
        }
        0x01 => {
            cursor.take(2)?;
        }
        _ => return None,
    }
    let moves = cursor.u32()? as usize;
    cursor.take(moves.checked_mul(5)?)?;
    if cursor.peek_bytes(4) == Some(&[0, 0, 0, 0]) {
        cursor.take(4)?;
    }
    Some(())
}

/// Skips a training annotation.
fn skip_training(cursor: &mut Cursor<'_>) -> Option<()> {
    let skip_texts = |cursor: &mut Cursor<'_>| -> Option<()> {
        for _ in 0..cursor.u16()? {
            cursor.u16()?; // language
            cursor.bytes()?;
        }
        Some(())
    };

    if cursor.take(2)? != [1, 1] {
        return None;
    }
    let question = cursor.u32()?;
    cursor.take(4 + 2)?; // time limit and points
    skip_texts(cursor)?; // questions
    skip_texts(cursor)?; // extra texts
    skip_texts(cursor)?; // hints
    skip_texts(cursor)?;
    for _ in 0..cursor.u8()? {
        match question {
            1 => {
                cursor.take(3 + 1)?; // move and points
            }
            2 => {
                cursor.take(1)?; // points
                skip_texts(cursor)?; // choices
            }
            _ => return None,
        }
        skip_texts(cursor)?; // feedback
    }
    Some(())
}

/// Returns the setup position of a game from the words between the start position and the
/// moves markers.
fn setup_position(words: &[u16], chess960: bool) -> Result<Chess, CbhGameError> {
    let mut board = Board::empty();
    let mut setup = Setup::empty();
    let mut castling = 0x0f;

    match words {
        [number] if chess960 => {
            let rank =
                chess960_rank(*number).ok_or(CbhGameError::Corrupt("illegal start position"))?;
            for (file, role) in rank.into_iter().enumerate() {
                for (color, rank, pawns) in [(Color::White, 0, 8), (Color::Black, 56, 48)] {
                    board.set_piece_at(
                        shakmaty::Square::new((rank + file) as u32),
                        Piece { color, role },
                    );
                    board.set_piece_at(
                        shakmaty::Square::new((pawns + file) as u32),
                        Piece {
                            color,
                            role: Role::Pawn,
                        },
                    );
                }
            }
        }
        _ => {
            let words = match words {
                [CB2G_CHESS960_SETUP, words @ ..] if chess960 => words,
                words => words,
            };
            let [number, flags, ep_file, pieces @ ..] = words else {
                return Err(CbhGameError::Corrupt("truncated start position"));
            };
            setup.turn = if flags & 0xff == 0 {
                Color::White
            } else {
                Color::Black
            };
            castling = (flags >> 8) as u8;
            setup.fullmoves = NonZeroU32::new(u32::from(*number)).unwrap_or(NonZeroU32::MIN);
            for &word in pieces {
                let (color, role, square) = cb2_piece(word)
                    .ok_or(CbhGameError::Corrupt("illegal piece in start position"))?;
                board.set_piece_at(square, Piece { color, role });
            }
            if (1..=8).contains(ep_file) {
                let rank = if setup.turn.is_white() { 40 } else { 16 };
                setup.ep_square = Some(shakmaty::Square::new(rank + u32::from(ep_file - 1)));
            }
        }
    }

    // ChessBase 2 setup positions name no castling squares.
    let named = chess960.then_some(&[u8::MAX; 6][..]);
    let mut castling_rights = shakmaty::Bitboard::EMPTY;
    for (bit, color, king_side) in [
        (0, Color::White, false),
        (1, Color::White, true),
        (2, Color::Black, false),
        (3, Color::Black, true),
    ] {
        if castling & (1 << bit) != 0 {
            if let Some(rook) = castling_rook(&board, color, king_side, named) {
                castling_rights.add(rook);
            }
        }
    }
    setup.board = board;
    setup.castling_rights = castling_rights;

    // ChessBase allows bad castling rights and invalid en passant squares, fix them silently.
    let mode = if chess960 {
        CastlingMode::Chess960
    } else {
        CastlingMode::Standard
    };
    Chess::from_setup(setup, mode)
        .or_else(PositionError::ignore_invalid_castling_rights)
        .or_else(PositionError::ignore_invalid_ep_square)
        .map_err(|_| CbhGameError::Corrupt("illegal start position"))
}

/// Decoder for the move tree of a `ChessBase` 2 game.
///
/// A move followed by `CB2G_ALTERNATIVE` has an alternative: its line continues up to the end
/// of the line, and the alternative starts from the position before the move. An alternative
/// of the first move of an alternative is another alternative of the same move.
struct Decoder {
    board: Chess,
    nodes: Vec<Node>,
    /// True if the move of the node was played by white.
    white: Vec<bool>,
    /// The move a line start node or the first move of an alternative is an alternative of.
    alternative_of: Vec<Option<usize>>,
    /// The error which stopped decoding the moves and the node where it occurred.
    broken: Option<(CbhGameError, usize)>,
}

impl Decoder {
    fn new(board: Chess) -> Self {
        Self {
            board,
            nodes: vec![Node::default()],
            white: vec![false],
            alternative_of: vec![None],
            broken: None,
        }
    }

    fn push_node(&mut self, node: Node, white: bool, alternative_of: Option<usize>) -> usize {
        self.nodes.push(node);
        self.white.push(white);
        self.alternative_of.push(alternative_of);
        self.nodes.len() - 1
    }

    /// Decodes the move tree, an error stops decoding at the current node.
    fn decode(&mut self, words: &[u16]) {
        let mut tail = 0;
        // The position before the last move and its node.
        let mut last: Option<(Chess, usize)> = None;
        let mut stack: Vec<(Chess, usize)> = Vec::new();
        let mut ended = false;

        for &word in words {
            let result = match word {
                _ if ended => Err(CbhGameError::Corrupt("moves after the end of the game")),
                CB2G_ALTERNATIVE => match last.take() {
                    None => Err(CbhGameError::Corrupt("alternative without a move")),
                    Some(_) if stack.len() >= MAX_VARIATION_DEPTH => {
                        Err(CbhGameError::Corrupt("variations nested too deep"))
                    }
                    Some(position) => {
                        stack.push(position);
                        Ok(())
                    }
                },
                CB2G_END_OF_LINE => {
                    last = None;
                    match stack.pop() {
                        Some((board, node)) => {
                            self.board = board;
                            let owner = self.alternative_of[node].unwrap_or(node);
                            tail = self.push_node(Node::default(), false, Some(owner));
                            self.nodes[owner].variations.push(tail);
                        }
                        None => ended = true,
                    }
                    Ok(())
                }
                word => {
                    let board = self.board.clone();
                    self.play(word).map(|mov| {
                        let alternative_of = if self.nodes[tail].is_move {
                            None
                        } else {
                            self.alternative_of[tail]
                        };
                        let node = Node {
                            is_move: true,
                            mov,
                            ..Node::default()
                        };
                        let node = self.push_node(node, board.turn().is_white(), alternative_of);
                        self.nodes[tail].next = Some(node);
                        tail = node;
                        last = Some((board, node));
                    })
                }
            };
            if let Err(err) = result {
                self.broken = Some((err, tail));
                return;
            }
        }
    }

    /// Plays a move word on the board after checking it.
    fn play(&mut self, word: u16) -> Result<Option<Move>, CbhGameError> {
        let turn = self.board.turn();
        let m = match cb2_move(word).ok_or(CbhGameError::Corrupt("bad move word"))? {
            Cb2Move::Null => {
                self.board = self
                    .board
                    .clone()
                    .swap_turn()
                    .map_err(|_| CbhGameError::Corrupt("null move in check"))?;
                return Ok(None);
            }
            Cb2Move::Castle { color, .. } | Cb2Move::Normal { color, .. } if color != turn => {
                return Err(CbhGameError::Corrupt("move out of turn"));
            }
            Cb2Move::Castle { king_side, .. } => {
                let side = if king_side {
                    CastlingSide::KingSide
                } else {
                    CastlingSide::QueenSide
                };
                let rook = self
                    .board
                    .castles()
                    .rook(turn, side)
                    .ok_or(CbhGameError::Corrupt("castling without castling right"))?;
                let king = self
                    .board
                    .board()
                    .king_of(turn)
                    .ok_or(CbhGameError::Corrupt("castling without king"))?;
                Move::Castle { king, rook }
            }
            Cb2Move::Normal {
                color,
                role,
                from,
                to,
                capture,
                promotion,
            } => {
                let board = self.board.board();
                if board.piece_at(from) != Some(Piece { color, role }) {
                    return Err(CbhGameError::Corrupt("no piece to move"));
                }
                let captured = board.role_at(to);
                match capture {
                    Cb2Capture::EnPassant => Move::EnPassant { from, to },
                    Cb2Capture::Nothing if captured.is_some() => {
                        return Err(CbhGameError::Corrupt("illegal move"));
                    }
                    Cb2Capture::Piece(role) if captured != Some(role) => {
                        return Err(CbhGameError::Corrupt("illegal move"));
                    }
                    _ => Move::Normal {
                        role,
                        from,
                        capture: captured,
                        to,
                        promotion,
                    },
                }
            }
        };
        if !self.board.is_legal(m) {
            return Err(CbhGameError::Corrupt("illegal move"));
        }
        self.board.play_unchecked(m);
        Ok(Some(m))
    }

    /// Returns the last node of the main line, the line start if it has no moves.
    fn main_line_end(&self) -> usize {
        let mut node = 0;
        while let Some(next) = self.nodes[node].next {
            node = next;
        }
        node
    }

    /// Returns the move nodes in the order of the PGN export: each move is followed by its
    /// alternatives and then by the rest of its line.
    fn pgn_order(&self, line: usize, order: &mut Vec<usize>) {
        let mut current = self.nodes[line].next;
        while let Some(node) = current {
            order.push(node);
            for &variation in &self.nodes[node].variations {
                self.pgn_order(variation, order);
            }
            current = self.nodes[node].next;
        }
    }

    /// Applies the annotations, which are numbered by the moves in the order of the PGN
    /// export, an annotation of the game as a whole has position -1.
    ///
    /// The texts of moves which do not exist are kept after the last move of the main line.
    fn annotate(&mut self, annotations: &[Annotation<'_>], errors: &mut Vec<String>) {
        let mut order = Vec::new();
        self.pgn_order(0, &mut order);
        let end = self.main_line_end();

        for annotation in annotations {
            let result = match usize::try_from(annotation.position)
                .ok()
                .map(|position| order.get(position).copied())
            {
                None if annotation.kind == CBA_EVALUATIONS => {
                    if let Some(evp) = cb_evaluations(annotation.data, false) {
                        add_evaluations(&mut self.nodes[0], &evp);
                    }
                    Ok(())
                }
                None => apply_annotation(
                    &mut self.nodes[0],
                    true,
                    false,
                    false,
                    annotation.kind,
                    annotation.data,
                ),
                Some(Some(node)) => apply_annotation(
                    &mut self.nodes[node],
                    false,
                    self.white[node],
                    false,
                    annotation.kind,
                    annotation.data,
                ),
                Some(None) if self.broken.is_some() => Ok(()),
                // Annotations of moves which do not exist are kept after the last move of the
                // main line, except for the symbols whose side is not known.
                Some(None) => {
                    let node = &mut self.nodes[end];
                    match annotation.kind {
                        CBA_TEXT_BEFORE | CBA_TEXT_AFTER => {
                            decode_text(annotation.data, &mut node.after, &mut node.nags);
                            Ok(())
                        }
                        CBA_SYMBOLS => Ok(()),
                        kind => {
                            apply_annotation(node, end == 0, true, false, kind, annotation.data)
                        }
                    }
                }
            };
            if let Err(err) = result {
                errors.push(err.to_string());
                return;
            }
        }
    }
}

/// Returns the tag and the content of the record at the given offset of the move or the
/// annotation file, `None` if there is no valid record.
fn record_content(data: &[u8], offset: u64) -> Option<(u16, &[u8])> {
    let record = data.get(usize::try_from(offset).ok()?..)?;
    if record.get(..8)? != CB2_RECORD_MAGIC {
        return None;
    }
    let size = le32(record.get(8..12)?) as usize;
    let spare = le32(record.get(12..16)?) as usize;
    let total = CB2_RECORD_OVERHEAD.checked_add(size)?.checked_add(spare)?;
    let record = record.get(..total)?;
    if le64(&record[total - 8..]) != total as u64 {
        return None;
    }
    let content = &record[CB2_RECORD_HEADER_SIZE..CB2_RECORD_HEADER_SIZE + size];
    let checksum = u64::from_be_bytes(record[16..24].try_into().ok()?);
    if checksum != cb2_checksum(content) {
        return None;
    }
    Some((le16(&record[24..26]), content))
}

/// The entities of the name file (`.2lid`).
///
/// The header of the file holds the number of entity types and, for each type, the size of
/// its container and the number of entities. The entities with the same number are stored
/// together, each in the container of its type.
#[derive(Default)]
struct Names<'a> {
    data: &'a [u8],
    header_size: usize,
    stride: usize,
    /// Offset in the stride, container size and number of entities of each type.
    types: Vec<(usize, usize, usize)>,
}

impl<'a> Names<'a> {
    fn new(data: &'a [u8]) -> Result<Self, Error> {
        const MAX_HEADER_SIZE: usize = 64 << 10;
        let bad = || invalid_data(tr!("bad header in name file"));

        let be = |offset: usize| -> Option<i32> {
            Some(i32::from_be_bytes(
                data.get(offset..offset + 4)?.try_into().ok()?,
            ))
        };
        let header_size = be(0).ok_or_else(bad)?;
        let num_types = be(4).ok_or_else(bad)?;
        let header_size = usize::try_from(header_size).map_err(|_| bad())?;
        let num_types = usize::try_from(num_types).map_err(|_| bad())?;
        if header_size > MAX_HEADER_SIZE
            || header_size > data.len()
            || !(1..=32).contains(&num_types)
            || 8 + 20 * num_types > header_size
        {
            return Err(bad());
        }

        let mut types = Vec::with_capacity(num_types);
        let mut stride = 0;
        for i in 0..num_types {
            let offset = 8 + 20 * i;
            let size = usize::try_from(be(offset).ok_or_else(bad)?).map_err(|_| bad())?;
            let count = i64::from_be_bytes(
                data[offset + 4..offset + 12]
                    .try_into()
                    .map_err(|_| bad())?,
            );
            let count = usize::try_from(count).map_err(|_| bad())?;
            types.push((stride, size, count));
            stride += size;
        }
        Ok(Self {
            data,
            header_size,
            stride,
            types,
        })
    }

    /// Reads all entities of a type, deleted and invalid entities are `None`.
    fn read<T, F>(&self, kind: usize, parse: F) -> Vec<Option<T>>
    where
        F: Fn(&mut Cursor<'a>) -> Option<T>,
    {
        let (offset, size, count) = match self.types.get(kind) {
            Some(&(offset, size, count)) if size >= 4 && self.stride > 0 => (offset, size, count),
            _ => return Vec::new(),
        };
        let available = self.data.len().saturating_sub(self.header_size) / self.stride;
        let count = count.min(available + 1);
        (0..count)
            .map(|id| {
                let start = self.header_size + id * self.stride + offset;
                let container = self.data.get(start..start + size)?;
                let length = le32(container) as usize;
                let payload = container.get(4..4 + length)?;
                if length == 0 || payload.starts_with(&CB2L_DELETED) {
                    return None;
                }
                parse(&mut Cursor::new(payload))
            })
            .collect()
    }
}

/// A little endian reader over a byte slice.
struct Cursor<'a> {
    data: &'a [u8],
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data }
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if n > self.data.len() {
            return None;
        }
        let (bytes, rest) = self.data.split_at(n);
        self.data = rest;
        Some(bytes)
    }

    fn peek(&self) -> Option<u8> {
        self.data.first().copied()
    }

    fn peek_bytes(&self, n: usize) -> Option<&'a [u8]> {
        self.data.get(..n)
    }

    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|bytes| bytes[0])
    }

    fn u16(&mut self) -> Option<u16> {
        self.take(2).map(le16)
    }

    fn u32(&mut self) -> Option<u32> {
        self.take(4).map(le32)
    }

    fn i32(&mut self) -> Option<i32> {
        self.u32().map(|value| value as i32)
    }

    /// Reads a byte string preceded by its length.
    fn bytes(&mut self) -> Option<&'a [u8]> {
        let size = self.u32()? as usize;
        self.take(size)
    }

    /// Reads a UTF-8 string preceded by its length.
    fn string(&mut self) -> Option<Cow<'a, str>> {
        self.bytes().map(String::from_utf8_lossy)
    }
}

fn le16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn le64(b: &[u8]) -> u64 {
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

#[cfg(test)]
mod tests {
    use std::{fs::File, io::Write, path::PathBuf};

    use shakmaty::uci::UciMove;

    use super::*;

    /// Returns the move word of a move in UCI notation played on the board, which it advances.
    fn word(board: &mut Chess, uci: &str) -> u16 {
        let m = UciMove::from_ascii(uci.as_bytes())
            .unwrap()
            .to_move(board)
            .unwrap();
        let word = (1..0xc02d)
            .find(|&word| match cb2_move(word) {
                Some(Cb2Move::Normal {
                    color,
                    role,
                    from,
                    to,
                    capture,
                    promotion,
                }) => {
                    let capture = match capture {
                        Cb2Capture::Nothing => None,
                        Cb2Capture::Piece(role) => Some(role),
                        Cb2Capture::EnPassant => Some(Role::Pawn),
                    };
                    color == board.turn()
                        && m.role() == role
                        && m.from() == Some(from)
                        && m.to() == to
                        && m.capture() == capture
                        && m.promotion() == promotion
                        && !m.is_castle()
                }
                Some(Cb2Move::Castle { color, king_side }) => {
                    m.is_castle()
                        && color == board.turn()
                        && king_side == (m.castling_side() == Some(CastlingSide::KingSide))
                }
                _ => false,
            })
            .unwrap();
        board.play_unchecked(m);
        word
    }

    fn record(tag: u16, content: &[u8]) -> Vec<u8> {
        let mut record = CB2_RECORD_MAGIC.to_vec();
        record.extend((content.len() as u32).to_le_bytes());
        record.extend(0u32.to_le_bytes());
        record.extend(cb2_checksum(content).to_be_bytes());
        record.extend(tag.to_le_bytes());
        record.extend(content);
        record.extend(((content.len() + CB2_RECORD_OVERHEAD) as u64).to_le_bytes());
        record
    }

    /// Writes a database with one game of the given move words and annotation content.
    fn write_database(dir: &Path, words: &[u16], annotations: Option<&[u8]>) -> PathBuf {
        let mut moves = vec![0u8; 12];
        let mut content: Vec<u8> = CB2G_MOVES.to_le_bytes().to_vec();
        for word in words {
            content.extend(word.to_le_bytes());
        }
        moves.extend(record(1, &content));

        let mut index = vec![0u8; 2 * CB2H_RECORD_SIZE];
        index[0x0a..0x0c].copy_from_slice(&(CB2H_RECORD_SIZE as u16).to_le_bytes());
        index[0x10..0x14].copy_from_slice(&2u32.to_le_bytes());
        let rec = &mut index[CB2H_RECORD_SIZE..];
        rec[2] = 1;
        rec[0x08..0x10].copy_from_slice(&12u64.to_le_bytes());
        rec[0x18..0x58].fill(0xff);
        rec[0x58] = 2;
        if let Some(annotations) = annotations {
            let mut data = vec![0u8; 12];
            data.extend(record(0x2000, annotations));
            File::create(dir.join("test.2cba"))
                .unwrap()
                .write_all(&data)
                .unwrap();
            rec[0x10..0x18].copy_from_slice(&12u64.to_le_bytes());
        }

        File::create(dir.join("test.2cbg"))
            .unwrap()
            .write_all(&moves)
            .unwrap();
        let path = dir.join("test.2cbh");
        File::create(&path).unwrap().write_all(&index).unwrap();
        path
    }

    fn text(before: bool, text: &str) -> Vec<u8> {
        let mut data = (if before { 0x82u16 } else { 0x02u16 })
            .to_le_bytes()
            .to_vec();
        data.extend([0, 0, 1, 0]);
        data.extend((text.len() as u32).to_le_bytes());
        data.extend(text.as_bytes());
        data
    }

    #[test]
    fn test_cbh2_variations_and_annotations() {
        // 1.e4 (1.d4 d5) (1.c4 c5) 1...e5 2.Nf3 (2.f4) 2...Nc6
        let mut words = Vec::new();
        let mut board = Chess::default();
        words.push(word(&mut board, "e2e4"));
        words.push(CB2G_ALTERNATIVE);
        words.push(word(&mut board, "e7e5"));
        let mut before = board.clone();
        words.push(word(&mut board, "g1f3"));
        words.push(CB2G_ALTERNATIVE);
        words.push(word(&mut board, "b8c6"));
        words.push(CB2G_END_OF_LINE);
        words.push(word(&mut before, "f2f4"));
        words.push(CB2G_END_OF_LINE);
        let mut board = Chess::default();
        words.push(word(&mut board, "d2d4"));
        words.push(CB2G_ALTERNATIVE);
        words.push(word(&mut board, "d7d5"));
        words.push(CB2G_END_OF_LINE);
        let mut board = Chess::default();
        words.push(word(&mut board, "c2c4"));
        words.push(word(&mut board, "c7c5"));
        words.push(CB2G_END_OF_LINE);

        // Positions count the moves in the order of the PGN export:
        // 0 e4, 1 d4, 2 d5, 3 c4, 4 c5, 5 e5, 6 Nf3, 7 f4, 8 Nc6.
        let mut annotations = Vec::new();
        for (position, items) in [
            (-1, vec![text(false, "Game")]),
            (1, vec![text(true, "Or")]),
            (5, vec![vec![0x03, 0x00, 0x01, 0x00, 0x00]]),
            (7, vec![text(false, "Risky")]),
            (20, vec![text(false, "End")]),
        ] {
            annotations.extend((position as i32).to_le_bytes());
            annotations.extend((items.len() as u32).to_le_bytes());
            for item in items {
                annotations.extend(item);
            }
        }
        annotations.extend(CB2A_END.to_le_bytes());

        let dir = tempfile::tempdir().unwrap();
        let path = write_database(dir.path(), &words, Some(&annotations));
        let db = Cbh2File::open(path).unwrap();
        assert_eq!((db.num_records, db.num_games()), (1, 1));
        let game = db.read_game(0).unwrap().unwrap();
        assert!(game.errors.is_empty(), "{:?}", game.errors);
        let pgn = game.to_pgn().unwrap().replace('\n', " ");
        assert!(
            pgn.contains(
                "{Game} 1. e4 ({Or} 1. d4 d5) (1. c4 c5) 1... e5 $1 2. Nf3 (2. f4 {Risky}) 2... Nc6 {End} 1-0"
            ),
            "{pgn}"
        );
    }

    #[test]
    fn test_cbh2_errors() {
        // An illegal move keeps the game up to the error.
        let mut board = Chess::default();
        let words = [
            word(&mut board, "e2e4"),
            word(&mut Chess::default(), "d2d4"),
            CB2G_END_OF_LINE,
        ];
        let dir = tempfile::tempdir().unwrap();
        let path = write_database(dir.path(), &words, None);
        let game = Cbh2File::open(&path)
            .unwrap()
            .read_game(0)
            .unwrap()
            .unwrap();
        assert_eq!(game.line.nodes.len(), 1);
        assert_eq!(game.errors.len(), 1);

        // A corrupt move record keeps the game without moves.
        let mut moves = std::fs::read(dir.path().join("test.2cbg")).unwrap();
        moves[12 + CB2_RECORD_HEADER_SIZE] ^= 0xff;
        std::fs::write(dir.path().join("test.2cbg"), moves).unwrap();
        let game = Cbh2File::open(&path)
            .unwrap()
            .read_game(0)
            .unwrap()
            .unwrap();
        assert!(game.line.nodes.is_empty());
        assert_eq!(game.errors.len(), 1);
    }

    #[test]
    fn test_cb2_quotation() {
        let string = |data: &mut Vec<u8>, text: &str| {
            data.push(text.len() as u8 + 1);
            data.extend(text.as_bytes());
            data.push(0);
        };
        let mut start = vec![1, 1, 0, 0, 0, 1, 0, 0, 0, 0];
        for name in ["Ljubojevic", "L", "Karpov", "An", "", "Moscow EUchT (2)"] {
            string(&mut start, name);
        }
        let mut end = Vec::new();
        end.push(1); // position flag
        end.extend([0; 2]);
        end.extend(0u32.to_le_bytes()); // moves
        let text = "1-0 Ljubojevic,L (2615)-Karpov,A (2690) Moscow EUchT (2) 1977";

        // Mega Database 2027 stores the source, the annotator and the teams.
        let mut data = start.clone();
        data.extend((1977u32 << 9).to_le_bytes());
        data.extend([0; 8]);
        string(&mut data, "");
        string(&mut data, "");
        data.extend([0; 10]);
        string(&mut data, "");
        let mut header = [0; 25];
        header[..2].copy_from_slice(&2615u16.to_le_bytes());
        header[2..4].copy_from_slice(&2690u16.to_le_bytes());
        header[6] = 2;
        data.extend(header);
        data.extend(2u32.to_le_bytes());
        data.extend([1, 0]); // teams
        data.extend(&end);
        let parsed = cb2_quotation(&data).expect("valid quotation");
        assert_eq!(parsed.text(), text);
        let mut cursor = Cursor { data: &data };
        assert!(quotation(&mut cursor).is_some());
        assert!(cursor.data.is_empty());

        let mut data = start;
        let mut header = [0; 53 + 8 + 18 + 5];
        header[..4].copy_from_slice(&(1977u32 << 9).to_le_bytes());
        header[28..30].copy_from_slice(&2615u16.to_le_bytes());
        header[30..32].copy_from_slice(&2690u16.to_le_bytes());
        header[34] = 2;
        data.extend(header);
        data.extend(0u32.to_le_bytes());
        data.extend([0; 5]);
        data.extend(0u32.to_le_bytes());
        data.extend([0; 18]);
        data.extend(0u32.to_le_bytes());
        data.extend(&end);
        assert_eq!(
            cb2_quotation(&data).map(|q| q.text()),
            Some(text.to_string())
        );

        assert_eq!(cb2_quotation(&data[..data.len() - 1]), None);
    }
}

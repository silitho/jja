//
// jja: swiss army knife for chess file formats
// src/cbhfile.rs: Interface to ChessBase database files
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
// Based in part upon Scidb's src/db/cbh/* which is:
//     Copyright (C) 2009-2013 Gregor Cramer
//     Licensed under the GNU General Public License, version 2 or later.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    fmt::{self, Display, Formatter},
    fs::File,
    io::{Error, ErrorKind},
    num::NonZeroU32,
    path::{Path, PathBuf},
};

use memmap::Mmap;
use shakmaty::{
    Bitboard, Board, CastlingMode, CastlingSide, Chess, Color, FromSetup, Move, Piece, Position,
    PositionError, Role, Setup, Square,
};

use crate::{
    cbh::*,
    cbh2file::cb2_quotation,
    game::{Game, GameDate, GameLine, GameNode, GameResult},
    tr,
};

/// Maximum nesting depth of variations accepted by the decoder.
pub(crate) const MAX_VARIATION_DEPTH: usize = 512;

/// A tournament record of a `ChessBase` database.
#[derive(Clone, Debug, Default)]
pub struct CbhTournament {
    /// Title of the tournament.
    pub title: String,
    /// Place of the tournament.
    pub place: String,
    /// Date of the tournament.
    pub date: GameDate,
    /// Type byte of the tournament: lower four bits are the type, upper three bits the time mode.
    pub kind: u8,
    /// Nation byte of the tournament, see `CB_NATIONS`.
    pub nation: u8,
    /// Category of the tournament, zero if unknown.
    pub category: u8,
    /// Number of rounds of the tournament, zero if unknown.
    pub rounds: u16,
}

/// A source record of a `ChessBase` database.
#[derive(Clone, Debug, Default)]
pub struct CbhSource {
    /// Title of the source.
    pub title: String,
    /// Date of the source.
    pub date: GameDate,
}

/// A team record of a `ChessBase` database.
#[derive(Clone, Debug, Default)]
pub struct CbhTeam {
    /// Title of the team, including team number and season.
    pub title: String,
    /// Nation byte of the team, see `CB_NATIONS`.
    pub nation: u8,
}

/// Reasons a `ChessBase` game can not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CbhGameError {
    /// The moves are stored with an unknown encoding mode.
    Encoding(u8),
    /// The game data is corrupt.
    Corrupt(&'static str),
}

impl Display for CbhGameError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            CbhGameError::Encoding(mode) => {
                write!(f, "{}", tr!("unsupported move encoding {}", mode))
            }
            CbhGameError::Corrupt(reason) => write!(f, "{}", tr!("corrupt game data: {}", reason)),
        }
    }
}

impl std::error::Error for CbhGameError {}

/// `CbhFile` is a struct that represents a `ChessBase` database (`.cbh` and its companion files).
pub struct CbhFile {
    /// Number of records in the game index, games and texts.
    pub num_records: u32,
    /// Players, indexed by record number.
    pub players: Vec<Option<String>>,
    /// Tournaments, indexed by record number.
    pub tournaments: Vec<Option<CbhTournament>>,
    /// Annotators, indexed by record number.
    pub annotators: Vec<Option<String>>,
    /// Sources, indexed by record number.
    pub sources: Vec<Option<CbhSource>>,
    /// Teams, indexed by record number.
    pub teams: Vec<Option<CbhTeam>>,
    index: Mmap,
    games: Mmap,
    annotations: Option<Mmap>,
    team_refs: Option<TeamRefs>,
}

/// Per game team references of a `ChessBase` database (`.cbj`).
struct TeamRefs {
    data: Mmap,
    offset: usize,
    record_size: usize,
    /// Game number of each index record, team references are indexed by game number.
    game_numbers: Vec<u32>,
}

impl CbhFile {
    /// Opens a `ChessBase` database.
    ///
    /// # Arguments
    ///
    /// * `file_name` - The path to the `.cbh` file, the companion files are looked up next to it.
    ///
    /// # Returns
    ///
    /// * `Result<Self, Error>` - Returns a `Result` containing a `CbhFile` instance if
    ///   successful, or an error if there was an issue opening the database.
    pub fn open<P: AsRef<Path>>(file_name: P) -> Result<Self, Error> {
        let path = file_name.as_ref();

        let index = map_file(path)?.ok_or_else(|| invalid_data(tr!("empty game index")))?;
        if index.len() < CBH_RECORD_SIZE
            || index[0] != 0
            || index[1] != 0
            || (index[2] != 0x2c && index[2] != 0x24)
            || index[3] != 0
            || index[4] != 0x2e
            || index[5] != 0x01
        {
            return Err(invalid_data(tr!("bad magic in game index")));
        }
        let num_records = be32(&index[6..10]).saturating_sub(1);
        let available = (index.len() / CBH_RECORD_SIZE).saturating_sub(1) as u32;
        let num_records = num_records.min(available);

        let games = map_file(&sibling(path, "cbg")?)?
            .ok_or_else(|| invalid_data(tr!("empty game file")))?;
        let annotations = match sibling(path, "cba") {
            Ok(path) => map_file(&path)?,
            Err(_) => None,
        };

        let players = read_records(path, "cbp", CBP_RECORD_SIZE, |rec| {
            let last = cb_name(&rec[9..39]);
            let first = cb_name(&rec[39..59]);
            if first.is_empty() {
                last
            } else {
                format!("{}, {}", last, first)
            }
        })?;
        let tournaments = read_records(path, "cbt", CBT_RECORD_SIZE, |rec| CbhTournament {
            title: cb_name(&rec[9..49]),
            place: cb_name(&rec[49..79]),
            date: cb_date(le24(&rec[79..82])),
            kind: rec[83],
            nation: rec[85],
            category: rec[86],
            rounds: u16::from(rec[88]),
        })?;
        let annotators = read_records(path, "cbc", CBC_RECORD_SIZE, |rec| cb_name(&rec[9..54]))?;
        let sources = read_records(path, "cbs", CBS_RECORD_SIZE, |rec| CbhSource {
            title: cb_name(&rec[9..34]),
            date: cb_date(le24(&rec[54..57])),
        })?;
        let teams = read_records(path, "cbe", CBE_RECORD_SIZE, |rec| {
            let mut title = cb_name(&rec[9..54]);
            let number = le32(&rec[54..58]);
            let season = rec[58];
            let year = u32::from(rec[59]) | (u32::from(rec[60]) << 8);
            if number != 0 {
                title.push(' ');
                title.push_str(&roman_numeral(number));
            }
            if year != 0 && !title.is_empty() {
                if season != 0 {
                    title.push_str(&format!(" {}/{:02}", year, (year + 1) % 100));
                } else {
                    title.push_str(&format!(" {}", year));
                }
            }
            CbhTeam {
                title,
                nation: rec[63],
            }
        })?;

        let team_refs = if teams.is_empty() {
            None
        } else {
            match sibling(path, "cbj") {
                Ok(path) => map_file(&path)?.and_then(|data| {
                    if data.len() < 12 || data[4] == 0 {
                        return None;
                    }
                    let record_size = usize::from(data[4]);
                    let count = le32(&data[8..12]) as usize;
                    let offset = data.len() % record_size;
                    if offset + count * record_size != data.len() || record_size < 8 {
                        return None;
                    }
                    let mut game_numbers = Vec::with_capacity(num_records as usize);
                    let mut number = 0u32;
                    for record in 0..num_records as usize {
                        let flags = index[(record + 1) * CBH_RECORD_SIZE];
                        game_numbers.push(number);
                        if flags & 0x2 == 0 {
                            number += 1;
                        }
                    }
                    Some(TeamRefs {
                        data,
                        offset,
                        record_size,
                        game_numbers,
                    })
                }),
                Err(_) => None,
            }
        };

        Ok(Self {
            num_records,
            players,
            tournaments,
            annotators,
            sources,
            teams,
            index,
            games,
            annotations,
            team_refs,
        })
    }

    /// Returns the number of game records, excluding text records.
    pub fn num_games(&self) -> u32 {
        (0..self.num_records)
            .filter(|&record| !self.is_text(record))
            .count() as u32
    }

    /// Returns true if the given record is a text record rather than a game.
    pub fn is_text(&self, record: u32) -> bool {
        self.index_record(record)[0] & 0x2 != 0
    }

    /// Reads and decodes the game with the given record number.
    ///
    /// # Returns
    ///
    /// * `Ok(None)` if the record is a text record.
    /// * `Ok(Some(Game))` if the game was decoded. Errors in the game are stored in
    ///   `Game::errors`: a game whose moves can not be decoded completely is kept up to the
    ///   error, and a game whose moves can not be decoded at all is kept without moves.
    pub fn read_game(&self, record: u32) -> Result<Option<Game>, CbhGameError> {
        let rec = self.index_record(record);
        if rec[0] & 0x2 != 0 {
            return Ok(None);
        }

        let mut game = self.read_header(record, rec);
        match self
            .decoder(rec, &mut game)
            .and_then(|mut decoder| decoder.decode())
        {
            Ok((line, errors)) => {
                game.line = line;
                game.errors = errors;
            }
            Err(err) => game.moves_error(err.to_string()),
        }
        Ok(Some(game))
    }

    /// Returns the decoder of the moves and the annotations of a game.
    ///
    /// The start position of the game is stored in `game`.
    fn decoder(&self, rec: &[u8], game: &mut Game) -> Result<Decoder<'_>, CbhGameError> {
        let offset = be32(&rec[1..5]) as usize;
        if offset == 0 || offset + 4 > self.games.len() {
            return Err(CbhGameError::Corrupt("no game data"));
        }
        let word = be32(&self.games[offset..offset + 4]);
        if word & CBG_FLAG_TEXT != 0 {
            return Err(CbhGameError::Corrupt("text instead of game data"));
        }
        let size = (word & CBG_SIZE_MASK) as usize;
        if size < 4 || offset + size > self.games.len() {
            return Err(CbhGameError::Corrupt("bad game size"));
        }
        let mode = ((word & CBG_MODE_MASK) >> 24) as u8;
        let encoding = if size == 4 {
            // A game without moves, the encoding does not matter.
            CbgEncoding::from_mode(0).expect("mode 0 is supported")
        } else {
            CbgEncoding::from_mode(mode).ok_or(CbhGameError::Encoding(mode))?
        };
        let mut data = &self.games[offset + 4..offset + size];

        let annotations = self.annotation_data(be32(&rec[5..9]) as usize)?;
        let mut records = annotations;
        while let Some((CBA_NO_MOVE, kind, data, rest)) = annotation_record(records) {
            game.tags.extend(annotation_tag(kind, data, true));
            records = rest;
        }

        let lookup = if word & CBG_FLAG_SETUP != 0 {
            let chess960_size = if encoding.chess960 {
                CBG_CHESS960_SIZE
            } else {
                0
            };
            if data.len() < CBG_SETUP_SIZE + chess960_size {
                return Err(CbhGameError::Corrupt("truncated setup position"));
            }
            let chess960 = if encoding.chess960 {
                Some(&data[CBG_SETUP_SIZE..CBG_SETUP_SIZE + CBG_CHESS960_SIZE])
            } else {
                None
            };
            let lookup = Lookup::setup(&data[..CBG_SETUP_SIZE], chess960)?;
            data = &data[CBG_SETUP_SIZE + chess960_size..];
            // A Chess960 game from the standard start position is a standard game.
            if lookup.board != Chess::default() {
                game.setup = Some(lookup.board.clone());
            }
            lookup
        } else if encoding.chess960 {
            return Err(CbhGameError::Corrupt(
                "Chess960 game without setup position",
            ));
        } else {
            Lookup::standard()
        };
        let mut decoder = Decoder::new(data, annotations, lookup, encoding);
        // The number of moves of the main line, as stored in the index.
        decoder.main_line_plies = (u32::from(rec[45]) * 2).saturating_sub(1);
        Ok(decoder)
    }

    fn index_record(&self, record: u32) -> &[u8] {
        let offset = (record as usize + 1) * CBH_RECORD_SIZE;
        &self.index[offset..offset + CBH_RECORD_SIZE]
    }

    fn annotation_data(&self, offset: usize) -> Result<&[u8], CbhGameError> {
        let data = match &self.annotations {
            Some(data) if offset != 0 => data,
            _ => return Ok(&[]),
        };
        if offset + 14 > data.len() {
            return Err(CbhGameError::Corrupt("bad annotation offset"));
        }
        let size = be32(&data[offset + 10..offset + 14]) as usize;
        if size < 14 || offset + size > data.len() {
            return Err(CbhGameError::Corrupt("bad annotation size"));
        }
        Ok(&data[offset + 14..offset + size])
    }

    fn read_header(&self, record: u32, rec: &[u8]) -> Game {
        let mut game = Game::default();

        let name = |names: &[Option<String>], index: u32| -> String {
            match names.get(index as usize) {
                Some(Some(name)) if !name.is_empty() => name.clone(),
                _ => "?".to_string(),
            }
        };
        game.white = name(&self.players, be24(&rec[9..12]));
        game.black = name(&self.players, be24(&rec[12..15]));

        game.event = "?".to_string();
        game.site = "?".to_string();
        if let Some(Some(tournament)) = self.tournaments.get(be24(&rec[15..18]) as usize) {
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

        if let Some(Some(annotator)) = self.annotators.get(be24(&rec[18..21]) as usize) {
            if !annotator.is_empty() {
                game.tags.push(("Annotator".to_string(), annotator.clone()));
            }
        }
        if let Some(Some(source)) = self.sources.get(be24(&rec[21..24]) as usize) {
            if !source.title.is_empty() {
                game.tags.push(("Source".to_string(), source.title.clone()));
                if !source.date.is_unknown() {
                    game.tags
                        .push(("SourceDate".to_string(), source.date.to_string()));
                }
            }
        }
        if let Some((white, black)) = self.team_refs(record) {
            for (tag, team) in [("WhiteTeam", white), ("BlackTeam", black)] {
                if let Some(Some(team)) = self.teams.get(team as usize) {
                    if !team.title.is_empty() {
                        game.tags.push((tag.to_string(), team.title.clone()));
                        if let Some(nation) = cb_nation(team.nation) {
                            game.tags
                                .push((format!("{}Country", tag), nation.to_string()));
                        }
                    }
                }
            }
        }

        game.date = cb_date(be24(&rec[24..27]));
        game.result = match rec[27] {
            0 => GameResult::BlackWins,
            1 => GameResult::Draw,
            2 => GameResult::WhiteWins,
            _ => GameResult::Unknown,
        };
        game.round = match (rec[29], rec[30]) {
            (0, _) => "?".to_string(),
            (round, 0) => round.to_string(),
            (round, subround) => format!("{}.{}", round, subround),
        };
        let elo = |value: u32| -> u16 {
            if value <= 4000 {
                value as u16
            } else {
                0
            }
        };
        game.white_elo = elo(be16(&rec[31..33]));
        game.black_elo = elo(be16(&rec[33..35]));
        game.eco = cb_eco(be16(&rec[35..37]) as u16);

        let medals = be16(&rec[37..39]);
        let mut flags = String::new();
        if rec[0] & 0x80 != 0 {
            flags.push('D');
        }
        for (bits, flag) in [
            (1 << 3, 'N'),
            (1 << 4, 'P'),
            ((1 << 6) | (1 << 8), 'T'),
            (1 << 12, 'E'),
            (1 << 0, '!'),
            ((1 << 13) | (1 << 14), '?'),
            (1 << 15, 'U'),
        ] {
            if medals & bits != 0 {
                flags.push(flag);
            }
        }
        game.flags = flags;

        game
    }

    fn team_refs(&self, record: u32) -> Option<(u32, u32)> {
        let refs = self.team_refs.as_ref()?;
        let number = *refs.game_numbers.get(record as usize)? as usize;
        let offset = refs.offset + number * refs.record_size;
        let data = refs.data.get(offset..offset + 8)?;
        Some((le32(&data[0..4]), le32(&data[4..8])))
    }
}

/// Returns the path of a companion file of the database, matching the case of the extension.
pub(crate) fn sibling(path: &Path, extension: &str) -> Result<PathBuf, Error> {
    let upper = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.chars().all(|c| c.is_ascii_uppercase()))
        .unwrap_or(false);
    let preferred = if upper {
        extension.to_ascii_uppercase()
    } else {
        extension.to_string()
    };
    for ext in [
        preferred,
        extension.to_ascii_uppercase(),
        extension.to_string(),
    ] {
        let candidate = path.with_extension(ext);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(Error::new(
        ErrorKind::NotFound,
        tr!(
            "Companion file `{}' not found.",
            path.with_extension(extension).display()
        ),
    ))
}

pub(crate) fn invalid_data<S: Into<String>>(message: S) -> Error {
    Error::new(ErrorKind::InvalidData, message.into())
}

/// Memory maps a file, returns `None` for empty files.
pub(crate) fn map_file(path: &Path) -> Result<Option<Mmap>, Error> {
    let file = File::open(path)?;
    if file.metadata()?.len() == 0 {
        return Ok(None);
    }
    // SAFETY: Mmap::map is unsafe because it involves file I/O which might lead to data races
    // if the underlying file is modified while the memory map is active. Here, it's safe
    // because we assume that the database files are not concurrently modified while they're
    // memory-mapped.
    Ok(Some(unsafe { Mmap::map(&file)? }))
}

/// Reads all records of a name file, missing files are treated as empty.
///
/// The header of a name file is as long as the file size modulo the record size, and starts
/// with the number of records as a little endian 32-bit integer.
fn read_records<T, F>(
    path: &Path,
    extension: &str,
    record_size: usize,
    parse: F,
) -> Result<Vec<Option<T>>, Error>
where
    F: Fn(&[u8]) -> T,
{
    let data = match sibling(path, extension) {
        Ok(path) => match map_file(&path)? {
            Some(data) => data,
            None => return Ok(Vec::new()),
        },
        Err(_) => return Ok(Vec::new()),
    };
    if data.len() < 4 {
        return Ok(Vec::new());
    }
    let header = data.len() % record_size;
    let count = (le32(&data[0..4]) as usize).min((data.len() - header) / record_size);
    let mut records = Vec::with_capacity(count);
    for i in 0..count {
        let offset = header + i * record_size;
        let rec = &data[offset..offset + record_size];
        if le32(rec) as i32 == CB_DELETED_RECORD {
            records.push(None);
        } else {
            records.push(Some(parse(rec)));
        }
    }
    Ok(records)
}

fn be16(b: &[u8]) -> u32 {
    (u32::from(b[0]) << 8) | u32::from(b[1])
}

fn be24(b: &[u8]) -> u32 {
    (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2])
}

fn be32(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

fn le24(b: &[u8]) -> u32 {
    u32::from(b[0]) | (u32::from(b[1]) << 8) | (u32::from(b[2]) << 16)
}

fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// Marker for an unused slot in the piece table.
const NO_SQUARE: u8 = 0xff;

/// Index of a piece in the piece table: `color * 6 + role`.
fn piece_index(color: Color, role: Role) -> usize {
    let role = match role {
        Role::King => 0,
        Role::Queen => 1,
        Role::Rook => 2,
        Role::Bishop => 3,
        Role::Knight => 4,
        Role::Pawn => 5,
    };
    if color.is_white() {
        role
    } else {
        6 + role
    }
}

fn square(sq: u8) -> Square {
    Square::new(u32::from(sq & 63))
}

/// The position together with the piece numbering `ChessBase` uses to encode moves.
///
/// `ChessBase` numbers the pieces of each kind, e.g. first and second knight, and encodes a move
/// with the piece number and an offset. Captured pieces are removed and the pieces with higher
/// numbers are renumbered, except for pawns which keep their numbers.
#[derive(Clone)]
struct Lookup {
    board: Chess,
    /// Square of each piece, by piece number and piece index.
    pieces: [[u8; 12]; 10],
    /// Piece number of the piece on each square.
    numbers: [u8; 64],
}

impl Lookup {
    fn standard() -> Self {
        let board = Chess::default();
        let mut lookup = Self {
            board: Chess::default(),
            pieces: [[NO_SQUARE; 12]; 10],
            numbers: [0; 64],
        };
        // Pieces of the same kind are numbered from the a-file to the h-file.
        let mut counts = [0u8; 12];
        for sq in (0u8..16).chain(48..64) {
            if let Some(piece) = board.board().piece_at(square(sq)) {
                let index = piece_index(piece.color, piece.role);
                let number = counts[index];
                counts[index] += 1;
                lookup.pieces[usize::from(number)][index] = sq;
                lookup.numbers[usize::from(sq)] = number;
            }
        }
        lookup.board = board;
        lookup
    }

    /// Decodes a setup position, see `Position::setup` in Scidb.
    ///
    /// `chess960` holds the Chess960 data following the setup position of a Chess960 game.
    fn setup(data: &[u8], chess960: Option<&[u8]>) -> Result<Self, CbhGameError> {
        let mut bits = BitReader::new(data);
        bits.skip(11);
        let turn = if bits.next(1) == 0 {
            Color::White
        } else {
            Color::Black
        };
        let ep_file = bits.next(4);
        bits.skip(4);
        let black_short = bits.next(1) != 0;
        let black_long = bits.next(1) != 0;
        let white_short = bits.next(1) != 0;
        let white_long = bits.next(1) != 0;
        let move_number = bits.next(8).max(1);

        let mut lookup = Self {
            board: Chess::default(),
            pieces: [[NO_SQUARE; 12]; 10],
            numbers: [0; 64],
        };
        let mut board = Board::empty();
        let mut counts = [0u8; 12];
        for i in 0..64u8 {
            if bits.next(1) == 0 {
                continue;
            }
            let (color, role) = match bits.next(4) {
                1 => (Color::White, Role::King),
                2 => (Color::White, Role::Queen),
                3 => (Color::White, Role::Knight),
                4 => (Color::White, Role::Bishop),
                5 => (Color::White, Role::Rook),
                6 => (Color::White, Role::Pawn),
                9 => (Color::Black, Role::King),
                10 => (Color::Black, Role::Queen),
                11 => (Color::Black, Role::Knight),
                12 => (Color::Black, Role::Bishop),
                13 => (Color::Black, Role::Rook),
                14 => (Color::Black, Role::Pawn),
                _ => return Err(CbhGameError::Corrupt("illegal piece in start position")),
            };
            let index = piece_index(color, role);
            let number = counts[index];
            if number == 10 {
                return Err(CbhGameError::Corrupt("too many pieces in start position"));
            }
            counts[index] += 1;
            let sq = cb_square(i);
            board.set_piece_at(square(sq), Piece { color, role });
            lookup.pieces[usize::from(number)][index] = sq;
            lookup.numbers[usize::from(sq)] = number;
        }
        if bits.overflow {
            return Err(CbhGameError::Corrupt("truncated start position"));
        }

        let mut castling_rights = Bitboard::EMPTY;
        for (allowed, color, king_side) in [
            (white_short, Color::White, true),
            (white_long, Color::White, false),
            (black_short, Color::Black, true),
            (black_long, Color::Black, false),
        ] {
            if allowed {
                if let Some(rook) = castling_rook(&board, color, king_side, chess960) {
                    castling_rights.add(rook);
                }
            }
        }
        let ep_square = if ep_file != 0 && ep_file <= 8 {
            let rank = if turn.is_white() { 40 } else { 16 };
            Some(square(rank + ep_file - 1))
        } else {
            None
        };

        let mut setup = Setup::empty();
        setup.board = board;
        setup.turn = turn;
        setup.castling_rights = castling_rights;
        setup.ep_square = ep_square;
        setup.fullmoves = NonZeroU32::new(u32::from(move_number)).unwrap_or(NonZeroU32::MIN);

        // ChessBase allows bad castling rights and invalid en passant squares, fix them silently.
        let mode = if chess960.is_some() {
            CastlingMode::Chess960
        } else {
            CastlingMode::Standard
        };
        lookup.board = Chess::from_setup(setup, mode)
            .or_else(PositionError::ignore_invalid_castling_rights)
            .or_else(PositionError::ignore_invalid_ep_square)
            .map_err(|_| CbhGameError::Corrupt("illegal start position"))?;
        Ok(lookup)
    }

    fn turn(&self) -> Color {
        self.board.turn()
    }

    /// Removes a captured piece from the piece table, renumbering the pieces of the same kind.
    fn capture(&mut self, sq: u8) {
        let piece = match self.board.board().piece_at(square(sq)) {
            Some(piece) => piece,
            None => return,
        };
        let index = piece_index(piece.color, piece.role);
        let captured = self.numbers[usize::from(sq)];
        self.pieces[usize::from(captured)][index] = NO_SQUARE;

        if piece.role == Role::Pawn {
            return;
        }

        for i in 0..10u8 {
            let sq = self.pieces[usize::from(i)][index];
            if sq != NO_SQUARE {
                let number = self.numbers[usize::from(sq)];
                if number > captured {
                    let number = usize::from(number);
                    self.pieces[number - 1][index] = self.pieces[number][index];
                    self.pieces[number][index] = NO_SQUARE;
                    self.numbers[usize::from(sq)] -= 1;
                }
            } else if i != captured {
                return;
            }
        }
    }

    /// Returns the origin and the target squares of the piece with the given number moved by
    /// the given offset.
    ///
    /// The offset wraps around the board; if `dont_wrap` is true a file overflow wraps within
    /// the same rank.
    fn target(
        &self,
        role: Role,
        number: u8,
        mut offset: u8,
        dont_wrap: bool,
    ) -> Result<(u8, u8), CbhGameError> {
        let from = self.pieces[usize::from(number)][piece_index(self.turn(), role)];
        if from == NO_SQUARE {
            return Err(CbhGameError::Corrupt("move of a missing piece"));
        }
        if dont_wrap && (from & 7) + (offset & 7) > 7 {
            offset = offset.wrapping_sub(8);
        }
        Ok((from, from.wrapping_add(offset) & 63))
    }

    /// Moves the piece with the given number by the given offset, updating the piece table.
    ///
    /// Returns the origin and the target squares, see `target`.
    fn advance(
        &mut self,
        role: Role,
        number: u8,
        offset: u8,
        dont_wrap: bool,
        capture: bool,
    ) -> Result<(u8, u8), CbhGameError> {
        let (from, to) = self.target(role, number, offset, dont_wrap)?;
        if capture {
            self.capture(to);
        }
        self.pieces[usize::from(number)][piece_index(self.turn(), role)] = to;
        self.numbers[usize::from(to)] = number;
        Ok((from, to))
    }

    /// Plays the given move on the board after checking its legality.
    fn play(&mut self, m: Move) -> Result<Option<Move>, CbhGameError> {
        if !self.board.is_legal(m) {
            return Err(CbhGameError::Corrupt("illegal move"));
        }
        self.board.play_unchecked(m);
        Ok(Some(m))
    }

    fn normal(&self, role: Role, from: u8, to: u8) -> Move {
        Move::Normal {
            role,
            from: square(from),
            capture: self.board.board().role_at(square(to)),
            to: square(to),
            promotion: None,
        }
    }

    fn piece_move(
        &mut self,
        role: Role,
        number: u8,
        offset: u8,
        dont_wrap: bool,
    ) -> Result<Option<Move>, CbhGameError> {
        let (from, to) = self.target(role, number, offset, dont_wrap)?;
        let m = self.normal(role, from, to);
        self.advance(role, number, offset, dont_wrap, true)?;
        self.play(m)
    }

    fn null_move(&mut self) -> Result<Option<Move>, CbhGameError> {
        self.board = self
            .board
            .clone()
            .swap_turn()
            .map_err(|_| CbhGameError::Corrupt("null move in check"))?;
        Ok(None)
    }

    /// Castles on the given side with the castling rook of the position, which also works for
    /// Chess960 games.
    fn castle(&mut self, king_side: bool) -> Result<Option<Move>, CbhGameError> {
        let turn = self.turn();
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
        self.castle_with(king as u8, rook as u8)
    }

    /// Castles with the king and the rook on the given squares, updating the piece table: the
    /// king moves to the g-file or the c-file and the rook next to it.
    fn castle_with(&mut self, king: u8, rook: u8) -> Result<Option<Move>, CbhGameError> {
        let turn = self.turn();
        let rank = king & !7;
        let king_side = rook > king;
        let king_to = rank | if king_side { 6 } else { 2 };
        let rook_to = rank | if king_side { 5 } else { 3 };
        let rook_index = piece_index(turn, Role::Rook);
        let rook_number = self.numbers[usize::from(rook)];
        if self.pieces[usize::from(rook_number)][rook_index] != rook {
            return Err(CbhGameError::Corrupt(
                "castling rook missing in piece table",
            ));
        }
        self.pieces[0][piece_index(turn, Role::King)] = king_to;
        self.pieces[usize::from(rook_number)][rook_index] = rook_to;
        self.numbers[usize::from(king_to)] = 0;
        self.numbers[usize::from(rook_to)] = rook_number;
        self.play(Move::Castle {
            king: square(king),
            rook: square(rook),
        })
    }

    fn pawn_push(&mut self, number: u8, two: bool) -> Result<Option<Move>, CbhGameError> {
        let offset: u8 = match (self.turn().is_white(), two) {
            (true, false) => 8,
            (true, true) => 16,
            (false, false) => 8u8.wrapping_neg(),
            (false, true) => 16u8.wrapping_neg(),
        };
        let (from, to) = self.advance(Role::Pawn, number, offset, false, false)?;
        let m = self.normal(Role::Pawn, from, to);
        self.play(m)
    }

    fn pawn_capture(&mut self, number: u8, right: bool) -> Result<Option<Move>, CbhGameError> {
        let offset: u8 = match (self.turn().is_white(), right) {
            (true, true) => 9,
            (true, false) => 7,
            (false, true) => 9u8.wrapping_neg(),
            (false, false) => 7u8.wrapping_neg(),
        };
        let (from, to) = self.advance(Role::Pawn, number, offset, false, true)?;
        if self.board.board().piece_at(square(to)).is_some() {
            let m = self.normal(Role::Pawn, from, to);
            return self.play(m);
        }
        // En passant, the captured pawn is behind the target square.
        let captured = if self.turn().is_white() {
            to.wrapping_sub(8)
        } else {
            to.wrapping_add(8)
        } & 63;
        self.capture(captured);
        self.play(Move::EnPassant {
            from: square(from),
            to: square(to),
        })
    }

    /// Plays a move given with its origin and target squares, used for promotions and for
    /// pieces which can not be encoded with a single byte.
    ///
    /// Castling is given as a move of the king from the e-file to the g-file or the c-file, or
    /// as a move of the king onto its own rook. In Chess960 games it is given as a move from
    /// the g-file or the c-file of the back rank onto itself. A move from a1 onto itself is a
    /// null move.
    fn square_move(
        &mut self,
        from: u8,
        to: u8,
        promotion: Role,
        chess960: bool,
    ) -> Result<Option<Move>, CbhGameError> {
        let from = cb_square(from);
        let to = cb_square(to);
        let turn = self.turn();
        let back_rank = if turn.is_white() { 0 } else { 7 };
        if from == to {
            return match (from, chess960, to >> 3 == back_rank, to & 7) {
                (0, _, _, _) => self.null_move(),
                (_, true, true, 6) => self.castle(true),
                (_, true, true, 2) => self.castle(false),
                _ => Err(CbhGameError::Corrupt("bad multiple byte move")),
            };
        }
        let piece = match self.board.board().piece_at(square(from)) {
            Some(piece) if piece.color == turn => piece,
            _ => return Err(CbhGameError::Corrupt("bad multiple byte move")),
        };
        let index = piece_index(turn, piece.role);
        let number = self.numbers[usize::from(from)];
        let target = self.board.board().piece_at(square(to));

        if piece.role == Role::King {
            match target {
                Some(target) if target.color == turn && target.role == Role::Rook => {
                    return self.castle_with(from, to);
                }
                None if !chess960
                    && from == back_rank * 8 + 4
                    && (to == from + 2 || to + 2 == from) =>
                {
                    return self.castle(to > from);
                }
                _ => {}
            }
        }

        let en_passant = piece.role == Role::Pawn && target.is_none() && (from & 7) != (to & 7);
        let promoted = piece.role == Role::Pawn && (to >> 3 == 0 || to >> 3 == 7);
        let m = if en_passant {
            Move::EnPassant {
                from: square(from),
                to: square(to),
            }
        } else {
            Move::Normal {
                role: piece.role,
                from: square(from),
                capture: target.map(|p| p.role),
                to: square(to),
                promotion: if promoted { Some(promotion) } else { None },
            }
        };

        // Keep the piece table in sync, the following single byte moves depend on it.
        let captured = if en_passant {
            if turn.is_white() {
                to.wrapping_sub(8) & 63
            } else {
                to.wrapping_add(8) & 63
            }
        } else {
            to
        };
        self.capture(captured);
        if promoted {
            if self.pieces[usize::from(number)][index] == from {
                self.pieces[usize::from(number)][index] = NO_SQUARE;
            }
            let promoted_index = piece_index(turn, promotion);
            let slot = (0..10u8)
                .find(|&n| self.pieces[usize::from(n)][promoted_index] == NO_SQUARE)
                .ok_or(CbhGameError::Corrupt("too many promoted pieces"))?;
            self.pieces[usize::from(slot)][promoted_index] = to;
            self.numbers[usize::from(to)] = slot;
        } else {
            if self.pieces[usize::from(number)][index] == from {
                self.pieces[usize::from(number)][index] = to;
            }
            self.numbers[usize::from(to)] = number;
        }

        self.play(m)
    }
}

/// Returns the rook a castling right of a setup position uses, `None` if there is none.
///
/// The Chess960 data names the squares of the kings, and of the castling rooks in the order
/// white king side, white queen side, black king side, black queen side. A named king off its
/// square drops the castling rights of its side, a named rook on the right wing is used, else
/// a Chess960 game uses the outermost rook on the wing, and a standard game with the king on
/// its home square uses the corner rook.
pub(crate) fn castling_rook(
    board: &Board,
    color: Color,
    king_side: bool,
    chess960: Option<&[u8]>,
) -> Option<Square> {
    let rank = if color.is_white() { 0 } else { 7 };
    let at = |file: u8| board.piece_at(square(rank * 8 + file));
    let king_file = (0..8u8).find(|&file| at(file) == Some(color.king()))?;
    let wing_rook = |file: u8| at(file) == Some(color.rook()) && (file > king_file) == king_side;
    // A named square is a ChessBase square on the back rank of the side.
    let named = |sq: u8| (sq < 64 && sq % 8 == rank).then_some(sq / 8);

    match chess960 {
        Some(data) => {
            let side = usize::from(color.is_black());
            if named(data[side]).is_some_and(|file| file != king_file) {
                return None;
            }
            let rook = data[2 + side * 2 + usize::from(!king_side)];
            let file = match named(rook) {
                Some(file) if wing_rook(file) => Some(file),
                _ => {
                    let files = (0..8u8).filter(|&file| wing_rook(file));
                    if king_side {
                        files.max()
                    } else {
                        files.min()
                    }
                }
            };
            file.map(|file| square(rank * 8 + file))
        }
        None => {
            let file = if king_side { 7 } else { 0 };
            (king_file == 4 && wing_rook(file)).then(|| square(rank * 8 + file))
        }
    }
}

/// A big-endian bit reader over a byte slice.
struct BitReader<'a> {
    data: &'a [u8],
    bit: usize,
    overflow: bool,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            bit: 0,
            overflow: false,
        }
    }

    fn skip(&mut self, n: usize) {
        self.bit += n;
    }

    fn next(&mut self, n: usize) -> u8 {
        let mut value = 0u8;
        for _ in 0..n {
            let byte = match self.data.get(self.bit / 8) {
                Some(&byte) => byte,
                None => {
                    self.overflow = true;
                    0
                }
            };
            value = (value << 1) | ((byte >> (7 - self.bit % 8)) & 1);
            self.bit += 1;
        }
        value
    }
}

/// A token of the move stream.
enum Token {
    Move(Option<Move>),
    Push,
    Pop,
    Skip,
}

/// A node of the move tree under construction.
///
/// Line start nodes have `is_move` set to false and hold no move.
#[derive(Default)]
pub(crate) struct Node {
    pub(crate) is_move: bool,
    pub(crate) mov: Option<Move>,
    pub(crate) next: Option<usize>,
    pub(crate) variations: Vec<usize>,
    pub(crate) nags: Vec<u8>,
    pub(crate) before: String,
    pub(crate) after: String,
    pub(crate) squares: Vec<String>,
    pub(crate) arrows: Vec<String>,
    pub(crate) commands: Vec<String>,
    pub(crate) medals: Vec<String>,
    pub(crate) evaluations: String,
    pub(crate) training: Vec<String>,
    pub(crate) quotations: Vec<String>,
}

/// Decoder for the move stream (`.cbg`) and the annotations (`.cba`) of a game.
struct Decoder<'a> {
    moves: &'a [u8],
    annotations: &'a [u8],
    encoding: CbgEncoding,
    stack: Vec<Lookup>,
    count: u32,
    nodes: Vec<Node>,
    /// Simple encoding: a move word read ahead of a variation start.
    pending_move: Option<u16>,
    /// Simple encoding: the end of a line follows the last move.
    pending_pop: bool,
    /// Number of moves of the main line according to the index, zero if unknown.
    main_line_plies: u32,
    /// The error which stopped decoding the moves and the node where it occurred.
    broken: Option<(CbhGameError, usize)>,
    /// Errors which did not stop decoding the moves.
    errors: Vec<String>,
}

impl<'a> Decoder<'a> {
    fn new(moves: &'a [u8], annotations: &'a [u8], lookup: Lookup, encoding: CbgEncoding) -> Self {
        Self {
            moves,
            annotations,
            encoding,
            stack: vec![lookup],
            count: 0,
            nodes: Vec::new(),
            pending_move: None,
            pending_pop: false,
            main_line_plies: 0,
            broken: None,
            errors: Vec::new(),
        }
    }

    /// Decodes the moves and the annotations of the game.
    ///
    /// A game which can not be decoded completely is kept up to the error: the error is
    /// returned together with the line and noted in a comment.
    fn decode(&mut self) -> Result<(GameLine, Vec<String>), CbhGameError> {
        self.nodes.push(Node::default());
        if let Err(err) = self.annotate_game() {
            self.annotation_error(err);
        }
        self.decode_line(0, 0)?;
        match self.broken.take() {
            None => self.annotate_rest(),
            Some((err, node)) => {
                // Keep the comment where the error occurred if the node is a move, otherwise
                // at the end of the main line which is always kept.
                let mut target = node;
                if !self.nodes[target].is_move {
                    target = 0;
                    while let Some(next) = self.nodes[target].next {
                        target = next;
                    }
                }
                let text = tr!("Error: {}, the rest of the game could not be decoded.", err);
                let after = &mut self.nodes[target].after;
                if !after.is_empty() {
                    after.push(' ');
                }
                after.push_str(&text);
                self.errors.push(err.to_string());
            }
        }
        Ok((self.build_line(0), std::mem::take(&mut self.errors)))
    }

    /// Stops decoding the moves because of an error at the given node.
    fn fail(&mut self, err: CbhGameError, node: usize) {
        if self.broken.is_none() {
            self.broken = Some((err, node));
        }
    }

    /// Reports an error in the annotations and drops the remaining annotations.
    fn annotation_error(&mut self, err: CbhGameError) {
        self.errors.push(err.to_string());
        self.annotations = &[];
    }

    fn next_byte(&mut self) -> Result<u8, CbhGameError> {
        let (&byte, rest) = self
            .moves
            .split_first()
            .ok_or(CbhGameError::Corrupt("unexpected end of moves"))?;
        self.moves = rest;
        Ok(self.encoding.translate(byte, self.count as u8))
    }

    /// Plays a move given as a word with the origin square in bits 0-5, the target square in
    /// bits 6-11 and the promotion piece in bits 12-13.
    fn square_move(&mut self, word: u16) -> Result<Option<Move>, CbhGameError> {
        let promotion = match (word >> 12) & 3 {
            0 => Role::Queen,
            1 => Role::Rook,
            2 => Role::Bishop,
            _ => Role::Knight,
        };
        let chess960 = self.encoding.chess960;
        let lookup = self.stack.last_mut().expect("empty position stack");
        lookup.square_move(
            (word & 63) as u8,
            ((word >> 6) & 63) as u8,
            promotion,
            chess960,
        )
    }

    /// Returns the next token of a move stream in the simple encoding: pairs of bytes with
    /// a move word, where bit 15 starts a variation before the move and bit 14 ends the line
    /// after the move.
    fn next_simple_token(&mut self) -> Result<Token, CbhGameError> {
        if self.pending_pop {
            self.pending_pop = false;
            if self.stack.len() > 1 {
                self.stack.pop();
            }
            return Ok(Token::Pop);
        }

        let word = match self.pending_move.take() {
            Some(word) => word,
            None => {
                if self.moves.is_empty() {
                    return Ok(Token::Pop);
                }
                let hi = u16::from(self.next_byte()?);
                let lo = u16::from(self.next_byte()?);
                let word = (hi << 8) | lo;
                if word & 0x8000 != 0 {
                    let top = self.stack.last().expect("empty position stack").clone();
                    self.stack.push(top);
                    self.pending_move = Some(word & !0x8000);
                    return Ok(Token::Push);
                }
                word
            }
        };

        let m = self.square_move(word & 0x3fff)?;
        self.count = self.count.wrapping_add(1);
        self.pending_pop = word & 0x4000 != 0;
        Ok(Token::Move(m))
    }

    fn next_token(&mut self) -> Result<Token, CbhGameError> {
        // After an error, all lines end.
        if self.broken.is_some() {
            return Ok(Token::Pop);
        }
        if self.encoding.simple {
            return self.next_simple_token();
        }

        // Every game ends with a final POP, but some games do not, so we must test
        // whether more bytes are available.
        if self.moves.is_empty() {
            return Ok(Token::Pop);
        }

        let token = self.next_byte()?;
        let lookup = self.stack.last_mut().expect("empty position stack");

        // Offset of a move given as a file and rank delta.
        let o = |x: i8, y: i8| x.wrapping_add(y.wrapping_mul(8)) as u8;

        let m = match token {
            0x00 => lookup.null_move()?,
            0x01..=0x08 => {
                const KING: [(i8, i8); 8] = [
                    (0, 1),
                    (1, 1),
                    (1, 0),
                    (1, 7),
                    (0, 7),
                    (7, 7),
                    (7, 0),
                    (7, 1),
                ];
                let (x, y) = KING[usize::from(token - 0x01)];
                lookup.piece_move(Role::King, 0, o(x, y), true)?
            }
            0x09 => lookup.castle(true)?,
            0x0a => lookup.castle(false)?,
            0x0b..=0x26 => lookup.piece_move(Role::Queen, 0, queen_offset(token - 0x0b), true)?,
            0x27..=0x34 => lookup.piece_move(Role::Rook, 0, rook_offset(token - 0x27), true)?,
            0x35..=0x42 => lookup.piece_move(Role::Rook, 1, rook_offset(token - 0x35), true)?,
            0x43..=0x50 => lookup.piece_move(Role::Bishop, 0, bishop_offset(token - 0x43), true)?,
            0x51..=0x5e => lookup.piece_move(Role::Bishop, 1, bishop_offset(token - 0x51), true)?,
            0x5f..=0x66 => {
                lookup.piece_move(Role::Knight, 0, knight_offset(token - 0x5f), false)?
            }
            0x67..=0x6e => {
                lookup.piece_move(Role::Knight, 1, knight_offset(token - 0x67), false)?
            }
            0x6f..=0x8e => {
                let number = (token - 0x6f) / 4;
                match (token - 0x6f) % 4 {
                    0 => lookup.pawn_push(number, false)?,
                    1 => lookup.pawn_push(number, true)?,
                    2 => lookup.pawn_capture(number, true)?,
                    _ => lookup.pawn_capture(number, false)?,
                }
            }
            0x8f..=0xaa => lookup.piece_move(Role::Queen, 1, queen_offset(token - 0x8f), true)?,
            0xab..=0xc6 => lookup.piece_move(Role::Queen, 2, queen_offset(token - 0xab), true)?,
            0xc7..=0xd4 => lookup.piece_move(Role::Rook, 2, rook_offset(token - 0xc7), true)?,
            0xd5..=0xe2 => lookup.piece_move(Role::Bishop, 2, bishop_offset(token - 0xd5), true)?,
            0xe3..=0xea => {
                lookup.piece_move(Role::Knight, 2, knight_offset(token - 0xe3), false)?
            }
            CBG_TOKEN_MULTI_BYTE => {
                let hi = u16::from(self.next_byte()?);
                let lo = u16::from(self.next_byte()?);
                self.square_move((hi << 8) | lo)?
            }
            CBG_TOKEN_PUSH => {
                let top = lookup.clone();
                self.stack.push(top);
                return Ok(Token::Push);
            }
            CBG_TOKEN_POP => {
                if self.stack.len() > 1 {
                    self.stack.pop();
                }
                return Ok(Token::Pop);
            }
            // Padding and unused tokens.
            _ => return Ok(Token::Skip),
        };

        self.count = self.count.wrapping_add(1);
        Ok(Token::Move(m))
    }

    /// Decodes a line until the end of the line, see `GameDecoder::decodeMoves` in Scidb.
    ///
    /// `ChessBase` stores the alternatives at a branching point as a sequence of pushed lines,
    /// followed by the moves of the last alternative. The first pushed line is the main line.
    fn decode_line(&mut self, mut root: usize, depth: usize) -> Result<(), CbhGameError> {
        if depth > MAX_VARIATION_DEPTH {
            self.fail(CbhGameError::Corrupt("variations nested too deep"), root);
            return Ok(());
        }

        let mut pushed: Vec<usize> = Vec::new();
        loop {
            let token = match self.next_token() {
                Ok(token) => token,
                // Some games lack the final end of line and continue with leftover bytes:
                // the game is complete if the main line has all the moves the index states.
                Err(_)
                    if depth == 0
                        && pushed.is_empty()
                        && self.main_line_plies > 0
                        && self.main_line_length() >= self.main_line_plies =>
                {
                    return Ok(());
                }
                Err(err) => {
                    self.fail(err, root);
                    Token::Pop
                }
            };
            match token {
                Token::Move(m) => {
                    let node = self.nodes.len();
                    self.nodes.push(Node {
                        is_move: true,
                        mov: m,
                        ..Node::default()
                    });
                    if pushed.is_empty() {
                        self.nodes[root].next = Some(node);
                    } else {
                        root = match self.branch(root, &pushed) {
                            Ok(first) => first,
                            Err(err) => {
                                self.fail(err, root);
                                return Ok(());
                            }
                        };
                        let last = pushed[0];
                        self.nodes[root].variations.push(last);
                        self.nodes[last].next = Some(node);
                        pushed.clear();
                    }
                    if let Err(err) = self.annotate(node, self.count.wrapping_sub(1)) {
                        self.annotation_error(err);
                    }
                    root = node;
                }
                Token::Push => {
                    let node = self.nodes.len();
                    self.nodes.push(Node::default());
                    pushed.push(node);
                    self.decode_line(node, depth + 1)?;
                }
                Token::Pop => {
                    if !pushed.is_empty() {
                        // Alternatives without a following move: keep the main line and
                        // its alternatives.
                        if let Err(err) = self.branch(root, &pushed) {
                            self.fail(err, root);
                        }
                    }
                    return Ok(());
                }
                Token::Skip => {}
            }
        }
    }

    /// Returns the number of moves of the main line decoded so far.
    fn main_line_length(&self) -> u32 {
        let mut length = 0;
        let mut current = self.nodes.first().and_then(|node| node.next);
        while let Some(index) = current {
            length += 1;
            current = self.nodes[index].next;
        }
        length
    }

    /// Continues the line at `root` with the first pushed line and attaches the other pushed
    /// lines as alternatives of its first move, returns the first move.
    fn branch(&mut self, root: usize, pushed: &[usize]) -> Result<usize, CbhGameError> {
        let main = pushed[0];
        let first = self.nodes[main]
            .next
            .take()
            .ok_or(CbhGameError::Corrupt("empty main line"))?;
        self.nodes[root].next = Some(first);
        for &variation in &pushed[1..] {
            if self.nodes[variation].next.is_some() {
                self.nodes[first].variations.push(variation);
            }
        }
        Ok(first)
    }

    /// Returns the next annotation record: its move number, type and data.
    ///
    /// Records are sorted by move number, the records of the game as a whole come first.
    fn peek_annotation(&self) -> Option<(u32, u8, &'a [u8], &'a [u8])> {
        annotation_record(self.annotations)
    }

    /// Reads the annotations of the game as a whole, they belong to the start of the game.
    fn annotate_game(&mut self) -> Result<(), CbhGameError> {
        while let Some((CBA_NO_MOVE, kind, data, rest)) = self.peek_annotation() {
            self.annotations = rest;
            self.apply_annotation(0, kind, data)?;
        }
        Ok(())
    }

    /// Reads the annotations left after decoding the moves: they belong to moves which do not
    /// exist. They are kept after the last move of the main line, or at the start of the game
    /// if it has no moves, except for the symbols.
    fn annotate_rest(&mut self) {
        let mut target = 0;
        while let Some(next) = self.nodes[target].next {
            target = next;
        }
        while let Some((_, kind, data, rest)) = self.peek_annotation() {
            self.annotations = rest;
            let node = &mut self.nodes[target];
            match kind {
                CBA_TEXT_BEFORE | CBA_TEXT_AFTER => {
                    decode_text(comment_text(data), &mut node.after, &mut node.nags);
                }
                // The side of the symbols is not known.
                CBA_SYMBOLS => {}
                _ => {
                    let _ = apply_annotation(node, target == 0, true, true, kind, data);
                }
            }
        }
    }

    /// Reads the annotations of the given move.
    fn annotate(&mut self, node: usize, move_number: u32) -> Result<(), CbhGameError> {
        loop {
            let (number, kind, data, rest) = match self.peek_annotation() {
                Some(annotation) => annotation,
                None => {
                    self.annotations = &[];
                    return Ok(());
                }
            };
            let target = if number == CBA_NO_MOVE {
                0
            } else if number > move_number {
                return Ok(());
            } else {
                node
            };
            self.annotations = rest;
            // Skip annotations of moves which do not exist.
            if target == 0 || number == move_number {
                self.apply_annotation(target, kind, data)?;
            }
        }
    }

    /// Applies an annotation to a move, or to the start of the game if `target` is zero.
    fn apply_annotation(
        &mut self,
        target: usize,
        kind: u8,
        data: &[u8],
    ) -> Result<(), CbhGameError> {
        let white = self.mover_is_white();
        let data = match kind {
            CBA_TEXT_BEFORE | CBA_TEXT_AFTER => comment_text(data),
            CBA_EVALUATIONS => {
                if let (0, Some(evp)) = (target, cb_evaluations(data, true)) {
                    add_evaluations(&mut self.nodes[0], &evp);
                }
                return Ok(());
            }
            _ => data,
        };
        apply_annotation(
            &mut self.nodes[target],
            target == 0,
            white,
            true,
            kind,
            data,
        )
    }

    /// Returns true if the last move was played by white.
    fn mover_is_white(&self) -> bool {
        self.stack
            .last()
            .map(|lookup| !lookup.turn().is_white())
            .unwrap_or(true)
    }

    /// Converts the move tree starting at the given line start node into a `GameLine`.
    fn build_line(&mut self, start: usize) -> GameLine {
        build_line(&mut self.nodes, start)
    }
}

/// Returns the first annotation record: its move number, type, data and the rest of the records.
fn annotation_record(annotations: &[u8]) -> Option<(u32, u8, &[u8], &[u8])> {
    if annotations.len() < 6 {
        return None;
    }
    let number = be24(annotations);
    let kind = annotations[3];
    let length = (be16(&annotations[4..6]) as usize).checked_sub(6)?;
    if 6 + length > annotations.len() {
        return None;
    }
    Some((
        number,
        kind,
        &annotations[6..6 + length],
        &annotations[6 + length..],
    ))
}

/// Returns the PGN tag of an annotation of the game as a whole, `None` if the annotation has
/// no tag.
pub(crate) fn annotation_tag(kind: u8, data: &[u8], classic: bool) -> Option<(String, String)> {
    let (name, value) = match kind {
        CBA_TIME_CONTROL => ("TimeControl", cb_time_control(data, classic)?),
        CBA_CLOCK_WHITE => ("WhiteClock", cb_clock(data, classic)?),
        CBA_CLOCK_BLACK => ("BlackClock", cb_clock(data, classic)?),
        _ => return None,
    };
    Some((name.to_string(), value))
}

/// Applies an annotation to a node, `game` is true for the start of the game and `white` is
/// true if the annotated move was played by white.
///
/// The data of a text annotation is the text without its language code.
#[allow(
    clippy::fn_params_excessive_bools,
    reason = "the flags select the target and the layout of the data"
)]
pub(crate) fn apply_annotation(
    target: &mut Node,
    game: bool,
    white: bool,
    classic: bool,
    kind: u8,
    data: &[u8],
) -> Result<(), CbhGameError> {
    match kind {
        CBA_TIME_SPENT => target.commands.extend(cb_time_spent(data, classic)),
        CBA_ENGINE_EVALUATION => target.commands.extend(cb_engine_evaluation(data)),
        CBA_STATISTICS => target.commands.extend(cb_statistics(data)),
        // The clocks of the game as a whole are tags.
        CBA_CLOCK_WHITE | CBA_CLOCK_BLACK if !game => target
            .commands
            .extend(cb_clock(data, classic).map(|clock| format!("[%clk {}]", clock))),
        CBA_MEDAL => target.medals.extend(cb_medal(data, classic)),
        // A question at a move is asked before the move.
        CBA_TRAINING => match training(data, classic) {
            Some(training) if game => target.training.push(training),
            Some(training) if target.before.is_empty() => target.before = training,
            Some(training) => target.before = format!("{} {}", training, target.before),
            None => {}
        },
        CBA_QUOTATION => {
            let quotation = if classic {
                CbQuotation::parse(data)
            } else {
                cb2_quotation(data)
            };
            if let Some(quotation) = quotation {
                target.quotations.push(quotation.text());
            }
        }
        CBA_TEXT_BEFORE if !game => decode_text(data, &mut target.before, &mut target.nags),
        CBA_TEXT_BEFORE | CBA_TEXT_AFTER => decode_text(data, &mut target.after, &mut target.nags),
        CBA_SYMBOLS => {
            if data.len() > 3 {
                return Err(CbhGameError::Corrupt("bad symbol annotation"));
            }
            // NAGs belong to moves, there is none at the start of the game.
            if game {
                return Ok(());
            }
            let nags = [
                data.first().and_then(|&b| cb_move_nag(b, white)),
                data.get(1).and_then(|&b| cb_eval_nag(b, white)),
                data.get(2).and_then(|&b| cb_prefix_nag(b)),
            ];
            for nag in nags.into_iter().flatten() {
                if !target.nags.contains(&nag) {
                    target.nags.push(nag);
                }
            }
        }
        CBA_SQUARES => {
            for chunk in data.as_chunks::<2>().0 {
                if let (Some(color), Some(sq)) = (cb_mark_color(chunk[0]), mark_square(chunk[1])) {
                    target.squares.push(format!("{}{}", color, sq));
                }
            }
        }
        CBA_ARROWS => {
            for chunk in data.as_chunks::<3>().0 {
                if let (Some(color), Some(from), Some(to)) = (
                    cb_mark_color(chunk[0]),
                    mark_square(chunk[1]),
                    mark_square(chunk[2]),
                ) {
                    target.arrows.push(format!("{}{}{}", color, from, to));
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// Sets the `[%evp]` command of the engine evaluations of the start of the game, unless the game
/// already has one.
pub(crate) fn add_evaluations(game: &mut Node, evp: &str) {
    if game.evaluations.is_empty() {
        game.evaluations = evp.to_string();
    }
}

/// Converts the move tree starting at the given line start node into a `GameLine`.
pub(crate) fn build_line(nodes: &mut [Node], start: usize) -> GameLine {
    let mut line = GameLine {
        comment: take_comment(&mut nodes[start]),
        nodes: Vec::new(),
    };
    let mut current = nodes[start].next;
    while let Some(index) = current {
        let node = &mut nodes[index];
        current = node.next;
        if !node.is_move {
            continue;
        }

        // Text before a move belongs to the line start or to the previous move.
        let before = std::mem::take(&mut node.before);
        if !before.is_empty() {
            let comment = match line.nodes.last_mut() {
                Some(previous) => &mut previous.comment,
                None => &mut line.comment,
            };
            append_comment(comment, &before);
        }

        let comment = take_comment(node);

        let mov = node.mov.take();
        let nags = std::mem::take(&mut node.nags);
        let variations = std::mem::take(&mut node.variations);
        let variations = variations
            .into_iter()
            .map(|variation| build_line(nodes, variation))
            .filter(|variation| !variation.nodes.is_empty())
            .collect();

        line.nodes.push(GameNode {
            mov,
            nags,
            comment,
            variations,
        });
    }
    line
}

/// Takes the commands, the coloured squares, the arrows, the medals, the evaluations, the
/// training questions, the quotations and the text after a move of a node as a comment, in the
/// order `ChessBase` writes them.
///
/// Squares and arrows are written as `[%csl Gd4,Re5]` and `[%cal Gd2d4]` commands, a quotation
/// follows the commands after a `;`.
fn take_comment(node: &mut Node) -> String {
    let mut comment = std::mem::take(&mut node.commands).concat();
    if !node.squares.is_empty() {
        comment.push_str(&format!("[%csl {}]", node.squares.join(",")));
        node.squares.clear();
    }
    if !node.arrows.is_empty() {
        comment.push_str(&format!("[%cal {}]", node.arrows.join(",")));
        node.arrows.clear();
    }
    comment.push_str(&std::mem::take(&mut node.medals).concat());
    comment.push_str(&std::mem::take(&mut node.evaluations));
    comment.push_str(&std::mem::take(&mut node.training).concat());
    for quotation in std::mem::take(&mut node.quotations) {
        if !comment.is_empty() {
            comment.push(';');
        }
        comment.push_str(&quotation);
    }
    let after = std::mem::take(&mut node.after);
    if !after.is_empty() {
        if !comment.is_empty() {
            comment.push(' ');
        }
        comment.push_str(&after);
    }
    comment
}

/// Appends a comment text to an existing comment, separated by a newline.
fn append_comment(comment: &mut String, text: &str) {
    if !comment.is_empty() {
        comment.push('\n');
    }
    comment.push_str(text);
}

/// Formats the square of a coloured square or arrow annotation.
fn mark_square(sq: u8) -> Option<String> {
    let sq = sq.checked_sub(1)?;
    if sq > 63 {
        return None;
    }
    let sq = cb_square(sq);
    Some(format!(
        "{}{}",
        char::from(b'a' + (sq & 7)),
        char::from(b'1' + (sq >> 3))
    ))
}

/// Returns the text of a comment annotation, which is preceded by a two byte language code.
fn comment_text(data: &[u8]) -> &[u8] {
    data.get(2..).unwrap_or_default()
}

/// Languages of the texts of a training question and their names in a `[%tqu]` command.
const TRAINING_LANGUAGES: [(u16, &str); 9] = [
    (0, "En"),
    (1, "De"),
    (2, "Fr"),
    (3, "Es"),
    (4, "It"),
    (5, "Nl"),
    (6, "Pt"),
    (12, "Pl"),
    (18, "Gr"),
];

/// Texts of a training question by language.
type Texts = Vec<(u16, String)>;

/// The answer of a solution of a training question.
enum TrainingAnswer {
    /// The move of a move question.
    Move([u8; 3]),
    /// The choice of a multiple choice question.
    Choice(Texts),
}

/// A solution of a training question.
struct TrainingSolution {
    answer: TrainingAnswer,
    feedback: Texts,
    points: u8,
}

/// Reads the texts of a training question, each preceded by its language and its size.
fn training_texts(data: &mut &[u8], classic: bool) -> Option<Texts> {
    let u16_le = |data: &mut &[u8]| Some(u16::from_le_bytes(take(data, 2)?.try_into().ok()?));
    let mut texts = Vec::new();
    for _ in 0..u16_le(data)? {
        let language = u16_le(data)?;
        let size = if classic {
            usize::from(u16_le(data)?)
        } else {
            u32::from_le_bytes(take(data, 4)?.try_into().ok()?) as usize
        };
        let mut text = String::new();
        decode_text(take(data, size)?, &mut text, &mut Vec::new());
        texts.push((language, text));
    }
    Some(texts)
}

/// Returns the text in the given language.
fn training_text(texts: &Texts, language: u16) -> Option<&str> {
    texts
        .iter()
        .find(|&&(lang, _)| lang == language)
        .map(|(_, text)| text.as_str())
}

/// Quotes a text of a `[%tqu]` command, which may not contain quotes and brackets.
fn training_quote(text: &str) -> String {
    let text: String = text
        .chars()
        .map(|c| match c {
            '"' => '\'',
            '{' | '[' => '(',
            '}' | ']' => ')',
            c if c.is_control() || c == '\u{a0}' => ' ',
            c => c,
        })
        .collect();
    format!(
        "\"{}\"",
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    )
}

/// Formats a training question as a `[%tqu]` command, as `ChessBase` writes it: for each
/// language the language, the question, the two hints and for each solution the move or the
/// choice, the feedback and the points.
///
/// `classic` selects the layout of a `ChessBase` annotation over a `ChessBase` 2 annotation.
/// Returns `None` if the data is not valid.
fn training(mut data: &[u8], classic: bool) -> Option<String> {
    let data = &mut data;
    let kind = if classic {
        if take(data, 2)? != [1, 0] {
            return None;
        }
        let kind = take(data, 1)?[0];
        take(data, 2)?; // size
        u32::from(kind)
    } else {
        if take(data, 2)? != [1, 1] {
            return None;
        }
        u32::from_le_bytes(take(data, 4)?.try_into().ok()?)
    };
    take(data, 4 + 2)?; // time limit and points
    let questions = training_texts(data, classic)?;
    training_texts(data, classic)?; // extra texts
    let hints1 = training_texts(data, classic)?;
    let hints2 = training_texts(data, classic)?;
    let mut solutions = Vec::new();
    for _ in 0..take(data, 1)?[0] {
        let (answer, points) = match kind {
            1 => {
                let answer = take(data, 3)?.try_into().ok()?;
                (TrainingAnswer::Move(answer), take(data, 1)?[0])
            }
            2 => {
                let points = take(data, 1)?[0];
                (
                    TrainingAnswer::Choice(training_texts(data, classic)?),
                    points,
                )
            }
            _ => return None,
        };
        let feedback = training_texts(data, classic)?;
        solutions.push(TrainingSolution {
            answer,
            feedback,
            points,
        });
    }

    // The languages of the questions, or of all texts if there is no question.
    let mut used: Vec<u16> = questions.iter().map(|&(language, _)| language).collect();
    if used.is_empty() {
        let mut texts = vec![&hints1, &hints2];
        for solution in &solutions {
            if let TrainingAnswer::Choice(choices) = &solution.answer {
                texts.push(choices);
            }
            texts.push(&solution.feedback);
        }
        used.extend(texts.into_iter().flatten().map(|&(language, _)| language));
    }
    let mut languages: Vec<(u16, &str)> = TRAINING_LANGUAGES
        .into_iter()
        .filter(|(language, _)| used.contains(language))
        .collect();
    if languages.is_empty() {
        languages.push(TRAINING_LANGUAGES[0]);
    }

    let mut fields = Vec::new();
    for (language, name) in languages {
        fields.push(training_quote(name));
        for texts in [&questions, &hints1, &hints2] {
            fields.push(training_quote(training_text(texts, language).unwrap_or("")));
        }
        for solution in &solutions {
            let answer = match &solution.answer {
                TrainingAnswer::Move(answer) => training_move(*answer),
                TrainingAnswer::Choice(choices) => training_text(choices, language)
                    .or_else(|| choices.first().map(|(_, text)| text.as_str()))
                    .unwrap_or("")
                    .to_string(),
            };
            let feedback = training_text(&solution.feedback, language)
                .or_else(|| {
                    solution
                        .feedback
                        .iter()
                        .find(|(lang, _)| TRAINING_LANGUAGES.iter().any(|(known, _)| known == lang))
                        .map(|(_, text)| text.as_str())
                })
                .unwrap_or("");
            fields.push(training_quote(&answer));
            fields.push(training_quote(feedback));
            fields.push(solution.points.to_string());
        }
    }
    Some(format!("[%tqu {}]", fields.join(",")))
}

/// Formats the move of a training question solution, e.g. `f7f8Q`, empty if it is not valid.
fn training_move([from, to, promotion]: [u8; 3]) -> String {
    if from >= 64 || to >= 64 {
        return String::new();
    }
    let square = |sq: u8| format!("{}{}", char::from(b'a' + sq / 8), char::from(b'1' + sq % 8));
    let mut uci = format!("{}{}", square(from), square(to));
    // The promotion byte of other moves is not initialised.
    let promotes = (from / 8).abs_diff(to / 8) <= 1
        && ((from % 8 == 6 && to % 8 == 7) || (from % 8 == 1 && to % 8 == 0));
    if promotes {
        match promotion {
            2 => uci.push('Q'),
            3 => uci.push('N'),
            4 => uci.push('B'),
            5 => uci.push('R'),
            _ => {}
        }
    }
    uci
}

/// Decodes the text of a comment annotation, see `GameDecoder::decodeComment` in Scidb.
///
/// `ChessBase` embeds figurines and symbols in the text, the latter are written out in text, a
/// diagram symbol is turned into a NAG.
pub(crate) fn decode_text(text: &[u8], comment: &mut String, nags: &mut Vec<u8>) {
    // NAG used by Scid for diagrams.
    const NAG_DIAGRAM: u8 = 201;

    if text.is_empty() {
        return;
    }

    // A text in UTF-8 is taken as it is, apart from control characters.
    if let Some(text) = cb_utf8(text) {
        let mut result = String::with_capacity(text.len());
        let mut chars = text.trim_start().chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\r' => {
                    result.push('\n');
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                }
                '\0'..='\x07' => {}
                c => result.push(c),
            }
        }
        let result = result.trim_end();
        if !result.is_empty() {
            append_comment(comment, result);
        }
        return;
    }

    let start = text
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(text.len());

    let mut bytes: Vec<u8> = Vec::with_capacity(text.len());
    let mut i = start;
    while i < text.len() {
        let c = text[i];
        if (0x20..0x7f).contains(&c) {
            bytes.push(c);
        } else if c == b'\r' {
            bytes.push(b'\n');
            if text.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
        } else if let Some(figurine) = cb_figurine(c) {
            bytes.push(figurine as u8);
        } else if let Some(symbol) = cb_comment_symbol(c) {
            bytes.extend_from_slice(symbol.as_bytes());
        } else if c == CB_COMMENT_DIAGRAM {
            if !nags.contains(&NAG_DIAGRAM) {
                nags.push(NAG_DIAGRAM);
            }
        } else if text.len() == 1 {
            // A single non-printable byte seems to be a special instruction.
            return;
        } else if c > 0x07 {
            bytes.push(c);
        }
        i += 1;
    }
    while bytes.last().is_some_and(|b| b.is_ascii_whitespace()) {
        bytes.pop();
    }
    if !bytes.is_empty() {
        append_comment(comment, &decode_cp1252(&bytes));
    }
}

fn queen_offset(index: u8) -> u8 {
    if index < 14 {
        rook_offset(index)
    } else {
        bishop_offset(index - 14)
    }
}

fn rook_offset(index: u8) -> u8 {
    if index < 7 {
        // Up the file, wrapping around the board.
        (index + 1) * 8
    } else {
        // Along the rank, wrapping within the rank.
        index - 6
    }
}

fn bishop_offset(index: u8) -> u8 {
    if index < 7 {
        // Up-right diagonal.
        (index + 1) * 9
    } else {
        // Up-left diagonal: file + x, rank - x for x in 1..=7.
        let x = index - 6;
        x.wrapping_add(8u8.wrapping_mul(8 - x))
    }
}

fn knight_offset(index: u8) -> u8 {
    const KNIGHT: [(i8, i8); 8] = [
        (2, 1),
        (1, 2),
        (-1, 2),
        (-2, 1),
        (-2, -1),
        (-1, -2),
        (1, -2),
        (2, -1),
    ];
    let (x, y) = KNIGHT[usize::from(index)];
    x.wrapping_add(y.wrapping_mul(8)) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offset(x: i32, y: i32) -> u8 {
        (x + y * 8) as u8
    }

    #[test]
    fn test_offsets() {
        // Rook: OFFSET(0, 1) .. OFFSET(0, 7), OFFSET(1, 0) .. OFFSET(7, 0)
        for i in 0..7 {
            assert_eq!(rook_offset(i), offset(0, i as i32 + 1));
            assert_eq!(rook_offset(i + 7), offset(i as i32 + 1, 0));
        }
        // Bishop: OFFSET(1, 1) .. OFFSET(7, 7), OFFSET(1, 7) .. OFFSET(7, 1)
        for i in 0..7 {
            assert_eq!(bishop_offset(i), offset(i as i32 + 1, i as i32 + 1));
            assert_eq!(bishop_offset(i + 7), offset(i as i32 + 1, 7 - i as i32));
        }
        // Queen: rook moves followed by bishop moves.
        assert_eq!(queen_offset(0), offset(0, 1));
        assert_eq!(queen_offset(13), offset(7, 0));
        assert_eq!(queen_offset(14), offset(1, 1));
        assert_eq!(queen_offset(27), offset(7, 1));
        // Knight
        assert_eq!(knight_offset(0), offset(2, 1));
        assert_eq!(knight_offset(4), (-10i32) as u8);
    }

    #[test]
    fn test_standard_lookup() {
        let lookup = Lookup::standard();
        let wr = piece_index(Color::White, Role::Rook);
        let bp = piece_index(Color::Black, Role::Pawn);
        assert_eq!(lookup.pieces[0][wr], 0); // a1
        assert_eq!(lookup.pieces[1][wr], 7); // h1
        assert_eq!(lookup.pieces[7][bp], 55); // h7
        assert_eq!(lookup.numbers[7], 1);
        assert_eq!(lookup.numbers[55], 7);
    }

    #[test]
    fn test_encoding_modes() {
        assert!(CbgEncoding::from_mode(1).is_none());
        assert!(CbgEncoding::from_mode(11).is_none());
        // Mode 0 subtracts the move number before the lookup, the others after it.
        let mode0 = CbgEncoding::from_mode(0).unwrap();
        assert_eq!(mode0.translate(5, 2), CBG_MODE_0[3]);
        let mode10 = CbgEncoding::from_mode(10).unwrap();
        assert!(mode10.chess960 && !mode10.simple);
        assert_eq!(mode10.translate(5, 2), CBG_MODE_10[5].wrapping_sub(2));
        assert!(CbgEncoding::from_mode(5).unwrap().simple);
    }

    #[test]
    fn test_chess960_castling() {
        // RBKNNQBR: king on c1, rooks on a1 and h1.
        let board: Board = "rbknnqbr/pppppppp/8/8/8/8/PPPPPPPP/RBKNNQBR"
            .parse()
            .unwrap();
        // Kings c1 c8, rooks h1 a1 h8 a8 as ChessBase squares, position number 748.
        let data = [0x10, 0x17, 0x38, 0x00, 0x3f, 0x07, 0x02, 0xec];
        assert_eq!(
            castling_rook(&board, Color::White, true, Some(&data)),
            Some(Square::H1)
        );
        assert_eq!(
            castling_rook(&board, Color::Black, false, Some(&data)),
            Some(Square::A8)
        );
        // An invalid named rook falls back to the outermost rook of the wing.
        let data = [0x10, 0x17, 0xff, 0x00, 0x3f, 0x07, 0x02, 0xec];
        assert_eq!(
            castling_rook(&board, Color::White, true, Some(&data)),
            Some(Square::H1)
        );
        // A standard game needs the king on its home square.
        assert_eq!(castling_rook(&board, Color::White, true, None), None);

        // Castling queen side: king c1 stays on c1, rook a1 goes to d1.
        let mut setup = Setup::empty();
        setup.board = "r1k4r/8/8/8/8/8/8/R1K4R".parse().unwrap();
        setup.castling_rights = Bitboard::from(Square::A1) | Bitboard::from(Square::H1);
        let mut lookup = Lookup {
            board: Chess::from_setup(setup, CastlingMode::Chess960).unwrap(),
            pieces: [[NO_SQUARE; 12]; 10],
            numbers: [0; 64],
        };
        let rook = piece_index(Color::White, Role::Rook);
        lookup.pieces[0][piece_index(Color::White, Role::King)] = 2;
        lookup.pieces[0][rook] = 0;
        lookup.pieces[1][rook] = 7;
        lookup.numbers[7] = 1;
        let m = lookup.castle(false).unwrap().unwrap();
        assert_eq!(
            m,
            Move::Castle {
                king: Square::C1,
                rook: Square::A1
            }
        );
        assert_eq!(lookup.pieces[0][rook], 3);
        assert_eq!(lookup.pieces[1][rook], 7);
        assert_eq!(lookup.board.board().king_of(Color::White), Some(Square::C1));
    }

    #[test]
    fn test_decode_comment() {
        let mut comment = String::new();
        let mut nags = Vec::new();
        decode_text(
            comment_text(b"\0\0  good \xb2 for \xa4\x9e  "),
            &mut comment,
            &mut nags,
        );
        assert_eq!(comment, "good += for N");
        assert_eq!(nags, vec![201]);

        // UTF-8: the bytes of "ä" must not be taken as a figurine.
        let mut comment = String::new();
        decode_text(
            comment_text("\0\0Atmosph\u{e4}re\r\n".as_bytes()),
            &mut comment,
            &mut nags,
        );
        assert_eq!(comment, "Atmosph\u{e4}re");
    }

    #[test]
    fn test_training() {
        let text = |data: &mut Vec<u8>, size: &[u8], text: &str| {
            data.extend(1u16.to_le_bytes());
            data.extend(0u16.to_le_bytes()); // English
            data.extend(size);
            data.extend(text.as_bytes());
        };
        // Find e7-e5 for 10 points.
        let mut classic = vec![1, 0, 1, 0, 0];
        let mut cb2 = vec![1, 1];
        cb2.extend(1u32.to_le_bytes());
        for (data, size) in [(&mut classic, 2), (&mut cb2, 4)] {
            data.extend([0; 6]);
            text(data, &6u32.to_le_bytes()[..size], "Prompt");
            data.extend([0; 6]);
            data.push(1);
            data.extend([4 * 8 + 6, 4 * 8 + 4, 0, 10]);
            text(data, &3u32.to_le_bytes()[..size], "Yes");
        }
        let tqu = Some(r#"[%tqu "En","Prompt","","","e7e5","Yes",10]"#.to_string());
        assert_eq!(training(&classic, true), tqu);
        assert_eq!(training(&cb2, false), tqu);
        assert_eq!(training(&cb2[..cb2.len() - 1], false), None);
        assert_eq!(training_move([6 * 8 + 6, 7 * 8 + 7, 5]), "g7h8R");
        assert_eq!(training_move([0, 1, 5]), "a1a2");
    }
}

//
// jja: swiss army knife for chess file formats
// src/cdb.rs: PocketBook Chess (pbchess) databases
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! PocketBook Chess (pbchess) databases, aka `cdb`.
//!
//! A `cdb` file is an SQLite database. The games are stored in the `games` table, the
//! movetext in PGN syntax with a few pbchess extensions. Conversion to and from PGN follows
//! the PGN export of pbchess, which writes the `WhiteId`, `BlackId`, `WhiteControls`,
//! `BlackControls`, `Termination` and `Flags` tags. The state pbchess does not export is
//! kept in additional tags so that it survives a round trip:
//!
//! - `PbFails`: number of failed attempts at a puzzle.
//! - `PbWhiteTime`, `PbBlackTime`: clocks in milliseconds.
//! - `PbResult`: the raw result code, only if it can not be derived from the `Result`
//!   and `Termination` tags.
//! - `PbBookmark`: a bookmark of the game, one tag per bookmark.
//! - `PbChapter`: a chapter of the table of contents which starts at the game, as its
//!   depth, starting from one, and its title, e.g. `2 Mate in 1`.
//! - `PbCurrent`: `1` on the game which is open in pbchess.
//! - `PbTitle`, `PbInfo`, `PbPuzzleStats`: the title, the description and the puzzle
//!   statistics of the database, on the first game. The puzzle statistics are written
//!   as `date:success:failed:movesSuccess:movesFailed:time` records separated by `;`.
//!
//! In the movetext, the `{+...}` and `{-...}` comments of pbchess are converted to plain
//! comments, promotions like `e8/Q` to `e8=Q`, and the current move marker `$500` to a
//! `[%pbcur]` command in the comment of the move. Other NAGs above 255 are ignored by
//! pbchess and they are dropped.

use std::{
    collections::HashMap,
    fmt::{self, Display, Formatter},
    path::Path,
};

use pgn_reader::Reader;
use rusqlite::{params, types::ValueRef, Connection, OpenFlags, Row};
use shakmaty::{fen::Fen, san::SanPlus, Chess, Color, EnPassantMode, Position};

use crate::{
    game::{Game, GameLine, GameResult, PgnError},
    pgngame::{PgnGame, PgnGameReader},
};

/// The schema version written to the `params` table.
pub const CDB_VERSION: &str = "2016.01";

/// The comment command marking the current move, `$500` in pbchess movetext.
pub const CDB_CURRENT_MOVE: &str = "[%pbcur]";

/// Bits of the `Flags` column which only have a meaning while pbchess runs.
const CDB_RUNTIME_FLAGS: i64 = 0x10000 | 0x40000 | 0x80000;

/// The game time control of pbchess, used if a game has none.
const CDB_DEFAULT_CONTROLS: &str = "NN|None|0";

const CDB_SCHEMA: &str = "
CREATE TABLE games (
    id INTEGER PRIMARY KEY,
    Event TEXT,
    Site  TEXT,
    Date  TEXT,
    Round TEXT,
    White TEXT,
    Black TEXT,
    WhiteId INTEGER,
    BlackId INTEGER,
    FEN   TEXT,
    Result INTEGER NOT NULL,
    Flags INTEGER,
    Fails INTEGER,
    wControls TEXT,
    wTime INTEGER,
    bControls TEXT,
    bTime INTEGER,
    ECO CHARACTER(3),
    MoveText TEXT
);
CREATE TABLE params (name VARCHAR(255) not NULL PRIMARY KEY, value TEXT);
CREATE TABLE bookmarks (id INTEGER PRIMARY KEY, gameid INTEGER, text TEXT);
CREATE TABLE contents (id INTEGER PRIMARY KEY, parent INTEGER, gameid INTEGER, text TEXT);
CREATE TABLE pzl_stats (
    date INTEGER,
    success INTEGER,
    failed INTEGER,
    movesSuccess INTEGER,
    movesFailed INTEGER,
    time INTEGER
);
";

/// The columns of the `games` table read by `CdbReader`, missing ones are read as `NULL`.
const CDB_COLUMNS: [&str; 18] = [
    "Event",
    "Site",
    "Date",
    "Round",
    "White",
    "Black",
    "WhiteId",
    "BlackId",
    "FEN",
    "Result",
    "Flags",
    "Fails",
    "wControls",
    "wTime",
    "bControls",
    "bTime",
    "ECO",
    "MoveText",
];

/// The termination messages of pbchess, by result code.
const CDB_TERMINATIONS: [(i64, &str); 14] = [
    (10, "White won"),
    (11, "White won by checkmate"),
    (12, "White won by resignation"),
    (13, "White won on time"),
    (20, "Black won"),
    (21, "Black won by checkmate"),
    (22, "Black won by resignation"),
    (23, "Black won on time"),
    (30, "Draw"),
    (34, "Draw by agreement"),
    (35, "Draw by stalemate"),
    (36, "Draw by insufficient material"),
    (37, "Draw by threefold repetition"),
    (38, "Draw by the fifty-move rule"),
];

/// The termination message of pbchess for in-progress result codes other than zero.
const CDB_IN_PROGRESS: &str = "Game is in progress";

/// An error of a `cdb` database.
#[derive(Debug)]
pub enum CdbError {
    /// An SQLite error.
    Sqlite(rusqlite::Error),
    /// The database has no `games` table with a `MoveText` column.
    NotCdb,
    /// The output file exists.
    Exists(String),
}

impl Display for CdbError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            CdbError::Sqlite(err) => write!(f, "{err}"),
            CdbError::NotCdb => write!(f, "not a pbchess database"),
            CdbError::Exists(path) => write!(f, "file `{path}' exists"),
        }
    }
}

impl std::error::Error for CdbError {}

impl From<rusqlite::Error> for CdbError {
    fn from(err: rusqlite::Error) -> Self {
        CdbError::Sqlite(err)
    }
}

/// Reads a column as text, `None` for `NULL`.
fn column_text(row: &Row, idx: usize) -> rusqlite::Result<Option<String>> {
    Ok(match row.get_ref(idx)? {
        ValueRef::Null => None,
        ValueRef::Integer(i) => Some(i.to_string()),
        ValueRef::Real(r) => Some(r.to_string()),
        ValueRef::Text(t) | ValueRef::Blob(t) => Some(String::from_utf8_lossy(t).into_owned()),
    })
}

/// Reads a column as an integer, `None` for `NULL` and for text which is not a number.
fn column_int(row: &Row, idx: usize) -> rusqlite::Result<Option<i64>> {
    Ok(match row.get_ref(idx)? {
        ValueRef::Null => None,
        ValueRef::Integer(i) => Some(i),
        ValueRef::Real(r) => Some(r as i64),
        ValueRef::Text(t) | ValueRef::Blob(t) => std::str::from_utf8(t)
            .ok()
            .and_then(|t| t.trim().parse().ok()),
    })
}

/// A row of the `games` table.
#[derive(Clone, Debug, Default)]
pub struct CdbRow {
    /// The game id, which bookmarks and chapters refer to.
    pub id: i64,
    /// Event, Site, Date, Round, White and Black.
    pub roster: [Option<String>; 6],
    /// Engine index of the white player.
    pub white_id: Option<i64>,
    /// Engine index of the black player.
    pub black_id: Option<i64>,
    /// Start position.
    pub fen: Option<String>,
    /// Result code.
    pub result: Option<i64>,
    /// Flags.
    pub flags: Option<i64>,
    /// Number of failed attempts at a puzzle.
    pub fails: Option<i64>,
    /// Time control of white.
    pub white_controls: Option<String>,
    /// Clock of white.
    pub white_time: Option<i64>,
    /// Time control of black.
    pub black_controls: Option<String>,
    /// Clock of black.
    pub black_time: Option<i64>,
    /// ECO code.
    pub eco: Option<String>,
    /// Movetext.
    pub movetext: Option<String>,
}

/// The data of a `cdb` database which is not stored in the `games` table.
#[derive(Clone, Debug, Default)]
pub struct CdbMeta {
    /// Title of the database.
    pub title: Option<String>,
    /// Description of the database.
    pub info: Option<String>,
    /// Id of the game which is open in pbchess.
    pub current: Option<i64>,
    /// Puzzle statistics, see `PbPuzzleStats`.
    pub puzzle_stats: Option<String>,
    /// Bookmarks by game id.
    pub bookmarks: HashMap<i64, Vec<String>>,
    /// Chapters by game id as depth and title.
    pub chapters: HashMap<i64, Vec<(usize, String)>>,
}

/// A reader of `cdb` databases.
pub struct CdbReader {
    conn: Connection,
    /// The select statement of the games, with the bounds `rowid > ?1` and `LIMIT ?2`.
    select: String,
    /// Number of games.
    pub num_games: u64,
    /// The data which is not stored in the `games` table.
    pub meta: CdbMeta,
}

/// Returns the columns of a table, empty if it does not exist.
fn table_columns(conn: &Connection, table: &str) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let columns = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(columns)
}

impl CdbReader {
    /// Opens a `cdb` database and reads its bookmarks, table of contents, parameters and
    /// puzzle statistics.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, CdbError> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;

        let columns = table_columns(&conn, "games")?;
        let has = |name: &str| columns.iter().any(|c| c.eq_ignore_ascii_case(name));
        if !has("MoveText") {
            return Err(CdbError::NotCdb);
        }
        let select = format!(
            "SELECT rowid, {} FROM games WHERE rowid > ?1 ORDER BY rowid LIMIT ?2",
            CDB_COLUMNS
                .iter()
                .map(|c| if has(c) { *c } else { "NULL" })
                .collect::<Vec<_>>()
                .join(", ")
        );
        let num_games =
            conn.query_row("SELECT count(*) FROM games", [], |row| row.get::<_, i64>(0))? as u64;

        let mut meta = CdbMeta::default();

        if !table_columns(&conn, "params")?.is_empty() {
            let mut stmt = conn.prepare("SELECT name, value FROM params")?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let value = column_text(row, 1)?;
                match column_text(row, 0)?.as_deref() {
                    Some("title") => meta.title = value,
                    Some("info") => meta.info = value,
                    Some("gameid") => {
                        meta.current = value.and_then(|v| v.trim().parse().ok());
                    }
                    _ => {}
                }
            }
        }

        if !table_columns(&conn, "pzl_stats")?.is_empty() {
            let mut stmt = conn.prepare(
                "SELECT date, success, failed, movesSuccess, movesFailed, time FROM pzl_stats \
                 ORDER BY rowid",
            )?;
            let mut rows = stmt.query([])?;
            let mut records = Vec::new();
            while let Some(row) = rows.next()? {
                let mut fields = Vec::with_capacity(6);
                for idx in 0..6 {
                    fields.push(
                        column_int(row, idx)?
                            .map(|v| v.to_string())
                            .unwrap_or_default(),
                    );
                }
                records.push(fields.join(":"));
            }
            if !records.is_empty() {
                meta.puzzle_stats = Some(records.join(";"));
            }
        }

        if !table_columns(&conn, "bookmarks")?.is_empty() {
            let mut stmt = conn.prepare("SELECT gameid, text FROM bookmarks ORDER BY rowid")?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                if let Some(gameid) = column_int(row, 0)? {
                    meta.bookmarks
                        .entry(gameid)
                        .or_default()
                        .push(column_text(row, 1)?.unwrap_or_default());
                }
            }
        }

        if !table_columns(&conn, "contents")?.is_empty() {
            let mut stmt =
                conn.prepare("SELECT rowid, parent, gameid, text FROM contents ORDER BY rowid")?;
            let mut rows = stmt.query([])?;
            let mut chapters = Vec::new();
            while let Some(row) = rows.next()? {
                chapters.push((
                    column_int(row, 0)?.unwrap_or(0),
                    column_int(row, 1)?.unwrap_or(0),
                    column_int(row, 2)?,
                    column_text(row, 3)?.unwrap_or_default(),
                ));
            }
            let parents: HashMap<i64, i64> = chapters
                .iter()
                .map(|(id, parent, _, _)| (*id, *parent))
                .collect();
            for (id, _, gameid, text) in chapters {
                let Some(gameid) = gameid else { continue };
                // The depth is the length of the parent chain, cycles are cut.
                let mut depth = 1;
                let mut node = id;
                while let Some(&parent) = parents.get(&node) {
                    if parent == 0 || parent == id || depth > parents.len() {
                        break;
                    }
                    depth += 1;
                    node = parent;
                }
                meta.chapters.entry(gameid).or_default().push((depth, text));
            }
        }

        Ok(Self {
            conn,
            select,
            num_games,
            meta,
        })
    }

    /// Reads at most `limit` games whose row id is greater than `after`, in order.
    pub fn read_rows(&self, after: i64, limit: usize) -> Result<Vec<CdbRow>, CdbError> {
        let mut stmt = self.conn.prepare_cached(&self.select)?;
        let mut rows = stmt.query(params![after, limit as i64])?;
        let mut result = Vec::with_capacity(limit);
        while let Some(row) = rows.next()? {
            let text = |idx| column_text(row, idx);
            let int = |idx| column_int(row, idx);
            result.push(CdbRow {
                id: int(0)?.unwrap_or(0),
                roster: [text(1)?, text(2)?, text(3)?, text(4)?, text(5)?, text(6)?],
                white_id: int(7)?,
                black_id: int(8)?,
                fen: text(9)?,
                result: int(10)?,
                flags: int(11)?,
                fails: int(12)?,
                white_controls: text(13)?,
                white_time: int(14)?,
                black_controls: text(15)?,
                black_time: int(16)?,
                eco: text(17)?,
                movetext: text(18)?,
            });
        }
        Ok(result)
    }
}

/// Returns true if a time control is set, pbchess does not export the `NN` control.
fn has_controls(controls: &Option<String>) -> bool {
    match controls {
        Some(c) => !c.is_empty() && !c.starts_with("NN"),
        None => false,
    }
}

/// Converts the movetext of pbchess into PGN movetext.
///
/// `{+...}` and `{-...}` comments become plain comments, promotions like `e8/Q` become
/// `e8=Q`, `$500` becomes a `[%pbcur]` comment and the other NAGs above 255 are dropped.
pub fn cdb_movetext_to_pgn(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut chars = text.chars().peekable();
    let mut prev = ' ';
    while let Some(c) = chars.next() {
        match c {
            '{' => {
                out.push('{');
                if let Some('+' | '-') = chars.peek() {
                    chars.next();
                }
                let mut closed = false;
                for c in chars.by_ref() {
                    out.push(c);
                    if c == '}' {
                        closed = true;
                        break;
                    }
                }
                if !closed {
                    out.push('}');
                }
                prev = '}';
                continue;
            }
            '$' => {
                let mut digits = String::new();
                while let Some(&d) = chars.peek() {
                    if !d.is_ascii_digit() {
                        break;
                    }
                    digits.push(d);
                    chars.next();
                }
                match digits.parse::<u32>() {
                    Ok(500) => {
                        out.push_str(" {");
                        out.push_str(CDB_CURRENT_MOVE);
                        out.push('}');
                    }
                    Ok(nag) if nag <= 255 => {
                        out.push('$');
                        out.push_str(&digits);
                    }
                    Ok(_) => {}
                    Err(_) => out.push('$'),
                }
                prev = '0';
                continue;
            }
            '/' if matches!(prev, '1' | '8')
                && matches!(
                    chars.peek(),
                    Some('Q' | 'R' | 'B' | 'N' | 'q' | 'r' | 'b' | 'n')
                ) =>
            {
                out.push('=');
            }
            c => out.push(c),
        }
        prev = c;
    }
    out
}

/// Converts a result code of pbchess into a PGN result.
fn cdb_result(code: i64) -> GameResult {
    match code / 10 {
        1 => GameResult::WhiteWins,
        2 => GameResult::BlackWins,
        3 => GameResult::Draw,
        _ => GameResult::Unknown,
    }
}

/// Returns the termination message of a result code, as pbchess exports it.
fn cdb_termination(code: i64) -> Option<&'static str> {
    if code == 0 {
        return None;
    }
    if let Some((_, message)) = CDB_TERMINATIONS.iter().find(|(c, _)| *c == code) {
        return Some(message);
    }
    match code / 10 {
        0 => Some(CDB_IN_PROGRESS),
        1 => Some("White won"),
        2 => Some("Black won"),
        3 => Some("Draw"),
        _ => None,
    }
}

/// Returns the result code for a PGN result and termination.
fn cdb_result_code(result: GameResult, termination: Option<&str>) -> i64 {
    let base = match result {
        GameResult::Unknown => return 0,
        GameResult::WhiteWins => 10,
        GameResult::BlackWins => 20,
        GameResult::Draw => 30,
    };
    let Some(termination) = termination.map(str::trim) else {
        return base;
    };
    if let Some((code, _)) = CDB_TERMINATIONS
        .iter()
        .find(|(c, m)| c / 10 * 10 == base && m.eq_ignore_ascii_case(termination))
    {
        return *code;
    }
    if base != 30 && termination.eq_ignore_ascii_case("time forfeit") {
        return base + 3;
    }
    base
}

impl CdbRow {
    /// Converts the row into a game.
    ///
    /// `first` is true for the first game of the database, which gets the tags of the
    /// database. Errors in the movetext are handled as for PGN games, see
    /// `PgnGame::into_game`.
    pub fn into_game(self, meta: &CdbMeta, first: bool) -> Game {
        let movetext = self.movetext.unwrap_or_default();
        // A tag pair guards the movetext against being read as tag pairs.
        let pgn = format!("[_ \"\"]\n\n{} *\n\n", cdb_movetext_to_pgn(&movetext));
        let mut reader = Reader::new(pgn.as_bytes());
        let mut pgn_game = match reader.read_game(&mut PgnGameReader::new()) {
            Ok(Some(game)) => game,
            _ => PgnGame::default(),
        };

        let code = self.result.unwrap_or(0);
        let [event, site, date, round, white, black] = self.roster;
        let mut tags = Vec::with_capacity(24);
        let mut tag = |name: &str, value: String| tags.push((name.to_string(), value));
        tag("Event", event.unwrap_or_default());
        tag("Site", site.unwrap_or_default());
        tag("Date", date.unwrap_or_default());
        tag("Round", round.unwrap_or_default());
        tag("White", white.unwrap_or_default());
        tag("Black", black.unwrap_or_default());
        tag("Result", cdb_result(code).to_string());
        if let Some(eco) = self.eco.filter(|eco| !eco.trim().is_empty()) {
            tag("ECO", eco);
        }
        if let Some(id) = self.white_id.filter(|&id| id != 0) {
            tag("WhiteId", id.to_string());
        }
        if has_controls(&self.white_controls) {
            tag("WhiteControls", self.white_controls.unwrap_or_default());
        }
        if let Some(id) = self.black_id.filter(|&id| id != 0) {
            tag("BlackId", id.to_string());
        }
        if has_controls(&self.black_controls) {
            tag("BlackControls", self.black_controls.unwrap_or_default());
        }
        let termination = cdb_termination(code);
        if let Some(termination) = termination {
            tag("Termination", termination.to_string());
        }
        if let Some(flags) = self
            .flags
            .map(|f| f & !CDB_RUNTIME_FLAGS)
            .filter(|&f| f != 0)
        {
            tag("Flags", flags.to_string());
        }
        if cdb_result_code(cdb_result(code), termination) != code {
            tag("PbResult", code.to_string());
        }
        if let Some(fails) = self.fails {
            tag("PbFails", fails.to_string());
        }
        if let Some(time) = self.white_time.filter(|&t| t != 0) {
            tag("PbWhiteTime", time.to_string());
        }
        if let Some(time) = self.black_time.filter(|&t| t != 0) {
            tag("PbBlackTime", time.to_string());
        }
        if let Some(bookmarks) = meta.bookmarks.get(&self.id) {
            for bookmark in bookmarks {
                tag("PbBookmark", bookmark.clone());
            }
        }
        if let Some(chapters) = meta.chapters.get(&self.id) {
            for (depth, title) in chapters {
                tag("PbChapter", format!("{depth} {title}"));
            }
        }
        if meta.current == Some(self.id) {
            tag("PbCurrent", "1".to_string());
        }
        if first {
            if let Some(ref title) = meta.title {
                tag("PbTitle", title.clone());
            }
            if let Some(ref info) = meta.info {
                tag("PbInfo", info.clone());
            }
            if let Some(ref stats) = meta.puzzle_stats {
                tag("PbPuzzleStats", stats.clone());
            }
        }
        if let Some(fen) = self.fen.filter(|fen| !fen.trim().is_empty()) {
            tag("SetUp", "1".to_string());
            tag("FEN", fen);
        }

        pgn_game.tags = tags;
        pgn_game.outcome = None;
        pgn_game.into_game()
    }
}

/// A chapter of the table of contents.
#[derive(Clone, Debug)]
pub struct CdbChapter {
    /// Depth, starting from one.
    pub depth: usize,
    /// Title.
    pub title: String,
}

/// A game encoded for a `cdb` database.
#[derive(Clone, Debug, Default)]
pub struct CdbGame {
    roster: [String; 6],
    white_id: i64,
    black_id: i64,
    fen: Option<String>,
    result: i64,
    flags: i64,
    fails: Option<i64>,
    white_controls: String,
    white_time: i64,
    black_controls: String,
    black_time: i64,
    eco: Option<String>,
    movetext: String,
    bookmarks: Vec<String>,
    chapters: Vec<CdbChapter>,
    current: bool,
    title: Option<String>,
    info: Option<String>,
    puzzle_stats: Option<String>,
}

/// Parses an integer tag value.
fn parse_int(value: &str) -> Option<i64> {
    value.trim().parse().ok()
}

/// Encodes a game for a `cdb` database.
pub fn encode_cdb_game(game: &Game) -> Result<CdbGame, PgnError> {
    let mut cdb = CdbGame {
        roster: [
            game.event.clone(),
            game.site.clone(),
            game.date.to_string(),
            game.round.clone(),
            game.white.clone(),
            game.black.clone(),
        ],
        white_controls: CDB_DEFAULT_CONTROLS.to_string(),
        black_controls: CDB_DEFAULT_CONTROLS.to_string(),
        eco: Some(game.eco.clone()).filter(|eco| !eco.is_empty()),
        ..CdbGame::default()
    };

    let mut termination = None;
    let mut raw_result = None;
    for (name, value) in &game.tags {
        match name.as_str() {
            "WhiteId" => cdb.white_id = parse_int(value).unwrap_or(0),
            "BlackId" => cdb.black_id = parse_int(value).unwrap_or(0),
            "WhiteControls" => cdb.white_controls = value.clone(),
            "BlackControls" => cdb.black_controls = value.clone(),
            "Termination" => termination = Some(value.as_str()),
            "Flags" => cdb.flags = parse_int(value).unwrap_or(0) & !CDB_RUNTIME_FLAGS,
            "PbResult" => raw_result = parse_int(value),
            "PbFails" => cdb.fails = parse_int(value),
            "PbWhiteTime" => cdb.white_time = parse_int(value).unwrap_or(0),
            "PbBlackTime" => cdb.black_time = parse_int(value).unwrap_or(0),
            "PbBookmark" => cdb.bookmarks.push(value.clone()),
            "PbChapter" => {
                let (depth, title) = match value.split_once(' ') {
                    Some((depth, title)) => (depth.trim().parse().ok(), title),
                    None => (value.trim().parse().ok(), ""),
                };
                cdb.chapters.push(CdbChapter {
                    depth: depth.unwrap_or(1).max(1),
                    title: title.to_string(),
                });
            }
            "PbCurrent" => cdb.current = value.trim() == "1",
            "PbTitle" => cdb.title = Some(value.clone()),
            "PbInfo" => cdb.info = Some(value.clone()),
            "PbPuzzleStats" => cdb.puzzle_stats = Some(value.clone()),
            _ => {}
        }
    }
    cdb.result = raw_result.unwrap_or_else(|| cdb_result_code(game.result, termination));

    if let Some(ref setup) = game.setup {
        cdb.fen = Some(Fen::from_position(setup, EnPassantMode::Legal).to_string());
    } else if let Some((_, fen)) = game.tags.iter().find(|(name, _)| name == "FEN") {
        // A start position which could not be set up is kept as it is.
        cdb.fen = Some(fen.clone());
    }

    let start = game.setup.clone().unwrap_or_default();
    let ply = (start.fullmoves().get() - 1) * 2 + u32::from(start.turn() == Color::Black);
    let mut movetext = String::new();
    write_cdb_line(&mut movetext, &game.line, &start, ply, true)?;
    cdb.movetext = movetext;

    Ok(cdb)
}

/// Appends a token to pbchess movetext, separated by a space.
fn push_token(text: &mut String, token: &str) {
    if !text.is_empty() && !text.ends_with(' ') {
        text.push(' ');
    }
    text.push_str(token);
}

/// Appends a comment to pbchess movetext, `+` for a comment after a move and `-` for a
/// comment before a move. Returns true if the comment contained the current move marker.
fn push_comment(text: &mut String, comment: &str, kind: char) -> bool {
    let mut current = false;
    let mut words = Vec::new();
    for word in comment.split_whitespace() {
        if word == CDB_CURRENT_MOVE && !current {
            current = true;
        } else {
            words.push(word);
        }
    }
    if !words.is_empty() {
        let comment = words.join(" ").replace('}', ")");
        push_token(text, &format!("{{{kind}{comment}}}"));
    }
    current
}

/// Writes a line of moves in the movetext style of pbchess: move numbers only before
/// white moves, `{+...}` comments after moves and `{-...}` comments before variations.
fn write_cdb_line(
    text: &mut String,
    line: &GameLine,
    position: &Chess,
    mut ply: u32,
    main: bool,
) -> Result<(), PgnError> {
    push_comment(text, &line.comment, if main { '+' } else { '-' });

    let mut position = position.clone();
    for node in &line.nodes {
        let before = position.clone();
        let san = match node.mov {
            Some(m) => SanPlus::from_move_and_play_unchecked(&mut position, m)
                .to_string()
                .replace('=', "/"),
            None => {
                position = position
                    .swap_turn()
                    .map_err(|_| PgnError::NullMoveInCheck)?;
                "--".to_string()
            }
        };
        if ply % 2 == 0 {
            push_token(text, &format!("{}.{san}", ply / 2 + 1));
        } else {
            push_token(text, &san);
        }
        for nag in &node.nags {
            push_token(text, &format!("${nag}"));
        }
        let mut comment = String::new();
        if push_comment(&mut comment, &node.comment, '+') {
            push_token(text, "$500");
        }
        if !comment.is_empty() {
            push_token(text, &comment);
        }

        for variation in &node.variations {
            if variation.nodes.is_empty() && variation.comment.trim().is_empty() {
                continue;
            }
            push_token(text, "(");
            write_cdb_line(text, variation, &before, ply, false)?;
            push_token(text, ")");
        }
        ply += 1;
    }
    Ok(())
}

/// A writer of `cdb` databases.
pub struct CdbFile {
    conn: Connection,
    /// Id of the last game written.
    last_id: i64,
    /// Ids of the last chapter at each depth.
    chapters: Vec<i64>,
    current: Option<i64>,
    title: Option<String>,
    info: Option<String>,
    puzzle_stats: Option<String>,
}

impl CdbFile {
    /// Creates a new `cdb` database, the file must not exist.
    pub fn create<P: AsRef<Path>>(path: P) -> Result<Self, CdbError> {
        let path = path.as_ref();
        if path.exists() {
            return Err(CdbError::Exists(path.display().to_string()));
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF;")?;
        conn.execute_batch(CDB_SCHEMA)?;
        conn.execute_batch("BEGIN")?;
        Ok(Self {
            conn,
            last_id: 0,
            chapters: Vec::new(),
            current: None,
            title: None,
            info: None,
            puzzle_stats: None,
        })
    }

    /// Adds a game.
    pub fn add_game(&mut self, game: CdbGame) -> Result<(), CdbError> {
        let id = self.last_id + 1;
        let [event, site, date, round, white, black] = &game.roster;
        self.conn
            .prepare_cached(
                "INSERT INTO games(id, Event, Site, Date, Round, White, Black, WhiteId, BlackId, \
                 FEN, Result, Flags, Fails, wControls, wTime, bControls, bTime, ECO, MoveText) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, \
                 ?17, ?18, ?19)",
            )?
            .execute(params![
                id,
                event,
                site,
                date,
                round,
                white,
                black,
                game.white_id,
                game.black_id,
                game.fen,
                game.result,
                game.flags,
                game.fails,
                game.white_controls,
                game.white_time,
                game.black_controls,
                game.black_time,
                game.eco,
                game.movetext,
            ])?;
        self.last_id = id;

        for bookmark in &game.bookmarks {
            self.conn
                .prepare_cached("INSERT INTO bookmarks(gameid, text) VALUES (?1, ?2)")?
                .execute(params![id, bookmark])?;
        }
        for chapter in &game.chapters {
            // The parent is the last chapter one level up.
            self.chapters.truncate(chapter.depth - 1);
            let parent = self.chapters.last().copied().unwrap_or(0);
            self.conn
                .prepare_cached("INSERT INTO contents(parent, gameid, text) VALUES (?1, ?2, ?3)")?
                .execute(params![parent, id, chapter.title])?;
            let chapter_id = self.conn.last_insert_rowid();
            while self.chapters.len() < chapter.depth - 1 {
                self.chapters.push(parent);
            }
            self.chapters.push(chapter_id);
        }
        if game.current && self.current.is_none() {
            self.current = Some(id);
        }
        if self.title.is_none() {
            self.title = game.title;
        }
        if self.info.is_none() {
            self.info = game.info;
        }
        if self.puzzle_stats.is_none() {
            self.puzzle_stats = game.puzzle_stats;
        }
        Ok(())
    }

    /// Writes the parameters and the puzzle statistics of the database and commits.
    pub fn finish(self) -> Result<(), CdbError> {
        let mut params_list = vec![("version", CDB_VERSION.to_string())];
        if let Some(title) = self.title {
            params_list.push(("title", title));
        }
        if let Some(info) = self.info {
            params_list.push(("info", info));
        }
        let current = self.current.unwrap_or(0);
        params_list.push(("gameid", current.to_string()));
        for (name, value) in params_list {
            self.conn.execute(
                "INSERT INTO params(name, value) VALUES (?1, ?2)",
                params![name, value],
            )?;
        }
        if let Some(stats) = self.puzzle_stats {
            for record in stats.split(';').filter(|r| !r.trim().is_empty()) {
                let mut fields = record
                    .split(':')
                    .map(|f| f.trim().parse::<i64>().ok())
                    .chain(std::iter::repeat(None));
                let values: Vec<Option<i64>> = (0..6).map(|_| fields.next().flatten()).collect();
                self.conn.execute(
                    "INSERT INTO pzl_stats(date, success, failed, movesSuccess, movesFailed, \
                     time) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![values[0], values[1], values[2], values[3], values[4], values[5]],
                )?;
            }
        }
        self.conn.execute_batch("COMMIT")?;
        self.conn.close().map_err(|(_, err)| CdbError::Sqlite(err))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(movetext: &str) -> CdbRow {
        CdbRow {
            id: 1,
            roster: [
                Some("Ev".into()),
                Some("Si".into()),
                Some("1857.11.06".into()),
                Some("4.5".into()),
                Some("Morphy, Paul".into()),
                Some("Paulsen, Louis".into()),
            ],
            result: Some(11),
            flags: Some(2 | 0x10000),
            fails: Some(3),
            white_controls: Some("GT|10m+5s|600000|5000".into()),
            black_controls: Some("NN|None|0".into()),
            white_time: Some(1234),
            movetext: Some(movetext.into()),
            ..CdbRow::default()
        }
    }

    #[test]
    fn test_cdb_movetext_to_pgn() {
        assert_eq!(
            cdb_movetext_to_pgn("{+a} 1.e4 $500 ( {-b} 1.d4 $501 ) e5 $1 {c} 2.f8/Q {+x/Q}"),
            "{a} 1.e4  {[%pbcur]} ( {b} 1.d4  ) e5 $1 {c} 2.f8=Q {x/Q}"
        );
    }

    #[test]
    fn test_cdb_roundtrip() {
        let mut meta = CdbMeta {
            title: Some("T".into()),
            current: Some(1),
            puzzle_stats: Some("1:2:3:4:5:6".into()),
            ..CdbMeta::default()
        };
        meta.bookmarks.insert(1, vec!["bm1".into(), "bm2".into()]);
        meta.chapters
            .insert(1, vec![(1, "Ch".into()), (2, "Sub ch".into())]);
        let movetext = "{+Start} 1.e4 c5 2.Nf3 e6 $500 {+after} ( {-The greedy} Nc6 $4 \
                        {+is punished} 3.d4 ) 3.d4 -- 4.dxc5";
        let game = row(movetext).into_game(&meta, true);
        assert!(game.errors.is_empty(), "{:?}", game.errors);
        let pgn = game.to_pgn().unwrap();
        for tag in [
            "[WhiteControls \"GT|10m+5s|600000|5000\"]",
            "[Termination \"White won by checkmate\"]",
            "[Flags \"2\"]",
            "[PbFails \"3\"]",
            "[PbWhiteTime \"1234\"]",
            "[PbBookmark \"bm2\"]",
            "[PbChapter \"2 Sub ch\"]",
            "[PbCurrent \"1\"]",
            "[PbTitle \"T\"]",
            "[PbPuzzleStats \"1:2:3:4:5:6\"]",
        ] {
            assert!(pgn.contains(tag), "{tag} missing in {pgn}");
        }
        assert!(!pgn.contains("BlackControls"));
        assert!(!pgn.contains("PbResult"));
        assert!(pgn.contains("{[%pbcur] after}"), "{pgn}");

        let cdb = encode_cdb_game(&game).unwrap();
        assert_eq!(cdb.movetext, movetext);
        assert_eq!(cdb.result, 11);
        assert_eq!(cdb.flags, 2);
        assert_eq!(cdb.fails, Some(3));
        assert_eq!(cdb.white_time, 1234);
        assert_eq!(cdb.bookmarks, vec!["bm1".to_string(), "bm2".to_string()]);
        assert_eq!(cdb.chapters.len(), 2);
        assert!(cdb.current);
    }

    #[test]
    fn test_cdb_result_codes() {
        for code in [0, 1, 2, 3, 10, 13, 22, 30, 34, 38, 39] {
            let mut r = row("1.e4");
            r.result = Some(code);
            let game = r.into_game(&CdbMeta::default(), false);
            assert_eq!(encode_cdb_game(&game).unwrap().result, code, "code {code}");
        }
    }

    #[test]
    fn test_cdb_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.cdb");
        let mut meta = CdbMeta::default();
        meta.chapters
            .insert(1, vec![(1, "A".into()), (2, "A1".into())]);
        meta.chapters
            .insert(2, vec![(2, "A2".into()), (1, "B".into())]);
        meta.bookmarks.insert(2, vec!["x".into()]);
        meta.current = Some(2);
        let mut file = CdbFile::create(&path).unwrap();
        for id in 1..=2 {
            let mut r = row("1.e4 e5 2.Nf3");
            r.id = id;
            let game = r.into_game(&meta, id == 1);
            file.add_game(encode_cdb_game(&game).unwrap()).unwrap();
        }
        file.finish().unwrap();
        assert!(CdbFile::create(&path).is_err());

        let reader = CdbReader::open(&path).unwrap();
        assert_eq!(reader.num_games, 2);
        assert_eq!(reader.meta.current, Some(2));
        assert_eq!(reader.meta.bookmarks.get(&2), Some(&vec!["x".to_string()]));
        assert_eq!(
            reader.meta.chapters.get(&2),
            Some(&vec![(2, "A2".to_string()), (1, "B".to_string())])
        );
        let rows = reader.read_rows(0, 10).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1].movetext.as_deref(), Some("1.e4 e5 2.Nf3"));
        assert_eq!(reader.read_rows(1, 10).unwrap().len(), 1);
    }
}

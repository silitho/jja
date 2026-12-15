//
// jja: swiss army knife for chess file formats
// src/ctgbook.rs: CTG book file interface
//
// Copyright (c) 2023 Ali Polatel <alip@chesswob.org>
// Based in part upon remoteglot which is:
//     Copyright 2007 Steinar H. Gunderson <steinar+remoteglot@gunderson.no>
//     Licensed under the GNU General Public License, version 2.
// Based in part upon cbvault which is:
//     Copyright (c) 2026 the cbvault contributors
//     Licensed under the MIT License.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    collections::{BTreeMap, HashSet},
    fs::File,
    io::{Error, ErrorKind, Read},
    path::{Path, PathBuf},
    sync::Mutex,
};

use indicatif::ProgressBar;
use memmap::Mmap;
use rayon::{prelude::*, ThreadPoolBuilder};
use shakmaty::{
    fen::{Epd, Fen},
    san::San,
    uci::UciMove,
    CastlingMode, Chess, Color, EnPassantMode, Move, Position, Rank, Role,
};
use termtree::Tree;

use crate::{
    abk::{ColorPriority, CompactSBookMoveEntry, NagPriority},
    ctg::*,
    hash::{zobrist_hash, ZobristHashSet, ZobristHasherBuilder},
    polyglot::{from_uci, is_castling_move, BookEntry, ColorWeight, CompactBookEntry, NagWeight},
    tr,
};

/// A structure representing a Chessbase CTG entry with data on the move and game statistics.
#[derive(Debug, Clone)]
pub struct CtgEntry {
    /// The move in UCI notation.
    pub uci: UciMove,
    /// The number of games.
    pub games: u32,
    /// The number of games won.
    pub win: u32,
    /// The number of games drawn.
    pub draw: u32,
    /// The number of games lost.
    pub loss: u32,
    /// NAG (Numeric Annotation Glyph) for the move, if available.
    pub nag: Option<Nag>,
    /// The evaluation for the move, if available.
    pub evaluation: Option<Nag>,
    /// The recommendation value for the move.
    pub recommendation: u8,
    /// The number of games used to calculate the average rating.
    pub rated_games: u32,
    /// The total score used to calculate the average rating.
    pub rating_sum: u32,
    /// The number of games used to calculate the average rating of the opponent.
    pub opponent_rated_games: u32,
    /// The total score used to calculate the average rating of the opponent.
    pub opponent_rating_sum: u32,
}

/// A structure representing a Chessbase CTG opening book with associated files and metadata.
pub struct CtgBook {
    ctg_file: Mmap,
    cto_file: Mmap,
    slots: u32,
    low: u32,
    high: u32,
}

#[derive(Clone, Copy)]
struct CtgProbe<'a> {
    stored: StoredPosition,
    moves: &'a [u8],
    stats: CtgStats,
}

struct CtgMove<'a> {
    child: Chess,
    probe: Option<CtgProbe<'a>>,
    entry: CtgEntry,
}

impl CtgEntry {
    /// Returns the number of games with a result.
    pub fn results(&self) -> u32 {
        self.win.saturating_add(self.draw).saturating_add(self.loss)
    }

    /// Returns the score of the move, `None` if no game has a result.
    pub fn score(&self) -> Option<f64> {
        let results = self.results();
        if results == 0 {
            None
        } else {
            Some((f64::from(self.win) + f64::from(self.draw) / 2.0) / f64::from(results))
        }
    }

    /// Calculate the average rating for the move.
    ///
    /// Returns a f64 representing the average rating, or 0.0 if there are no games.
    pub fn avg(&self) -> f64 {
        if self.rated_games == 0 {
            0.0
        } else {
            f64::from(self.rating_sum) / f64::from(self.rated_games)
        }
    }

    /// Calculate the average rating of the opponent for the move.
    ///
    /// Returns a f64 representing the average rating, or 0.0 if there are no games.
    pub fn opponent_avg(&self) -> f64 {
        if self.opponent_rated_games == 0 {
            0.0
        } else {
            f64::from(self.opponent_rating_sum) / f64::from(self.opponent_rated_games)
        }
    }

    /// Calculate the performance rating for the move.
    ///
    /// Returns a f64 representing the performance rating, or 0.0 if there are no games.
    pub fn perf(&self) -> f64 {
        if self.opponent_rated_games == 0 {
            return 0.0;
        }

        let difference = match self.score() {
            None => 0.0,
            Some(score) if score <= 0.0 => -800.0,
            Some(score) if score >= 1.0 => 800.0,
            Some(score) => (400.0 * (score / (1.0 - score)).log10()).clamp(-800.0, 800.0),
        };

        self.opponent_avg() + difference
    }

    /// Calculate the colored recommendation of the move.
    pub fn color(&self) -> CtgColor {
        CtgColor::new(self.nag, self.recommendation)
    }
}

/// Generate a display string for the move including annotations and colored recommendations.
///
/// `position`: A reference to the current `Chess` position.
/// `entry`: A reference to the `CtgEntry` with move information.
/// `move_`: A reference to the `Move` being displayed.
///
/// Returns a `String` with the move in SAN notation, including NAGs and colored recommendations.
pub fn display_move(position: &Chess, entry: &CtgEntry, move_: &Move) -> String {
    let mut san = San::from_move(position, *move_).to_string();
    if let Some(nag) = &entry.nag {
        san.push_str(&nag.to_string());
    }
    if let Some(evaluation) = &entry.evaluation {
        san.push(' ');
        san.push_str(&evaluation.to_string());
    }

    entry.color().paint(san)
}

/// Sorts a list of `CtgEntry` moves according to the following criteria:
///
/// 1. Moves with recommendation green are prioritized.
/// 2. Moves with NAG "!!" are prioritized.
/// 3. Moves with recommendation blue are prioritized.
/// 4. Moves with recommendation red come last.
/// 5. If colors are equal, prioritize moves with more points, then higher performance.
///    Points are calculated as (2*wins)+draws.
///
/// # Arguments
///
/// * `moves` - A mutable slice of `CtgEntry` that needs to be sorted.
///
pub fn sort_ctg_moves(moves: &mut [CtgEntry]) {
    fn rank(entry: &CtgEntry) -> i8 {
        match (entry.color(), entry.nag) {
            (CtgColor::Green, _) => 2,
            (_, Some(Nag::Hard)) => 1,
            (CtgColor::Blue, _) => 0,
            (CtgColor::None, _) => -1,
            (CtgColor::Red, _) => -2,
        }
    }

    moves.sort_by(|a, b| {
        let a_points = 2 * u64::from(a.win) + u64::from(a.draw);
        let b_points = 2 * u64::from(b.win) + u64::from(b.draw);

        let a_priority = (rank(a), a_points, a.perf());
        let b_priority = (rank(b), b_points, b.perf());

        b_priority
            .partial_cmp(&a_priority)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
}

/// Returns the path of a CTG companion file, trying the upper case extension too.
fn companion_path(path: &Path, extension: &str) -> PathBuf {
    let lower = path.with_extension(extension);
    if lower.exists() {
        return lower;
    }
    let upper = path.with_extension(extension.to_ascii_uppercase());
    if upper.exists() {
        upper
    } else {
        lower
    }
}

/*
 * Database Interface Implementation
 */
impl CtgBook {
    /// Opens a CTG database with the given filename.
    ///
    /// # Arguments
    ///
    /// * `file_name` - A string slice containing the filename of the CTG database.
    ///
    /// # Returns
    ///
    /// A `Result` containing a `CtgBook` instance if successful, or an `Error` otherwise.
    pub fn open<P: AsRef<Path>>(file_name: P) -> Result<Self, Error> {
        let path: &Path = file_name.as_ref();

        let filename_cto = companion_path(path, "cto");
        let filename_ctb = companion_path(path, "ctb");

        let file = File::open(path)?;
        let file_cto = File::open(filename_cto)?;
        let mut file_ctb = File::open(filename_ctb)?;

        // SAFETY: Mmap::map is unsafe because it involves file I/O which might lead to data races
        // if the underlying file is modified while the memory map is active. Here, it's safe
        // because we assume that the CTG and CTO files are not concurrently modified while they're
        // memory-mapped.
        let (ctg_file, cto_file) = unsafe { (Mmap::map(&file)?, Mmap::map(&file_cto)?) };

        if ctg_file.is_empty()
            || ctg_file.len() % CTG_PAGE_SIZE != 0
            || cto_file.len() < CTG_CTO_HEADER_SIZE
        {
            return Err(Error::from(ErrorKind::InvalidData));
        }
        let slots = u32::try_from((cto_file.len() - CTG_CTO_HEADER_SIZE) / 4)
            .map_err(|_| Error::from(ErrorKind::InvalidData))?;

        // We only need the CTB file to calculate the page bounds,
        // so we don't keep it open after this function.
        let mut buf = [0; CTG_CTB_HEADER_SIZE];
        file_ctb.read_exact(&mut buf)?;

        // Read out upper and lower page limits.
        let low = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]);
        let high = u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]);
        if low > high {
            return Err(Error::from(ErrorKind::InvalidData));
        }

        Ok(CtgBook {
            ctg_file,
            cto_file,
            slots,
            low,
            high,
        })
    }

    /// Returns the total number of pages in the CTG opening book.
    pub fn total_pages(&self) -> usize {
        (self.ctg_file.len() / CTG_PAGE_SIZE).saturating_sub(1)
    }

    /// Returns the total number of positions in the CTG opening book.
    ///
    /// # Returns
    ///
    /// A `Result` containing the number of positions as `usize` if successful, or an `Error` otherwise.
    pub fn total_positions(&self) -> Result<usize, Error> {
        Ok(self
            .ctg_file
            .as_chunks::<CTG_PAGE_SIZE>()
            .0
            .iter()
            .skip(1)
            .map(|page| usize::from(u16::from_be_bytes([page[0], page[1]])))
            .sum())
    }

    /// Extracts all positions from the CTG database, starting from the given EPD string as a
    /// `BTreeMap<u64, Vec<CompactSBookMoveEntry>>`.
    ///
    /// # Arguments
    ///
    /// * `epd` - A string slice containing the EPD of the initial position.
    /// * `no_colors: bool` - Avoid assigning weights/priorities based on CTG move colors
    /// * `no_nags: bool` - Avoid assigning weights/priorities based on CTG move NAGs
    /// * `color_priorities` - CTG colour to ABK priority map
    /// * `nag_priorities` - CTG NAG to ABK priority map
    /// * `progress_bar` - An optional progress bar to report progress.
    ///
    /// # Returns
    ///
    /// A reference to a `BTreeMap` with move entries mapped by Zobrist hash.
    pub fn extract_abk(
        &self,
        epd: &str,
        no_colors: bool,
        no_nags: bool,
        color_priorities: ColorPriority,
        nag_priorities: NagPriority,
        progress_bar: Option<&ProgressBar>,
    ) -> BTreeMap<u64, Vec<CompactSBookMoveEntry>> {
        let epd = Epd::from_ascii(epd.as_bytes()).expect("malformed EPD");
        let root: Chess = epd
            .into_position(CastlingMode::Standard)
            .expect("invalid EPD");

        self.extract_abk2(
            root,
            no_colors,
            no_nags,
            color_priorities,
            nag_priorities,
            progress_bar,
        )
    }

    /// Extracts all positions from the CTG database, starting from the given `root` position as a
    /// `BTreeMap<u64, Vec<PackedSbookMoveEntry>>`.
    ///
    /// # Arguments
    ///
    /// * `root` - A `Chess` instance representing the initial position.
    /// * `no_colors: bool` - Avoid assigning weights/priorities based on CTG move colors
    /// * `no_nags: bool` - Avoid assigning weights/priorities based on CTG move NAGs
    /// * `color_priorities` - CTG colour to ABK priority map
    /// * `nag_priorities` - CTG NAG to ABK priority map
    /// * `progress_bar` - An optional progress bar to report progress.
    ///
    /// # Returns
    ///
    /// A reference to a `BTreeMap` with move entries mapped by Zobrist hash.
    pub fn extract_abk2(
        &self,
        root: Chess,
        no_colors: bool,
        no_nags: bool,
        color_priorities: ColorPriority,
        nag_priorities: NagPriority,
        progress_bar: Option<&ProgressBar>,
    ) -> BTreeMap<u64, Vec<CompactSBookMoveEntry>> {
        let entries = self.walk(
            root,
            |_, moves| {
                let mut entries: Vec<CompactSBookMoveEntry> = Vec::with_capacity(moves.len());
                for mov in moves {
                    let priority = match (no_colors, mov.color(), no_nags, mov.nag) {
                        (false, CtgColor::Red, _, _) => color_priorities.red,
                        (false, CtgColor::Blue, _, _) => color_priorities.blue,
                        (false, CtgColor::Green, _, _) => color_priorities.green,
                        (_, _, false, Some(Nag::Good)) => nag_priorities.good,
                        (_, _, false, Some(Nag::Mistake)) => nag_priorities.mistake,
                        (_, _, false, Some(Nag::Hard)) => nag_priorities.hard,
                        (_, _, false, Some(Nag::Blunder)) => nag_priorities.blunder,
                        (_, _, false, Some(Nag::Interesting)) => nag_priorities.interesting,
                        (_, _, false, Some(Nag::Dubious)) => nag_priorities.dubious,
                        (_, _, false, Some(Nag::Forced)) => nag_priorities.forced,
                        (_, _, false, Some(Nag::Only)) => nag_priorities.only,
                        _ => 0,
                    };

                    let (from, to, promotion) = match mov.uci {
                        UciMove::Normal {
                            from,
                            to,
                            promotion,
                        } => (
                            from as u8,
                            to as u8,
                            match promotion {
                                Some(Role::Rook) => 1,
                                Some(Role::Knight) => 2,
                                Some(Role::Bishop) => 3,
                                Some(Role::Queen) => 4,
                                _ => 0,
                            },
                        ),
                        _ => panic!("{}", tr!("Unexpected UCI `{}' in CTG entry", mov.uci)),
                    };

                    let new_entry = CompactSBookMoveEntry {
                        from,
                        to,
                        promotion,
                        priority,
                        ngames: mov.results(),
                        nwon: mov.win,
                        nlost: mov.loss,
                    };

                    match entries.binary_search_by_key(
                        &std::cmp::Reverse(new_entry.priority),
                        |mov: &CompactSBookMoveEntry| std::cmp::Reverse(mov.priority),
                    ) {
                        Ok(pos) | Err(pos) => entries.insert(pos, new_entry),
                    }
                }
                entries
            },
            progress_bar,
        );

        let mut map: BTreeMap<u64, Vec<CompactSBookMoveEntry>> = BTreeMap::new();
        for (key, entry) in entries {
            map.entry(key).or_default().push(entry);
        }
        map
    }

    /// Extracts all positions from the CTG database, starting from the given EPD string as a
    /// vector of `PolyGlot` book entries.
    ///
    /// # Arguments
    ///
    /// * `epd` - A string slice containing the EPD of the initial position.
    /// * `edit_learn` - If true, preserve CTG nags in the learn field.
    /// * `no_colors: bool` - Avoid assigning weights/priorities based on CTG move colors
    /// * `no_nags: bool` - Avoid assigning weights/priorities based on CTG move NAGs
    /// * `color_weights: ColorWeight` - Convert CTG colour recommendations to weights.
    /// * `nag_weights: NagWeight` - Convert CTG nags to weights.
    /// * `progress_bar` - An optional progress bar to report progress.
    ///
    /// # Returns
    ///
    /// A vector of `BookEntry` sorted by key.
    #[allow(clippy::too_many_arguments, reason = "conversion options")]
    pub fn extract_bin(
        &self,
        epd: &str,
        edit_learn: bool,
        no_colors: bool,
        no_nags: bool,
        color_weights: ColorWeight,
        nag_weights: NagWeight,
        progress_bar: Option<&ProgressBar>,
    ) -> Vec<BookEntry> {
        let epd = Epd::from_ascii(epd.as_bytes()).expect("malformed EPD");
        let root: Chess = epd
            .into_position(CastlingMode::Standard)
            .expect("invalid EPD");

        self.extract_bin2(
            root,
            edit_learn,
            no_colors,
            no_nags,
            color_weights,
            nag_weights,
            progress_bar,
        )
    }

    /// Extracts all positions from the CTG database, starting from the given `root` position as a
    /// vector of `PolyGlot` book entries.
    ///
    /// # Arguments
    ///
    /// * `root` - A `Chess` instance representing the initial position.
    /// * `edit_learn` - If true, preserve CTG nags in the learn field.
    /// * `no_colors: bool` - Avoid assigning weights/priorities based on CTG move colors
    /// * `no_nags: bool` - Avoid assigning weights/priorities based on CTG move NAGs
    /// * `color_weights: ColorWeight` - Convert CTG colour recommendations to weights.
    /// * `nag_weights: NagWeight` - Convert CTG nags to weights.
    /// * `progress_bar` - An optional progress bar to report progress.
    ///
    /// # Returns
    ///
    /// A vector of `BookEntry` sorted by key.
    #[allow(clippy::too_many_arguments, reason = "conversion options")]
    pub fn extract_bin2(
        &self,
        root: Chess,
        edit_learn: bool,
        no_colors: bool,
        no_nags: bool,
        color_weights: ColorWeight,
        nag_weights: NagWeight,
        progress_bar: Option<&ProgressBar>,
    ) -> Vec<BookEntry> {
        let entries = self.walk(
            root,
            |pos, moves| {
                let mut entries: Vec<CompactBookEntry> = Vec::with_capacity(moves.len());
                for mov in moves {
                    // The weight is the average of the colour, NAG and result weights.
                    let weights = [
                        u64::from(match (no_colors, mov.color()) {
                            (false, CtgColor::Green) => color_weights.green,
                            (false, CtgColor::Blue) => color_weights.blue,
                            (false, CtgColor::Red) => color_weights.red,
                            _ => 0,
                        }),
                        u64::from(match (no_nags, mov.nag) {
                            (false, Some(Nag::Good)) => nag_weights.good,
                            (false, Some(Nag::Mistake)) => nag_weights.mistake,
                            (false, Some(Nag::Hard)) => nag_weights.hard,
                            (false, Some(Nag::Blunder)) => nag_weights.blunder,
                            (false, Some(Nag::Interesting)) => nag_weights.interesting,
                            (false, Some(Nag::Dubious)) => nag_weights.dubious,
                            (false, Some(Nag::Forced)) => nag_weights.forced,
                            (false, Some(Nag::Only)) => nag_weights.only,
                            _ => 0,
                        }),
                        if mov.results() > 0 {
                            // TODO: Make this configurable with --{win,draw,loss}-factor={2,1,0}
                            (u64::from(mov.win) * 2 + u64::from(mov.draw)).min(u64::from(u16::MAX))
                        } else if mov.opponent_rated_games > 0 {
                            (mov.perf() as u64).min(u64::from(u16::MAX))
                        } else if mov.rated_games > 0 {
                            (mov.avg() as u64).min(u64::from(u16::MAX))
                        } else {
                            u64::from(nag_weights.blunder)
                        },
                    ];

                    let weight_items: u64 = weights.len().try_into().expect("CTG weight count");
                    let weight_total: u64 = weights.into_iter().sum();
                    let weight = (weight_total / weight_items) as u16;

                    let learn = if !edit_learn {
                        0
                    } else {
                        match mov.nag {
                            Some(Nag::Good) => 1,
                            Some(Nag::Mistake) => 2,
                            Some(Nag::Hard) => 3,
                            Some(Nag::Blunder) => 4,
                            Some(Nag::Interesting) => 5,
                            Some(Nag::Dubious) => 6,
                            Some(Nag::Forced) => 7,
                            Some(Nag::Only) => 8,
                            _ => 0,
                        }
                    };

                    let new_entry = CompactBookEntry {
                        learn,
                        weight,
                        mov: from_uci(mov.uci, is_castling_move(pos, &mov.uci)),
                    };

                    match entries.binary_search_by_key(
                        &std::cmp::Reverse(new_entry.weight),
                        |mov: &CompactBookEntry| std::cmp::Reverse(mov.weight),
                    ) {
                        Ok(pos) | Err(pos) => {
                            entries.insert(pos, new_entry);
                        }
                    };
                }
                entries
            },
            progress_bar,
        );

        entries
            .into_iter()
            .map(|(key, entry)| BookEntry {
                key,
                mov: entry.mov,
                weight: entry.weight,
                learn: entry.learn,
            })
            .collect()
    }

    fn walk<T, F>(
        &self,
        root: Chess,
        convert: F,
        progress_bar: Option<&ProgressBar>,
    ) -> Vec<(u64, T)>
    where
        T: Send,
        F: Fn(&Chess, &[CtgEntry]) -> Vec<T> + Sync,
    {
        type Shard<T> = Mutex<(ZobristHashSet, Vec<(u64, T)>)>;

        fn visit<T, F>(
            book: &CtgBook,
            position: Chess,
            probe: Option<CtgProbe<'_>>,
            shards: &[Shard<T>],
            convert: &F,
            progress_bar: Option<&ProgressBar>,
        ) where
            T: Send,
            F: Fn(&Chess, &[CtgEntry]) -> Vec<T> + Sync,
        {
            let key = zobrist_hash(&position);
            let shard = &shards[key as usize % shards.len()];
            if !shard.lock().expect("lock CTG shard").0.insert(key) {
                return;
            }
            let probe = match probe {
                Some(probe) => probe,
                None => return,
            };

            let (entries, children): (Vec<_>, Vec<_>) = book
                .probe_moves(&position, &probe)
                .into_iter()
                .map(|mov| (mov.entry, (mov.child, mov.probe)))
                .unzip();
            if entries.is_empty() {
                return;
            }

            let converted = convert(&position, &entries);
            shard
                .lock()
                .expect("lock CTG shard")
                .1
                .extend(converted.into_iter().map(|entry| (key, entry)));
            if let Some(progress_bar) = progress_bar {
                progress_bar.inc(1);
            }

            children.into_par_iter().for_each(|(child, probe)| {
                visit(book, child, probe, shards, convert, progress_bar)
            });
        }

        let shards: Vec<Shard<T>> = (0..256)
            .map(|_| {
                Mutex::new((
                    ZobristHashSet::with_hasher(ZobristHasherBuilder),
                    Vec::new(),
                ))
            })
            .collect();

        let pool = ThreadPoolBuilder::new()
            .stack_size(256 * 1024 * 1024)
            .thread_name(|i| format!("jja-ctg-{}", i))
            .build()
            .expect("build CTG thread pool");
        let probe = self.probe(&root);
        pool.install(|| visit(self, root, probe, &shards, &convert, progress_bar));

        let mut entries: Vec<(u64, T)> = shards
            .into_iter()
            .flat_map(|shard| shard.into_inner().expect("lock CTG shard").1)
            .collect();
        entries.par_sort_by_key(|(key, _)| *key);
        entries
    }

    /// Writes all possible games contained in a CTG book to a PGN file.
    ///
    /// This function traverses the CTG book, which is a type of opening book, and writes all
    /// possible games to the output file in PGN format. A game is considered "possible" if it
    /// follows a path of moves in the book from the given starting position to a position with no
    /// more book moves. Each game is written as a separate round, and the rounds are numbered
    /// consecutively starting from 1.
    ///
    /// The `output` argument is a mutable reference to a `Write` trait object where the generated PGN will be written.
    /// The `event`, `site`, `date`, `white`, `black`, and `result` arguments are used to fill in the corresponding PGN tags for each game.
    /// The `max_ply` argument determines the limit of variation depth in plies.
    /// The `progress_bar` is an optional reference to a progress bar to report progress.
    ///
    /// # Errors
    ///
    /// This function will panic if writing to the output file fails.
    ///
    /// # Panics
    ///
    /// Panics if the disk is full or the file isn't writable.
    #[allow(clippy::too_many_arguments, reason = "PGN tags")]
    pub fn write_pgn(
        &self,
        output: &mut dyn std::io::Write,
        position: &Chess,
        event: &str,
        site: &str,
        date: &str,
        white: &str,
        black: &str,
        result: &str,
        max_ply: usize,
        progress_bar: Option<&ProgressBar>,
    ) {
        let ce = console::colors_enabled();
        console::set_colors_enabled(false); // Avoid CTG move colours in PGN

        let fen_header: String;
        let fen = if *position == Chess::default() {
            None
        } else {
            fen_header = Fen::from_position(position, EnPassantMode::Legal).to_string();
            Some(&fen_header)
        };

        if let Some(progress_bar) = progress_bar {
            progress_bar.set_message(tr!("Writing:"));
            progress_bar.set_length(0);
            progress_bar.set_position(0);
        }
        self._write_pgn(
            output,
            position,
            &HashSet::with_hasher(ZobristHasherBuilder),
            &mut Vec::new(),
            fen,
            &mut 1,
            event,
            site,
            date,
            white,
            black,
            result,
            max_ply,
            position.turn(),
            progress_bar,
        );
        if let Some(progress_bar) = progress_bar {
            progress_bar.set_message(tr!("Writing done."));
        }

        console::set_colors_enabled(ce);
    }

    #[allow(clippy::too_many_arguments, reason = "PGN tags")]
    fn _write_pgn(
        &self,
        output: &mut dyn std::io::Write,
        position: &Chess,
        position_set: &ZobristHashSet,
        move_history: &mut Vec<String>,
        fen: Option<&String>,
        round: &mut usize,
        event: &str,
        site: &str,
        date: &str,
        white: &str,
        black: &str,
        result: &str,
        max_ply: usize,
        initial_color: Color,
        progress_bar: Option<&ProgressBar>,
    ) {
        // Return if the maximum ply is reached
        if move_history.len() >= max_ply {
            return;
        }

        // Each recursive call gets a localized copy of visited positions, preventing global skips.
        // TODO: This is a relatively memory-intensive operation but does the right thing.
        let mut position_set = position_set.clone();

        if let Some(mut entries) = self.lookup_moves(position) {
            sort_ctg_moves(&mut entries);

            for entry in entries {
                let mov = match entry.uci.to_move(position) {
                    Ok(mov) => mov,
                    Err(_) => continue,
                };
                let san = display_move(position, &entry, &mov);
                move_history.push(san);
                let mut new_position = position.clone();
                new_position.play_unchecked(mov);

                // If the new position has been seen before, skip it to avoid infinite recursion.
                let hash = zobrist_hash(&new_position);
                if !position_set.insert(hash) {
                    // Insert returned false, the set already contained this value.
                    move_history.pop();
                    continue;
                }

                // Recursively generate all games starting from the new position.
                self._write_pgn(
                    output,
                    &new_position,
                    &position_set,
                    move_history,
                    fen,
                    round,
                    event,
                    site,
                    date,
                    white,
                    black,
                    result,
                    max_ply,
                    initial_color,
                    progress_bar,
                );

                // Undo the move and remove it from the move history.
                move_history.pop();
            }
        } else {
            // This is a leaf node.
            if !move_history.is_empty() {
                let opening = move_history
                    .iter()
                    .enumerate()
                    .map(|(i, san)| {
                        let move_number = i / 2 + 1;
                        let move_text = san.to_string();
                        match (initial_color, i, i % 2) {
                            (Color::White, _, 0) => format!("{}. {} ", move_number, move_text),
                            (Color::Black, 0, 0) => format!("{}... {} ", move_number, move_text),
                            (Color::Black, _, 1) => format!("{}. {} ", move_number + 1, move_text),
                            _ => format!("{} ", move_text),
                        }
                    })
                    .collect::<String>();

                let fen_header = if let Some(fen) = fen {
                    format!("[FEN \"{}\"]\n[Setup \"1\"]\n", fen)
                } else {
                    String::new()
                };

                writeln!(
                    output,
                    "[Event \"{}\"]\n\
                    [Site \"{}\"]\n\
                    [Date \"{}\"]\n\
                    [Round \"{}\"]\n\
                    [White \"{}\"]\n\
                    [Black \"{}\"]\n\
                    [Result \"{}\"]\n{}\
                    [Annotator \"{} v{}\"]",
                    event,
                    site,
                    date,
                    round,
                    white,
                    black,
                    result,
                    fen_header,
                    crate::built_info::PKG_NAME,
                    crate::built_info::PKG_VERSION,
                )
                .expect("write output PGN");

                writeln!(output, "\n{} {}\n", opening.trim(), result).expect("write output PGN");
                *round += 1;
                if let Some(progress_bar) = progress_bar {
                    progress_bar.inc(1);
                }
            }
        }
    }

    /// Recursively build a tree of chess moves from the given position up to the maximum ply.
    ///
    /// `position`: A reference to the current `Chess` position.
    /// `max_ply`: The maximum ply depth for the tree.
    ///
    /// A `Tree<String>` of moves and variations.
    pub fn tree(&self, position: &Chess, max_ply: u16) -> Tree<String> {
        fn build_tree(
            book: &CtgBook,
            position: &Chess,
            parent: &mut Tree<String>,
            ply: u16,
            max_ply: u16,
            visited_keys: &HashSet<u64>,
        ) {
            if ply >= max_ply {
                return;
            }

            if let Some(mut book_entries) = book.lookup_moves(position) {
                sort_ctg_moves(book_entries.as_mut_slice());
                for entry in book_entries {
                    let m = match entry.uci.to_move(position) {
                        Ok(m) => m,
                        Err(_) => continue,
                    };
                    let mut new_position = position.clone();
                    new_position.play_unchecked(m);

                    let key = zobrist_hash(&new_position);
                    if visited_keys.contains(&key) {
                        continue;
                    }

                    let mut new_visited_keys = visited_keys.clone(); // Clone visited_keys
                    new_visited_keys.insert(key);

                    let mut new_tree = Tree::new(display_move(position, &entry, &m));
                    build_tree(
                        book,
                        &new_position,
                        &mut new_tree,
                        ply + 1,
                        max_ply,
                        &new_visited_keys,
                    );

                    parent.push(new_tree);
                }
            }
        }

        let epd = format!(
            "{}",
            Epd::from_position(position, EnPassantMode::PseudoLegal)
        );
        let mut root_tree = Tree::new(epd);

        let key = zobrist_hash(position);
        let mut visited_keys = HashSet::new();
        visited_keys.insert(key);

        build_tree(self, position, &mut root_tree, 0, max_ply, &visited_keys);

        root_tree
    }

    fn slot_page(&self, slot: u32) -> Option<u32> {
        if slot >= self.slots {
            return None;
        }

        let offset = CTG_CTO_HEADER_SIZE + slot as usize * 4;
        let bytes = self.cto_file.get(offset..offset + 4)?;
        match u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) {
            u32::MAX => None,
            page => Some(page),
        }
    }

    fn search_page(&self, page: u32, key: &[u8]) -> Option<(&[u8], &[u8])> {
        let start = (page as usize + 1) * CTG_PAGE_SIZE;
        let page = self.ctg_file.get(start..start + CTG_PAGE_SIZE)?;

        let count = u16::from_be_bytes([page[0], page[1]]);
        let used = usize::from(u16::from_be_bytes([page[2], page[3]]));
        let page = page.get(..used)?;

        let mut pos = CTG_PAGE_HEADER_SIZE;
        for _ in 0..count {
            let key_len = usize::from(*page.get(pos)? & 0x1f);
            let moves_at = pos + key_len;
            let moves_len = usize::from(*page.get(moves_at)?);
            let stats_at = moves_at + moves_len;
            let end = stats_at + CTG_STATS_SIZE;
            if key_len < 2 || moves_len == 0 || end > page.len() {
                return None;
            }

            if &page[pos..moves_at] == key {
                return Some((&page[moves_at + 1..stats_at], &page[stats_at..end]));
            }
            pos = end;
        }

        None
    }

    fn lookup_key(&self, key: &[u8]) -> Option<(&[u8], &[u8])> {
        let hash = key_hash(key);

        for bits in 0..31 {
            let mask = (1u32 << bits) - 1;
            let slot = (hash & mask) + mask;

            if slot >= self.low {
                if let Some(entry) = self
                    .slot_page(slot)
                    .and_then(|page| self.search_page(page, key))
                {
                    return Some(entry);
                }
            }

            if slot >= self.high {
                break;
            }
        }

        None
    }

    fn probe(&self, position: &Chess) -> Option<CtgProbe<'_>> {
        StoredPosition::candidates(position).find_map(|stored| {
            let key = stored.encode()?;
            let (moves, stats) = self.lookup_key(key.as_bytes())?;
            Some(CtgProbe {
                stored,
                moves,
                stats: CtgStats::parse(stats)?,
            })
        })
    }

    /// Looks up the statistics of a position in the CTG database.
    pub fn lookup_stats(&self, position: &Chess) -> Option<CtgStats> {
        self.probe(position).map(|probe| probe.stats)
    }

    /// `lookup_moves` takes a `shakmaty::Chess` position and returns an `Option` of a vector
    /// of `CtgEntry`. This function is responsible for encoding the position, decoding the
    /// book moves into legal moves, and returning a vector of `CtgEntry` structures with the
    /// statistics of the positions the moves lead to.
    pub fn lookup_moves(&self, position: &Chess) -> Option<Vec<CtgEntry>> {
        let probe = self.probe(position)?;
        let book: Vec<CtgEntry> = self
            .probe_moves(position, &probe)
            .into_iter()
            .map(|mov| mov.entry)
            .collect();

        if book.is_empty() {
            None
        } else {
            Some(book)
        }
    }

    fn probe_moves<'a>(&'a self, position: &Chess, probe: &CtgProbe<'a>) -> Vec<CtgMove<'a>> {
        let mut moves = Vec::with_capacity(probe.moves.len() / 2);
        for &[byte, annotation] in probe.moves.as_chunks::<2>().0 {
            let mov = match move_code(byte)
                .and_then(|code| decode_move(position, &probe.stored, &code))
            {
                Some(mov) => mov,
                None => continue,
            };

            let mut child = position.clone();
            child.play_unchecked(mov);
            let child_probe = self.probe(&child);
            let stats = child_probe
                .as_ref()
                .map(|probe| probe.stats)
                .unwrap_or_default();

            // The child statistics are from the opponent's point of view.
            let entry = CtgEntry {
                uci: UciMove::from_standard(mov),
                games: stats.games,
                win: stats.losses,
                draw: stats.draws,
                loss: stats.wins,
                nag: match annotation & 0x1f {
                    0 => None,
                    n => Some(Nag::from(n)),
                },
                evaluation: ctg_evaluation(stats.evaluation, child.turn() == Color::Black),
                recommendation: stats.recommendation,
                rated_games: stats.opponent_rated_games,
                rating_sum: stats.opponent_rating_sum,
                opponent_rated_games: stats.rated_games,
                opponent_rating_sum: stats.rating_sum,
            };

            moves.push(CtgMove {
                child,
                probe: child_probe,
                entry,
            });
        }
        moves
    }
}

fn decode_move(position: &Chess, stored: &StoredPosition, code: &MoveCode) -> Option<Move> {
    let (from, to) = stored.move_squares(code)?;
    let promotion = (code.role == Role::Pawn && matches!(to.rank(), Rank::First | Rank::Eighth))
        .then_some(Role::Queen);

    UciMove::Normal {
        from,
        to,
        promotion,
    }
    .to_move(position)
    .ok()
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use shakmaty::{fen::Fen, Square};

    use super::*;

    struct TestEntry {
        fen: &'static str,
        moves: Vec<(u8, u8)>,
        games: u32,
        wins: u32,
        draws: u32,
        losses: u32,
        recommendation: u8,
        evaluation: u8,
    }

    fn position(fen: &str) -> Chess {
        Fen::from_ascii(fen.as_bytes())
            .expect("valid FEN")
            .into_position(CastlingMode::Standard)
            .expect("legal FEN")
    }

    fn u24(value: u32) -> [u8; 3] {
        let bytes = value.to_be_bytes();
        [bytes[1], bytes[2], bytes[3]]
    }

    fn write_book(dir: &Path, entries: &[TestEntry]) -> PathBuf {
        let mut page = vec![0u8; CTG_PAGE_SIZE];
        let mut pos = CTG_PAGE_HEADER_SIZE;
        for entry in entries {
            let stored = StoredPosition::candidates(&position(entry.fen))
                .next()
                .unwrap();
            let key = stored.encode().expect("encodable position");
            let mut bytes = key.as_bytes().to_vec();
            bytes.push((entry.moves.len() * 2 + 1) as u8);
            for &(byte, annotation) in &entry.moves {
                bytes.push(byte);
                bytes.push(annotation);
            }
            let mut stats = [0u8; CTG_STATS_SIZE];
            stats[0..3].copy_from_slice(&u24(entry.games));
            stats[3..6].copy_from_slice(&u24(entry.wins));
            stats[6..9].copy_from_slice(&u24(entry.losses));
            stats[9..12].copy_from_slice(&u24(entry.draws));
            stats[30] = entry.recommendation;
            stats[32] = entry.evaluation;
            bytes.extend_from_slice(&stats);
            page[pos..pos + bytes.len()].copy_from_slice(&bytes);
            pos += bytes.len();
        }
        page[0..2].copy_from_slice(&(entries.len() as u16).to_be_bytes());
        page[2..4].copy_from_slice(&(pos as u16).to_be_bytes());

        let path = dir.join("test.ctg");
        let mut ctg = File::create(&path).unwrap();
        ctg.write_all(&[0u8; CTG_PAGE_SIZE]).unwrap();
        ctg.write_all(&page).unwrap();

        let mut cto = File::create(dir.join("test.cto")).unwrap();
        cto.write_all(&[0, 0x10, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0])
            .unwrap();
        cto.write_all(&0u32.to_be_bytes()).unwrap();

        let mut ctb = File::create(dir.join("test.CTB")).unwrap();
        ctb.write_all(&[0, 0x0c, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0])
            .unwrap();

        path
    }

    const ROOT: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    const E4: &str = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1";
    const D4: &str = "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq - 0 1";
    const E4E5: &str = "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2";

    fn test_book(dir: &Path) -> CtgBook {
        let path = write_book(
            dir,
            &[
                TestEntry {
                    fen: ROOT,
                    moves: vec![(0x5f, 0xe1), (0xe6, 0x00)],
                    games: 100,
                    wins: 40,
                    draws: 30,
                    losses: 30,
                    recommendation: 0,
                    evaluation: 0,
                },
                TestEntry {
                    fen: E4,
                    moves: vec![(0x5f, 0x00)],
                    games: 60,
                    wins: 15,
                    draws: 20,
                    losses: 25,
                    recommendation: CTG_MAIN_MOVE,
                    evaluation: 14,
                },
                TestEntry {
                    fen: D4,
                    moves: vec![],
                    games: 40,
                    wins: 15,
                    draws: 10,
                    losses: 15,
                    recommendation: CTG_DONT_PLAY,
                    evaluation: 0,
                },
                TestEntry {
                    fen: E4E5,
                    moves: vec![],
                    games: 50,
                    wins: 20,
                    draws: 20,
                    losses: 10,
                    recommendation: 0,
                    evaluation: 0,
                },
            ],
        );
        CtgBook::open(path).expect("open test book")
    }

    #[test]
    fn test_ctgbook_totals() {
        let dir = tempfile::tempdir().unwrap();
        let book = test_book(dir.path());
        assert_eq!(book.total_pages(), 1);
        assert_eq!(book.total_positions().unwrap(), 4);
    }

    #[test]
    fn test_ctgbook_lookup_moves() {
        let dir = tempfile::tempdir().unwrap();
        let book = test_book(dir.path());

        let moves = book.lookup_moves(&position(ROOT)).expect("root in book");
        assert_eq!(moves.len(), 2);

        let e4 = &moves[0];
        assert_eq!(e4.uci.to_string(), "e2e4");
        assert_eq!(e4.games, 60);
        assert_eq!((e4.win, e4.draw, e4.loss), (25, 20, 15));
        assert_eq!(e4.nag, Some(Nag::Good));
        assert_eq!(e4.color(), CtgColor::Green);
        assert_eq!(e4.evaluation, Some(Nag::SlightEdgeBlack));

        let d4 = &moves[1];
        assert_eq!(d4.uci.to_string(), "d2d4");
        assert_eq!(d4.color(), CtgColor::Red);
        assert_eq!(d4.evaluation, None);
    }

    #[test]
    fn test_ctgbook_lookup_black_to_move() {
        let dir = tempfile::tempdir().unwrap();
        let book = test_book(dir.path());

        let moves = book.lookup_moves(&position(E4)).expect("1.e4 in book");
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].uci.to_string(), "e7e5");
        assert_eq!((moves[0].win, moves[0].draw, moves[0].loss), (10, 20, 20));

        assert!(book.lookup_moves(&position(D4)).is_none(), "leaf node");
        assert!(book
            .lookup_moves(&position(
                "rnbqkbnr/pppppppp/8/8/2P5/8/PP1PPPPP/RNBQKBNR b KQkq - 0 1"
            ))
            .is_none());
    }

    #[test]
    fn test_ctgbook_decode_castling_and_promotion() {
        let pos = position("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        let stored = StoredPosition::candidates(&pos).next().unwrap();
        let mov = decode_move(&pos, &stored, &move_code(0x6b).unwrap()).unwrap();
        assert_eq!(UciMove::from_standard(mov).to_string(), "e1g1");
        let mov = decode_move(&pos, &stored, &move_code(0xf6).unwrap()).unwrap();
        assert_eq!(UciMove::from_standard(mov).to_string(), "e1c1");

        let pos = position("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1");
        let stored = StoredPosition::candidates(&pos).next().unwrap();
        let mov = decode_move(&pos, &stored, &move_code(0x6b).unwrap()).unwrap();
        assert_eq!(UciMove::from_standard(mov).to_string(), "e8g8");

        let pos = position("8/P6k/8/8/8/8/8/K7 w - - 0 1");
        let stored = StoredPosition::candidates(&pos).next().unwrap();
        assert!(stored.transform.mirrored);
        let mov = decode_move(&pos, &stored, &move_code(0xec).unwrap()).unwrap();
        assert_eq!(UciMove::from_standard(mov).to_string(), "a7a8q");
        assert_eq!(mov.from(), Some(Square::A7));
    }
}

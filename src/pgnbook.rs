//
// jja: swiss army knife for chess file formats
// src/pgnbook.rs: Portable Game Notation parsing and import
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    collections::HashMap,
    fs::File,
    io::{self, Cursor, Read, Write},
    mem,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use rayon::ThreadPoolBuilder;

use pgn_reader::{BufferedReader, RawHeader, San, SanPlus, Skip, Visitor};

use shakmaty::fen::{Epd, Fen};
use shakmaty::uci::Uci;
use shakmaty::{CastlingMode, Chess, Color, EnPassantMode, Outcome, ParseOutcomeError, Position};

use crate::hash::zobrist_hash;
use crate::pgnfilt::{game_passes_filter, Field, FilterComponent};
use crate::polyglot::from_uci;
use crate::system::{DISPLAY_PROGRESS, IS_TTY};
use crate::{
    finalize_progress_bar_if_tty, inc_progress_bar_if_tty, print_progress_bar_info_if_tty,
};

#[derive(Copy, Clone, Default, Debug, Eq, PartialEq)]
pub struct GameEntry {
    pub mov: u16,
    pub ngames: u64,
    pub nwon: u64,
    pub nlost: u64,
}

pub struct GameBase {
    pub path: Box<Path>,
    pub book: Arc<rocksdb::DBWithThreadMode<rocksdb::MultiThreaded>>,
}

impl Drop for GameBase {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&*self.path) {
            eprintln!("Error removing the database directory: {}", e);
        }
    }
}

impl GameEntry {
    pub const SERIALIZED_SIZE: usize = mem::size_of::<u16>() + 3 * mem::size_of::<u64>();

    pub fn weight(self) -> u64 {
        let draws: u64 = self
            .ngames
            .saturating_sub(self.nwon.saturating_add(self.nlost));
        2u64.saturating_mul(self.nwon).saturating_add(draws)
    }

    pub fn serialize<W: Write>(&self, writer: &mut W) -> std::io::Result<()> {
        writer.write_all(&self.mov.to_le_bytes())?;
        writer.write_all(&self.ngames.to_le_bytes())?;
        writer.write_all(&self.nwon.to_le_bytes())?;
        writer.write_all(&self.nlost.to_le_bytes())?;
        Ok(())
    }

    pub fn deserialize<R: Read>(reader: &mut R) -> std::io::Result<Self> {
        let mut mov_bytes = [0; mem::size_of::<u16>()];
        let mut ngames_bytes = [0; mem::size_of::<u64>()];
        let mut nwon_bytes = [0; mem::size_of::<u64>()];
        let mut nlost_bytes = [0; mem::size_of::<u64>()];

        reader.read_exact(&mut mov_bytes)?;
        reader.read_exact(&mut ngames_bytes)?;
        reader.read_exact(&mut nwon_bytes)?;
        reader.read_exact(&mut nlost_bytes)?;

        Ok(Self {
            mov: u16::from_le_bytes(mov_bytes),
            ngames: u64::from_le_bytes(ngames_bytes),
            nwon: u64::from_le_bytes(nwon_bytes),
            nlost: u64::from_le_bytes(nlost_bytes),
        })
    }
}

// Keep this struct small & packed, we send it between threads.
pub struct GameData {
    result: Outcome,
    position: Chess,
    sans: Vec<San>,
}

pub struct Game {
    data: GameData,
    valid: bool,
    headers: HashMap<Field, String>,
}

// Number of candidates moves on average.
// Used by the vectors in merge operators.
pub const MERGE_INLINE_CAPACITY: usize = 16;

fn game_entry_merge(
    _key: &[u8],
    existing_val: Option<&[u8]>,
    operands: &rocksdb::MergeOperands,
) -> Option<Vec<u8>> {
    let mut merged_entries: smallvec::SmallVec<[GameEntry; MERGE_INLINE_CAPACITY]> =
        smallvec::smallvec![];

    if let Some(existing_entry_bytes) = existing_val {
        let existing_entry = GameEntry::deserialize(&mut Cursor::new(existing_entry_bytes)).ok()?;
        merged_entries.push(existing_entry);
    }

    for operand in operands {
        let new_entry = GameEntry::deserialize(&mut Cursor::new(operand)).ok()?;

        // If the value is found then Result::Ok is returned, containing the index of the
        // matching element. If there are multiple matches, then any one of the matches
        // could be returned. The index is chosen deterministically, but is subject to
        // change in future versions of Rust. If the value is not found then Result::Err is
        // returned, containing the index where a matching element could be inserted while
        // maintaining sorted order.
        match merged_entries.binary_search_by(|probe| probe.mov.cmp(&new_entry.mov)) {
            Ok(index) => {
                merged_entries[index].ngames += new_entry.ngames;
                merged_entries[index].nwon += new_entry.nwon;
                merged_entries[index].nlost += new_entry.nlost;
            }
            Err(index) => {
                merged_entries.insert(index, new_entry);
            }
        }
    }

    let mut merged_entry_bytes = Vec::with_capacity(merged_entries.len());
    for entry in &merged_entries {
        entry.serialize(&mut merged_entry_bytes).unwrap();
    }
    Some(merged_entry_bytes)
}

fn game_entry_partial_merge(
    _key: &[u8],
    left: Option<&[u8]>,
    right: &rocksdb::MergeOperands,
) -> Option<Vec<u8>> {
    let mut merged_entries = Vec::with_capacity(MERGE_INLINE_CAPACITY);

    if let Some(left_entry_bytes) = left {
        let left_entry = GameEntry::deserialize(&mut Cursor::new(left_entry_bytes)).ok()?;
        merged_entries.push(left_entry);
    }

    for operand in right {
        let right_entry = GameEntry::deserialize(&mut Cursor::new(operand)).ok()?;

        // See note in game_entry_merge about binary_search_by()
        match merged_entries.binary_search_by(|probe| probe.mov.cmp(&right_entry.mov)) {
            Ok(index) => {
                merged_entries[index].ngames += right_entry.ngames;
                merged_entries[index].nwon += right_entry.nwon;
                merged_entries[index].nlost += right_entry.nlost;
            }
            Err(index) => {
                merged_entries.insert(index, right_entry);
            }
        }
    }

    let mut merged_entry_bytes = Vec::with_capacity(merged_entries.len());
    for entry in &merged_entries {
        entry.serialize(&mut merged_entry_bytes).unwrap();
    }
    Some(merged_entry_bytes)
}

pub fn deserialize_game_entries(
    data: &[u8],
) -> smallvec::SmallVec<[GameEntry; MERGE_INLINE_CAPACITY]> {
    let mut cursor = Cursor::new(data);
    let mut game_entries = smallvec::smallvec![];

    while let Ok(entry) = GameEntry::deserialize(&mut cursor) {
        game_entries.push(entry);
    }

    game_entries
}

pub struct OpeningBookMaker {
    verbose: u8,
    games: usize,
    nfilt: usize,
    game: Game,
    max_ply: u64,
    parsed_filter_expr: Option<Vec<FilterComponent>>,
}

impl OpeningBookMaker {
    fn new(
        verbose: u8,
        max_ply: u64,
        parsed_filter_expr: Option<Vec<FilterComponent>>,
    ) -> OpeningBookMaker {
        OpeningBookMaker {
            verbose,
            games: 0,
            nfilt: 0,
            game: Game {
                data: GameData {
                    result: Outcome::Draw,
                    position: Chess::default(),
                    sans: Vec::new(),
                },
                valid: true,
                headers: HashMap::with_capacity(18),
            },
            max_ply,
            parsed_filter_expr,
        }
    }
}

impl Visitor for OpeningBookMaker {
    type Result = Game;

    fn begin_game(&mut self) {
        self.games += 1;
    }

    fn header(&mut self, key: &[u8], value: RawHeader<'_>) {
        // Collect headers in a HashMap for filtering in end_headers.
        if self.parsed_filter_expr.is_some() {
            if let Some(field) = Field::from_utf8(key) {
                self.game
                    .headers
                    .insert(field, value.decode_utf8_lossy().to_string());
            }
        }

        // Support games from a non-standard starting position.
        if key == b"FEN" {
            let fen = match Fen::from_ascii(value.as_bytes()) {
                Ok(fen) => fen,
                Err(err) => {
                    let msg = format!(
                        "invalid FEN header in game {}: {} ({:?})",
                        self.games, err, value
                    );
                    if *IS_TTY {
                        print_progress_bar_info_if_tty!(
                            "Skipping",
                            &msg,
                            progress_bar::Color::Red,
                            progress_bar::Style::Bold
                        );
                    } else {
                        eprintln!("{}", msg);
                    }
                    self.game.valid = false;
                    return;
                }
            };

            self.game.data.position = match fen.into_position(CastlingMode::Chess960) {
                Ok(pos) => pos,
                Err(err) => {
                    let msg = format!(
                        "illegal FEN header in game {}: {} ({:?})",
                        self.games, err, value
                    );
                    if *IS_TTY {
                        print_progress_bar_info_if_tty!(
                            "Skipping",
                            &msg,
                            progress_bar::Color::Red,
                            progress_bar::Style::Bold
                        );
                    } else {
                        eprintln!("{}", msg);
                    }
                    self.game.valid = false;
                    return;
                }
            };
        } else if key == b"Result" {
            let value = value.as_bytes();
            self.game.data.result = match Outcome::from_ascii(value) {
                Ok(outcome) => outcome,
                Err(ParseOutcomeError::Unknown) => {
                    self.game.valid = false;
                    return;
                }
                Err(err) => {
                    let msg = format!(
                        "invalid Result header `{:?}' in game {}: {}",
                        value, self.games, err
                    );
                    if *IS_TTY {
                        print_progress_bar_info_if_tty!(
                            "Skipping",
                            &msg,
                            progress_bar::Color::Red,
                            progress_bar::Style::Bold
                        );
                    } else {
                        eprintln!("{}", msg);
                    }
                    self.game.valid = false;
                    return;
                }
            };
        }
    }

    fn end_headers(&mut self) -> Skip {
        if let Some(parsed_filter_expr) = &self.parsed_filter_expr {
            if !game_passes_filter(parsed_filter_expr, &self.game.headers, self.verbose) {
                self.game.valid = false; // skip game.
                self.nfilt += 1;
            } else if self.verbose > 0 {
                let msg = format!("matching header filter for game {}", self.games);
                if *IS_TTY {
                    print_progress_bar_info_if_tty!(
                        "Success",
                        &msg,
                        progress_bar::Color::Green,
                        progress_bar::Style::Bold
                    );
                } else {
                    eprintln!("{}", msg);
                }
            }
        }
        Skip(!self.game.valid)
    }

    fn begin_variation(&mut self) -> Skip {
        Skip(true) // stay in the mainline
    }

    fn san(&mut self, san_plus: SanPlus) {
        if self.game.valid && self.max_ply as usize > self.game.data.sans.len() {
            self.game.data.sans.push(san_plus.san);
        }
    }

    fn end_game(&mut self) -> Self::Result {
        // Let's spare some capacity as we'll send this to another thread.
        self.game.data.sans.shrink_to_fit();

        mem::replace(
            &mut self.game,
            Game {
                data: GameData {
                    sans: Vec::with_capacity(self.max_ply as usize),
                    position: Chess::default(),
                    result: Outcome::Draw,
                },
                valid: true,
                headers: HashMap::with_capacity(18),
            },
        )
    }
}

/// Create an opening book from a set of PGN files.
///
/// # Arguments
/// * pgn_files: A list of PGN file paths.
/// * db_path: Path to the output PolyGlot opening book.
/// * verbose: Level of verbosity
/// * max_ply: Maximum number of plies to include in the opening book.
/// * filter_side: Given a colour, only includes only moves with that colour to move.
/// * threads: Number of threads to use for parallel processing.
/// * batch_size: Write batch size in number of games.
/// * compression_which: Compression type to use for the rocksdb database.
/// * compression_level: The compression level to use for the rocksdb database.
/// * max_open_files: Maximum number of open files for the rocksdb database.
/// * parsed_filter_expr: Optional filter expression to filter headers.
///
/// # Returns
/// A Result containing a GameBase representing the opening book, or an error if there was a
/// problem creating the book.
#[allow(clippy::too_many_arguments)]
pub fn create_opening_book(
    pgn_files: &[String],
    db_path: &Path,
    verbose: u8,
    max_ply: u64,
    filter_side: Option<Color>,
    threads: usize,
    batch_size: usize,
    compression_which: rocksdb::DBCompressionType,
    compression_level: i32,
    max_open_files: i32,
    parsed_filter_expr: Option<Vec<FilterComponent>>,
) -> Result<GameBase, Box<dyn std::error::Error>> {
    let mut db_options = rocksdb::Options::default();
    db_options.create_if_missing(true);
    db_options.set_error_if_exists(true);

    db_options.increase_parallelism(threads as i32);
    db_options.set_max_background_jobs((threads as i32 + 1) / 2);

    // Memtable, 64MB * threads
    db_options.set_write_buffer_size(0x4000000 * threads);

    // Prevents too many open files
    db_options.set_max_open_files(max_open_files.saturating_mul(threads as i32));

    // Prepare for bulk load.
    // 1. set max background jobs to at least 4
    // 2. disables autocompaction, should issue a manual compaction afterwards.
    // 3. Set memtable to Vector (does not support concurrent writes).
    db_options.prepare_for_bulk_load();

    db_options.set_memtable_factory(rocksdb::MemtableFactory::Vector);
    db_options.set_allow_concurrent_memtable_write(false);

    // Compression
    db_options.set_compression_type(compression_which);
    db_options.set_compression_per_level(&[
        compression_which,
        compression_which,
        compression_which,
        compression_which,
        compression_which,
    ]);
    db_options.set_compression_options(-14, compression_level, 0, 0);
    db_options.set_bottommost_compression_options(-14, compression_level, 0, 0, true);

    // Merge operators
    db_options.set_merge_operator(
        "game_entry_merge",
        game_entry_merge,
        game_entry_partial_merge,
    );

    /*
    if verbose > 1 {
        db_options.set_log_level(rocksdb::LogLevel::Debug);
    } else if verbose > 0 {
        db_options.set_log_level(rocksdb::LogLevel::Info);
    }
    */

    let opening_book = rocksdb::DB::open(&db_options, db_path)?;
    opening_book.create_cf("opening_book", &db_options)?;

    let opening_book = Arc::new(opening_book);
    let opening_base = GameBase {
        path: db_path.into(),
        book: opening_book.clone(),
    };

    /* Handle interruptions */
    let interrupted = Arc::new(AtomicBool::new(false));

    let interrupted_clone = interrupted.clone();
    ctrlc::set_handler(move || {
        interrupted_clone.store(true, Ordering::SeqCst);
    })?;

    // Distrubute the thread count between book and parser threads, such that
    // Parsers get 1/4 of thread count, and
    // Writers get 3/4 of thread count.
    // Writers must have more threads or they can't keep up with pgn parsing,
    // and the memory usage of the program grows indefinitely.
    let mut thread_count_ppgn = (threads + 3) / 4; // Add 3 to the numerator to ensure rounding up
    let mut thread_count_book = threads.saturating_sub(thread_count_ppgn);
    if thread_count_ppgn == 0 || thread_count_book == 0 {
        thread_count_ppgn = 1;
        thread_count_book = 1;
    };

    let mut games = 0; // Total number of games.
    let mut nfilt = 0; // Total number of games filtered out.
    let (send, recv) =
        crossbeam::channel::bounded::<GameData>(batch_size.saturating_mul(thread_count_book));

    let mut book_threads = Vec::new();
    for i in 0..thread_count_book {
        let recv = recv.clone();
        let opening_book = opening_book.clone();
        let interrupted_clone = interrupted.clone();
        let book_thread = std::thread::Builder::new()
            .name(format!("jja-book-{}", i))
            .spawn(move || {
                let mut batch = rocksdb::WriteBatch::default();
                let mut batch_counter = 0;
                let opening_book_cf = opening_book.cf_handle("opening_book").unwrap();

                for game_data in recv {
                    if interrupted_clone.load(Ordering::SeqCst) {
                        break;
                    }

                    let mut pos = game_data.position;
                    let mut hash = zobrist_hash(&pos);

                    for san in game_data.sans.into_iter() {
                        let mov = match san.to_move(&pos) {
                            Ok(mov) => mov,
                            Err(err) => {
                                let epd =
                                    format!("{}", Epd::from_position(pos, EnPassantMode::Legal));
                                let msg = format!(
                                    "illegal SAN move `{}' in position `{}': {}",
                                    san, epd, err
                                );
                                if *IS_TTY {
                                    print_progress_bar_info_if_tty!(
                                        "Skipping",
                                        &msg,
                                        progress_bar::Color::Red,
                                        progress_bar::Style::Bold
                                    );
                                } else {
                                    eprintln!("{}", msg);
                                }
                                break;
                            }
                        };
                        let uci = Uci::from_move(&mov, CastlingMode::Standard);
                        let wtm = pos.turn().is_white();
                        let entry_key = hash;

                        pos.play_unchecked(&mov);
                        hash = zobrist_hash(&pos);

                        // Filter based on side to move.
                        if let Some(filter_side) = filter_side {
                            if (wtm && filter_side != Color::White)
                                || (!wtm && filter_side != Color::Black)
                            {
                                continue;
                            }
                        }

                        let new_entry = GameEntry {
                            mov: from_uci(uci),
                            ngames: 1,
                            nwon: if (game_data.result
                                == Outcome::Decisive {
                                    winner: Color::White,
                                }
                                && wtm)
                                || (game_data.result
                                    == Outcome::Decisive {
                                        winner: Color::Black,
                                    }
                                    && !wtm)
                            {
                                1
                            } else {
                                0
                            },
                            nlost: if (game_data.result
                                == Outcome::Decisive {
                                    winner: Color::White,
                                }
                                && !wtm)
                                || (game_data.result
                                    == Outcome::Decisive {
                                        winner: Color::Black,
                                    }
                                    && wtm)
                            {
                                1
                            } else {
                                0
                            },
                        };

                        let key = entry_key.to_le_bytes();
                        let mut new_entry_bytes = Vec::new();
                        new_entry.serialize(&mut new_entry_bytes).unwrap();

                        batch.merge_cf(&opening_book_cf, key, &new_entry_bytes);
                        batch_counter += 1;

                        if batch_counter >= batch_size {
                            opening_book
                                .write(batch)
                                .expect("Failed to write batch merge operation");
                            batch = rocksdb::WriteBatch::default();
                            batch_counter = 0;
                        }
                    }
                }

                if batch_counter > 0 {
                    opening_book
                        .write(batch)
                        .expect("Failed to write batch merge operation");
                }
            })?;
        book_threads.push(book_thread);
    }

    // Create a ThreadPool with the desired number of threads
    let parser_pool = ThreadPoolBuilder::new()
        .num_threads(thread_count_ppgn)
        .thread_name(|i| format!("jja-parser-{}", i))
        .build()?;

    let interrupted_clone = interrupted.clone();
    let pgn_files_par_iter = parser_pool.install(|| {
        pgn_files
            .par_iter()
            .map(|arg| -> Result<(usize, usize), String> {
                let mut opening_book_maker =
                    OpeningBookMaker::new(verbose, max_ply, parsed_filter_expr.clone());

                print_progress_bar_info_if_tty!(
                    "Opening",
                    &format!("input PGN file `{}'", arg),
                    progress_bar::Color::Yellow,
                    progress_bar::Style::Bold
                );
                let file = match File::open(arg) {
                    Ok(file) => file,
                    Err(err) => {
                        interrupted_clone.store(true, Ordering::SeqCst);
                        return Err(format!("Failed to open PGN file `{}': {}", arg, err));
                    }
                };

                let uncompressed: Box<dyn Read + Send> = if arg.ends_with(".zst") {
                    Box::new(match zstd::Decoder::new(file) {
                        Ok(decoder) => decoder,
                        Err(err) => {
                            interrupted_clone.store(true, Ordering::SeqCst);
                            return Err(format!("Failed to open PGN file `{}': {}", arg, err));
                        }
                    })
                } else if arg.ends_with(".bz2") {
                    Box::new(bzip2::read::MultiBzDecoder::new(file))
                } else if arg.ends_with(".xz") {
                    Box::new(xz2::read::XzDecoder::new(file))
                } else if arg.ends_with(".gz") {
                    Box::new(flate2::read::GzDecoder::new(file))
                } else if arg.ends_with(".lz4") {
                    Box::new(match lz4::Decoder::new(file) {
                        Ok(decoder) => decoder,
                        Err(err) => {
                            interrupted_clone.store(true, Ordering::SeqCst);
                            return Err(format!("Failed to open PGN file `{}': {}", arg, err));
                        }
                    })
                } else {
                    Box::new(file)
                };

                for game in BufferedReader::new(uncompressed).into_iter(&mut opening_book_maker) {
                    if interrupted.load(Ordering::SeqCst) {
                        break;
                    }
                    match game {
                        Ok(game) => {
                            if !game.data.sans.is_empty() {
                                send.send(game.data).unwrap();
                            }
                            inc_progress_bar_if_tty!();
                        }
                        Err(err) => {
                            let msg = format!(
                                "to parse PGN input file `{}' at game {} due to error: {}",
                                arg, opening_book_maker.games, err
                            );
                            if *IS_TTY {
                                print_progress_bar_info_if_tty!(
                                    "Stopping",
                                    &msg,
                                    progress_bar::Color::Red,
                                    progress_bar::Style::Bold
                                );
                            } else {
                                eprintln!("{}", msg);
                            }
                            break;
                        }
                    };
                }
                Ok((opening_book_maker.games, opening_book_maker.nfilt))
            })
            .collect::<Result<Vec<(usize, usize)>, String>>()
    });

    // Update the total games and nfilt counters
    match pgn_files_par_iter {
        Ok(results) => {
            for (local_games, local_nfilt) in results {
                games += local_games;
                nfilt += local_nfilt;
            }
        }
        Err(err) => {
            print_progress_bar_info_if_tty!(
                "Failed",
                &format!("to parse PGN: {}", err),
                progress_bar::Color::Red,
                progress_bar::Style::Bold
            );
            /* interrupted is already true here, nothing else to do. */
        }
    }

    drop(send); // Close the sender so receivers can exit gracefully.
    for book_thread in book_threads {
        book_thread.join().unwrap();
    }

    if interrupted.load(Ordering::SeqCst) {
        print_progress_bar_info_if_tty!(
            "Failed",
            "to read all games, process interrupted.",
            progress_bar::Color::Red,
            progress_bar::Style::Bold
        );
        print_progress_bar_info_if_tty!(
            "Cleaning",
            "up the temporary database, this may take a while.",
            progress_bar::Color::Red,
            progress_bar::Style::Bold
        );
        finalize_progress_bar_if_tty!();
        return Err(Box::new(io::Error::new(
            io::ErrorKind::Interrupted,
            "operation was interrupted",
        )));
    }

    print_progress_bar_info_if_tty!(
        "Success",
        &format!(
            "reading {} games, with {} filtered out, in {} input PGN files.",
            games,
            nfilt,
            pgn_files.len(),
        ),
        progress_bar::Color::Green,
        progress_bar::Style::Bold
    );

    print_progress_bar_info_if_tty!(
        "Compacting",
        "the temporary rocksdb database. This may take a while.",
        progress_bar::Color::Green,
        progress_bar::Style::Bold
    );

    // Note about prepare_for_bulk_load();
    // It's recommended to manually call CompactRange(NULL, NULL) before reading from the database,
    // because otherwise the read can be very slow.
    opening_book.compact_range(None::<&[u8]>, None::<&[u8]>);

    Ok(opening_base)
}

#[cfg(test)]
mod tests {
    use quick_csv::Csv;

    use shakmaty::uci::Uci;
    use shakmaty::Square;

    fn get_jja() -> std::process::Command {
        test_bin::get_test_bin("jja")
    }

    #[test]
    fn pgn_make_test_001() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let temp = tempfile::tempdir().expect("tempdir");

        let src = root.join("samples").join("sample-1.pgn");
        let dst = temp.path().join("book-1.bin");

        let src = src.to_str().expect("src");
        let dst = dst.to_str().expect("dst");

        let r = get_jja()
            .args(["make", src, "--min-games=1", "-o", dst])
            .status()
            .expect("execute jja-make");
        assert!(r.success());

        let o = get_jja()
            .args(["find", dst])
            .output()
            .expect("execute jja-find");
        assert!(o.status.success());

        let reader = Csv::from_reader(o.stdout.as_slice())
            .delimiter(b',')
            .has_header(true);

        for record_result in reader {
            let record = record_result.expect("csv record");
            let mut columns = record.columns().expect("cannot convert csv record to utf8");

            let uci =
                Uci::from_ascii(columns.nth(1).expect("uci column").as_bytes()).expect("uci move");
            let weight = str::parse::<u16>(columns.next().expect("weight column")).expect("weight");

            assert_eq!(
                uci,
                Uci::Normal {
                    from: Square::E2,
                    to: Square::E4,
                    promotion: None
                }
            );
            assert_eq!(weight, 65520);

            break;
        }
    }
}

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
    io::{self, BufRead, BufReader, Cursor, Read, Write},
    mem,
    path::Path,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex,
    },
};

use pgn_reader::{BufferedReader, RawHeader, San, SanPlus, Skip, Visitor};

use shakmaty::fen::{Epd, Fen};
use shakmaty::uci::Uci;
use shakmaty::{CastlingMode, Chess, Color, EnPassantMode, Position};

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

pub struct Game {
    result: i8,
    valid: bool,
    sans: Vec<San>,
    position: Chess,
    headers: HashMap<Field, String>,
}

fn game_entry_merge(
    _key: &[u8],
    existing_val: Option<&[u8]>,
    operands: &rocksdb::MergeOperands,
) -> Option<Vec<u8>> {
    let mut merged_entries = Vec::new();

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

    let mut merged_entry_bytes = Vec::new();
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
    let mut merged_entries = Vec::new();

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

    let mut merged_entry_bytes = Vec::new();
    for entry in &merged_entries {
        entry.serialize(&mut merged_entry_bytes).unwrap();
    }
    Some(merged_entry_bytes)
}

pub fn deserialize_game_entries(data: &[u8]) -> Vec<GameEntry> {
    let mut cursor = Cursor::new(data);
    let mut game_entries: Vec<GameEntry> =
        Vec::with_capacity(data.len() / GameEntry::SERIALIZED_SIZE);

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
                result: 0,
                valid: true,
                sans: Vec::new(),
                headers: HashMap::with_capacity(18),
                position: Chess::default(),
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

            self.game.position = match fen.into_position(CastlingMode::Chess960) {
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
            let result_str = match std::str::from_utf8(value.as_bytes()) {
                Ok(s) => s,
                Err(_) => {
                    let msg = format!("invalid Result header in game {}: {:?}", self.games, value);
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

            let result_str = result_str.trim();
            self.game.result = if result_str.starts_with("1-") {
                1
            } else if result_str.starts_with('0') {
                -1
            } else if result_str.starts_with("1/") {
                0
            } else if result_str.starts_with('*') || result_str.starts_with('?') {
                self.game.valid = false;
                return;
            } else {
                eprintln!("invalid Result header in game {}: {:?}", self.games, value);
                self.game.valid = false;
                return;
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
        if self.game.valid && self.max_ply as usize > self.game.sans.len() {
            self.game.sans.push(san_plus.san);
        }
    }

    fn end_game(&mut self) -> Self::Result {
        mem::replace(
            &mut self.game,
            Game {
                result: 0,
                valid: true,
                sans: Vec::with_capacity(self.max_ply as usize),
                headers: HashMap::with_capacity(18),
                position: Chess::default(),
            },
        )
    }
}

/// Create an opening book from a set of PGN files.
///
/// # Arguments
/// * pgn_files: A list of PGN file paths.
/// * max_ply: Maximum number of plies to include in the opening book.
/// * filter_side: Given a colour, only includes only moves with that colour to move.
/// * threads: Number of threads to use for parallel processing.
/// * compression_which: Compression type to use for the rocksdb database.
/// * compression_level: The compression level to use for the rocksdb database.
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
    compression_which: rocksdb::DBCompressionType,
    compression_level: i32,
    max_open_files: i32,
    parsed_filter_expr: Option<Vec<FilterComponent>>,
) -> Result<GameBase, Box<dyn std::error::Error>> {
    let mut db_options = rocksdb::Options::default();
    db_options.create_if_missing(true);
    db_options.set_error_if_exists(true);
    db_options.create_missing_column_families(true);
    db_options.increase_parallelism(threads as i32);
    db_options.set_max_background_jobs((threads as i32 + 1) / 2);
    db_options.set_max_open_files(if max_open_files < 0 {
        max_open_files
    } else {
        max_open_files.saturating_mul(threads as i32)
    });
    db_options.prepare_for_bulk_load();
    db_options.set_compression_type(compression_which);
    db_options.set_compression_options(-14, compression_level, 0, 32 * 1024);
    db_options.set_zstd_max_train_bytes(128 * 32 * 1024);
    let opening_book = rocksdb::DB::open(&db_options, db_path)?;
    {
        let mut db_options = rocksdb::Options::default();
        db_options.set_merge_operator(
            "game_entry_merge",
            game_entry_merge,
            game_entry_partial_merge,
        );
        opening_book.create_cf("opening_book", &db_options)?;
    }
    let opening_book = Arc::new(opening_book);
    let opening_base = GameBase {
        path: db_path.into(),
        book: opening_book,
    };

    // Create an Arc<AtomicBool> to share between the main thread and the Ctrl+C handler
    let interrupted = Arc::new(AtomicBool::new(false));
    let interrupted_clone = interrupted.clone();

    // Set the Ctrl+C handler
    ctrlc::set_handler(move || {
        interrupted_clone.store(true, Ordering::SeqCst);
    })?;

    let games = Arc::new(AtomicUsize::new(0));
    let nfilt = Arc::new(AtomicUsize::new(0));
    for arg in pgn_files {
        let file = File::open(arg)?;
        print_progress_bar_info_if_tty!(
            "Opening",
            &format!("input PGN file `{}'", arg),
            progress_bar::Color::Yellow,
            progress_bar::Style::Bold
        );

        let uncompressed: Arc<Mutex<dyn Read + Send>> = if arg.ends_with(".zst") {
            Arc::new(Mutex::new(zstd::Decoder::new(file)?))
        } else if arg.ends_with(".bz2") {
            Arc::new(Mutex::new(bzip2::read::MultiBzDecoder::new(file)))
        } else if arg.ends_with(".xz") {
            Arc::new(Mutex::new(xz2::read::XzDecoder::new(file)))
        } else if arg.ends_with(".gz") {
            Arc::new(Mutex::new(flate2::read::GzDecoder::new(file)))
        } else if arg.ends_with(".lz4") {
            Arc::new(Mutex::new(lz4::Decoder::new(file)?))
        } else {
            Arc::new(Mutex::new(file))
        };

        // Create a channel for sending single PGNs
        let (pgn_sender, pgn_receiver) = crossbeam::channel::bounded(1024 * threads);
        let pgn_receiver = Arc::new(Mutex::new(pgn_receiver));

        // Create a channel to update the progressbar
        let (progress_sender, progress_receiver) = crossbeam::channel::unbounded();

        // Spawn reporting thread to update the progress bar
        let interrupted_clone = interrupted.clone();
        let progress_receiver_clone = progress_receiver.clone();
        let report_thread = std::thread::Builder::new()
            .name("jja-report".to_string())
            .spawn(move || {
                while progress_receiver_clone.recv().is_ok() {
                    inc_progress_bar_if_tty!();
                    if interrupted_clone.load(Ordering::SeqCst) {
                        break;
                    }
                }
            })?;

        // Spawn a thread for reading uncompressed data and extracting single PGNs
        let uncompressed_clone = Arc::clone(&uncompressed);
        let pgn_sender_clone = pgn_sender.clone();
        let interrupted_clone = interrupted.clone();
        let read_pgn_thread = std::thread::Builder::new()
            .name("jja-reader".to_string())
            .spawn(move || {
                read_and_send_pgns(uncompressed_clone, pgn_sender_clone, interrupted_clone);
            })?;

        // Spawn parser threads
        let mut parser_threads = Vec::new();
        for _ in 0..threads {
            let pgn_receiver = Arc::clone(&pgn_receiver);
            let opening_book = opening_base.book.clone();
            let mut opening_book_maker =
                OpeningBookMaker::new(verbose, max_ply, parsed_filter_expr.clone());
            let pgn_file_name = arg.clone();
            let games_clone = Arc::clone(&games);
            let nfilt_clone = Arc::clone(&nfilt);
            let interrupted = interrupted.clone();
            let progress_sender = progress_sender.clone();
            let parser_thread = std::thread::Builder::new()
                .name("jja-parser".to_string())
                .spawn(move || {
                    let opening_book_cf = opening_book.cf_handle("opening_book").unwrap();

                    // Receive single PGNs from the channel, parse them, process the game, and write the batch
                    while let Ok(pgn) = pgn_receiver.lock().unwrap().recv() {
                        // Parse the PGN and process the game as before
                        // Write the batch directly to the database
                        let pgn_bytes = pgn.into_bytes();
                        let mut reader = BufferedReader::new_cursor(&pgn_bytes[..]);

                        match reader.read_game(&mut opening_book_maker) {
                            Ok(None) => continue,
                            Ok(Some(game)) => {
                                // Process game
                                if interrupted.load(Ordering::SeqCst) {
                                    break;
                                }

                                let mut pos = game.position;
                                let mut hash = zobrist_hash(&pos);

                                let mut batch = rocksdb::WriteBatch::default();

                                for san in game.sans.into_iter() {
                                    let mov = match san.to_move(&pos) {
                                        Ok(mov) => mov,
                                        Err(err) => {
                                            let epd = format!(
                                                "{}",
                                                Epd::from_position(pos, EnPassantMode::Legal)
                                            );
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
                                        nwon: if game.result == 1 && wtm
                                            || game.result == -1 && !wtm
                                        {
                                            1
                                        } else {
                                            0
                                        },
                                        nlost: if game.result == 1 && !wtm
                                            || game.result == -1 && wtm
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
                                }
                                opening_book
                                    .write(batch)
                                    .expect("Failed to write batch merge operation");
                            }
                            Err(err) => {
                                let msg = format!(
                                    "to parse PGN input file `{}' at game {} due to error: {}",
                                    pgn_file_name,
                                    games_clone.load(Ordering::SeqCst) + opening_book_maker.games,
                                    err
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
                                continue;
                            }
                        };
                        games_clone.fetch_add(opening_book_maker.games, Ordering::SeqCst);
                        nfilt_clone.fetch_add(opening_book_maker.nfilt, Ordering::SeqCst);
                        opening_book_maker.games = 0;
                        opening_book_maker.nfilt = 0;
                        progress_sender.send(()).unwrap();
                    }
                })?;
            parser_threads.push(parser_thread);
        }

        // Join the report_thread, read_pgn_thread and parser_threads
        read_pgn_thread.join().unwrap();

        drop(pgn_sender);
        for parser_thread in parser_threads {
            parser_thread.join().unwrap();
        }

        drop(progress_sender);
        report_thread.join().unwrap();

        if interrupted.load(Ordering::SeqCst) {
            print_progress_bar_info_if_tty!(
                "Failed",
                "to read all games, process interrupted.",
                progress_bar::Color::Red,
                progress_bar::Style::Bold
            );
            finalize_progress_bar_if_tty!();
            return Err(Box::new(io::Error::new(
                io::ErrorKind::Interrupted,
                "operation was interrupted",
            )));
        }
    }

    print_progress_bar_info_if_tty!(
        "Success",
        &format!(
            "reading {} games, with {} filtered out, in {} input PGN files.",
            games.load(Ordering::SeqCst),
            nfilt.load(Ordering::SeqCst),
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
    opening_base
        .book
        .compact_range(None::<&[u8]>, None::<&[u8]>);

    Ok(opening_base)
}

fn read_and_send_pgns(
    reader: Arc<Mutex<dyn Read + Send>>,
    pgn_sender: crossbeam::channel::Sender<String>,
    interrupt: Arc<AtomicBool>,
) {
    let mut locked_reader = reader.lock().unwrap();
    let buf_reader = BufReader::new(&mut *locked_reader);

    let mut pgn = String::new();
    for line_result in buf_reader.lines() {
        let line = line_result.unwrap();
        if line.starts_with("[Event") && !pgn.is_empty() {
            // Send the accumulated PGN and start a new one
            pgn_sender.send(pgn).unwrap();
            pgn = String::new();

            if interrupt.load(Ordering::SeqCst) {
                break;
            }
        }
        pgn.push_str(&line);
        pgn.push('\n');
    }

    // Send the last PGN
    if !pgn.is_empty() {
        pgn_sender.send(pgn).unwrap();
    }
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

//
// jja: swiss army knife for chess file formats
// src/main.rs: Main entry point
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::io;
use std::path::Path;

use pgnparse::parser::parse_pgn_to_rust_struct;
use shakmaty::fen::Epd;
use shakmaty::uci::Uci;
use shakmaty::{CastlingMode, Chess};

use clap::{Arg, Command};
use humansize::{format_size, DECIMAL};

use jja::built_info;
use jja::ctgdatabase::CtgDatabase;
use jja::polyglot::to_move;
use jja::polyglotdatabase::PolyGlotDatabase;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    //eprintln!("Jin, Jîyan, Azadî!");

    let matches = Command::new(built_info::PKG_NAME)
        .version(built_info::PKG_VERSION)
        .author(built_info::PKG_AUTHORS)
        .about(built_info::PKG_DESCRIPTION)
        .propagate_version(true)
        .subcommand_required(true)
        .subcommand(
            Command::new("info")
                .about("Show brief information about the given file")
                .arg(
                    Arg::new("input")
                        .required(true)
                        .help("Path to the chess file")
                        .num_args(1..2),
                ),
        )
        .subcommand(
            Command::new("find")
                .about("Query the given file")
                .arg(
                    Arg::new("input")
                        .required(true)
                        .help("Path to the chess file")
                        .num_args(1..2),
                )
                .arg(
                    Arg::new("fen")
                        .short('f')
                        .help("Query the given position in EPD format")
                        .num_args(1..2),
                )
                .arg(
                    Arg::new("pgn")
                        .short('p')
                        .help("Query the leaf node of the given PGN line")
                        .num_args(1..2),
                ),
        )
        .get_matches();

    match matches.subcommand().unwrap() {
        ("info", matches) => {
            let file = matches.get_one::<String>("input").expect("input file");
            let path = Path::new(file);
            command_info(path)?
        }
        ("find", matches) => {
            let file = matches.get_one::<String>("input").expect("input file");
            let path = Path::new(file);

            let has_fen = matches.contains_id("fen");
            let has_pgn = matches.contains_id("pgn");

            if !has_fen && !has_pgn {
                eprintln!("At least one of --fen or --pgn must be given.");
                std::process::exit(1);
            }

            let epd = if has_fen {
                matches
                    .get_one::<String>("fen")
                    .expect("missing FEN")
                    .split_whitespace()
                    .take(4)
                    .collect::<Vec<&str>>()
                    .join(" ")
            } else {
                /* has_pgn */
                let pgn = matches.get_one::<String>("pgn").expect("missing PGN");
                let pgn = parse_pgn_to_rust_struct(pgn);
                pgn.moves
                    .last()
                    .ok_or(io::Error::from(io::ErrorKind::InvalidInput))?
                    .epd_after
                    .clone()
            };

            command_find(path, &epd)?
        }
        _ => unreachable!("Exhausted list of subcommands and subcommand_required prevents `None`"),
    }

    Ok(())
}

fn command_info(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let stat = fs::metadata(path)?;
    if !stat.is_file() {
        return Err(Box::new(io::Error::from(io::ErrorKind::InvalidInput)));
    }
    let size = stat.len();

    /* No filetype detection, we rely on file extension,
     * we also do not handle invalid UTF-8 in file extensions.
     */
    let ext = path
        .extension()
        .ok_or(Box::new(io::Error::from(io::ErrorKind::InvalidInput)))?
        .to_str()
        .ok_or(Box::new(io::Error::from(io::ErrorKind::InvalidInput)))?;
    let path = path
        .to_str()
        .ok_or(Box::new(io::Error::from(io::ErrorKind::InvalidInput)))?;

    println!("# jja Chess File Information");
    println!("Path: {}", path);
    println!("Size: {} ({} bytes)", format_size(size, DECIMAL), size);
    println!("Type: {}", ext);

    if ext == "bin" {
        polyglot_info(path)?;
    } else if ext == "ctg" {
        ctg_info(path)?
    }

    Ok(())
}

fn ctg_info(filename: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut db = CtgDatabase::open(filename)?;

    println!("## jja CTG File Information");
    println!(
        "Page Bounds (pad/low/high): {}/{}/{}",
        db.page_bounds.pad, db.page_bounds.low, db.page_bounds.high
    );

    db.close()?;

    Ok(())
}

fn polyglot_info(filename: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut db = PolyGlotDatabase::open(filename)?;

    println!("## jja PolyGlot File Information");
    println!("Number of entries: {}", db.num_entries);

    db.close()?;

    Ok(())
}

fn command_find(path: &Path, epd: &str) -> Result<(), Box<dyn std::error::Error>> {
    /* No filetype detection, we rely on file extension,
     * we also do not handle invalid UTF-8 in file extensions.
     */
    let ext = path
        .extension()
        .ok_or(Box::new(io::Error::from(io::ErrorKind::InvalidInput)))?
        .to_str()
        .ok_or(Box::new(io::Error::from(io::ErrorKind::InvalidInput)))?;
    let path = path
        .to_str()
        .ok_or(Box::new(io::Error::from(io::ErrorKind::InvalidInput)))?;

    if ext == "bin" {
        polyglot_find(path, epd)?;
    } else if ext == "ctg" {
        ctg_find(path, epd)?;
    }

    Ok(())
}

fn ctg_find(filename: &str, epd: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut db = CtgDatabase::open(filename)?;

    if let Some(moves) = db.lookup_moves(epd)? {
        println!("*,uci,nag,win,draw,loss,perf");
        let mut i = 1;
        for entry in &moves {
            let mut display = format!("{},{},", i, entry.uci);
            if let Some(nags) = &entry.nags {
                display.push_str(nags);
            }
            let perf = if entry.rating2_div == 0 {
                0.0
            } else {
                entry.rating2_sum as f64 / entry.rating2_div as f64
            };
            println!(
                "{},{},{},{},{:.2}",
                display, entry.win, entry.draw, entry.loss, perf
            );
            i += 1;
        }
    }

    db.close()?;

    Ok(())
}

fn polyglot_find(filename: &str, epd: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut db = PolyGlotDatabase::open(filename)?;
    let epd = Epd::from_ascii(epd.as_bytes())?;
    let pos: Chess = epd.into_position(CastlingMode::Standard)?;

    if let Some(entries) = db.lookup_moves(&pos)? {
        println!("*,uci,weight");
        let mut i = 1;
        for entry in &entries {
            if let Some(mv) = to_move(&pos, entry.mv) {
                let uci = Uci::from_standard(&mv);
                let weight = entry.weight;
                println!("{},{},{}", i, uci, weight);
            }
            i += 1;
        }
    }

    Ok(())
}

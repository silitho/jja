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

use clap::{Arg, Command};
use humansize::{format_size, DECIMAL};
use shakmaty::fen::{Epd, Fen};
use shakmaty::{CastlingMode, Chess, EnPassantMode};

use jja::built_info;
use jja::ctgdatabase::CtgDatabase;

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
                    Arg::new("epd")
                        .short('e')
                        .required(true)
                        .help("Query the given position in EPD format")
                        .num_args(1..2),
                ),
        )
        .get_matches();

    match matches.subcommand().unwrap() {
        ("info", matches) => {
            let file = matches.get_one::<String>("input").expect("input file");
            let path = Path::new(file);
            command_info(&path)?
        }
        ("find", matches) => {
            let file = matches.get_one::<String>("input").expect("input file");
            let path = Path::new(file);

            let epd = matches
                .get_one::<String>("epd")
                .expect("EPD")
                .split_whitespace()
                .take(4)
                .collect::<Vec<&str>>()
                .join(" ");

            command_find(&path, &epd)?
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

    if ext == "ctg" {
        ctg_info(&path)?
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

    if ext == "ctg" {
        ctg_find(&path, &epd)?;
    }

    Ok(())
}

fn ctg_find(filename: &str, epd: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut db = CtgDatabase::open(filename)?;

    if let Some(moves) = db.lookup_moves(&epd)? {
        println!("index,uci_move,nags,comments,win,draw,loss,rating_sum,rating_div");
        let mut i = 1;
        for entry in &moves {
            let mut display = format!("{},{},", i, entry.uci);
            if let Some(nags) = &entry.nags {
                display.push_str(&nags);
            }
            display.push_str(",");
            if let Some(comm) = &entry.comm {
                display.push_str(&comm);
            }
            display.push_str(&format!(",{},{},{},{},{}",
                    entry.win, entry.draw, entry.loss,
                    entry.rating_sum, entry.rating_div));
            i += 1;
            println!("{}", display);
        }
    }

    db.close()?;

    Ok(())
}

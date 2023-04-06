//
// jja: swiss army knife for chess file formats
// src/system.rs: External system interface (tty detection, invoke editor, ...)
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

extern crate atty;
extern crate default_editor;

use std::io::{Seek, Write};
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::{io::Read, process::Command};

use atty::Stream;

use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};

use once_cell::sync::Lazy;

use tempfile::NamedTempFile;

use sha2::{Digest, Sha256};

use crate::quote::print_quote;

/* TTY handling */
lazy_static! {
    /// A global boolean variable indicating whether stdout is a TTY.
    /// Initialized lazily with `atty::is(atty::Stream::Stdout)`.
    /// The system call will be executed only once, when `IS_TTY` is accessed for the first time.
    pub static ref IS_TTY: bool = atty::is(Stream::Stdout);
}

/* Progress bar handling */
pub static DISPLAY_PROGRESS: Lazy<AtomicBool> = Lazy::new(|| AtomicBool::new(true));

/* Multithreading */
pub static NPROC: Lazy<AtomicUsize> = Lazy::new(|| AtomicUsize::new(num_cpus::get()));

lazy_static! {
    pub static ref NPROC_STR: String = NPROC.load(std::sync::atomic::Ordering::SeqCst).to_string();
}

/// `edit_tempfile` allows the user to edit a temporary file using their system's default text editor.
///
/// # Arguments
///
/// * `contents: Option<String>` - The initial content of the temporary file. Pass `Some(contents)`
/// to set the initial content, or `None` for an empty file.
///
/// # Returns
///
/// * `Result<String, Box<dyn std::error::Error>>` - Returns a `Result` containing a `String` with
/// the edited content of the temporary file if successful, or an error if there was an issue.
///
/// # Errors
///
/// This function will return an error if there is an issue creating the temporary file, invoking
/// the editor, or reading the edited content.
pub fn edit_tempfile(contents: Option<String>) -> Result<String, Box<dyn std::error::Error>> {
    let editor = default_editor::get()?;

    let mut tmpfile = NamedTempFile::new()?;
    let contents = contents.unwrap();
    tmpfile.write_all(contents.as_bytes())?;

    let mut hasher = Sha256::new();
    hasher.update(contents.as_bytes());
    let hash_orig = hasher.finalize();

    if *IS_TTY {
        Command::new(editor).arg(tmpfile.path()).status()?;
    }

    // Seek to start
    tmpfile.rewind()?;

    // Read
    let mut buf = String::new();
    tmpfile.read_to_string(&mut buf)?;

    let mut hasher = Sha256::new();
    hasher.update(buf.as_bytes());
    let hash_data = hasher.finalize();

    if !*IS_TTY && hash_orig == hash_data {
        print_quote(None);
        std::process::exit(1);
    }

    Ok(buf)
}

#[cfg(unix)]
pub fn get_username() -> Result<String, Box<dyn std::error::Error>> {
    use nix::unistd::{getuid, User};

    let user = User::from_uid(getuid())?;
    let username = match user {
        Some(u) => {
            let gecos_str = u.gecos.to_string_lossy().into_owned();
            let name = gecos_str.split(',').next().unwrap_or("");
            if name.is_empty() {
                u.name
            } else {
                name.to_owned()
            }
        }
        None => return Err("Failed to get user information".into()),
    };

    Ok(username)
}

#[cfg(windows)]
pub fn get_username() -> Result<String, Box<dyn std::error::Error>> {
    use username::get_user_name;
    get_user_name().map_err(|e| e.into())
}

pub fn get_progress_bar(size: u64) -> Result<ProgressBar, Box<dyn std::error::Error>> {
    if !DISPLAY_PROGRESS.load(std::sync::atomic::Ordering::SeqCst) {
        return Ok(ProgressBar::hidden());
    }

    let st = ProgressStyle::default_bar()
        .template(concat!(
            "{msg:<15.bold.magenta}",
            " [{pos:.bold.yellow}/{len:.bold.green}]",
            " {per_sec:.bold.green}",
            " [{wide_bar:.cyan/blue}]",
            " [{elapsed_precise:.yellow}] ETA {eta_precise}"
        ))?
        .progress_chars("=>-");

    let pb = ProgressBar::new(size);
    pb.set_style(st);
    pb.set_draw_target(ProgressDrawTarget::stderr_with_hz(1));

    Ok(pb)
}

pub fn get_progress_spinner() -> Result<ProgressBar, Box<dyn std::error::Error>> {
    if !DISPLAY_PROGRESS.load(std::sync::atomic::Ordering::SeqCst) {
        return Ok(ProgressBar::hidden());
    }

    let st = ProgressStyle::default_spinner()
        .template(concat!(
            "{msg:<15.bold.magenta}",
            " [{pos:.bold.yellow}/?]",
            " {per_sec:.bold.green}",
            " [{elapsed_precise:.yellow}]"
        ))?
        .tick_chars("-\\|/x");

    let pb = ProgressBar::new_spinner();
    pb.set_style(st);
    pb.set_draw_target(ProgressDrawTarget::stderr_with_hz(1));

    Ok(pb)
}

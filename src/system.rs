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

/// The `inc_progress_bar_if_tty` macro increments the progress bar if the `IS_TTY` value is true,
/// meaning the program is running in a TTY (interactive terminal) environment.
///
/// This macro is useful when you want to update the progress bar only when the program is running
/// in a TTY, and avoid doing so in non-interactive environments like output redirection or pipes.
#[macro_export]
macro_rules! inc_progress_bar_if_tty {
    () => {
        if *IS_TTY && DISPLAY_PROGRESS.load(std::sync::atomic::Ordering::SeqCst) {
            progress_bar::inc_progress_bar();
        }
    };
}

/// The `finalize_progress_bar_if_tty` macro increments the progress bar if the `IS_TTY` value is
/// true, meaning the program is running in a TTY (interactive terminal) environment.
///
/// This macro is useful when you want to finalize the progress bar only when the program is running
/// in a TTY, and avoid doing so in non-interactive environments like output redirection or pipes.
#[macro_export]
macro_rules! finalize_progress_bar_if_tty {
    () => {
        if *IS_TTY && DISPLAY_PROGRESS.load(std::sync::atomic::Ordering::SeqCst) {
            progress_bar::finalize_progress_bar();
        }
    };
}

/// Initialize a progress bar if the global `IS_TTY` variable is true.
///
/// # Arguments
///
/// * `$arg` - The maximum value of the progress bar, typically determined by the total number of
/// steps.
///
#[macro_export]
macro_rules! init_progress_bar_if_tty {
    ($arg:expr) => {
        if *IS_TTY && DISPLAY_PROGRESS.load(std::sync::atomic::Ordering::SeqCst) {
            progress_bar::init_progress_bar($arg);
        }
    };
}

/// Set the progress bar action and appearance if the global `IS_TTY` variable is true.
///
/// # Arguments
///
/// * `$arg1` - The title or action being performed.
/// * `$arg2` - The color of the text being printed.
/// * `$arg3` - The text style (e.g., bold, italic).
///
#[macro_export]
macro_rules! print_progress_bar_info_if_tty {
    ($arg1:expr, $arg2:expr, $arg3:expr, $arg4:expr) => {
        if *IS_TTY && DISPLAY_PROGRESS.load(std::sync::atomic::Ordering::SeqCst) {
            progress_bar::print_progress_bar_info($arg1, $arg2, $arg3, $arg4);
        }
    };
}

/// Set the progress bar action and appearance if the global `IS_TTY` variable is true.
///
/// # Arguments
///
/// * `$arg1` - The title or action being performed.
/// * `$arg2` - The color of the text being printed.
/// * `$arg3` - The text style (e.g., bold, italic).
///
#[macro_export]
macro_rules! set_progress_bar_action_if_tty {
    ($arg1:expr, $arg2:expr, $arg3:expr) => {
        if *IS_TTY && DISPLAY_PROGRESS.load(std::sync::atomic::Ordering::SeqCst) {
            progress_bar::set_progress_bar_action($arg1, $arg2, $arg3);
        }
    };
}

/// Set the progress bar's maximum value if the global `IS_TTY` variable is true.
///
/// This macro will update the progress bar's maximum value, given as an argument.
/// If `IS_TTY` is false, the macro will do nothing.
///
/// # Arguments
///
/// * `$max` - A usize representing the maximum value for the progress bar.
///
#[macro_export]
macro_rules! set_progress_bar_max_if_tty {
    ($max:expr) => {
        if *IS_TTY && DISPLAY_PROGRESS.load(std::sync::atomic::Ordering::SeqCst) {
            progress_bar::set_progress_bar_max($max);
        }
    };
}

/// Set the progress bar's progression if the global `IS_TTY` variable is true.
///
/// This macro will update the progress bar to display the current progression value, given as an argument.
/// If `IS_TTY` is false, the macro will do nothing.
///
/// # Arguments
///
/// * `$progression` - A usize representing the current progression value.
///
#[macro_export]
macro_rules! set_progress_bar_progression_if_tty {
    ($progression:expr) => {
        if *IS_TTY && DISPLAY_PROGRESS.load(std::sync::atomic::Ordering::SeqCst) {
            progress_bar::set_progress_bar_progression($progression);
        }
    };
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

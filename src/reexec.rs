//
// jja: swiss army knife for chess file formats
// src/reexec.c: Reexecuting Self for fun and profit
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::env::current_exe;
use std::io::Error;
use std::os::unix::process::CommandExt;
use std::process::Command;

/// Executes the current program with the provided arguments. It replaces the current process with
/// the new instance of the program.
///
/// # Arguments
///
/// * `args`: A slice of string slices, containing the arguments to be passed to the new instance
/// of the program.
///
/// # Returns
///
/// * jja_exec never returns on success
/// * `Error`: If an error occurs during the execution, it returns an `io::Error`.
pub fn jja_exec(args: &[&str]) -> Error {
    let jja = current_exe().expect("jja");
    eprintln!("+ {} {}", jja.display(), args.join(" "));
    Command::new(jja.as_path()).args(args).exec()
}

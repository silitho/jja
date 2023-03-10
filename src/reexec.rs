//
// jja: swiss army knife for chess file formats
// src/reexec.c: Reexecuting Self for fun and profit
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::process::Command;
use std::os::unix::process::CommandExt;
use std::io::Error;
use std::env::current_exe;

pub fn jja_exec(args: &[&str]) -> Error {
    let jja = current_exe().expect("jja");
    Command::new(jja.as_path()).args(args).exec()
}

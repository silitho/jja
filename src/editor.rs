//
// jja: swiss army knife for chess file formats
// src/editor.rs: Text editor interface
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

extern crate default_editor;

use std::io::{Seek, Write};
use std::{io::Read, process::Command};

use tempfile::NamedTempFile;

use sha2::{Digest, Sha256};

use crate::quote::print_quote;

pub fn edit_tempfile(contents: Option<String>) -> Result<String, Box<dyn std::error::Error>> {
    let editor = default_editor::get()?;

    let mut tmpfile = NamedTempFile::new()?;
    let contents = contents.unwrap();
    tmpfile.write_all(contents.as_bytes())?;

    let mut hasher = Sha256::new();
    hasher.update(contents.as_bytes());
    let hash_orig = hasher.finalize();

    Command::new(editor).arg(tmpfile.path()).status()?;

    // Seek to start
    tmpfile.rewind()?;

    // Read
    let mut buf = String::new();
    tmpfile.read_to_string(&mut buf)?;

    let mut hasher = Sha256::new();
    hasher.update(buf.as_bytes());
    let hash_data = hasher.finalize();

    if hash_orig == hash_data {
        print_quote();
        std::process::exit(1);
    }

    Ok(buf)
}

//
// jja: swiss army knife for chess file formats
// src/editor.rs: Text editor interface
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::{Seek, Write};
use std::{io::Read, process::Command};

use tempfile::NamedTempFile;

extern crate default_editor;

pub fn edit_tempfile(contents: Option<String>) -> Result<String, Box<dyn std::error::Error>> {
    let editor = default_editor::get()?;

    let mut tmpfile = NamedTempFile::new()?;
    if let Some(contents) = contents {
        tmpfile.write_all(contents.as_bytes())?;
    }

    Command::new(editor).arg(tmpfile.path()).status()?;

    // Seek to start
    tmpfile.rewind()?;

    // Read
    let mut buf = String::new();
    tmpfile.read_to_string(&mut buf)?;

    Ok(buf)
}

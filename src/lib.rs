//
// jja: swiss army knife for chess file formats
// src/lib.rs: Common utility functions
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

#[macro_use]
extern crate lazy_static;

pub mod chess;
pub mod ctg;
pub mod ctgdatabase;
pub mod eco;
pub mod editor;
pub mod polyglot;
pub mod polyglotdatabase;
pub mod quote;
pub mod reexec;

pub mod built_info {
    // The file has been placed there by the build script.
    include!(concat!(env!("OUT_DIR"), "/built.rs"));
}

//
// jja: swiss army knife for chess file formats
// src/lib.rs: Common utility functions
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

// TODO: RTFM!
// #![deny(missing_docs)]

//! The main module contains various sub-modules related to chess file formats, opening databases,
//! ECO classification, text editing, and other utilities.
//!
//! # Modules
//!
//! * `chess` - Functions and data structures for working with chess positions and moves.
//! * `ctg` - Utilities for working with CTG format.
//! * `ctgdatabase` - An implementation of a CTG opening database.
//! * `eco` - ECO classification module, providing opening names and ECO codes.
//! * `system` - Functions for working with the external system (tty detection, invoke text editor).
//! * `polyglot` - Utilities for working with PolyGlot format.
//! * `polyglotdatabase` - An implementation of a PolyGlot opening database.
//! * `quote` - A module for printing random chess-related quotes.
//! * `reexec` - A module for re-executing the current program.

#[macro_use]
extern crate lazy_static;

// I18n
// When the "i18n" feature is enabled, use the tr macro from the tr crate
#[cfg(feature = "i18n")]
pub use tr::tr;

// When the "i18n" feature is disabled, define the tr macro to perform formatting without translation
#[cfg(not(feature = "i18n"))]
#[macro_export]
macro_rules! tr {
    ($s:expr) => {
        $s.to_string()
    };
    ($s:expr, $($arg:expr),*) => {
        format!($s, $($arg),*)
    };
}

/// Arena book constants and utilities
pub mod abk;
/// Interface to Arena book files (aka `abk')
pub mod abkbook;
/// Chess logic
pub mod chess;
/// CTG constants and utilities
pub mod ctg;
/// CTG book file interface
pub mod ctgbook;
/// ECO classification
pub mod eco;
/// Utilities for Zobrist Hashing
pub mod hash;
/// PolyGlot Book Merging
pub mod merge;
/// Chessmaster book constants and utilities
pub mod obk;
/// Interface to Chessmaster book files (aka `obk')
pub mod obkbook;
/// Portable Game Notation utilities
pub mod pgn;
/// Portable Game Notation parsing and import
pub mod pgnbook;
/// Portable Game Notation header filtering
pub mod pgnfilt;
/// PolyGlot constants and utilities
pub mod polyglot;
/// PolyGlot book file interface
pub mod polyglotbook;
/// Chess Quotes
pub mod quote;
/// Random playouts using books
pub mod random;
/// Reexecuting Self for fun and profit
pub mod reexec;
/// External system interface (tty detection, invoke editor, ...)
pub mod system;

pub mod built_info {
    // The file has been placed there by the build script.
    include!(concat!(env!("OUT_DIR"), "/built.rs"));
}

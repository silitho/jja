//
// jja: swiss army knife for chess file formats
// src/uci/error.rs: UCI engine interface errors
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon uci crate which is:
//     Copyright (c) 2017 Ankit Goel
//
// SPDX-License-Identifier: MIT

use std::convert::From;
use std::fmt;
use std::io;

/// The error type for any errors encountered with the engine.
#[derive(Debug)]
pub enum EngineError {
    /// Wrapper around any io errors encountered while trying to communicate with the engine.
    Io(io::Error),

    /// Engine doesn't recognize the specified option.
    UnknownOption(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            EngineError::Io(ref err) => write!(f, "IO error: {}", err),
            EngineError::UnknownOption(ref option) => {
                write!(f, "No such option: '{}'", option.as_str())
            }
        }
    }
}

impl std::error::Error for EngineError {
    #[allow(deprecated)]
    fn description(&self) -> &str {
        match *self {
            EngineError::Io(ref err) => err.description(),
            EngineError::UnknownOption(..) => "Unknown option",
        }
    }

    fn cause(&self) -> Option<&dyn std::error::Error> {
        match *self {
            EngineError::Io(ref err) => Some(err),
            EngineError::UnknownOption(..) => None,
        }
    }
}

impl From<io::Error> for EngineError {
    fn from(err: io::Error) -> EngineError {
        EngineError::Io(err)
    }
}

/// A Result type which uses [`EngineError`] for representing errors.
///
/// [`EngineError`]: enum.EngineError.html
pub type Result<T> = std::result::Result<T, EngineError>;

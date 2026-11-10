//
// jja: swiss army knife for chess file formats
// src/si5file.rs: Interface to Scid version 5 database files
//
// Copyright (c) 2026 Ali Polatel <alip@chesswob.org>
// Based in part upon Scid's src/codec_scid5.h which is:
//     Copyright (C) 2022 Fulvio Benini
//     Licensed under the MIT License.
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{BufReader, BufWriter, Error, ErrorKind, Read, Write},
    path::{Path, PathBuf},
};

use crate::{si5::*, tr};

/// Returns the paths of the index (`.si5`), game (`.sg5`) and name (`.sn5`) files of a Scid
/// database, given the path of any of them or the path without an extension.
pub fn si5_paths<P: AsRef<Path>>(path: P) -> [PathBuf; 3] {
    let path = path.as_ref();
    [
        path.with_extension("si5"),
        path.with_extension("sg5"),
        path.with_extension("sn5"),
    ]
}

/// `Si5File` is a struct that represents a Scid version 5 database open for appending games.
pub struct Si5File {
    /// Number of games in the database.
    pub num_games: u64,
    index: BufWriter<File>,
    games: BufWriter<File>,
    names: BufWriter<File>,
    games_size: u64,
    name_ids: [HashMap<String, u32>; 4],
}

impl Si5File {
    /// Creates a new, empty Scid version 5 database.
    ///
    /// # Arguments
    ///
    /// * `file_name` - The path to the `.si5` file, the `.sg5` and `.sn5` files are created
    /// next to it. None of the files may exist.
    ///
    /// # Returns
    ///
    /// * `Result<Self, Error>` - Returns a `Result` containing a `Si5File` instance if
    /// successful, or an error if there was an issue creating the database.
    pub fn create<P: AsRef<Path>>(file_name: P) -> Result<Self, Error> {
        let paths = si5_paths(file_name);
        for path in &paths {
            if path.exists() {
                return Err(Error::new(
                    ErrorKind::AlreadyExists,
                    tr!("File `{}' already exists.", path.display()),
                ));
            }
        }
        let create = |path: &Path| -> Result<BufWriter<File>, Error> {
            Ok(BufWriter::with_capacity(
                1 << 20,
                OpenOptions::new().write(true).create_new(true).open(path)?,
            ))
        };
        let index = create(&paths[0])?;
        let games = create(&paths[1])?;
        let names = create(&paths[2])?;

        Ok(Self {
            num_games: 0,
            index,
            games,
            names,
            games_size: 0,
            name_ids: Default::default(),
        })
    }

    /// Returns the number of unique names of the given type.
    pub fn num_names(&self, kind: NameType) -> usize {
        self.name_ids[kind as usize].len()
    }

    /// Appends an encoded game to the database, see `CodecSCID5::addGame` in Scid.
    pub fn add_game(&mut self, game: EncodedGame) -> Result<(), Si5Error> {
        if self.num_games >= SI5_LIMIT_NUMGAMES {
            return Err(Si5Error::GameLimit);
        }
        let length = game.data.len() as u64;
        if length >= SI5_LIMIT_GAMELEN {
            return Err(Si5Error::GameTooLong);
        }

        // Check all limits before writing anything, so a failed game leaves no trace.
        let kinds = [
            NameType::Player,
            NameType::Player,
            NameType::Event,
            NameType::Site,
            NameType::Round,
        ];
        let mut new_names = [0u64; 4];
        for (kind, name) in kinds.iter().zip(game.names.iter()) {
            if !self.name_ids[*kind as usize].contains_key(name) {
                new_names[*kind as usize] += 1;
            }
        }
        for kind in NameType::ALL {
            if self.name_ids[kind as usize].len() as u64 + new_names[kind as usize] > kind.limit() {
                return Err(Si5Error::NameLimit(kind));
            }
        }

        // Games are stored in blocks, a game must not cross a block boundary.
        let space = SI5_LIMIT_GAMELEN - (self.games_size % SI5_LIMIT_GAMELEN);
        let padding = if space < length { space } else { 0 };
        let offset = self.games_size + padding;
        if offset >= SI5_LIMIT_GAMEOFFSET {
            return Err(Si5Error::OffsetLimit);
        }

        let mut ids = [0u32; 5];
        for (i, (kind, name)) in kinds.iter().zip(game.names.iter()).enumerate() {
            ids[i] = self.add_name(*kind, name)?;
        }

        if padding > 0 {
            self.games.write_all(&vec![0u8; padding as usize])?;
        }
        self.games.write_all(&game.data)?;
        self.games_size = offset + length;

        let mut entry = game.entry;
        entry.white = ids[0];
        entry.black = ids[1];
        entry.event = ids[2];
        entry.site = ids[3];
        entry.round = ids[4];
        entry.offset = offset;
        entry.length = length as u32;
        self.index.write_all(&entry.encode())?;
        self.num_games += 1;

        Ok(())
    }

    /// Returns the ID of a name, adding it to the name file if it is new.
    ///
    /// Names are stored as a varint of `length << 3 | type` followed by the name.
    fn add_name(&mut self, kind: NameType, name: &str) -> Result<u32, Si5Error> {
        let ids = &mut self.name_ids[kind as usize];
        if let Some(&id) = ids.get(name) {
            return Ok(id);
        }
        let id = ids.len() as u32;
        let mut value = ((name.len() as u64) << 3) | kind as u64;
        while value >= 128 {
            self.names.write_all(&[(value as u8) | 128])?;
            value >>= 7;
        }
        self.names.write_all(&[value as u8])?;
        self.names.write_all(name.as_bytes())?;
        ids.insert(name.to_string(), id);
        Ok(id)
    }

    /// Flushes all data to disk and closes the database.
    pub fn finish(mut self) -> Result<(), Error> {
        self.games.flush()?;
        self.names.flush()?;
        self.index.flush()?;
        self.games.get_ref().sync_all()?;
        self.names.get_ref().sync_all()?;
        self.index.get_ref().sync_all()?;
        Ok(())
    }
}

/// Summary information about a Scid version 5 database.
#[derive(Clone, Debug, Default)]
pub struct Si5Info {
    /// Number of games.
    pub num_games: u64,
    /// Size of the game file in bytes.
    pub games_size: u64,
    /// Number of names, indexed by `NameType`.
    pub num_names: [u64; 4],
    /// Database information entries, e.g. `type` and `description`.
    pub info: Vec<String>,
}

impl Si5Info {
    /// Reads summary information about a Scid version 5 database.
    pub fn read<P: AsRef<Path>>(file_name: P) -> Result<Self, Error> {
        let paths = si5_paths(file_name);
        let index_size = fs::metadata(&paths[0])?.len();
        if index_size % SI5_INDEX_ENTRY_SIZE as u64 != 0 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                tr!("Index file `{}' is corrupt.", paths[0].display()),
            ));
        }
        let mut result = Self {
            num_games: index_size / SI5_INDEX_ENTRY_SIZE as u64,
            games_size: fs::metadata(&paths[1])?.len(),
            ..Self::default()
        };

        let corrupt = || {
            Error::new(
                ErrorKind::InvalidData,
                tr!("Name file `{}' is corrupt.", paths[2].display()),
            )
        };
        let mut names = BufReader::new(File::open(&paths[2])?);
        let mut byte = [0u8; 1];
        let mut name = Vec::new();
        loop {
            let mut value = 0u64;
            let mut shift = 0;
            loop {
                if names.read(&mut byte)? == 0 {
                    if shift == 0 {
                        return Ok(result);
                    }
                    return Err(corrupt());
                }
                value |= u64::from(byte[0] & 127) << shift;
                if byte[0] < 128 {
                    break;
                }
                shift += 7;
                if shift >= 64 {
                    return Err(corrupt());
                }
            }
            let kind = (value & 7) as u8;
            let length = value >> 3;
            if length > SI5_LIMIT_GAMEOFFSET {
                return Err(corrupt());
            }
            name.resize(length as usize, 0);
            names.read_exact(&mut name).map_err(|_| corrupt())?;
            match kind {
                0..=3 => result.num_names[usize::from(kind)] += 1,
                SI5_NAME_INFO => result
                    .info
                    .push(String::from_utf8_lossy(&name).into_owned()),
                _ => return Err(corrupt()),
            }
        }
    }
}

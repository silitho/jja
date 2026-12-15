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

use memmap::Mmap;

use crate::{game::Game, si5::*, tr};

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
    ///   next to it. None of the files may exist.
    ///
    /// # Returns
    ///
    /// * `Result<Self, Error>` - Returns a `Result` containing a `Si5File` instance if
    ///   successful, or an error if there was an issue creating the database.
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

/// Maps a file into memory, empty files are mapped as an empty slice.
fn map_file(path: &Path) -> Result<Option<Mmap>, Error> {
    let file = File::open(path)?;
    if file.metadata()?.len() == 0 {
        return Ok(None);
    }
    // SAFETY: The database files are not expected to change while they are read.
    Ok(Some(unsafe { Mmap::map(&file)? }))
}

/// Reads the varint length and type prefix of a name, `None` at the end of the data.
fn read_name_prefix(data: &mut &[u8]) -> Result<Option<(u8, usize)>, ()> {
    let mut value = 0u64;
    let mut shift = 0;
    loop {
        let (&byte, rest) = match data.split_first() {
            Some(split) => split,
            None if shift == 0 => return Ok(None),
            None => return Err(()),
        };
        *data = rest;
        value |= u64::from(byte & 127) << shift;
        if byte < 128 {
            break;
        }
        shift += 7;
        if shift >= 64 {
            return Err(());
        }
    }
    let length = usize::try_from(value >> 3).map_err(|_| ())?;
    Ok(Some(((value & 7) as u8, length)))
}

/// `Si5Reader` is a struct that represents a Scid version 5 database open for reading games.
pub struct Si5Reader {
    /// Number of games in the database.
    pub num_games: u64,
    index: Option<Mmap>,
    games: Option<Mmap>,
    names: [Vec<String>; 4],
}

impl Si5Reader {
    /// Opens a Scid version 5 database for reading.
    ///
    /// # Arguments
    ///
    /// * `file_name` - The path to the `.si5` file, the `.sg5` and `.sn5` files must exist
    ///   next to it.
    pub fn open<P: AsRef<Path>>(file_name: P) -> Result<Self, Error> {
        let paths = si5_paths(file_name);
        let index = map_file(&paths[0])?;
        let index_size = index.as_ref().map_or(0, |index| index.len());
        if index_size % SI5_INDEX_ENTRY_SIZE != 0 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                tr!("Index file `{}' is corrupt.", paths[0].display()),
            ));
        }
        let games = map_file(&paths[1])?;

        let corrupt = || {
            Error::new(
                ErrorKind::InvalidData,
                tr!("Name file `{}' is corrupt.", paths[2].display()),
            )
        };
        let mut names: [Vec<String>; 4] = Default::default();
        let data = fs::read(&paths[2])?;
        let mut data = data.as_slice();
        while let Some((kind, length)) = read_name_prefix(&mut data).map_err(|_| corrupt())? {
            let name = data.get(..length).ok_or_else(corrupt)?;
            data = &data[length..];
            match kind {
                0..=3 => names[usize::from(kind)].push(String::from_utf8_lossy(name).into_owned()),
                SI5_NAME_INFO => {}
                _ => return Err(corrupt()),
            }
        }

        Ok(Self {
            num_games: (index_size / SI5_INDEX_ENTRY_SIZE) as u64,
            index,
            games,
            names,
        })
    }

    /// Returns the index entry of a game, `None` if the game number is out of range.
    pub fn index_entry(&self, number: u64) -> Option<IndexEntry> {
        let index = self.index.as_ref()?;
        let offset = usize::try_from(number)
            .ok()?
            .checked_mul(SI5_INDEX_ENTRY_SIZE)?;
        index
            .get(offset..offset + SI5_INDEX_ENTRY_SIZE)
            .map(IndexEntry::decode)
    }

    /// Reads and decodes a game, see `Game::Decode` in Scid.
    ///
    /// Errors in the game are stored in `Game::errors`, see `decode_game`.
    ///
    /// # Arguments
    ///
    /// * `number` - The game number, starting from zero.
    pub fn read_game(&self, number: u64) -> Result<Game, Si5Error> {
        let entry = self
            .index_entry(number)
            .ok_or(Si5Error::Decoding("bad game number"))?;
        let mut errors = Vec::new();
        let mut name = |kind: NameType, id: u32| -> &str {
            match self.names[kind as usize].get(id as usize) {
                Some(name) => name.as_str(),
                None => {
                    errors.push(Si5Error::Decoding("bad name ID").to_string());
                    ""
                }
            }
        };
        let names = [
            name(NameType::Player, entry.white),
            name(NameType::Player, entry.black),
            name(NameType::Event, entry.event),
            name(NameType::Site, entry.site),
            name(NameType::Round, entry.round),
        ];
        let data = usize::try_from(entry.offset).ok().and_then(|start| {
            let games = self.games.as_ref()?;
            games.get(start..start.checked_add(entry.length as usize)?)
        });
        let mut game = match data {
            Some(data) => decode_game(&entry, names, data),
            None => {
                let mut game = decode_header(&entry, names);
                game.moves_error(Si5Error::Decoding("bad game offset").to_string());
                game
            }
        };
        errors.append(&mut game.errors);
        game.errors = errors;
        Ok(game)
    }
}

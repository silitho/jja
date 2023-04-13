//
// jja: swiss army knife for chess file formats
// src/brainlearn.rs: Brainlearn book constants and utilities
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
// Based in part upon BrainLearn's src/learn.* which is
//     Copyright (C) 2004-2023 The Stockfish developers (see AUTHORS file)
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use crate::tr;

#[derive(Debug, PartialEq, Eq)]
pub enum LearningMode {
    Off,
    Standard,
    SelfLearning,
}

#[derive(Copy, Clone, Debug)]
pub struct LearningMove {
    depth: u16,
    score: i16,
    best_move: u16,
    performance: i32,
}

#[derive(Debug)]
pub struct PersistedLearningMove {
    key: u64,
    learning_move: LearningMove,
}

pub struct LearningData {
    is_paused: bool,
    is_read_only: bool,
    need_persisting: bool,
    learning_mode: LearningMode,
    ht: HashMap<u64, Vec<LearningMove>>,
}

pub fn is_experience(file_size: usize) -> bool {
    file_size % std::mem::size_of::<PersistedLearningMove>() == 0
}

impl LearningData {
    pub fn new() -> Self {
        LearningData {
            is_paused: false,
            is_read_only: false,
            need_persisting: false,
            learning_mode: LearningMode::Off,
            ht: HashMap::new(),
        }
    }

    pub fn pause(&mut self) {
        self.is_paused = true;
    }

    pub fn resume(&mut self) {
        self.is_paused = false;
    }

    pub fn is_paused(&self) -> bool {
        self.is_paused
    }

    pub fn load(&mut self, filename: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let file = match File::open(filename) {
            Ok(file) => file,
            Err(_) => {
                eprintln!("{}", tr!("File not found: {:?}", filename));
                return Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    tr!("File not found"),
                )));
            }
        };

        let mut buf_reader = BufReader::new(file);

        // Get experience file size
        let file_size = buf_reader.seek(SeekFrom::End(0))? as usize;

        // File size should be a multiple of 'PersistedLearningMove'
        if file_size % std::mem::size_of::<PersistedLearningMove>() != 0 {
            eprintln!(
                "{}",
                tr!(
                    "The file {:?} with size {} is not a valid experience file",
                    filename,
                    file_size
                )
            );
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                tr!("Invalid experience file"),
            )));
        }

        // Read the entire file
        buf_reader.seek(SeekFrom::Start(0))?;
        let mut file_data = vec![0u8; file_size];
        buf_reader.read_exact(&mut file_data)?;

        // Loop the moves from this file
        let q_learning = self.learning_mode == LearningMode::SelfLearning;
        let persisted_learning_moves = unsafe {
            std::slice::from_raw_parts(
                file_data.as_ptr() as *const PersistedLearningMove,
                file_size / std::mem::size_of::<PersistedLearningMove>(),
            )
        };

        for plm in persisted_learning_moves {
            self.insert_or_update(plm, q_learning);
        }

        Ok(())
    }

    pub fn insert_or_update(&mut self, plm: &PersistedLearningMove, q_learning: bool) {
        match self.ht.entry(plm.key) {
            Entry::Vacant(entry) => {
                // Insert new key and learningMove
                entry.insert(vec![plm.learning_move]);

                // Flag for persisting
                self.need_persisting = true;
            }
            Entry::Occupied(mut entry) => {
                let range = entry.get_mut();

                // Check if this move already exists for this position
                let mut best_new_move_candidate: Option<&mut LearningMove> = None;
                let pos = range
                    .iter_mut()
                    .position(|lm| lm.best_move == plm.learning_move.best_move);

                match pos {
                    Some(index) => {
                        let existing_move = &mut range[index];

                        if existing_move.depth < plm.learning_move.depth
                            || (existing_move.depth == plm.learning_move.depth
                                && existing_move.score < plm.learning_move.score)
                        {
                            *existing_move = plm.learning_move;

                            // Since an existing move was replaced, check the best move again
                            best_new_move_candidate = Some(existing_move);

                            // Flag for persisting
                            self.need_persisting = true;
                        }
                    }
                    None => {
                        range.push(plm.learning_move);
                        best_new_move_candidate = Some(&mut range[range.len() - 1]);

                        // Flag for persisting
                        self.need_persisting = true;
                    }
                }

                // Do we have a candidate for new best move?
                if let Some(best_new_move_candidate) = best_new_move_candidate {
                    let current_best_move = &mut range[0];
                    let new_best_move: bool;

                    if q_learning {
                        new_best_move = best_new_move_candidate.score > current_best_move.score;
                    } else {
                        new_best_move = current_best_move.depth < best_new_move_candidate.depth
                            || (current_best_move.depth == best_new_move_candidate.depth
                                && current_best_move.score <= best_new_move_candidate.score);
                    }

                    if new_best_move {
                        std::mem::swap(current_best_move, best_new_move_candidate);
                    }
                }
            }
        }
    }
}

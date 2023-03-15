//
// jja: swiss army knife for chess file formats
// src/random.rs: Random playouts using books
//
// Copyright (c) 2023 Ali Polatel <alip@exherbo.org>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use rand::seq::SliceRandom;
use shakmaty::{Chess, Move, Position};

/// Plays a random chess game starting from the given position with the specified initial_move.
///
/// # Arguments
///
/// * position - A mutable reference to a Chess object representing the current position.
/// * initial_move - A reference to a Move object representing the initial move to be played.
///
/// # Returns
///
/// Returns a shakmaty::Outcome indicating the outcome of the random game, such as a win, draw, or loss.
pub fn play_random_game(position: &mut Chess, initial_move: &Move) -> shakmaty::Outcome {
    // Play the initial move.
    position.play_unchecked(initial_move);

    // Play the random game
    let mut rng = rand::thread_rng();
    while !position.is_game_over() {
        let legal_moves: Vec<Move> = position.legal_moves().as_slice().to_vec();

        if legal_moves.is_empty() {
            break;
        }

        let random_move = legal_moves.choose(&mut rng).unwrap();
        position.play_unchecked(random_move);
    }

    position.outcome().expect("game outcome")
}

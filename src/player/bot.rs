use std::{fmt::Display, i32};

use minimax::Minimax;
use rand::seq::{IndexedRandom, index};

use crate::board::GameBoard;

use super::{PlayerBehavior, PlayerType};
mod minimax;

pub struct Bot {
    player_type: PlayerType,
    algorithm: Algorithm,
}
impl Bot {
    pub fn new(player_type: PlayerType, algorithm: Algorithm) -> Self {
        Bot {
            player_type,
            algorithm,
        }
    }
}

impl PlayerBehavior for Bot {
    fn get_move(&self, game_board: &GameBoard) -> Result<usize, crate::Error> {
        let algorithm_builder = AlgorithmMethods::new(game_board);
        match self.algorithm {
            Algorithm::Random => algorithm_builder.random().map_err(|e| e.into()),
            Algorithm::Minimax(depth) => algorithm_builder
                .minimax(self.player_type, depth)
                .map_err(|e| e.into()),
        }
    }
    fn player_type(&self) -> PlayerType {
        self.player_type
    }
}

pub enum Error {
    RandomError,
    NoLegalMovesError,
    InsertMoveError(crate::board::Error),
    MinimaxError(minimax::Error),
}

impl From<minimax::Error> for Error {
    fn from(value: minimax::Error) -> Self {
        Error::MinimaxError(value)
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::RandomError => write!(f, "Random number generator failed to generate number"),
            Error::NoLegalMovesError => write!(f, "No legal moves found in bot"),
            Error::InsertMoveError(e) => write!(f, "Failed to insert move :{}", e),
            Error::MinimaxError(e) => write!(f, "Failed to minimax: {}", e),
        }
    }
}
pub enum Algorithm {
    Random,
    Minimax(i32),
}

struct AlgorithmMethods<'a> {
    game_board: &'a GameBoard,
}
impl<'a> AlgorithmMethods<'a> {
    fn new(game_board: &'a GameBoard) -> Self {
        AlgorithmMethods { game_board }
    }
    fn random(&self) -> Result<usize, Error> {
        let mut rng = rand::rng();
        self.game_board
            .get_legal_moves()
            .ok_or(Error::NoLegalMovesError)?
            .choose(&mut rng)
            .copied()
            .ok_or(Error::RandomError)
    }
    fn minimax(&self, turn: PlayerType, depth: i32) -> Result<usize, Error> {
        let result = Minimax::new(self.game_board, turn, depth).run()?;
        match result {
            Some(col) => Ok(col),
            None => Ok(self.random()?),
        }
    }
}

use std::fmt::Display;

use crate::board::GameBoard;
use crate::player::PlayerType;

pub struct Minimax<'a> {
    game_board: &'a GameBoard,
    turn: PlayerType,
    depth: i32,
}
impl<'a> Minimax<'a> {
    pub fn new(game_board: &'a GameBoard, turn: PlayerType, depth: i32) -> Self {
        Minimax {
            game_board,
            turn,
            depth,
        }
    }
    pub fn run(&self) -> Result<Option<usize>, Error> {
        let mut score = i32::MIN;
        let mut col = None;
        for i in self
            .game_board
            .get_legal_moves()
            .ok_or(Error::NoLegalMovesError(self.depth as usize))?
        {
            let mut new_board = *self.game_board;
            let result = if self.turn == PlayerType::X {
                new_board
                    .insert(i, PlayerType::X)
                    .map_err(Error::InsertMoveError)?;
                Self::minimax(&new_board, self.depth, true, i32::MIN, i32::MAX)?
            } else {
                new_board
                    .insert(i, PlayerType::O)
                    .map_err(Error::InsertMoveError)?;
                Self::minimax(&new_board, self.depth, false, i32::MIN, i32::MAX)?
            };
            if result > score {
                score = result;
                col = Some(i);
            }
        }
        Ok(col)
    }
    fn minimax(
        game_board: &GameBoard,
        depth: i32,
        maximizing: bool,
        mut alpha: i32,
        mut beta: i32,
    ) -> Result<i32, Error> {
        if game_board.is_win(PlayerType::X) {
            return Ok(10000 + depth);
        } else if game_board.is_win(PlayerType::O) {
            return Ok(-10000 - depth);
        } else if game_board.get_legal_moves().is_none() || depth == 0 {
            return Ok(Self::evaluate_board(game_board, &depth, maximizing));
        };

        if maximizing {
            let mut max = i32::MIN;
            for i in game_board
                .get_legal_moves()
                .ok_or(Error::NoLegalMovesError(depth as usize))?
            {
                let mut new_board = *game_board;
                new_board
                    .insert(i, PlayerType::X)
                    .map_err(Error::InsertMoveError)?;
                let eval = Self::minimax(&new_board, depth - 1, false, alpha, beta)?;
                max = max.max(eval);
                alpha = alpha.max(eval);
                if beta <= alpha {
                    break;
                }
            }
            Ok(max)
        } else {
            let mut min = i32::MAX;
            for i in game_board
                .get_legal_moves()
                .ok_or(Error::NoLegalMovesError(depth as usize))?
            {
                let mut new_board = *game_board;
                new_board
                    .insert(i, PlayerType::O)
                    .map_err(Error::InsertMoveError)?;
                let eval = Self::minimax(&new_board, depth - 1, true, alpha, beta)?;
                min = min.min(eval);
                beta = beta.min(eval);
                if beta <= alpha {
                    break;
                }
            }
            Ok(min)
        }
    }
    fn evaluate_board(game_board: &GameBoard, depth: &i32, maximizing: bool) -> i32 {
        let player_type = match maximizing {
            true => PlayerType::X,
            false => PlayerType::O,
        };

        let player_board = game_board.get_board(player_type).to_bits();
        let opponent_board = game_board.get_board(!player_type).to_bits();

        let mut player_score = 0;
        let mut opponent_score = 0;

        for &mask in GameBoard::WIN_MASKS.iter() {
            if (mask & opponent_board) == 0 {
                let count = (mask & player_board).count_ones();
                player_score += match count {
                    3 => 100,
                    2 => 10,
                    1 => 1,
                    _ => 0,
                };
            }
            if (mask & player_board) == 0 {
                let count = (mask & opponent_board).count_ones();
                opponent_score += match count {
                    3 => 100,
                    2 => 10,
                    1 => 1,
                    _ => 0,
                };
            }
        }
        player_score - opponent_score
    }
}
enum MinimaxType {
    Maximizing,
    Minimizing,
}
pub enum Error {
    NoLegalMovesError(usize),
    InsertMoveError(crate::board::Error),
}
impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NoLegalMovesError(depth) => {
                write!(f, "Could not get legal moves at depth {}", depth)
            }
            Error::InsertMoveError(e) => write!(f, "Could not insert move in minimax: {}", e),
        }
    }
}

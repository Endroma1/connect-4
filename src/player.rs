use std::{fmt::Display, ops::Not};

use crate::{Error, RoundResult, board::GameBoard};
pub mod bot;
pub mod human_player;
pub trait PlayerBehavior {
    fn get_move(&self, game_board: &GameBoard) -> Result<usize, Error>;
    fn player_type(&self) -> PlayerType;
    fn handle_turn(&mut self, game_board: &mut GameBoard, round: i8) -> Result<RoundResult, Error> {
        if round >= 42 {
            return Ok(RoundResult::Draw);
        }
        loop {
            let index = self.get_move(game_board)?;
            match game_board.insert(index, self.player_type()) {
                Ok(()) => break,
                Err(e) => {
                    println!("{e}");
                    continue;
                }
            }
        }
        if game_board.is_win(self.player_type()) {
            Ok(RoundResult::Win(self.player_type()))
        } else {
            Ok(RoundResult::Continue)
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PlayerType {
    X,
    O,
}

impl Not for PlayerType {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            PlayerType::X => PlayerType::O,
            PlayerType::O => PlayerType::X,
        }
    }
}
impl Display for PlayerType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlayerType::X => write!(f, "\u{1F534}"),
            PlayerType::O => write!(f, "\u{1F7E1}"),
        }
    }
}

use std::fmt::Display;

use board::GameBoard;
use player::{PlayerBehavior, PlayerType, bot::Bot};
pub mod board;
pub mod player;

#[derive(Clone, Copy)]
pub struct Round<P1, P2>
where
    P1: PlayerBehavior,
    P2: PlayerBehavior,
{
    player1: P1,
    player2: P2,
    game_board: GameBoard,
    round: i8,
    turn: PlayerType,
    game_over: bool,
}

impl<P1, P2> Iterator for Round<P1, P2>
where
    P1: PlayerBehavior,
    P2: PlayerBehavior,
{
    type Item = Result<RoundResult, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.game_over {
            return None;
        }

        match self.try_next() {
            Ok(val) => {
                if !matches!(val, RoundResult::Continue) {
                    self.game_over = true
                };

                Some(Ok(val))
            }
            Err(e) => Some(Err(e)),
        }
    }
}

impl<P1, P2> Round<P1, P2>
where
    P1: PlayerBehavior,
    P2: PlayerBehavior,
{
    fn try_next(&mut self) -> Result<RoundResult, Error> {
        let result = match self.turn {
            PlayerType::X => self.player1.handle_turn(&mut self.game_board, self.round),
            PlayerType::O => self.player2.handle_turn(&mut self.game_board, self.round),
        }?;
        self.round += 1;
        self.turn = !self.turn;

        Ok(result)
    }
    pub fn new(player1: P1, player2: P2) -> Self {
        Round {
            player1,
            player2,
            game_board: GameBoard::default(),
            round: 0,
            turn: PlayerType::X,
            game_over: false,
        }
    }
    pub fn print_to_terminal(&self) {
        println!("{}", self.game_board);
    }
    pub fn round(&self) -> i8 {
        self.round
    }
    pub fn turn(&self) -> PlayerType {
        self.turn
    }
    pub fn set_player1(&mut self, player1: P1) -> &mut Self {
        self.player1 = player1;
        self
    }
    pub fn set_player2(&mut self, player2: P2) -> &mut Self {
        self.player2 = player2;
        self
    }
    pub fn set_board(&mut self, game_board: GameBoard) -> &mut Self {
        self.game_board = game_board;
        self
    }
}
pub enum RoundResult {
    Win(PlayerType),
    Draw,
    Continue,
}

pub enum Error {
    ValueError(&'static str),
    IOError(std::io::Error),
    RegexError(regex::Error),
    ParseIntError(std::num::ParseIntError),
    BoardError(board::Error),
    BotError(player::bot::Error),
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Error::IOError(value)
    }
}
impl From<regex::Error> for Error {
    fn from(value: regex::Error) -> Self {
        Error::RegexError(value)
    }
}
impl From<std::num::ParseIntError> for Error {
    fn from(value: std::num::ParseIntError) -> Self {
        Error::ParseIntError(value)
    }
}
impl From<board::Error> for Error {
    fn from(value: board::Error) -> Self {
        Error::BoardError(value)
    }
}
impl From<player::bot::Error> for Error {
    fn from(value: player::bot::Error) -> Self {
        Error::BotError(value)
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ValueError(e) => write!(f, "{e}"),
            Self::IOError(e) => write!(f, "{}", e),
            Self::RegexError(e) => write!(f, "{}", e),
            Self::ParseIntError(e) => write!(f, "{e}"),
            Self::BoardError(e) => write!(f, "{e}"),
            Self::BotError(e) => write!(f, "{e}"),
        }
    }
}

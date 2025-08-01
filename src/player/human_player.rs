use std::io;

use regex::Regex;

use crate::{Error, board::GameBoard};

use super::{PlayerBehavior, PlayerType};

#[derive(Clone, Copy)]
pub struct HumanPlayer {
    player_type: PlayerType,
}

impl PlayerBehavior for HumanPlayer {
    fn player_type(&self) -> PlayerType {
        self.player_type
    }
    fn get_move(&self, _game_board: &GameBoard) -> Result<usize, Error> {
        loop {
            let mut buf = String::new();
            io::stdin().read_line(&mut buf)?;

            let x = match Self::parse(&buf) {
                Ok(val) => val,
                Err(e) => {
                    println!("{e}");
                    continue;
                }
            };
            return Ok(x);
        }
    }
}

impl HumanPlayer {
    pub fn new(player_type: PlayerType) -> Self {
        HumanPlayer { player_type }
    }
    fn parse(input: &str) -> Result<usize, Error> {
        let re = Regex::new(r"^\s*(\d+)\s*$")?;
        let capture = re.captures(input).ok_or(Error::ValueError(
            "Input not valid, did not capture any numbers",
        ))?;

        let x = capture
            .get(1)
            .ok_or(Error::ValueError(
                "Input not valid, did not capture first number",
            ))?
            .as_str()
            .parse::<usize>()?;

        Ok(x)
    }
}

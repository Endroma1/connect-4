use std::fmt::Display;

use connect_4::{
    Round, RoundResult,
    player::{
        PlayerType,
        bot::{Algorithm, Bot},
        human_player::HumanPlayer,
    },
};
use indicatif::ProgressBar;

fn main() {
    //normal_game();
    Benchmark::new(100).run();
}

fn normal_game() {
    let player1 = Bot::new(PlayerType::X, Algorithm::Minimax(4));

    let player2 = Bot::new(PlayerType::O, Algorithm::Random);
    let mut round = Round::new(player1, player2);

    while let Some(result) = round.next() {
        let rr = result.unwrap_or_else(|e| panic!("{}, round: {}", e, round.round()));

        round.print_to_terminal();
        match rr {
            RoundResult::Win(p) => println!("Player {} won", p),
            RoundResult::Draw => println!("Draw!"),
            RoundResult::Continue => continue,
        }
    }
}

struct Benchmark {
    n: i32,
    p1_wins: i32,
    p2_wins: i32,
    draws: i32,
}

impl Benchmark {
    fn new(n: i32) -> Self {
        Benchmark {
            n,
            p1_wins: 0,
            p2_wins: 0,
            draws: 0,
        }
    }
    fn run(&mut self) {
        let progress_bar = ProgressBar::new(self.n as u64);
        for _ in 0..self.n {
            progress_bar.inc(1);
            let player1 = Bot::new(PlayerType::X, Algorithm::Minimax(6));
            let player2 = Bot::new(PlayerType::O, Algorithm::Random);
            let mut round = Round::new(player1, player2);

            while let Some(result) = round.next() {
                let rr = result.unwrap_or_else(|e| panic!("{}, round: {}", e, round.round()));

                match rr {
                    RoundResult::Win(p) => match p {
                        PlayerType::X => self.p1_wins += 1,
                        PlayerType::O => self.p2_wins += 1,
                    },
                    RoundResult::Draw => self.draws += 1,
                    RoundResult::Continue => continue,
                }
            }
        }
        println!("{}", self)
    }
}
impl Display for Benchmark {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "P1 wins: {}", self.p1_wins)?;
        writeln!(f, "P2 wins: {}", self.p2_wins)?;
        writeln!(f, "Draws: {}", self.draws)
    }
}

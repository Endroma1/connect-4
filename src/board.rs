use std::fmt::Display;

use crate::player::PlayerType;

#[derive(Clone, Copy, Default, Debug)]
pub struct Board {
    board: u64,
}
impl Board {
    const COL_HEIGHT: usize = 6;
    const BITS_PER_COLUMN: usize = 7;

    pub fn insert(&mut self, x: usize, y: usize) -> &mut Self {
        let index = x * Self::BITS_PER_COLUMN + y;

        self.board |= 1u64 << index;
        self
    }
    fn is_occupied(&self, index: usize) -> bool {
        (self.board & (0b1 << index)) != 0
    }
    fn is_win(&self) -> bool {
        let bb = self.board;

        // Horizontal check: shift right by 1 row (adjacent bit in the same row)
        let mut m = bb & (bb >> 1);
        if (m & (m >> 2)) != 0 {
            return true;
        }

        // Vertical check: shift right by one whole column (7 bits)
        m = bb & (bb >> Self::BITS_PER_COLUMN);
        if (m & (m >> (2 * Self::BITS_PER_COLUMN))) != 0 {
            return true;
        }

        // Diagonal / check (up-right): shift right by 6 bits (one row up, one column right)
        m = bb & (bb >> (Self::BITS_PER_COLUMN - 1));
        if (m & (m >> (2 * (Self::BITS_PER_COLUMN - 1)))) != 0 {
            return true;
        }

        // Diagonal \ check (up-left): shift right by 8 bits (one row up, one column left)
        m = bb & (bb >> (Self::BITS_PER_COLUMN + 1));
        if (m & (m >> (2 * (Self::BITS_PER_COLUMN + 1)))) != 0 {
            return true;
        }

        false
    }
    pub fn to_bits(&self) -> u64 {
        self.board
    }
}
#[derive(Default, Clone, Copy)]
pub struct GameBoard {
    player1_board: Board,
    player2_board: Board,
}
impl GameBoard {
    pub fn new() -> Self {
        Self::default()
    }

    pub const WIN_MASKS: [u64; 69] = [
        0x000000000000000F,
        0x000000000000001E,
        0x000000000000003C,
        0x0000000000000078,
        0x00000000000007C0,
        0x0000000000000F80,
        0x0000000000001F00,
        0x0000000000003E00,
        0x000000000001E000,
        0x000000000003C000,
        0x0000000000078000,
        0x00000000000F0000,
        0x0000000000F00000,
        0x0000000001E00000,
        0x0000000003C00000,
        0x0000000007800000,
        0x00000000F0000000,
        0x00000001E0000000,
        0x00000003C0000000,
        0x0000000780000000,
        0x000000F000000000,
        0x000001E000000000,
        0x000003C000000000,
        0x0000078000000000,
        0x000000000000010F,
        0x000000000000020F,
        0x000000000000040F,
        0x000000000000080F,
        0x000000000000100F,
        0x000000000000200F,
        0x000000000000400F,
        0x00000000000081E0,
        0x00000000000101E0,
        0x00000000000201E0,
        0x00000000000401E0,
        0x00000000000801E0,
        0x00000000001001E0,
        0x00000000002001E0,
        0x0000000000000111,
        0x0000000000000222,
        0x0000000000000444,
        0x0000000000000888,
        0x0000000000001110,
        0x0000000000002220,
        0x0000000000004440,
        0x0000000000008880,
        0x0000000000011100,
        0x0000000000022200,
        0x0000000000044400,
        0x0000000000088800,
        0x00000000000008E0,
        0x00000000000011C0,
        0x0000000000002380,
        0x0000000000004700,
        0x0000000000008E00,
        0x0000000000011C00,
        0x0000000000023800,
        0x0000000000047000,
        0x000000000008E000,
        0x000000000011C000,
        0x0000000000238000,
        0x0000000000470000,
        0x00000000008E0000,
        0x00000000011C0000,
        0x0000000002380000,
        0x0000000004700000,
        0x0000000008E00000,
        0x0000000011C00000,
        0x0000000023800000,
    ];

    pub fn insert(&mut self, column: usize, player_type: PlayerType) -> Result<(), Error> {
        let y = self
            .lowest_slot(column)
            .ok_or(Error::NotLegalMove(column))?;
        match player_type {
            PlayerType::X => self.player1_board.insert(column, y),
            PlayerType::O => self.player2_board.insert(column, y),
        };

        Ok(())
    }
    pub fn get_board(&self, player_type: PlayerType) -> &Board {
        match player_type {
            PlayerType::X => &self.player1_board,
            PlayerType::O => &self.player2_board,
        }
    }
    pub fn lowest_slot(&self, column: usize) -> Option<usize> {
        for row in 0..Board::COL_HEIGHT {
            let index = column * Board::BITS_PER_COLUMN + row;

            if !self.player1_board.is_occupied(index) && !self.player2_board.is_occupied(index) {
                return Some(row);
            }
        }
        None
    }
    pub fn is_win(&self, player: PlayerType) -> bool {
        match player {
            PlayerType::X => self.player1_board.is_win(),
            PlayerType::O => self.player2_board.is_win(),
        }
    }
    pub fn get_piece(&self, x: usize, y: usize) -> Option<PlayerType> {
        let index = x * Board::BITS_PER_COLUMN + y;
        if (self.player1_board.board & (1u64 << index)) != 0 {
            Some(PlayerType::X)
        } else if (self.player2_board.board & (1u64 << index)) != 0 {
            Some(PlayerType::O)
        } else {
            None
        }
    }
    pub fn top_masks() -> &'static [u64; 7] {
        &[
            1 << 5,
            1 << (7 + 5),
            1 << (14 + 5),
            1 << (21 + 5),
            1 << (28 + 5),
            1 << (35 + 5),
            1 << (42 + 5),
        ]
    }
    pub fn get_legal_moves(&self) -> Option<Vec<usize>> {
        let legal_moves: Vec<usize> = (0..7)
            .filter(|col| self.and_boards() & Self::top_masks()[*col] == 0)
            .collect();

        (!legal_moves.is_empty()).then_some(legal_moves)
    }
    fn and_boards(&self) -> u64 {
        self.player1_board.board | self.player2_board.board
    }
}

impl Display for GameBoard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in (0..Board::COL_HEIGHT).rev() {
            for column in 0..7 {
                let result = self.get_piece(column, row);

                match result {
                    Some(pt) => write!(f, "{}", pt)?,
                    None => write!(f, "\u{26AB}")?,
                };
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
#[derive(Debug)]
pub enum Error {
    NotLegalMove(usize),
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotLegalMove(i) => write!(f, "Not a legal move, column: {}", i),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_legal_moves() {
        let mut board = GameBoard::default();

        // Fill the board completely
        for col in 0..7 {
            for _ in 0..6 {
                // Alternate players so we fill every slot
                board.insert(col, PlayerType::X).unwrap();
            }
        }

        assert!(board.get_legal_moves().is_none(), "Board should be full");

        // Remove one piece (if you have a remove function) or test a partial board:
        // For this example, we just create a partially filled board manually
        let mut partial = GameBoard::default();
        for col in 0..6 {
            partial.insert(col, PlayerType::X).unwrap();
        }

        assert!(
            partial.get_legal_moves().is_some(),
            "Board should not be full"
        );
    }
}

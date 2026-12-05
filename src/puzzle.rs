use crate::{
    board::Board,
    game::{after, capture, in_check, legal_moves},
    mate::unique_line,
    movegen::Move,
};
use std::fmt;
pub struct Puzzle {
    pub board: Board,
    pub line: Vec<Move>,
    pub score: usize,
}
impl Puzzle {
    pub fn from_position(board: Board, depth: u8) -> Option<Self> {
        let line = unique_line(&board, depth)?;
        let decoys = legal_moves(&board)
            .into_iter()
            .filter(|&m| {
                m != line[0]
                    && (capture(&board, m)
                        || in_check(&after(&board, m), board.side_to_move.other()))
            })
            .count();
        Some(Self {
            board,
            line,
            score: 10 * depth as usize + decoys,
        })
    }
}
impl fmt::Display for Puzzle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Mate in {} | {:?} to move | Difficulty {}",
            self.line.len().div_ceil(2),
            self.board.side_to_move,
            self.score
        )?;
        writeln!(f, "FEN: {}", self.board.fen())?;
        write!(f, "{}", self.board)?;
        writeln!(
            f,
            "Solution: {}",
            self.line
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
}

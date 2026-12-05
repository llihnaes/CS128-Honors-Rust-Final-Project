use crate::{
    board::Board,
    game::{after, in_check, legal_moves},
    search::best_move,
};
use std::collections::{HashMap, VecDeque};

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn index(&mut self, len: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 32) as usize) % len
    }
}
/// Keep the finish of a decisive game. Positions a few plies before actual
/// mate are good candidates, but the played line alone proves nothing.
pub fn candidates(rng: &mut Rng, depth: u8) -> Vec<Board> {
    let mut b = Board::starting();
    let mut recent = VecDeque::new();
    let mut repetitions = HashMap::new();
    for ply in 0..240 {
        let mut moves = legal_moves(&b);
        if moves.is_empty() {
            if in_check(&b, b.side_to_move) {
                return recent
                    .into_iter()
                    .rev()
                    .skip(2 * depth as usize - 2)
                    .step_by(2)
                    .collect();
            }
            break;
        }
        let key = b
            .fen()
            .split_whitespace()
            .take(4)
            .collect::<Vec<_>>()
            .join(" ");
        let visits = repetitions.entry(key).or_insert(0);
        *visits += 1;
        if *visits >= 3 || b.halfmove >= 100 {
            break;
        }
        for i in (1..moves.len()).rev() {
            let j = rng.index(i + 1);
            moves.swap(i, j);
        }
        let m = if rng.index(if ply < 12 { 2 } else { 6 }) == 0 {
            moves[0]
        } else {
            best_move(&b, &moves, if ply % 4 == 0 { 2 } else { 1 }).unwrap()
        };
        let next = after(&b, m);
        recent.push_back(b);
        if recent.len() > 12 {
            recent.pop_front();
        }
        b = next;
    }
    Vec::new()
}

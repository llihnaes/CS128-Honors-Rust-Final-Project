use crate::{
    board::Board,
    game::{after, in_check, legal_moves},
    movegen::{Move, pseudo_legal_moves},
    search::ordered,
};

/// A budget exhaustion aborts the entire candidate, including uniqueness checks.
struct Solver {
    remaining: usize,
}
impl Solver {
    fn visit(&mut self) -> Result<(), ()> {
        self.remaining = self.remaining.checked_sub(1).ok_or(())?;
        Ok(())
    }

    // A defender can refute a move with any escape. Otherwise keep the
    // longest defense, which gives a representative line against best play.
    fn defense(&mut self, b: &Board, remaining: u8) -> Result<Option<Vec<Move>>, ()> {
        self.visit()?;
        let checked = in_check(b, b.side_to_move);
        if remaining == 0 && !checked {
            return Ok(None);
        }
        let replies = legal_moves(b);
        if replies.is_empty() {
            return Ok(checked.then(Vec::new));
        }
        if remaining == 0 || b.halfmove >= 100 {
            return Ok(None);
        }
        let mut longest = Vec::new();
        for m in replies {
            let Some(mut line) = self.attack(&after(b, m), remaining)? else {
                return Ok(None);
            };
            if line.len() + 1 > longest.len() {
                line.insert(0, m);
                longest = line;
            }
        }
        Ok(Some(longest))
    }
    fn attack(&mut self, b: &Board, depth: u8) -> Result<Option<Vec<Move>>, ()> {
        self.visit()?;
        let mut best: Option<Vec<Move>> = None;
        // On the last attacking ply only checks can mate. Test this before
        // king safety so quiet pseudo-legal moves need no further work.
        let moves = if depth == 1 {
            pseudo_legal_moves(b)
        } else {
            ordered(b)
        };
        for m in moves {
            let next = after(b, m);
            if depth == 1
                && (!in_check(&next, next.side_to_move) || in_check(&next, b.side_to_move))
            {
                continue;
            }
            if let Some(mut line) = self.defense(&next, depth - 1)? {
                line.insert(0, m);
                if line.len() == 1 {
                    return Ok(Some(line));
                }
                if best.as_ref().is_none_or(|old| line.len() < old.len()) {
                    best = Some(line);
                }
            }
        }
        Ok(best)
    }
}
/// Require exactly one winning first move and an exact best-defense distance.
pub fn unique_line(b: &Board, depth: u8) -> Option<Vec<Move>> {
    if !(1..=3).contains(&depth) {
        return None;
    }
    let mut solver = Solver { remaining: 200_000 };
    let mut winner = None;
    for m in ordered(b) {
        if let Some(mut line) = solver.defense(&after(b, m), depth - 1).ok()? {
            line.insert(0, m);
            if winner.is_some() || line.len() != 2 * depth as usize - 1 {
                return None;
            }
            winner = Some(line);
        }
    }
    winner
}

/// After the unique opening, several moves can still force mate. Check
/// the position after the player's move against every legal defense.
pub fn continuation(position: &Board, moves_left: u8) -> Option<Vec<Move>> {
    let mut solver = Solver {
        remaining: usize::MAX,
    };
    solver
        .defense(position, moves_left)
        .expect("bounded puzzle depth")
}

use crate::{
    board::{Board, Color, PieceKind::*},
    game::{after, capture, in_check, legal_moves},
    movegen::Move,
};

/// Reward material, pawn progress and active minor pieces in shallow self-play.
fn evaluate(b: &Board) -> i32 {
    let mut score = 0;
    for (s, p) in b.squares.iter().enumerate() {
        let Some(p) = p else { continue };
        let rank = if p.color == Color::White {
            s / 8
        } else {
            7 - s / 8
        };
        let center = 7 - ((2 * (s % 8) as i32 - 7).abs() + (2 * (s / 8) as i32 - 7).abs()) / 2;
        let value = match p.kind {
            Pawn => 100 + 4 * rank as i32,
            Knight => 320 + 4 * center,
            Bishop => 330 + 2 * center,
            Rook => 500,
            Queen => 900,
            King => 0,
        };
        score += if p.color == b.side_to_move {
            value
        } else {
            -value
        };
    }
    score
}
pub(crate) fn ordered(b: &Board) -> Vec<Move> {
    let mut moves = legal_moves(b);
    moves.sort_by_cached_key(|&m| {
        std::cmp::Reverse(
            2 * u8::from(in_check(&after(b, m), b.side_to_move.other())) + u8::from(capture(b, m)),
        )
    });
    moves
}
/// Negamax alpha-beta, with all scores relative to the current player.
fn search(b: &Board, depth: u8, mut alpha: i32, beta: i32) -> i32 {
    if depth == 0 && !in_check(b, b.side_to_move) {
        return if legal_moves(b).is_empty() {
            0
        } else {
            evaluate(b)
        };
    }
    let moves = ordered(b);
    if moves.is_empty() {
        return if in_check(b, b.side_to_move) {
            -30000 - depth as i32
        } else {
            0
        };
    }
    if depth == 0 {
        return evaluate(b);
    }
    let mut best = i32::MIN;
    for m in moves {
        let score = -search(&after(b, m), depth - 1, -beta, -alpha);
        best = best.max(score);
        alpha = alpha.max(best);
        if alpha >= beta {
            break;
        }
    }
    best
}
/// The caller shuffles moves first to vary ties between equally ranked moves.
pub fn best_move(b: &Board, moves: &[Move], depth: u8) -> Option<Move> {
    let mut best = None;
    let mut score = -32000;
    for &m in moves {
        let value = -search(&after(b, m), depth.saturating_sub(1), -32000, -score);
        if value > score {
            best = Some(m);
            score = value;
        }
    }
    best
}

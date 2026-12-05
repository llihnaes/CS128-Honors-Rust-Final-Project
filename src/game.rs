use crate::board::{Board, Color, Piece, PieceKind, piece_letter, square_name};
use crate::movegen::{Move, pseudo_legal_moves};
use PieceKind::*;
use std::fmt;

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", square_name(self.from), square_name(self.to))?;
        if let Some(kind) = self.promotion {
            write!(
                f,
                "{}",
                piece_letter(Piece {
                    color: Color::Black,
                    kind
                })
            )?;
        }
        Ok(())
    }
}
fn offset(square: usize, dx: i32, dy: i32) -> Option<usize> {
    let x = (square % 8) as i32 + dx;
    let y = (square / 8) as i32 + dy;
    ((0..8).contains(&x) && (0..8).contains(&y)).then_some((y * 8 + x) as usize)
}
/// Scan out from the target so the first blocker ends each sliding attack.
pub fn attacked(b: &Board, target: usize, by: Color) -> bool {
    for (dx, dy) in [
        (1, 2),
        (2, 1),
        (2, -1),
        (1, -2),
        (-1, -2),
        (-2, -1),
        (-2, 1),
        (-1, 2),
    ] {
        if offset(target, dx, dy).is_some_and(|s| {
            b.squares[s]
                == Some(Piece {
                    color: by,
                    kind: Knight,
                })
        }) {
            return true;
        }
    }
    for (dx, dy) in [
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1),
    ] {
        let diagonal = dx != 0 && dy != 0;
        let mut pos = target;
        while let Some(s) = offset(pos, dx, dy) {
            if let Some(p) = b.squares[s] {
                let attacks = match p.kind {
                    Queen => true,
                    Bishop => diagonal,
                    Rook => !diagonal,
                    King => pos == target,
                    Pawn => {
                        pos == target && diagonal && dy == if by == Color::White { -1 } else { 1 }
                    }
                    Knight => false,
                };
                if p.color == by && attacks {
                    return true;
                }
                break;
            }
            pos = s;
        }
    }
    false
}
pub fn in_check(b: &Board, color: Color) -> bool {
    b.squares
        .iter()
        .position(|p| *p == Some(Piece { kind: King, color }))
        .is_some_and(|s| attacked(b, s, color.other()))
}
pub(crate) fn castles(b: &Board, from: usize, moves: &mut Vec<Move>) {
    let (home, rights) = if b.side_to_move == Color::White {
        (4, b.castling)
    } else {
        (60, b.castling >> 2)
    };
    if from != home || rights & 3 == 0 {
        return;
    }
    for (bit, rook, transit, to) in [
        (1, home + 3, home + 1, home + 2),
        (2, home - 4, home - 1, home - 2),
    ] {
        if rights & bit == 0
            || b.squares[rook]
                != Some(Piece {
                    kind: Rook,
                    color: b.side_to_move,
                })
        {
            continue;
        }
        if (from.min(rook) + 1..from.max(rook)).any(|s| b.squares[s].is_some()) {
            continue;
        }
        if !attacked(b, from, b.side_to_move.other())
            && !attacked(b, transit, b.side_to_move.other())
        {
            moves.push(Move {
                from,
                to,
                promotion: None,
            });
        }
    }
}
pub fn capture(b: &Board, m: Move) -> bool {
    b.squares[m.to].is_some()
        || (b.ep == Some(m.to) && b.squares[m.from].is_some_and(|p| p.kind == Pawn))
}
/// Apply a generated move to a copy, including rights that expire on this ply.
pub fn after(b: &Board, m: Move) -> Board {
    let mut next = b.clone();
    let mut piece = next.squares[m.from]
        .take()
        .expect("generated move has a piece");
    next.ep = None;
    next.halfmove = if piece.kind == Pawn || capture(b, m) {
        0
    } else {
        b.halfmove.saturating_add(1)
    };
    if piece.kind == Pawn {
        if b.ep == Some(m.to) && b.squares[m.to].is_none() && m.from % 8 != m.to % 8 {
            next.squares[m.from / 8 * 8 + m.to % 8] = None;
        }
        if m.from.abs_diff(m.to) == 16 {
            next.ep = Some((m.from + m.to) / 2);
        }
    }
    if piece.kind == King {
        next.castling &= if piece.color == Color::White { 12 } else { 3 };
        if m.to.abs_diff(m.from) == 2 {
            let rook = if m.to > m.from {
                m.from + 3
            } else {
                m.from - 4
            };
            next.squares[(m.from + m.to) / 2] = next.squares[rook].take();
        }
    }
    for (sq, bit) in [(7, 1), (0, 2), (63, 4), (56, 8)] {
        if m.from == sq || m.to == sq {
            next.castling &= !bit;
        }
    }
    if let Some(kind) = m.promotion {
        piece.kind = kind
    }
    next.squares[m.to] = Some(piece);
    next.side_to_move = piece.color.other();
    if piece.color == Color::Black {
        next.fullmove = next.fullmove.saturating_add(1);
    }
    next
}
pub fn legal_moves(b: &Board) -> Vec<Move> {
    pseudo_legal_moves(b)
        .into_iter()
        .filter(|&m| !in_check(&after(b, m), b.side_to_move))
        .collect()
}
#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Playing,
    Checkmate,
    Stalemate,
}
pub fn status(b: &Board) -> Status {
    if !legal_moves(b).is_empty() {
        Status::Playing
    } else if in_check(b, b.side_to_move) {
        Status::Checkmate
    } else {
        Status::Stalemate
    }
}

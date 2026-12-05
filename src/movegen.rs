use crate::board::{Board, Color, PieceKind};

/// A single move. `promotion` is `Some(kind)` when a pawn reaches the last rank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: usize,
    pub to: usize,
    pub promotion: Option<PieceKind>,
}

/// True if (file, rank) is a real square. Both go from 0 to 7.
fn on_board(file: i32, rank: i32) -> bool {
    (0..8).contains(&file) && (0..8).contains(&rank)
}

/// Converts (file, rank) to a board index (a1 = 0, h8 = 63).
fn square_of(file: i32, rank: i32) -> usize {
    (rank * 8 + file) as usize
}

fn file_of(square: usize) -> i32 {
    (square % 8) as i32
}

fn rank_of(square: usize) -> i32 {
    (square / 8) as i32
}

/// Moves for pieces that jump a fixed distance: knights and kings.
/// Each offset is (file change, rank change).
fn add_step_moves(board: &Board, from: usize, offsets: &[(i32, i32)], moves: &mut Vec<Move>) {
    let color = board.squares[from].unwrap().color;
    for offset in offsets {
        let file = file_of(from) + offset.0;
        let rank = rank_of(from) + offset.1;
        if !on_board(file, rank) {
            continue;
        }
        let to = square_of(file, rank);
        match board.squares[to] {
            None => moves.push(Move {
                from,
                to,
                promotion: None,
            }),
            Some(other) => {
                if other.color != color && other.kind != PieceKind::King {
                    moves.push(Move {
                        from,
                        to,
                        promotion: None,
                    });
                }
            }
        }
    }
}

/// Moves for pieces that slide in straight lines: rooks, bishops, and queens.
/// Each direction is walked one square at a time until the edge of the board
/// or a piece is reached.
fn add_slide_moves(board: &Board, from: usize, directions: &[(i32, i32)], moves: &mut Vec<Move>) {
    let color = board.squares[from].unwrap().color;
    for direction in directions {
        let mut file = file_of(from) + direction.0;
        let mut rank = rank_of(from) + direction.1;
        while on_board(file, rank) {
            let to = square_of(file, rank);
            match board.squares[to] {
                None => moves.push(Move {
                    from,
                    to,
                    promotion: None,
                }),
                Some(other) => {
                    if other.color != color && other.kind != PieceKind::King {
                        moves.push(Move {
                            from,
                            to,
                            promotion: None,
                        }); // capture
                    }
                    break; // a piece blocks the way either way
                }
            }
            file += direction.0;
            rank += direction.1;
        }
    }
}

/// Adds a pawn move, offering all promotions if the pawn lands on the last rank.
fn add_pawn_move(from: usize, to: usize, promotes: bool, moves: &mut Vec<Move>) {
    if promotes {
        for kind in [
            PieceKind::Queen,
            PieceKind::Rook,
            PieceKind::Bishop,
            PieceKind::Knight,
        ] {
            moves.push(Move {
                from,
                to,
                promotion: Some(kind),
            });
        }
    } else {
        moves.push(Move {
            from,
            to,
            promotion: None,
        });
    }
}

/// Pawn moves: one step forward, two from the start rank, diagonal captures,
/// and promotion.
fn add_pawn_moves(board: &Board, from: usize, moves: &mut Vec<Move>) {
    let pawn = board.squares[from].unwrap();
    let (forward, start_rank, last_rank) = if pawn.color == Color::White {
        (1, 1, 7)
    } else {
        (-1, 6, 0)
    };
    let file = file_of(from);
    let rank = rank_of(from);
    let next_rank = rank + forward;
    if !on_board(file, next_rank) {
        return;
    }

    // Moving straight ahead: only onto an empty square.
    let one_step = square_of(file, next_rank);
    if board.squares[one_step].is_none() {
        add_pawn_move(from, one_step, next_rank == last_rank, moves);
        if rank == start_rank {
            let two_steps = square_of(file, rank + 2 * forward);
            if board.squares[two_steps].is_none() {
                add_pawn_move(from, two_steps, false, moves);
            }
        }
    }

    // Capturing diagonally: only onto an enemy piece.
    let capture_files = [file - 1, file + 1];
    for capture_file in capture_files {
        if !on_board(capture_file, next_rank) {
            continue;
        }
        let target = square_of(capture_file, next_rank);
        match board.squares[target] {
            Some(other) => {
                if other.color != pawn.color && other.kind != PieceKind::King {
                    add_pawn_move(from, target, next_rank == last_rank, moves);
                }
            }
            None if board.ep == Some(target)
                && board.squares[square_of(capture_file, rank)]
                    == Some(crate::board::Piece {
                        kind: PieceKind::Pawn,
                        color: pawn.color.other(),
                    }) =>
            {
                add_pawn_move(from, target, false, moves)
            }
            None => {}
        }
    }
}

/// All pseudo-legal moves for the side to move.
///
/// "Pseudo-legal" means every move follows the piece's movement rules, but
/// some may leave the mover's own king in check.
pub fn pseudo_legal_moves(board: &Board) -> Vec<Move> {
    let straight = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let diagonal = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
    let knight_jumps = [
        (1, 2),
        (2, 1),
        (2, -1),
        (1, -2),
        (-1, -2),
        (-2, -1),
        (-2, 1),
        (-1, 2),
    ];
    let king_steps = [
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1),
    ];

    let mut moves = Vec::new();
    for square in 0..64 {
        let piece = match board.squares[square] {
            Some(piece) => piece,
            None => continue,
        };
        if piece.color != board.side_to_move {
            continue;
        }
        match piece.kind {
            PieceKind::Pawn => add_pawn_moves(board, square, &mut moves),
            PieceKind::Knight => add_step_moves(board, square, &knight_jumps, &mut moves),
            PieceKind::King => {
                add_step_moves(board, square, &king_steps, &mut moves);
                crate::game::castles(board, square, &mut moves);
            }
            PieceKind::Rook => add_slide_moves(board, square, &straight, &mut moves),
            PieceKind::Bishop => add_slide_moves(board, square, &diagonal, &mut moves),
            PieceKind::Queen => {
                add_slide_moves(board, square, &straight, &mut moves);
                add_slide_moves(board, square, &diagonal, &mut moves);
            }
        }
    }
    moves
}

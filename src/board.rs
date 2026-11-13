use std::fmt;

/// The two sides in a chess game.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    White,
    Black,
}

/// The six kinds of chess piece.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PieceKind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

/// A piece on the board: what kind it is and whose it is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub kind: PieceKind,
    pub color: Color,
}

/// A chess position.
///
/// Squares are numbered from white's side: a1 = 0, b1 = 1, ..., h1 = 7,
/// a2 = 8, ..., h8 = 63. So, index = rank * 8 + file, where
/// rank and file both start at 0.
#[derive(Clone)]
pub struct Board {
    pub squares: [Option<Piece>; 64],
    pub side_to_move: Color,
}

impl Board {
    /// The standard starting position, with white to move.
    pub fn starting() -> Board {
        Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap()
    }

    /// Builds a board from a FEN string.
    ///
    /// Only the first two FEN fields are used: the piece placement and the
    /// side to move. Castling rights, en passant, and move counters are ignored.
    /// Returns an error message if the FEN is malformed.
    pub fn from_fen(fen: &str) -> Result<Board, String> {
        // Split the text at the first space into the placement and the rest.
        let space = match fen.find(' ') {
            Some(index) => index,
            None => return Err(String::from("FEN needs a piece placement and a side to move")),
        };
        let placement = &fen[..space];
        let rest = &fen[space + 1..];

        let mut squares: [Option<Piece>; 64] = [None; 64];
        let mut rank: i32 = 7; // FEN lists rank 8 first
        let mut file: i32 = 0;

        for ch in placement.chars() {
            if ch == '/' {
                // End of a rank: it must have been filled with exactly 8 squares.
                if file != 8 {
                    return Err(String::from("each rank must describe exactly 8 squares"));
                }
                if rank == 0 {
                    return Err(String::from("too many ranks"));
                }
                rank -= 1;
                file = 0;
                continue;
            }

            // A digit means that many empty squares in a row.
            match ch.to_digit(10) {
                Some(count) => {
                    if count == 0 || file + count as i32 > 8 {
                        return Err(String::from("bad number of empty squares"));
                    }
                    file += count as i32;
                    continue;
                }
                None => {}
            }

            // Otherwise it must be a piece letter.
            let (kind, color) = match ch {
                'P' => (PieceKind::Pawn, Color::White),
                'N' => (PieceKind::Knight, Color::White),
                'B' => (PieceKind::Bishop, Color::White),
                'R' => (PieceKind::Rook, Color::White),
                'Q' => (PieceKind::Queen, Color::White),
                'K' => (PieceKind::King, Color::White),
                'p' => (PieceKind::Pawn, Color::Black),
                'n' => (PieceKind::Knight, Color::Black),
                'b' => (PieceKind::Bishop, Color::Black),
                'r' => (PieceKind::Rook, Color::Black),
                'q' => (PieceKind::Queen, Color::Black),
                'k' => (PieceKind::King, Color::Black),
                _ => return Err(format!("unknown piece letter '{}'", ch)),
            };
            if file >= 8 {
                return Err(String::from("rank has too many squares"));
            }
            let index = (rank * 8 + file) as usize;
            squares[index] = Some(Piece { kind, color });
            file += 1;
        }

        // After the last character we must be at the end of rank 1.
        if rank != 0 || file != 8 {
            return Err(String::from("FEN must describe exactly 8 ranks of 8 squares"));
        }

        let side_to_move = if rest.starts_with('w') {
            Color::White
        } else if rest.starts_with('b') {
            Color::Black
        } else {
            return Err(String::from("side to move must be 'w' or 'b'"));
        };

        Ok(Board {
            squares,
            side_to_move,
        })
    }
}

/// The letter used when printing a piece: uppercase for white, lowercase for black.
fn piece_letter(piece: Piece) -> char {
    let letter = match piece.kind {
        PieceKind::Pawn => 'p',
        PieceKind::Knight => 'n',
        PieceKind::Bishop => 'b',
        PieceKind::Rook => 'r',
        PieceKind::Queen => 'q',
        PieceKind::King => 'k',
    };
    if piece.color == Color::White {
        letter.to_ascii_uppercase()
    } else {
        letter
    }
}

impl fmt::Display for Board {
    /// Prints the board with rank 8 at the top, like a diagram in a chess book.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut text = String::new();
        for i in 0..8 {
            let rank = 7 - i;
            text.push_str(&format!("{} ", rank + 1));
            for file in 0..8 {
                match self.squares[rank * 8 + file] {
                    Some(piece) => text.push(piece_letter(piece)),
                    None => text.push('.'),
                }
                text.push(' ');
            }
            text.push('\n');
        }
        text.push_str("  a b c d e f g h\n");
        write!(f, "{}", text)
    }
}
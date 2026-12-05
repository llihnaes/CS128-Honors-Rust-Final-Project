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
    pub castling: u8,
    pub ep: Option<usize>,
    pub halfmove: u32,
    pub fullmove: u32,
}

impl Board {
    /// The standard starting position, with white to move.
    pub fn starting() -> Board {
        Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap()
    }

    /// Builds a board from a FEN string.
    ///
    /// Two-field positions default to no special rights and move one.
    /// Returns an error message if the FEN is malformed.
    pub fn from_fen(fen: &str) -> Result<Board, String> {
        // Split the text at the first space into the placement and the rest.
        let space = match fen.find(' ') {
            Some(index) => index,
            None => {
                return Err(String::from(
                    "FEN needs a piece placement and a side to move",
                ));
            }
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
            if let Some(count) = ch.to_digit(10) {
                if count == 0 || file + count as i32 > 8 {
                    return Err(String::from("bad number of empty squares"));
                }
                file += count as i32;
                continue;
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
            return Err(String::from(
                "FEN must describe exactly 8 ranks of 8 squares",
            ));
        }

        let fields: Vec<_> = rest.split_whitespace().collect();
        if fields.len() != 1 && fields.len() != 5 {
            return Err("expected two or six FEN fields".into());
        }
        let side_to_move = match fields[0] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err("invalid side".into()),
        };
        let mut castling = 0;
        let mut ep = None;
        let mut halfmove = 0;
        let mut fullmove = 1;
        if fields.len() == 5 {
            if fields[1] != "-" {
                for c in fields[1].chars() {
                    let i = "KQkq".find(c).ok_or("invalid castling right")?;
                    if castling & (1 << i) != 0 {
                        return Err("duplicate right".into());
                    }
                    castling |= 1 << i;
                }
            }
            if fields[2] != "-" {
                let bytes = fields[2].as_bytes();
                let rank = if side_to_move == Color::White {
                    b'6'
                } else {
                    b'3'
                };
                if bytes.len() != 2 || !(b'a'..=b'h').contains(&bytes[0]) || bytes[1] != rank {
                    return Err("invalid en passant".into());
                }
                ep = Some(((rank - b'1') * 8 + (bytes[0] - b'a')) as usize);
            }
            halfmove = fields[3].parse().map_err(|_| "invalid halfmove")?;
            fullmove = fields[4].parse().map_err(|_| "invalid fullmove")?;
            if fullmove == 0 {
                return Err("fullmove starts at one".into());
            }
        }
        Ok(Board {
            castling,
            ep,
            halfmove,
            fullmove,
            squares,
            side_to_move,
        })
    }
}

/// The letter used when printing a piece: uppercase for white, lowercase for black.
pub(crate) fn piece_letter(piece: Piece) -> char {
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
impl Color {
    pub fn other(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }
}

pub fn square_name(s: usize) -> String {
    format!("{}{}", (b'a' + (s % 8) as u8) as char, 1 + s / 8)
}

impl Board {
    pub fn fen(&self) -> String {
        let mut ranks = Vec::new();
        for rank in (0..8).rev() {
            let mut row = String::new();
            let mut empty = 0;
            for sq in &self.squares[rank * 8..rank * 8 + 8] {
                if let Some(piece) = sq {
                    if empty > 0 {
                        row.push(char::from(b'0' + empty));
                        empty = 0;
                    }
                    row.push(piece_letter(*piece));
                } else {
                    empty += 1;
                }
            }
            if empty > 0 {
                row.push(char::from(b'0' + empty));
            }
            ranks.push(row);
        }
        let rights: String = "KQkq"
            .chars()
            .enumerate()
            .filter(|(i, _)| self.castling & (1 << i) != 0)
            .map(|(_, c)| c)
            .collect();
        format!(
            "{} {} {} {} {} {}",
            ranks.join("/"),
            if self.side_to_move == Color::White {
                "w"
            } else {
                "b"
            },
            if rights.is_empty() { "-" } else { &rights },
            self.ep.map_or_else(|| "-".into(), square_name),
            self.halfmove,
            self.fullmove
        )
    }
}

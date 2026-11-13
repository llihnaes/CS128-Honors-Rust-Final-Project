use puzzlesmith::board::Board;
use puzzlesmith::movegen::pseudo_legal_moves;

fn main() {
    let board = Board::starting();
    println!("{}", board);

    let moves = pseudo_legal_moves(&board);
    println!("White has {} moves in the starting position.", moves.len());
}
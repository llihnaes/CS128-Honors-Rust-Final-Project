use puzzlesmith::{
    board::square_name,
    game::{after, legal_moves},
    mate::continuation,
    puzzle::Puzzle,
};
use std::io::{self, Write};

/// Return false when the player quits the entire batch or closes stdin.
pub fn play(puzzle: &Puzzle) -> io::Result<bool> {
    let mut board = puzzle.board.clone();
    let mut remaining = puzzle.line.len().div_ceil(2) as u8;
    let mut selected = String::new();
    println!(
        "{:?} to move | Mate in {remaining} | Difficulty {}",
        board.side_to_move, puzzle.score
    );
    println!("Uppercase = White, lowercase = Black. Select a square or type a move like e2e4.");
    println!("Promote with q, r, b or n. Type cancel to deselect or quit to exit.\n{board}");
    loop {
        if selected.is_empty() {
            print!("Piece or move > ");
        } else {
            print!("Move {selected} to > ");
        }
        io::stdout().flush()?;
        let mut input = String::new();
        if io::stdin().read_line(&mut input)? == 0 {
            return Ok(false);
        }
        let mut entry = input
            .split_whitespace()
            .collect::<String>()
            .to_ascii_lowercase();
        match entry.as_str() {
            "quit" | "q" => return Ok(false),
            "cancel" => {
                selected.clear();
                continue;
            }
            "" => continue,
            _ => {}
        }
        let moves = legal_moves(&board);
        if selected.is_empty() && entry.len() == 2 {
            let targets: Vec<_> = moves
                .iter()
                .filter(|m| square_name(m.from) == entry)
                .map(|m| m.to_string()[2..].to_owned())
                .collect();
            if targets.is_empty() {
                println!("Choose one of your pieces with a legal move.");
                continue;
            }
            println!("Destinations: {}", targets.join(", "));
            selected = entry;
            continue;
        }
        if !selected.is_empty() && entry.len() <= 3 {
            entry.insert_str(0, &selected);
        }
        selected.clear();
        let Some(m) = moves.into_iter().find(|m| m.to_string() == entry) else {
            println!("Illegal move. Try again.");
            continue;
        };
        let next = after(&board, m);
        let defense = if remaining as usize == puzzle.line.len().div_ceil(2) {
            (m == puzzle.line[0]).then(|| puzzle.line[1..].to_vec())
        } else {
            continuation(&next, remaining - 1)
        };
        let Some(line) = defense else {
            println!("Incorrect. That move misses the forced mate. Try again.");
            continue;
        };
        println!("Correct! You played {m}.");
        let Some(&reply) = line.first() else {
            println!("{next}Checkmate! Puzzle solved.");
            return Ok(true);
        };
        board = after(&next, reply);
        remaining -= 1;
        println!("Opponent played {reply}. Mate in {remaining}.\n{board}");
    }
}

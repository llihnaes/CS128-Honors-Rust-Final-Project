# PuzzleSmith

CS 128 Honors Rust Final Project | Group #9 | Sean Hill (`seanah2`)

PuzzleSmith generates chess puzzles and lets you solve them in the terminal. The goal is to force checkmate in one, two, or three of your own moves. Each puzzle has exactly one first move that forces mate within the limit.

## Play

Follow [RUN.md](RUN.md) to download the project and install Rust. From the folder containing `Cargo.toml`, run:

```sh
cargo run --release
```

Select a piece by entering its square, then choose a destination from the list. You can also enter both squares together. For a promotion, add `q`, `r`, `b`, or `n` for queen, rook, bishop, or knight. PuzzleSmith tells you whether a move is illegal or misses the mate. You can retry from the same position. After a correct move, the computer replies automatically or announces checkmate.

### Other ways to run

| Goal | Command |
| --- | --- |
| Play three mate-in-two puzzles | `cargo run --release -- generate --count 3 --mate-in 2` |
| Repeat the same mate-in-three demo | `cargo run --release -- generate --mate-in 3 --seed 128` |
| Export a puzzle with its solution | `cargo run --release -- generate --output puzzles.txt` |
| Run the tests | `cargo test --release` |

Only `--output` writes a puzzle file. It skips interactive play and requires a new filename. Each [sample](samples/) includes a board, a FEN string describing the position, a difficulty score, and one solution against a longest-lasting defense.

## Project goals and motivation

I chose this project because I have been learning chess and wanted to combine it with programming. Building a chess engine gave me a way to practice game trees, pruning, testing, and Rust's ownership model. My goals were to generate original positions through self-play, verify each puzzle against every legal defense, and give players immediate feedback.

## Technical overview

- [Board](src/board.rs) stores 64 squares as `[Option<Piece>; 64]` and reads and writes FEN positions.
- [Move generation](src/movegen.rs) and [game rules](src/game.rs) handle legal moves, castling, en passant, promotion, check, checkmate, and stalemate.
- [Search](src/search.rs) uses depth-limited alpha-beta pruning. [Self-play](src/selfplay.rs) mixes engine moves with random choices and collects positions near checkmate.
- [The solver](src/mate.rs) checks every possible first move for a forced mate. A single successful defense refutes a proposed solution. The solver rejects ambiguous openings and mates shorter than requested.
- [Puzzle scoring](src/puzzle.rs) adds ten points per attacking move and one point per incorrect first move that checks or captures. This estimates difficulty from the number of tempting alternatives.
- [The command line](src/main.rs) handles generation and optional export. [Interactive play](src/play.rs) checks moves and accepts alternative winning continuations after the unique opening.

## Proposal milestones

| Stage | Planned work |
| --- | --- |
| Checkpoint 1 | Board representation, FEN, piece movement, and movement tests |
| Checkpoint 2 | Legal moves, game states, position counts, alpha-beta search, and mate solving |
| Final submission | Self-play, unique puzzles through mate in three, scoring, export, tests, and examples |

Interactive play was a stretch goal and is now included. Mate in four and material-winning puzzles remain future ideas.

## Challenges and testing

A move can follow a piece's movement rules and still expose its king. The [tests](tests/chess.rs) cover pins, king safety, special moves, and legal position counts. They also use a separate search to check the three sample puzzles and reject a position with multiple winning first moves.

Proving uniqueness can be expensive. PuzzleSmith skips a candidate if it exhausts its search budget. If generation reaches the game limit, try another seed or a smaller batch.

## References

- [Chess Programming Wiki](https://www.chessprogramming.org/) for search and move ordering
- [Lichess puzzle database](https://database.lichess.org/#puzzles) for puzzle formats and ratings
- [lichess-puzzler](https://github.com/ornicar/lichess-puzzler) for inspiration on automated puzzle generation
- [The Rust Programming Language](https://doc.rust-lang.org/book/) for ownership, testing, and error handling

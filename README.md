# CS128-Honors-Rust-Final-Project
## Group #9

Sean Hill: seanah2

For setup and demo commands, see [RUN.md](RUN.md). The [samples](samples/) directory contains one generated puzzle at each supported depth.
## Project Introduction

My chess puzzle generator is a command-line tool that creates original chess puzzles from scratch. Instead of looking puzzles up in a database, it plays self-play games with a chess engine, searches the positions that come up, and keeps only the ones that have exactly one first move that forces mate within the requested number of moves. Each puzzle is given a difficulty rating and exported as a FEN position together with its solution.

### Goals and objectives

- Build a chess engine core in Rust: board representation, legal move generation, and check, checkmate, and stalemate detection.
- Implement an alpha-beta search and a "forced mate in N" solver on top of that core.
- Generate original puzzles ranging from mate in 1 up to mate in 3 (mate in 4 as a stretch goal).
- Guarantee that every puzzle is sound: exactly one first move forces mate in N, and every other first move fails.
- Rate each puzzle's difficulty automatically.
- Provide a simple CLI, for example puzzlesmith generate --count 10 --mate-in 3, that writes puzzles to a file.
- Stretch goals: puzzles that win material or require a sacrifice, and an interactive terminal mode where you solve the puzzles.
### Why this project


  I chose this project because I have really been enjoying learning chess and I want to combine my new passion with a coding project to help me learn both. it combines several things I want to practice: algorithms (search,   
  pruning, game trees), careful correctness testing, and Rust's ownership model in a program with real data structures. I know that plenty of chess bots and chess games exist but I thought it would be a cool project to build
  for this class and help me to learn. 

## Technical Overview

- Board and pieces (board.rs). A simple `[Option<Piece>; 64]` board with a side-to-move field. We deliberately avoid bitboards to keep the code readable. The board is cheap to clone, so the search copies it instead of implementing make/unmake. Includes FEN parsing and printing, which we need for tests and for exporting puzzles.
- Move generation (movegen.rs). Generates candidate moves for each piece, including castling, en passant, and all four promotion choices.
- Game state (game.rs). Applies moves, filters out moves that leave the moving king in check, detects check, checkmate, and stalemate, and reports whether a game is over.
- Search (search.rs). Alpha-beta search with a depth limit and basic move ordering (captures and checks first).
- Mate solver (mate.rs). Answers "can the side to move force mate in at most N moves?" and "which first moves do?" This is the key tool for validating puzzles, because a puzzle is only valid if exactly one first move works.
- Position source (selfplay.rs). Plays games with the engine at low depth plus some randomness, so that varied positions come up. Uses a small hand-written pseudo-random number generator, so no external crate is required.
- Puzzle filter and difficulty rating (puzzle.rs). For each candidate position, run the mate solver and keep it only if exactly one first move works. The difficulty score is based on the solution length and how many plausible-looking wrong moves (checks and captures that fail) there are.
- CLI and export (main.rs). Command-line options for the number of puzzles and the mate depth, and output as FEN plus solution (plain text, with a printable board).

## Testing plan
- Unit tests for each piece's moves (for example, a rook on an empty board has 14 moves).
- Tests for tricky legality cases: pinned pieces, moving into check, and a king that has no legal moves.
- Tests that count positions at a given depth and compare against published counts, which is the standard way to verify a move generator.
- Known mate-in-1, mate-in-2, and mate-in-3 positions that the solver must solve correctly, and positions with two solutions that the filter must reject.

## Checkpoints

### Checkpoint 1: Board and move generation

  Board representation, starting position, FEN parsing and printing.
  Pseudo-legal move generation for all pieces.
- Unit tests for piece movement.

### Checkpoint 2: Legal moves, search, and mate solver

  Legal move filtering, check and checkmate and stalemate detection, and perft tests.
  Alpha-beta search with a depth limit.
  Mate-in-N solver that solves known puzzle positions.

### Internal milestone after checkpoint 2: Generator and filter

  Self-play position generator.
  Unique-solution filter, producing valid mate-in-1 and mate-in-2 puzzles.

### Final submission

Mate-in-3 puzzles, difficulty rating, CLI options, and export to a file.
Final tests, README cleanup, and sample puzzles for a demo.
If time remains: mate in 4, material-winning and sacrifice puzzles, or an interactive solve mode.

## Possible Challenges
  Move generation correctness. Pins, discovered checks, and "can't move into check" rules are easy to get subtly wrong. We plan to rely on many small positional tests, and to write those tests early.
Search performance. Proving uniqueness requires refuting every other first move, which is much more expensive than just finding one solution. Mate in 3 and especially mate in 4 may be slow with a simple board that is cloned at each step. I expect to need move ordering and a per-position time limit ("give up on this candidate after a couple of seconds").
Finding interesting positions. Random self-play produces few positions where a forced mate exists, so the generator may need to run many games or bias the play toward attacking positions.
Defining difficulty. There is no objective definition of puzzle difficulty. Our rating will be a heuristic, and we may need to adjust it after trying the puzzles myself.
Learning Rust. I am still relatively new to Rust, so ownership and borrowing in a codebase with several interacting modules, error handling, and structuring tests across modules will take practice.
Scope creep. Features like castling, en passant, and material puzzles are tempting but are not needed for a complete project, so we plan to add them only after the core is done.

## References
Chess Programming Wiki, for the standard techniques we use (alpha-beta search, move ordering): https://www.chessprogramming.org
Lichess open puzzle database, for the FEN format and as an example of how puzzles and ratings are presented: https://database.lichess.org/#puzzles
lichess-puzzler, the open-source tool that generates Lichess puzzles, as inspiration for the idea of generating puzzles automatically: https://github.com/ornicar/lichess-puzzler
The Rust Programming Language book, for ownership, error handling, and testing: https://doc.rust-lang.org/book/


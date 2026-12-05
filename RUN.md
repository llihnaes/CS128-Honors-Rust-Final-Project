# Run PuzzleSmith

PuzzleSmith generates chess puzzles in the terminal and saves them as plain text. You need Git to clone the project and Rust 1.88 or newer to build it. Cargo comes with Rust. For a new installation, follow the platform prompts, then reopen your terminal. [Install Git](https://git-scm.com/downloads) · [Install Rust](https://rustup.rs/)

## Generate your first puzzle

Once the project owner has shared the `finish-puzzlesmith` branch on GitHub, run these commands in PowerShell, Terminal, or the VS Code terminal:

```sh
git clone --branch finish-puzzlesmith https://github.com/llihnaes/CS128-Honors-Rust-Final-Project.git puzzlesmith
cd puzzlesmith
cargo run --release -- generate --count 1 --mate-in 1 --seed 128 --output demo.txt
```

**If you received the finished project as a ZIP**, extract it, open the folder containing `Cargo.toml` in VS Code, and select **Terminal → New Terminal**. Run just the `cargo run` command above.

Look for `Wrote 1 puzzle(s) to demo.txt (seed 128).` Open `demo.txt` in the project folder. For this example, White has mate in one. The solution `c8h8` means move the white queen from c8 to h8. You can compare your file with [the included sample](samples/mate-1.txt). To run the example again, choose a fresh output filename.

## Choose your puzzles

| Option | What to supply | Default |
| --- | --- | --- |
| `--count` | Number of puzzles, at least 1 | 1 |
| `--mate-in` | Attacking moves to force checkmate, from 1 to 3 | 1 |
| `--seed` | An unsigned integer to reproduce a run | Current time |
| `--output` | A new filename in an existing directory | `puzzles.txt` |

For example, generate three mate-in-two puzzles with fresh self-play games:

```sh
cargo run --release -- generate --count 3 --mate-in 2 --output practice.txt
```

Each entry includes a printable board, the side to move, a FEN string for loading the position in a chess viewer, and one solution against a longest-lasting defense. Each puzzle has exactly one winning first move within its move limit. The difficulty score awards ten points per attacking move and one per incorrect first move that checks or captures.

## Check your installation

- `cargo run` shows the starting board and reports 20 legal moves for White.
- `cargo test --release` runs the move-generation and puzzle-solver tests.
- `cargo run --release -- generate --help` lists the generator options.

If Cargo cannot find `Cargo.toml`, open the terminal in the extracted or cloned project folder. If generation reaches its game limit, try another seed or request fewer puzzles.

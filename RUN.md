# Run PuzzleSmith

Install [Rust 1.88 or newer](https://rustup.rs/).

Download the zip then run:

```sh
git clone -b finish-puzzlesmith https://github.com/llihnaes/CS128-Honors-Rust-Final-Project.git puzzlesmith
cd puzzlesmith
```

**Generate one puzzle.** Run this in the project folder:

```sh
cargo run --release -- generate
```

Open `puzzles.txt` to see the board and solution. To run again, rename that file first.

**Run the tests (optional).** Type `cargo test --release`.

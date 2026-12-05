# Run PuzzleSmith

Install [Rust 1.88 or newer](https://rustup.rs/).

**Get the project.** If you received a ZIP, extract it and open a terminal in the folder containing `Cargo.toml`. To download the published branch with [Git](https://git-scm.com/downloads), run:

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

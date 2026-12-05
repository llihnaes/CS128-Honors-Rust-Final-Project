# Run PuzzleSmith

Install stable Rust 1.88 or newer, including Cargo. On Windows with the MSVC toolchain, install the C++ build tools if rustup requests them. PuzzleSmith uses only the Rust standard library.

## Get the source

Clone the project and enter its directory.

```sh
git clone https://github.com/llihnaes/CS128-Honors-Rust-Final-Project.git puzzlesmith
cd puzzlesmith
```

For a downloaded ZIP, extract it and open a terminal in the folder containing Cargo.toml.

## Generate a puzzle

```sh
cargo run --release -- generate --count 1 --mate-in 3 --seed 128 --output demo.txt
```

Open demo.txt to see the board, the side to move, the FEN, the difficulty score, and a solution against a longest-lasting defense. A move like e2e4 goes from e2 to e4. A final letter such as q means promotion. Each accepted position has exactly one first move that forces mate within the requested depth. Other defenses may lead to different continuations.

Use a new output filename each run. The defaults are one mate-in-one puzzle and puzzles.txt. Choose depths from 1 to 3. Omit the seed for fresh games or repeat it to reproduce a run. Use the release build for faster searches. Generation can take longer for larger batches. A search budget skips expensive positions, and a game limit reports an error if the requested count cannot be reached.

Difficulty scores start at ten points per attacking move and add one for each incorrect legal first move that checks or captures. The score is a project heuristic.

## Demo and tests

- Run `cargo run` to print the initial board and its legal move count.
- Open the three text files in `samples/` for ready-to-show examples.
- Run `cargo test --release` to check move counts, special moves, forced mates, and exported solutions.
- Run `cargo run --release -- generate --help` for command options.

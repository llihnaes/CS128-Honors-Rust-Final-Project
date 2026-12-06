# Run PuzzleSmith

Install [Rust 1.88 or newer](https://rustup.rs/), then open a new terminal.

**Get the project** using either option.

- **ZIP** - [Download main](https://github.com/llihnaes/CS128-Honors-Rust-Final-Project/archive/refs/heads/main.zip), extract it, and open a terminal in the folder containing `Cargo.toml`. In VS Code, open that folder and select **Terminal > New Terminal**.
- **Git** - Run these two commands if you have [Git](https://git-scm.com/downloads) installed.

```sh
git clone https://github.com/llihnaes/CS128-Honors-Rust-Final-Project.git puzzlesmith
cd puzzlesmith
```

**Start a mate-in-one puzzle**

```sh
cargo run --release
```

Check whose turn it is. Uppercase pieces are White and lowercase pieces are Black. Enter a square like `e2`, press Enter, then choose a listed destination. You can also type the whole move, like `e2e4`. Type `cancel` to deselect or `quit` to exit.

PuzzleSmith lets you retry wrong moves and plays the opponent automatically. Run the command again for a new puzzle. Playing creates no puzzle file.

For mate in three, run `cargo run --release -- generate --mate-in 3`. To run the tests, use `cargo test --release`.

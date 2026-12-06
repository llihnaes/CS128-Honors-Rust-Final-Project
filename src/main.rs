mod play;
use puzzlesmith::{
    puzzle::Puzzle,
    selfplay::{Rng, candidates},
};
use std::{
    collections::HashSet,
    env,
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

const HELP: &str = "puzzlesmith generate [--count N] [--mate-in 1|2|3] [--output PATH] [--seed N]\nDefaults: one mate-in-1 puzzle, interactive play, and a time-based seed. Use --output PATH to export instead of playing.";
fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("--help" | "-h") => {
            println!("{HELP}");
            return Ok(());
        }
        None | Some("generate" | "play") => {}
        Some(other) => return Err(format!("unknown command {other}\n{HELP}")),
    }
    let mut count = 1usize;
    let mut depth = 1u8;
    let mut path: Option<PathBuf> = None;
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64;
    while let Some(key) = args.next() {
        if key == "--help" || key == "-h" {
            println!("{HELP}");
            return Ok(());
        }
        let val = args
            .next()
            .ok_or_else(|| format!("missing value for {key}"))?;
        match key.as_str() {
            "--count" => {
                count = val
                    .parse()
                    .map_err(|_| "count must be a positive integer")?
            }
            "--mate-in" => depth = val.parse().map_err(|_| "mate-in must be 1, 2 or 3")?,
            "--seed" => {
                seed = val
                    .parse()
                    .map_err(|_| "seed must be an unsigned integer")?
            }
            "--output" => path = Some(val.into()),
            _ => return Err(format!("unknown option {key}")),
        }
    }
    if count == 0 || !(1..=3).contains(&depth) {
        return Err("count must be positive and mate-in must be 1, 2 or 3".into());
    }
    if let Some(path) = path.as_ref().filter(|p| p.exists()) {
        return Err(format!(
            "{} already exists. Choose a new output path.",
            path.display()
        ));
    }
    let mut rng = Rng::new(seed);
    let mut seen = HashSet::new();
    let mut puzzles = Vec::new();
    for _ in 0..count.saturating_mul(500) {
        for board in candidates(&mut rng, depth) {
            let key = board
                .fen()
                .split_whitespace()
                .take(4)
                .collect::<Vec<_>>()
                .join(" ");
            if seen.insert(key)
                && let Some(puzzle) = Puzzle::from_position(board, depth)
            {
                puzzles.push(puzzle);
                if count > 1 {
                    eprintln!("Found puzzle {} of {count}", puzzles.len());
                }
                if puzzles.len() == count {
                    break;
                }
            }
        }
        if puzzles.len() == count {
            break;
        }
    }
    if puzzles.len() != count {
        return Err(format!(
            "found {} of {count} puzzles within the game limit. Try another seed.",
            puzzles.len()
        ));
    }
    let Some(path) = path else {
        for (i, puzzle) in puzzles.iter().enumerate() {
            println!("Puzzle {} of {count}", i + 1);
            if !play::play(puzzle).map_err(|e| e.to_string())? {
                break;
            }
        }
        return Ok(());
    };
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    for (i, puzzle) in puzzles.iter().enumerate() {
        writeln!(file, "Puzzle {}\n{puzzle}", i + 1).map_err(|e| e.to_string())?;
    }
    eprintln!("Saved puzzles to {}.", path.display());
    eprintln!("Seed: {seed}");
    Ok(())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}

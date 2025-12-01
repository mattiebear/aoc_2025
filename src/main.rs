mod puzzles;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <puzzle>", args[0]);
        eprintln!("Example: cargo run 1a");
        std::process::exit(1);
    }

    let puzzle = &args[1];
    println!("Running puzzle: {}", puzzle);

    puzzles::solve();
}

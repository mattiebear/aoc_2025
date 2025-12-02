mod puzzles;

use regex::Regex;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <puzzle>", args[0]);
        eprintln!("Example: cargo run 1a");
        std::process::exit(1);
    }

    let puzzle = &args[1];

    let re = Regex::new(r"^(\d{1,2})([ab])$").unwrap();
    let captures = re.captures(puzzle).unwrap();

    let day = captures[1].parse::<i8>().unwrap();
    let solution = captures[2].to_string();

    println!("Day is {}", day);
    println!("Solution is {}", solution);

    // TODO:
    // 1. Parse the input into a day number and task
    // 2. Check if those exist in code
    // 3. Load the correct input (if exists)
    // 4. Load the correct function based on params
    // 5. Run the input and version through the params
    // 6. Return a special object with result

    puzzles::solve();
}

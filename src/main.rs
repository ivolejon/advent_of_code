use std::env;
use std::process::ExitCode;

#[path = "solutions/y2026.rs"]
mod y2026;

const USAGE: &str = "Usage: cargo run -- [YEAR DAY PART]\nPART is 1 or 2. With no arguments, runs 2026 day 2 part 2.";
const DEFAULT: (u16, u8, u8) = (2026, 2, 2);

type Solver = fn(&str, u8) -> i128;

fn puzzle(year: u16, day: u8) -> Option<(Solver, &'static str)> {
    match (year, day) {
        (2026, 2) => Some((
            y2026::day2,
            include_str!("data/2026_2_fulminating_farmland.txt"),
        )),
        _ => None,
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let (year, day, part) = match args {
        [] => DEFAULT,
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USAGE}");
            return Ok(());
        }
        [year, day, part] => (
            year.parse().map_err(|_| "YEAR must be a number")?,
            day.parse().map_err(|_| "DAY must be a number")?,
            match part.as_str() {
                "1" => 1,
                "2" => 2,
                _ => return Err("PART must be 1 or 2".into()),
            },
        ),
        _ => return Err("Expected YEAR DAY PART or no arguments".into()),
    };
    let (solve, input) =
        puzzle(year, day).ok_or_else(|| format!("No Rust solution for {year} day {day}"))?;
    println!("{}", solve(input, part));
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    if let Err(message) = run(&args) {
        eprintln!("{message}\n{USAGE}");
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}

use std::{env, path::PathBuf, process::ExitCode};

const USAGE: &str = "Usage: advent-of-code [YEAR DAY PART [INPUT_FILE]]\n\
                    With no arguments, run 2026 day 2 part 2.\n\
                    If INPUT_FILE is omitted, use the bundled input.";

#[derive(Debug, PartialEq, Eq)]
struct Run {
    year: u16,
    day: u8,
    part: u8,
    input_path: Option<PathBuf>,
}

fn parse_args(args: &[String]) -> Result<Option<Run>, String> {
    match args {
        [] => Ok(Some(Run {
            year: 2026,
            day: 2,
            part: 2,
            input_path: None,
        })),
        [flag] if flag == "--help" || flag == "-h" => Ok(None),
        [year, day, part] | [year, day, part, _] => {
            let year = year.parse().map_err(|_| "YEAR must be a number")?;
            let day = day.parse().map_err(|_| "DAY must be between 1 and 25")?;
            if !(1..=25).contains(&day) {
                return Err("DAY must be between 1 and 25".into());
            }
            let part = match part.as_str() {
                "1" => 1,
                "2" => 2,
                _ => return Err("PART must be 1 or 2".into()),
            };
            Ok(Some(Run {
                year,
                day,
                part,
                input_path: args.get(3).map(PathBuf::from),
            }))
        }
        _ => Err("expected YEAR DAY PART and an optional INPUT_FILE".into()),
    }
}

fn run(request: Run) -> Result<String, String> {
    Err(format!(
        "No Rust solution for year {}, day {}",
        request.year, request.day
    ))
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(None) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Some(request)) => match run(request) {
            Ok(answer) => {
                println!("{answer}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Option<Run>, String> {
        let args: Vec<_> = args.iter().map(|arg| arg.to_string()).collect();
        parse_args(&args)
    }

    #[test]
    fn default_preserves_the_active_zig_solution() {
        assert_eq!(parse(&[]), parse(&["2026", "2", "2"]));
    }

    #[test]
    fn accepts_custom_input() {
        let request = parse(&["2025", "1", "2", "other input.txt"])
            .unwrap()
            .unwrap();
        assert_eq!(request.year, 2025);
        assert_eq!(request.day, 1);
        assert_eq!(request.part, 2);
        assert_eq!(request.input_path, Some(PathBuf::from("other input.txt")));
    }

    #[test]
    fn validates_arguments() {
        assert_eq!(parse(&["--help"]), Ok(None));
        assert!(parse(&["today", "1", "1"]).is_err());
        assert!(parse(&["2025", "0", "1"]).is_err());
        assert!(parse(&["2025", "26", "1"]).is_err());
        assert!(parse(&["2025", "1", "3"]).is_err());
        assert!(parse(&["2025", "1"]).is_err());
    }
}

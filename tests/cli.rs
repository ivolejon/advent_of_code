use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_advent_of_code"))
        // The bundled inputs must also work outside the project root.
        .current_dir(std::env::temp_dir())
        .args(args)
        .output()
        .expect("run the puzzle executable")
}

#[test]
fn runs_bundled_puzzles() {
    for (args, answer) in [
        (&[][..], "Part 2 total distance: 5629\n"),
        (&["2015", "2", "2"][..], "3737498\n"),
        (&["2024", "1", "1"][..], "1222801\n"),
        (&["2025", "1", "2"][..], "5847\n"),
        (&["2025", "7", "2"][..], "4194\n"),
        (&["2025", "9", "2"][..], "1452422268\n"),
    ] {
        let output = run(args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        assert_eq!(output.stdout, answer.as_bytes(), "{args:?}");
    }
}

#[test]
fn invalid_puzzle_exits_with_an_error() {
    let output = run(&["2026", "1", "1"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no solution for 2026 day 1 part 1"));
}

use std::io::Write;
use std::process::{Command, Stdio};

fn command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_advent_of_code"))
}

#[test]
fn default_and_explicit_farmland_parts_match_zig() {
    for (args, answer) in [(&[][..], "5629\n"), (&["2026", "2", "1"][..], "3368\n")] {
        let output = command().args(args).output().unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout, answer.as_bytes());
    }
}

#[test]
fn custom_input_from_stdin() {
    let mut child = command()
        .args(["2025", "1", "2", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"L50\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"1\n");
}

#[test]
fn unsupported_day_and_part_report_errors() {
    for (args, message) in [
        (["2025", "10", "1"], "no solution for 2025 day 10"),
        (["2025", "9", "3"], "part must be 1 or 2"),
    ] {
        let output = command().args(args).output().unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains(message));
    }
}

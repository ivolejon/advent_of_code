use std::process::Command;

fn command() -> Command {
    Command::new(env!("CARGO_BIN_EXE_advent_of_code"))
}

#[test]
fn default_puzzle() {
    let output = command().output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"Part 2: 5629\n");
}

#[test]
fn explicit_day_and_part() {
    let both = command().args(["2024", "1"]).output().unwrap();
    assert!(both.status.success());
    assert_eq!(both.stdout, b"Part 1: 1222801\nPart 2: 22545250\n");

    let one = command().args(["2024", "1", "1"]).output().unwrap();
    assert!(one.status.success());
    assert_eq!(one.stdout, b"Part 1: 1222801\n");
}

#[test]
fn laboratories_counts_all_timelines() {
    let output = command().args(["2025", "7", "2"]).output().unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"Part 2: 16716444407407\n");
}

#[test]
fn rejects_unsupported_selection() {
    for (args, message) in [
        (["2025", "1", "3"], "PART must be 1 or 2."),
        (["2025", "25", "1"], "No solution for that year and day."),
    ] {
        let output = command().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains(message));
    }
}

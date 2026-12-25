/// Return the number of rotations ending at zero and the total zero crossings.
pub fn solve(input: &str) -> (i128, i128) {
    let mut position = 50;
    let mut endings = 0;
    let mut crossings = 0;
    for rotation in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let (direction, distance) = rotation.split_at(1);
        let distance: i128 = distance.parse().expect("invalid rotation distance");
        let remainder = distance % 100;
        crossings += distance / 100;
        let (next, crossed) = match direction {
            "L" => (position - remainder, position > 0 && remainder >= position),
            "R" => (position + remainder, position + remainder >= 100),
            _ => panic!("invalid rotation direction"),
        };
        position = next.rem_euclid(100);
        endings += i128::from(position == 0);
        crossings += i128::from(crossed);
    }
    (endings, crossings)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example() {
        assert_eq!(solve("L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82"), (3, 6));
    }

    #[test]
    fn full_turns_and_departures_from_zero() {
        assert_eq!(solve("L50\r\nR100\r\nL250\r\nR150\r\n"), (3, 6));
        assert_eq!(solve("R1000"), (0, 10));
    }

    #[test]
    fn bundled_input() {
        assert_eq!(
            solve(include_str!("data/2025_1_solution1_solution2_secret_entrance.txt")),
            (995, 5847)
        );
    }
}

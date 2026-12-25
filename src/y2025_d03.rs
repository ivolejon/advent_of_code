/// Sum the maximum joltage from selecting 2 and 12 batteries in each bank.
pub fn solve(input: &str) -> (i128, i128) {
    let mut part1 = 0;
    let mut part2 = 0;
    for bank in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        part1 += max_joltage(bank.as_bytes(), 2);
        part2 += max_joltage(bank.as_bytes(), 12);
    }
    (part1, part2)
}

fn max_joltage(bank: &[u8], count: usize) -> i128 {
    assert!(bank.len() >= count, "not enough batteries in bank");
    let mut value = 0;
    let mut start = 0;
    for remaining in (1..=count).rev() {
        // Leave room for the rest. On a tie, take the earliest digit so
        // that all later digits remain available.
        let mut best = start;
        for index in start..=bank.len() - remaining {
            if bank[index] > bank[best] {
                best = index;
            }
            if bank[best] == b'9' {
                break;
            }
        }
        value = value * 10 + i128::from(bank[best] - b'0');
        start = best + 1;
    }
    value
}

#[cfg(test)]
mod tests {
    use super::{max_joltage, solve};

    #[test]
    fn example() {
        let banks = "987654321111111\n811111111111119\n234234234234278\n818181911112111";
        assert_eq!(solve(banks), (357, 3121910778619));
    }

    #[test]
    fn positions_and_ties() {
        assert_eq!(max_joltage(b"919", 2), 99);
        assert_eq!(max_joltage(b"129", 2), 29);
        assert_eq!(solve("123456789123\r\n"), (93, 123456789123));
    }

    #[test]
    fn bundled_input() {
        assert_eq!(
            solve(include_str!("data/2025_3_lobby.txt")),
            (17301, 172162399742349)
        );
    }
}

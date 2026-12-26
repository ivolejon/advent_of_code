pub fn solve(day: u8, part: u8, input: &str) -> String {
    match (day, part) {
        (1, 1) => secret_entrance(input, false).to_string(),
        (1, 2) => secret_entrance(input, true).to_string(),
        (2, 1) => gift_shop(input, false).to_string(),
        (2, 2) => gift_shop(input, true).to_string(),
        (3, 1) => lobby(input, 2).to_string(),
        (3, 2) => lobby(input, 12).to_string(),
        _ => panic!("unsupported 2025 day {day} part {part}"),
    }
}

fn secret_entrance(input: &str, count_clicks: bool) -> u64 {
    let mut position = 50_i32;
    let mut zeros = 0;
    for rotation in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let (direction, amount) = rotation.split_at(1);
        let amount: u64 = amount.parse().expect("rotation must be a nonnegative integer");
        let remainder = (amount % 100) as i32;
        let (next, remainder_hits_zero) = match direction {
            "L" => (position - remainder, position > 0 && remainder >= position),
            "R" => (position + remainder, position + remainder >= 100),
            _ => panic!("unknown dial direction: {direction}"),
        };
        position = next.rem_euclid(100);
        zeros += if count_clicks {
            amount / 100 + u64::from(remainder_hits_zero)
        } else {
            u64::from(position == 0)
        };
    }
    zeros
}

fn gift_shop(input: &str, allow_more_copies: bool) -> u128 {
    input
        .split(',')
        .map(str::trim)
        .filter(|range| !range.is_empty())
        .map(|range| {
            let (start, end) = range.split_once('-').expect("expected an ID range");
            let start: u64 = start.trim().parse().expect("invalid start ID");
            let end: u64 = end.trim().parse().expect("invalid end ID");
            (start..=end)
                .filter(|id| {
                    let text = id.to_string();
                    let digits = text.as_bytes();
                    let half = digits.len() / 2;
                    if allow_more_copies {
                        (1..=half).any(|width| {
                            digits.len() % width == 0
                                && digits.chunks_exact(width).all(|chunk| chunk == &digits[..width])
                        })
                    } else {
                        digits[..half] == digits[half..]
                    }
                })
                .map(u128::from)
                .sum::<u128>()
        })
        .sum()
}

fn lobby(input: &str, batteries: usize) -> u64 {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|bank| max_joltage(bank.as_bytes(), batteries))
        .sum()
}

fn max_joltage(bank: &[u8], batteries: usize) -> u64 {
    assert!(bank.len() >= batteries, "battery bank is too short");
    assert!(bank.iter().all(u8::is_ascii_digit), "invalid battery digit");
    let mut start = 0;
    let mut joltage = 0;
    for needed in (1..=batteries).rev() {
        // Leave enough digits for the rest. On ties, the first leaves more choices.
        let mut best = start;
        for i in start..=bank.len() - needed {
            if bank[i] > bank[best] {
                best = i;
            }
            if bank[best] == b'9' {
                break;
            }
        }
        joltage = joltage * 10 + u64::from(bank[best] - b'0');
        start = best + 1;
    }
    joltage
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_entrance_sample() {
        let input = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82";
        assert_eq!(solve(1, 1, input), "3");
        assert_eq!(solve(1, 2, input), "6");
    }

    #[test]
    fn dial_counts_full_turns_but_not_starting_at_zero() {
        let input = "L50\r\nL1\r\nR101\r\nL200\r\nR1\r\n";
        assert_eq!(solve(1, 1, input), "3");
        assert_eq!(solve(1, 2, input), "5");
    }

    #[test]
    fn gift_shop_sample() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
                     1698522-1698528,446443-446449,38593856-38593862,565653-565659,\
                     824824821-824824827,2121212118-2121212124\n";
        assert_eq!(solve(2, 1, input), "1227775554");
        assert_eq!(solve(2, 2, input), "4174379265");
    }

    #[test]
    fn repeated_ids_are_counted_once_per_range() {
        let input = "0-9,111-111,1111-1111,1212-1212";
        assert_eq!(solve(2, 1, input), "2323");
        assert_eq!(solve(2, 2, input), "2434");
    }

    #[test]
    fn lobby_sample() {
        let input = "987654321111111\n811111111111119\n234234234234278\n818181911112111";
        assert_eq!(solve(3, 1, input), "357");
        assert_eq!(solve(3, 2, input), "3121910778619");
    }

    #[test]
    fn lobby_preserves_order_and_leaves_enough_batteries() {
        assert_eq!(solve(3, 1, "9890\n129\n00"), "128");
        assert_eq!(solve(3, 2, "012345678901"), "12345678901");
    }

    #[test]
    fn bundled_inputs() {
        let cases = [
            (
                1,
                include_str!("data/2025_1_solution1_solution2_secret_entrance.txt"),
                "995",
                "5847",
            ),
            (
                2,
                include_str!("data/2025_2_solution1_solution2_gift_shop.txt"),
                "38310256125",
                "58961152806",
            ),
            (3, include_str!("data/2025_3_lobby.txt"), "17301", "172162399742349"),
        ];
        for (day, input, part_one, part_two) in cases {
            assert_eq!(solve(day, 1, input), part_one, "day {day}, part 1");
            assert_eq!(solve(day, 2, input), part_two, "day {day}, part 2");
        }
    }
}

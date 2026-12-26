pub fn solve(day: u8, part: u8, input: &str) -> i128 {
    match (day, part) {
        (1, 1 | 2) => secret_entrance(input, part == 2),
        (2, 1 | 2) => gift_shop(input, part == 2),
        (3, 1) => lobby(input, 2),
        (3, 2) => lobby(input, 12),
        _ => unreachable!("unsupported day or part"),
    }
}

fn secret_entrance(input: &str, count_clicks: bool) -> i128 {
    let mut position = 50;
    let mut count = 0;

    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let (direction, distance) = line.split_at(1);
        let distance: i128 = distance.parse().unwrap();
        let remainder = distance % 100;
        let end = match direction {
            "L" => position - remainder,
            "R" => position + remainder,
            _ => unreachable!("invalid dial direction"),
        };

        if count_clicks {
            // Every full turn hits zero once. The remaining clicks may hit it once more.
            let crosses_zero = match direction {
                "L" => position != 0 && end <= 0,
                _ => end >= 100,
            };
            count += distance / 100 + i128::from(crosses_zero);
        }
        position = end.rem_euclid(100);
        if !count_clicks && position == 0 {
            count += 1;
        }
    }
    count
}

fn gift_shop(input: &str, allow_more_repeats: bool) -> i128 {
    input
        .trim()
        .split(',')
        .map(|range| {
            let (start, end) = range.split_once('-').unwrap();
            let start: i128 = start.trim().parse().unwrap();
            let end: i128 = end.trim().parse().unwrap();
            (start..=end)
                .filter(|id| {
                    let id = id.to_string();
                    let digits = id.as_bytes();
                    let half = digits.len() / 2;
                    if allow_more_repeats {
                        (1..=half).any(|width| {
                            digits.len() % width == 0
                                && digits
                                    .chunks_exact(width)
                                    .all(|chunk| chunk == &digits[..width])
                        })
                    } else {
                        digits[..half] == digits[half..]
                    }
                })
                .sum::<i128>()
        })
        .sum()
}

fn lobby(input: &str, batteries: usize) -> i128 {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let bank = line.as_bytes();
            let mut start = 0;
            let mut joltage = 0;
            for remaining in (1..=batteries).rev() {
                // Leave enough digits for the rest, and keep the first on ties.
                let mut best = start;
                for index in start + 1..=bank.len() - remaining {
                    if bank[index] > bank[best] {
                        best = index;
                    }
                }
                joltage = 10 * joltage + i128::from(bank[best] - b'0');
                start = best + 1;
            }
            joltage
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn secret_entrance_examples() {
        let input = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82";
        assert_eq!(solve(1, 1, input), 3);
        assert_eq!(solve(1, 2, input), 6);
        assert_eq!(solve(1, 2, "R1000"), 10);
        assert_eq!(solve(1, 2, "L50\r\nL100\r\nL1"), 2);
    }

    #[test]
    fn gift_shop_examples() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
                     1698522-1698528,446443-446449,38593856-38593862,565653-565659,\
                     824824821-824824827,2121212118-2121212124";
        assert_eq!(solve(2, 1, input), 1_227_775_554);
        assert_eq!(solve(2, 2, input), 4_174_379_265);
        assert_eq!(solve(2, 1, "111-111,1111-1111"), 1_111);
        assert_eq!(solve(2, 2, "111-111,1111-1111"), 1_222);
    }

    #[test]
    fn lobby_examples() {
        let input = "987654321111111\n811111111111119\n234234234234278\n818181911112111";
        assert_eq!(solve(3, 1, input), 357);
        assert_eq!(solve(3, 2, input), 3_121_910_778_619);
        assert_eq!(solve(3, 1, "990"), 99);
        assert_eq!(solve(3, 2, "123456789123"), 123_456_789_123);
    }

    #[test]
    fn bundled_inputs() {
        let day1 = include_str!("data/2025_1_solution1_solution2_secret_entrance.txt");
        let day2 = include_str!("data/2025_2_solution1_solution2_gift_shop.txt");
        let day3 = include_str!("data/2025_3_lobby.txt");
        assert_eq!(solve(1, 1, day1), 995);
        assert_eq!(solve(1, 2, day1), 5_847);
        assert_eq!(solve(2, 1, day2), 38_310_256_125);
        assert_eq!(solve(2, 2, day2), 58_961_152_806);
        assert_eq!(solve(3, 1, day3), 17_301);
        assert_eq!(solve(3, 2, day3), 172_162_399_742_349);
    }
}

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    let answer = match (day, part) {
        (1, 1 | 2) => secret_entrance(input, part == 2),
        (2, 1 | 2) => gift_shop(input, part == 2),
        (3, 1) => lobby(input, 2),
        (3, 2) => lobby(input, 12),
        _ => return Err(format!("unsupported 2025 day {day} part {part}")),
    }?;
    Ok(answer.to_string())
}

fn secret_entrance(input: &str, count_clicks: bool) -> Result<u128, String> {
    let mut position = 50;
    let mut total = 0;
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (left, distance) = if let Some(distance) = line.strip_prefix('L') {
            (true, distance)
        } else if let Some(distance) = line.strip_prefix('R') {
            (false, distance)
        } else {
            return Err(format!("line {}: expected an L or R rotation", index + 1));
        };
        let distance: u64 = distance
            .parse()
            .map_err(|_| format!("line {}: invalid rotation distance", index + 1))?;
        let remainder = (distance % 100) as i32;
        if count_clicks {
            total += u128::from(distance / 100);
            // Every full turn hits zero once. Count a residual hit only after moving.
            let hits = if left {
                position > 0 && remainder >= position
            } else {
                position + remainder >= 100
            };
            total += u128::from(hits);
        }
        let delta = if left { -remainder } else { remainder };
        position = (position + delta).rem_euclid(100);
        if !count_clicks && position == 0 {
            total += 1;
        }
    }
    Ok(total)
}

fn gift_shop(input: &str, allow_more_than_twice: bool) -> Result<u128, String> {
    let input = input.trim();
    if input.is_empty() {
        return Ok(0);
    }
    let mut total = 0u128;
    for range in input.split(',') {
        let (start, end) = range
            .split_once('-')
            .ok_or_else(|| format!("expected an ID range, got {range:?}"))?;
        let start = parse_id(start)?;
        let end = parse_id(end)?;
        if start > end {
            return Err(format!("reversed ID range: {range:?}"));
        }
        for id in start..=end {
            let text = id.to_string();
            let digits = text.as_bytes();
            let len = digits.len();
            let invalid = if allow_more_than_twice {
                (1..=len / 2).any(|width| {
                    len % width == 0
                        && digits.chunks_exact(width).all(|chunk| chunk == &digits[..width])
                })
            } else {
                len % 2 == 0 && digits[..len / 2] == digits[len / 2..]
            };
            if invalid {
                total = total
                    .checked_add(u128::from(id))
                    .ok_or_else(|| "ID sum exceeds u128".to_string())?;
            }
        }
    }
    Ok(total)
}

fn parse_id(text: &str) -> Result<u64, String> {
    text.trim()
        .parse()
        .map_err(|_| format!("invalid ID: {text:?}"))
}

fn lobby(input: &str, count: usize) -> Result<u128, String> {
    let mut total = 0;
    for (index, line) in input.lines().enumerate() {
        let digits = line.trim().as_bytes();
        if digits.is_empty() {
            continue;
        }
        if digits.len() < count || !digits.iter().all(u8::is_ascii_digit) {
            return Err(format!(
                "line {}: expected at least {count} digits",
                index + 1
            ));
        }
        let mut start = 0;
        let mut joltage = 0;
        for needed in (1..=count).rev() {
            let end = digits.len() - needed;
            let mut best = start;
            // Keep the first maximum so later selections have the largest suffix.
            for i in start..=end {
                if digits[i] > digits[best] {
                    best = i;
                }
                if digits[best] == b'9' {
                    break;
                }
            }
            joltage = 10 * joltage + u128::from(digits[best] - b'0');
            start = best + 1;
        }
        total += joltage;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::solve;

    fn assert_parts(day: u8, input: &str, expected: [&str; 2]) {
        assert_eq!(solve(day, 1, input).unwrap(), expected[0]);
        assert_eq!(solve(day, 2, input).unwrap(), expected[1]);
    }

    #[test]
    fn secret_entrance_example() {
        assert_parts(
            1,
            "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82",
            ["3", "6"],
        );
    }

    #[test]
    fn counts_zero_on_arrival_but_not_when_leaving() {
        assert_parts(1, "R50\r\nR0\r\nL1\r\nR1\r\nR200\r\nL201", ["4", "6"]);
    }

    #[test]
    fn gift_shop_example() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,\
                     446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
        assert_parts(2, input, ["1227775554", "4174379265"]);
    }

    #[test]
    fn tries_each_period_and_counts_an_id_only_once() {
        assert_parts(2, "1212-1212,121212-121212,1111-1111,1-1", ["2323", "123535"]);
    }

    #[test]
    fn lobby_example() {
        let input = "987654321111111\n811111111111119\n234234234234278\n818181911112111";
        assert_parts(3, input, ["357", "3121910778619"]);
        assert_eq!(solve(3, 1, "9198").unwrap(), "99");
    }

    #[test]
    fn bundled_inputs() {
        assert_parts(
            1,
            include_str!("data/2025_1_solution1_solution2_secret_entrance.txt"),
            ["995", "5847"],
        );
        assert_parts(
            2,
            include_str!("data/2025_2_solution1_solution2_gift_shop.txt"),
            ["38310256125", "58961152806"],
        );
        assert_parts(
            3,
            include_str!("data/2025_3_lobby.txt"),
            ["17301", "172162399742349"],
        );
    }

    #[test]
    fn rejects_invalid_requests_and_inputs() {
        assert!(solve(4, 1, "").is_err());
        assert!(solve(1, 3, "").is_err());
        assert!(solve(1, 1, "X20").is_err());
        assert!(solve(1, 2, "L-1").is_err());
        assert!(solve(2, 1, "2-1").is_err());
        assert!(solve(2, 2, "1-x").is_err());
        assert!(solve(3, 1, "1x2").is_err());
        assert!(solve(3, 2, "123").is_err());
    }
}

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    let answer = match (day, part) {
        (1, 1 | 2) => secret_entrance(input, part == 2),
        (2, 1 | 2) => gift_shop(input, part == 2),
        (3, 1) => lobby(input, 2),
        (3, 2) => lobby(input, 12),
        _ => return Err(format!("unsupported 2025 day {day}, part {part}")),
    }?;
    Ok(answer.to_string())
}

fn secret_entrance(input: &str, count_clicks: bool) -> Result<u128, String> {
    let mut position = 50;
    let mut count = 0;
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
            return Err(format!("invalid dial direction on line {}", index + 1));
        };
        let distance: u64 = distance
            .parse()
            .map_err(|_| format!("invalid rotation on line {}", index + 1))?;
        let remainder = distance % 100;
        let crosses_zero = if left {
            position > 0 && remainder >= position
        } else {
            position + remainder >= 100
        };
        position = if left {
            (position + 100 - remainder) % 100
        } else {
            (position + remainder) % 100
        };
        count += if count_clicks {
            u128::from(distance / 100) + u128::from(crosses_zero)
        } else {
            u128::from(position == 0)
        };
    }
    Ok(count)
}

fn gift_shop(input: &str, any_repetition: bool) -> Result<u128, String> {
    let mut sum = 0u128;
    for range in input.trim().split(',') {
        let (start, end) = range
            .split_once('-')
            .ok_or_else(|| format!("invalid ID range: {range:?}"))?;
        let start = start
            .trim()
            .parse::<u64>()
            .map_err(|_| format!("invalid ID range: {range:?}"))?;
        let end = end
            .trim()
            .parse::<u64>()
            .map_err(|_| format!("invalid ID range: {range:?}"))?;
        if start > end {
            return Err(format!("reversed ID range: {range:?}"));
        }
        for id in start..=end {
            if is_repeated_id(id.to_string().as_bytes(), any_repetition) {
                sum = sum
                    .checked_add(u128::from(id))
                    .ok_or("invalid ID sum overflowed")?;
            }
        }
    }
    Ok(sum)
}

fn is_repeated_id(digits: &[u8], any_repetition: bool) -> bool {
    let len = digits.len();
    if !any_repetition {
        return len % 2 == 0 && digits[..len / 2] == digits[len / 2..];
    }
    (1..=len / 2).any(|width| {
        len % width == 0 && digits.chunks_exact(width).all(|chunk| chunk == &digits[..width])
    })
}

fn lobby(input: &str, width: usize) -> Result<u128, String> {
    let mut sum = 0;
    for (index, line) in input.lines().enumerate() {
        let bank = line.trim().as_bytes();
        if bank.is_empty() {
            continue;
        }
        if bank.len() < width || !bank.iter().all(u8::is_ascii_digit) {
            return Err(format!("invalid battery bank on line {}", index + 1));
        }

        let mut start = 0;
        let mut joltage = 0;
        for needed in (1..=width).rev() {
            // Leave room for the remaining digits and keep the first maximum on ties.
            let end = bank.len() - needed;
            let mut best = start;
            for i in start..=end {
                if bank[i] > bank[best] {
                    best = i;
                }
                if bank[best] == b'9' {
                    break;
                }
            }
            joltage = joltage * 10 + u128::from(bank[best] - b'0');
            start = best + 1;
        }
        sum += joltage;
    }
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn secret_entrance_sample() {
        let sample = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82";
        assert_eq!(solve(1, 1, sample).unwrap(), "3");
        assert_eq!(solve(1, 2, sample).unwrap(), "6");
    }

    #[test]
    fn dial_counts_full_turns_but_not_starting_position() {
        let input = "L50\r\nL1\r\nR1\r\nR200\r\nL201\r\n";
        assert_eq!(solve(1, 1, input).unwrap(), "3");
        assert_eq!(solve(1, 2, input).unwrap(), "6");
    }

    #[test]
    fn gift_shop_sample() {
        let sample = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
                      1698522-1698528,446443-446449,38593856-38593862,565653-565659,\
                      824824821-824824827,2121212118-2121212124";
        assert_eq!(solve(2, 1, sample).unwrap(), "1227775554");
        assert_eq!(solve(2, 2, sample).unwrap(), "4174379265");
    }

    #[test]
    fn gift_shop_counts_each_invalid_id_once_per_range() {
        let input = "99-99, 111-111, 1111-1111\n";
        assert_eq!(solve(2, 1, input).unwrap(), "1210");
        assert_eq!(solve(2, 2, input).unwrap(), "1321");
    }

    #[test]
    fn lobby_sample() {
        let sample = "987654321111111\n811111111111119\n234234234234278\n818181911112111";
        assert_eq!(solve(3, 1, sample).unwrap(), "357");
        assert_eq!(solve(3, 2, sample).unwrap(), "3121910778619");
    }

    #[test]
    fn malformed_inputs_return_errors() {
        assert!(solve(1, 1, "Q12").is_err());
        assert!(solve(1, 2, "R-1").is_err());
        assert!(solve(2, 1, "6-2").is_err());
        assert!(solve(2, 2, "5-five").is_err());
        assert!(solve(3, 1, "1x").is_err());
        assert!(solve(3, 2, "123").is_err());
        assert!(solve(4, 1, "").is_err());
        assert!(solve(1, 3, "").is_err());
    }
}

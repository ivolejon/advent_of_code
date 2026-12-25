pub fn solve(day: u32, part: u32, input: &str) -> Result<String, String> {
    match (day, part) {
        (1, 1 | 2) => dial_password(part, input).map(|answer| answer.to_string()),
        (2, 1 | 2) => sum_invalid_ids(part, input).map(|answer| answer.to_string()),
        _ => Err(format!("unsupported day/part: {day}/{part}")),
    }
}

fn dial_password(part: u32, input: &str) -> Result<u128, String> {
    const DIAL_SIZE: u64 = 100;
    let mut position = 50;
    let mut landings = 0;
    let mut clicks = 0;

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
            return Err(format!("invalid rotation on line {}: {line:?}", index + 1));
        };
        let distance: u64 = distance
            .parse()
            .map_err(|_| format!("invalid distance on line {}: {distance:?}", index + 1))?;
        let remainder = distance % DIAL_SIZE;
        // Each full turn hits zero once. The residual rotation must reach
        // zero on a click; already being at zero is not itself a click.
        clicks += u128::from(distance / DIAL_SIZE);
        if left {
            clicks += u128::from(position != 0 && remainder >= position);
            position = (position + DIAL_SIZE - remainder) % DIAL_SIZE;
        } else {
            clicks += u128::from(position + remainder >= DIAL_SIZE);
            position = (position + remainder) % DIAL_SIZE;
        }
        landings += u128::from(position == 0);
    }

    Ok(if part == 1 { landings } else { clicks })
}

fn sum_invalid_ids(part: u32, input: &str) -> Result<u128, String> {
    let input = input.trim();
    if input.is_empty() {
        return Ok(0);
    }
    let mut sum = 0u128;
    for range in input.split(',').map(str::trim) {
        let (start, end) = range
            .split_once('-')
            .ok_or_else(|| format!("invalid ID range: {range:?}"))?;
        let start = start
            .trim()
            .parse::<u64>()
            .map_err(|_| format!("invalid start of ID range: {range:?}"))?;
        let end = end
            .trim()
            .parse::<u64>()
            .map_err(|_| format!("invalid end of ID range: {range:?}"))?;
        if start > end {
            return Err(format!("reversed ID range: {range:?}"));
        }
        for id in start..=end {
            let digits = id.to_string();
            let digits = digits.as_bytes();
            let half = digits.len() / 2;
            let invalid = if part == 1 {
                digits[..half] == digits[half..]
            } else {
                (1..=half).any(|width| {
                    digits.len() % width == 0
                        && digits.chunks_exact(width).all(|chunk| chunk == &digits[..width])
                })
            };
            if invalid {
                sum = sum
                    .checked_add(u128::from(id))
                    .ok_or_else(|| "invalid-ID sum overflowed".to_string())?;
            }
        }
    }
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn secret_entrance_example() {
        let input = "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82";
        assert_eq!(solve(1, 1, input).unwrap(), "3");
        assert_eq!(solve(1, 2, input).unwrap(), "6");
    }

    #[test]
    fn secret_entrance_full_turns_from_zero() {
        let input = "R50\r\nL100\r\nL1\r\nR101\r\nR1\r\n";
        assert_eq!(solve(1, 1, input).unwrap(), "3");
        assert_eq!(solve(1, 2, input).unwrap(), "4");
    }

    #[test]
    fn gift_shop_example() {
        let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
                     1698522-1698528,446443-446449,38593856-38593862,\
                     565653-565659,824824821-824824827,2121212118-2121212124\n";
        assert_eq!(solve(2, 1, input).unwrap(), "1227775554");
        assert_eq!(solve(2, 2, input).unwrap(), "4174379265");
    }

    #[test]
    fn gift_shop_counts_each_invalid_id_once_per_range() {
        let input = "111-111,1111-1111,1212-1212,12121-12121";
        assert_eq!(solve(2, 1, input).unwrap(), "2323");
        assert_eq!(solve(2, 2, input).unwrap(), "2434");
    }

    #[test]
    fn malformed_input_is_reported() {
        for (day, input) in [(1, "X10"), (1, "L-10"), (2, "12-11"), (2, "1-?")] {
            assert!(solve(day, 1, input).is_err());
        }
    }

    #[test]
    fn real_inputs() {
        let dial = include_str!("data/2025_1_solution1_solution2_secret_entrance.txt");
        assert_eq!(solve(1, 1, dial).unwrap(), "995");
        assert_eq!(solve(1, 2, dial).unwrap(), "5847");
        let ids = include_str!("data/2025_2_solution1_solution2_gift_shop.txt");
        assert_eq!(solve(2, 1, ids).unwrap(), "38310256125");
        assert_eq!(solve(2, 2, ids).unwrap(), "58961152806");
    }
}

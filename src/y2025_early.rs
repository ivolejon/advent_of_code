use std::collections::HashSet;

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    if !(1..=2).contains(&part) {
        return Err(format!("unsupported part: {part}"));
    }
    let answer = match day {
        1 => secret_entrance(input, part)?,
        2 => gift_shop(input, part)?,
        3 => lobby(input, if part == 1 { 2 } else { 12 })?,
        4 => printing_department(input, part)?,
        5 => cafeteria(input, part)?,
        _ => return Err(format!("unsupported 2025 day: {day}")),
    };
    Ok(answer.to_string())
}

fn rows(input: &str) -> impl Iterator<Item = &str> {
    input.lines().map(str::trim).filter(|line| !line.is_empty())
}

fn number(text: &str) -> Result<u64, String> {
    text.trim()
        .parse()
        .map_err(|_| format!("invalid number: {text:?}"))
}

fn interval(text: &str) -> Result<(u64, u64), String> {
    let (start, end) = text
        .split_once('-')
        .ok_or_else(|| format!("invalid range: {text:?}"))?;
    let (start, end) = (number(start)?, number(end)?);
    if start > end {
        return Err(format!("reversed range: {text:?}"));
    }
    Ok((start, end))
}

fn secret_entrance(input: &str, part: u8) -> Result<u128, String> {
    let mut position = 50;
    let mut total = 0;
    for rotation in rows(input) {
        let (left, distance) = if let Some(distance) = rotation.strip_prefix('L') {
            (true, number(distance)?)
        } else if let Some(distance) = rotation.strip_prefix('R') {
            (false, number(distance)?)
        } else {
            return Err(format!("invalid rotation: {rotation:?}"));
        };
        let remainder = distance % 100;
        let crosses = if left {
            position != 0 && remainder >= position
        } else {
            position + remainder >= 100
        };
        position = if left {
            (position + 100 - remainder) % 100
        } else {
            (position + remainder) % 100
        };
        total += if part == 1 {
            u128::from(position == 0)
        } else {
            u128::from(distance / 100) + u128::from(crosses)
        };
    }
    Ok(total)
}

fn gift_shop(input: &str, part: u8) -> Result<u128, String> {
    let mut total = 0;
    for range in input.split(',').filter(|range| !range.trim().is_empty()) {
        let (start, end) = interval(range)?;
        for id in start..=end {
            let digits = id.to_string();
            let bytes = digits.as_bytes();
            let repeats = |size| {
                bytes.len() % size == 0 && bytes.chunks_exact(size).all(|s| s == &bytes[..size])
            };
            let invalid = if part == 1 {
                bytes.len() % 2 == 0 && repeats(bytes.len() / 2)
            } else {
                (1..=bytes.len() / 2).any(repeats)
            };
            if invalid {
                total += u128::from(id);
            }
        }
    }
    Ok(total)
}

fn lobby(input: &str, count: usize) -> Result<u128, String> {
    let mut total = 0;
    for bank in rows(input) {
        let digits = bank.as_bytes();
        if digits.len() < count || !digits.iter().all(u8::is_ascii_digit) {
            return Err(format!("invalid battery bank: {bank:?}"));
        }
        let mut start = 0;
        let mut joltage = 0;
        for remaining in (1..=count).rev() {
            // Pick the first largest digit that leaves enough digits to finish.
            let window = &digits[start..=digits.len() - remaining];
            let mut best = 0;
            for i in 1..window.len() {
                if window[i] > window[best] {
                    best = i;
                }
            }
            joltage = joltage * 10 + u128::from(window[best] - b'0');
            start += best + 1;
        }
        total += joltage;
    }
    Ok(total)
}

fn printing_department(input: &str, part: u8) -> Result<u128, String> {
    let mut grid: Vec<Vec<u8>> = rows(input).map(|row| row.as_bytes().to_vec()).collect();
    let height = grid.len();
    let width = grid.first().map_or(0, Vec::len);
    if grid
        .iter()
        .any(|row| row.len() != width || row.iter().any(|&cell| cell != b'.' && cell != b'@'))
    {
        return Err("expected a rectangular grid of '.' and '@'".into());
    }

    let mut total = 0;
    let mut accessible = Vec::new();
    loop {
        for row in 0..height {
            for col in 0..width {
                if grid[row][col] != b'@' {
                    continue;
                }
                // Count within the surrounding square, including the center roll.
                let mut rolls = 0;
                for nearby in &grid[row.saturating_sub(1)..(row + 2).min(height)] {
                    rolls += nearby[col.saturating_sub(1)..(col + 2).min(width)]
                        .iter()
                        .filter(|&&cell| cell == b'@')
                        .count();
                }
                if rolls <= 4 {
                    accessible.push((row, col));
                }
            }
        }
        total += accessible.len() as u128;
        if part == 1 || accessible.is_empty() {
            return Ok(total);
        }
        for (row, col) in accessible.drain(..) {
            grid[row][col] = b'.';
        }
    }
}

fn cafeteria(input: &str, part: u8) -> Result<u128, String> {
    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let mut fresh = HashSet::new();
    let mut reading_ids = false;
    for row in rows(input) {
        if !reading_ids && row.contains('-') {
            ranges.push(interval(row)?);
        } else {
            reading_ids = true;
            let id = number(row)?;
            if part == 1 && ranges.iter().any(|&(start, end)| start <= id && id <= end) {
                fresh.insert(id);
            }
        }
    }
    if part == 1 {
        return Ok(fresh.len() as u128);
    }

    ranges.sort_unstable();
    let mut total = 0;
    let mut merged: Option<(u64, u64)> = None;
    for (start, end) in ranges {
        if let Some((low, high)) = merged {
            if start <= high {
                merged = Some((low, high.max(end)));
                continue;
            }
            total += u128::from(high) - u128::from(low) + 1;
        }
        merged = Some((start, end));
    }
    if let Some((low, high)) = merged {
        total += u128::from(high) - u128::from(low) + 1;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::solve;

    fn answers(day: u8, input: &str, first: &str, second: &str) {
        assert_eq!(solve(day, 1, input).unwrap(), first);
        assert_eq!(solve(day, 2, input).unwrap(), second);
    }

    #[test]
    fn secret_entrance() {
        answers(
            1,
            "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82",
            "3",
            "6",
        );
        answers(1, "R50\r\nL200\r\nL1\r\nR1", "3", "4");
    }

    #[test]
    fn gift_shop() {
        answers(
            2,
            "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
             1698522-1698528,446443-446449,38593856-38593862,565653-565659,\
             824824821-824824827,2121212118-2121212124",
            "1227775554",
            "4174379265",
        );
        answers(2, "111-111,111111-111111", "111111", "111222");
    }

    #[test]
    fn lobby() {
        answers(
            3,
            "987654321111111\n811111111111119\n234234234234278\n818181911112111",
            "357",
            "3121910778619",
        );
    }

    #[test]
    fn printing_department() {
        answers(
            4,
            "..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n\
             .@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.",
            "13",
            "43",
        );
        answers(4, "@@@\n@@@", "4", "6");
    }

    #[test]
    fn cafeteria() {
        answers(
            5,
            "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32",
            "3",
            "14",
        );
        answers(
            5,
            "0-18446744073709551615\n\n9\n9",
            "1",
            "18446744073709551616",
        );
    }

    #[test]
    fn reports_bad_input() {
        for (day, part, input) in [
            (6, 1, ""),
            (1, 3, ""),
            (1, 2, "X9"),
            (2, 1, "10-9"),
            (3, 2, "99"),
            (4, 2, "@@\n@"),
            (5, 1, "1-2\n\noops"),
        ] {
            assert!(solve(day, part, input).is_err());
        }
    }
}

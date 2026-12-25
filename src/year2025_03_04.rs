pub fn solve(day: u32, part: u32, input: &str) -> Result<String, String> {
    match (day, part) {
        (3, 1) => lobby(input, 2).map(|total| total.to_string()),
        (3, 2) => lobby(input, 12).map(|total| total.to_string()),
        (4, 1 | 2) => printing_department(input, part == 2).map(|total| total.to_string()),
        _ => Err(format!("unsupported 2025 day {day}, part {part}")),
    }
}

fn lobby(input: &str, batteries: usize) -> Result<u64, String> {
    let mut total = 0u64;
    for (line, bank) in input.lines().enumerate() {
        let bank = bank.as_bytes();
        if bank.is_empty() {
            continue;
        }
        if bank.len() < batteries || !bank.iter().all(u8::is_ascii_digit) {
            return Err(format!("invalid battery bank on line {}", line + 1));
        }

        let mut start = 0;
        let mut joltage = 0u64;
        for remaining in (1..=batteries).rev() {
            // Pick the first maximum that still leaves enough digits to the right.
            let end = bank.len() - remaining;
            let mut best = start;
            for i in start..=end {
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
        total = total
            .checked_add(joltage)
            .ok_or_else(|| "total joltage exceeds u64".to_string())?;
    }
    Ok(total)
}

fn printing_department(input: &str, repeat: bool) -> Result<usize, String> {
    let mut grid = Vec::new();
    let mut width = None;
    for (line, row) in input.lines().enumerate() {
        if row.is_empty()
            || row.len() != *width.get_or_insert(row.len())
            || !row.bytes().all(|cell| matches!(cell, b'.' | b'@'))
        {
            return Err(format!("invalid printing grid on line {}", line + 1));
        }
        grid.push(row.as_bytes().to_vec());
    }
    let Some(width) = width else {
        return Ok(0);
    };
    let height = grid.len();
    let mut accessible = Vec::new();
    let mut total = 0;
    loop {
        for (r, row) in grid.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell != b'@' {
                    continue;
                }
                let mut rolls = 0;
                for neighbor_row in &grid[r.saturating_sub(1)..=(r + 1).min(height - 1)] {
                    rolls += neighbor_row[c.saturating_sub(1)..=(c + 1).min(width - 1)]
                        .iter()
                        .filter(|&&neighbor| neighbor == b'@')
                        .count();
                }
                // The count includes the roll itself, so fewer than four neighbors means <= 4.
                if rolls <= 4 {
                    accessible.push((r, c));
                }
            }
        }
        total += accessible.len();
        if !repeat || accessible.is_empty() {
            return Ok(total);
        }
        for (r, c) in accessible.drain(..) {
            grid[r][c] = b'.';
        }
    }
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn lobby_sample() {
        let input = "987654321111111\n811111111111119\n234234234234278\n818181911112111\n";
        assert_eq!(solve(3, 1, input).unwrap(), "357");
        assert_eq!(solve(3, 2, input).unwrap(), "3121910778619");
    }

    #[test]
    fn lobby_preserves_order_and_prefers_earlier_ties() {
        assert_eq!(solve(3, 1, "198\n991\n19\n").unwrap(), "216");
        assert!(solve(3, 1, "42x").is_err());
        assert!(solve(3, 2, "123").is_err());
    }

    #[test]
    fn printing_department_sample() {
        let input = concat!(
            "..@@.@@@@.\n",
            "@@@.@.@.@@\n",
            "@@@@@.@.@@\n",
            "@.@@@@..@.\n",
            "@@.@@@@.@@\n",
            ".@@@@@@@.@\n",
            ".@.@.@.@@@\n",
            "@.@@@.@@@@\n",
            ".@@@@@@@@.\n",
            "@.@.@@@.@.\n",
        );
        assert_eq!(solve(4, 1, input).unwrap(), "13");
        assert_eq!(solve(4, 2, input).unwrap(), "43");
    }

    #[test]
    fn printing_department_rectangular_crlf_and_invalid_grid() {
        let input = "@@@\r\n@@@\r\n";
        assert_eq!(solve(4, 1, input).unwrap(), "4");
        assert_eq!(solve(4, 2, input).unwrap(), "6");
        assert!(solve(4, 2, "@@\n@\n").is_err());
    }
}

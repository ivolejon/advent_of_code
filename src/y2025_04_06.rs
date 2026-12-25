use std::collections::HashSet;

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    match (day, part) {
        (4, 1 | 2) => printing_department(input, part == 2).map(|total| total.to_string()),
        (5, 1 | 2) => cafeteria(input, part == 2).map(|total| total.to_string()),
        (6, 1 | 2) => trash_compactor(input, part == 2).map(|total| total.to_string()),
        _ => Err(format!("unsupported 2025 day {day}, part {part}")),
    }
}

fn printing_department(input: &str, remove: bool) -> Result<usize, String> {
    let mut grid: Vec<_> = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    let height = grid.len();
    let width = grid.first().map_or(0, Vec::len);
    if width == 0
        || grid
            .iter()
            .any(|row| row.len() != width || row.iter().any(|&cell| !matches!(cell, b'.' | b'@')))
    {
        return Err("expected a nonempty rectangular grid of '.' and '@'".into());
    }

    let mut removed = 0;
    loop {
        let mut accessible = Vec::new();
        for (r, row) in grid.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell != b'@' {
                    continue;
                }
                // The neighborhood includes the center, so fewer than four neighbors
                // means fewer than five rolls in this clipped rectangle.
                let mut rolls = 0;
                for neighbor_row in &grid[r.saturating_sub(1)..=(r + 1).min(height - 1)] {
                    rolls += neighbor_row[c.saturating_sub(1)..=(c + 1).min(width - 1)]
                        .iter()
                        .filter(|&&neighbor| neighbor == b'@')
                        .count();
                }
                if rolls < 5 {
                    accessible.push((r, c));
                }
            }
        }
        removed += accessible.len();
        if !remove || accessible.is_empty() {
            return Ok(removed);
        }
        for (r, c) in accessible {
            grid[r][c] = b'.';
        }
    }
}

fn cafeteria(input: &str, count_ranges: bool) -> Result<u128, String> {
    fn parse_id(text: &str) -> Result<u64, String> {
        text.parse().map_err(|_| format!("invalid ID: {text:?}"))
    }

    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let mut ingredients = HashSet::new();
    let mut reading_ingredients = false;
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        match (reading_ingredients, line.split_once('-')) {
            (false, Some((start, end))) => {
                let (start, end) = (parse_id(start)?, parse_id(end)?);
                if start > end {
                    return Err(format!("reversed ID range: {line}"));
                }
                ranges.push((start, end));
            }
            _ => {
                reading_ingredients = true;
                ingredients.insert(parse_id(line)?);
            }
        }
    }
    ranges.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (start, end) in ranges {
        match merged.last_mut() {
            Some((_, last_end)) if start <= *last_end => *last_end = (*last_end).max(end),
            _ => merged.push((start, end)),
        }
    }
    if count_ranges {
        return Ok(merged
            .iter()
            .map(|&(start, end)| u128::from(end) - u128::from(start) + 1)
            .sum());
    }
    Ok(ingredients
        .iter()
        .filter(|&&id| {
            let after = merged.partition_point(|&(start, _)| start <= id);
            after > 0 && id <= merged[after - 1].1
        })
        .count() as u128)
}

#[derive(Clone, Copy)]
enum Operation {
    Add,
    Multiply,
}

impl Operation {
    fn parse(symbol: &[u8]) -> Result<Self, String> {
        match symbol {
            b"+" => Ok(Self::Add),
            b"*" => Ok(Self::Multiply),
            _ => Err(format!("invalid operator: {:?}", String::from_utf8_lossy(symbol))),
        }
    }

    fn initial(self) -> i128 {
        match self {
            Self::Add => 0,
            Self::Multiply => 1,
        }
    }

    fn apply(self, left: i128, right: i128) -> Result<i128, String> {
        match self {
            Self::Add => left.checked_add(right),
            Self::Multiply => left.checked_mul(right),
        }
        .ok_or_else(|| "worksheet arithmetic overflow".into())
    }
}

fn worksheet_number(text: &str) -> Result<i128, String> {
    text.parse().map_err(|_| format!("invalid worksheet number: {text:?}"))
}

fn trash_compactor(input: &str, vertical: bool) -> Result<i128, String> {
    let lines: Vec<_> = input.lines().collect();
    let Some((operators, rows)) = lines.split_last() else {
        return Err("empty worksheet".into());
    };
    if rows.is_empty() || operators.trim().is_empty() {
        return Err("expected number rows followed by an operator row".into());
    }
    let mut total = 0;
    if !vertical {
        let operations: Vec<_> = operators
            .split_ascii_whitespace()
            .map(|op| Operation::parse(op.as_bytes()))
            .collect::<Result<_, _>>()?;
        let mut results: Vec<_> = operations.iter().map(|op| op.initial()).collect();
        for row in rows {
            let mut numbers = row.split_ascii_whitespace();
            for (op, result) in operations.iter().zip(&mut results) {
                let number = numbers.next().ok_or("not enough worksheet numbers in row")?;
                *result = op.apply(*result, worksheet_number(number)?)?;
            }
            if numbers.next().is_some() {
                return Err("too many worksheet numbers in row".into());
            }
        }
        for result in results {
            total = Operation::Add.apply(total, result)?;
        }
        return Ok(total);
    }

    if lines.iter().any(|line| !line.is_ascii()) {
        return Err("vertical worksheet must be ASCII".into());
    }
    fn at(line: &str, col: usize) -> u8 {
        line.as_bytes().get(col).copied().unwrap_or(b' ')
    }
    let width = lines.iter().map(|line| line.len()).max().unwrap_or(0);
    let separator = |col| lines.iter().all(|line| at(line, col) == b' ');
    let mut col = 0;
    let mut number = Vec::with_capacity(rows.len());
    while col < width {
        if separator(col) {
            col += 1;
            continue;
        }
        let op = Operation::parse(&[at(operators, col)])?;
        let start = col;
        while col < width && !separator(col) {
            col += 1;
        }
        // Each worksheet problem is separated by a blank column. Read its
        // numbers vertically, starting at its rightmost column.
        let mut result = op.initial();
        for digit_col in (start..col).rev() {
            if digit_col != start && at(operators, digit_col) != b' ' {
                return Err("expected a blank column between worksheet problems".into());
            }
            number.clear();
            number.extend(rows.iter().map(|row| at(row, digit_col)));
            let text = std::str::from_utf8(&number).map_err(|err| err.to_string())?;
            result = op.apply(result, worksheet_number(text.trim_matches(' '))?)?;
        }
        total = Operation::Add.apply(total, result)?;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::solve;

    fn both_parts(day: u8, input: &str, first: &str, second: &str) {
        assert_eq!(solve(day, 1, input).unwrap(), first);
        assert_eq!(solve(day, 2, input).unwrap(), second);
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
        both_parts(4, input, "13", "43");
    }

    #[test]
    fn printing_department_rectangular_crlf() {
        both_parts(4, "@@@\r\n@@@\r\n", "4", "6");
        assert!(solve(4, 2, "..\n.").is_err());
    }

    #[test]
    fn cafeteria_sample() {
        both_parts(5, "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32\n", "3", "14");
    }

    #[test]
    fn cafeteria_counts_distinct_ids_and_inclusive_range_endpoints() {
        both_parts(5, "3-5\n5-7\n4-4\n\n3\n3\n7\n8", "2", "5");
        assert_eq!(
            solve(5, 2, "0-18446744073709551615").unwrap(),
            "18446744073709551616"
        );
    }

    #[test]
    fn trash_compactor_sample_with_omitted_trailing_spaces() {
        let input = "123 328  51 64\n 45 64  387 23\n  6 98  215 314\n*   +   *   +\n";
        both_parts(6, input, "4277556", "3263827");
    }

    #[test]
    fn trash_compactor_vertical_width_can_exceed_first_row() {
        both_parts(6, "1\n23\n+", "24", "15");
    }
}

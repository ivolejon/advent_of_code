use std::collections::HashSet;

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    match (day, part) {
        (4, 1 | 2) => printing_department(input, part == 2).map(|total| total.to_string()),
        (5, 1 | 2) => cafeteria(input, part == 2).map(|total| total.to_string()),
        (6, 1 | 2) => trash_compactor(input, part == 2).map(|total| total.to_string()),
        _ => Err(format!("unsupported 2025 day {day} part {part}")),
    }
}

fn printing_department(input: &str, repeat: bool) -> Result<usize, String> {
    let mut grid: Vec<_> = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    let width = grid.first().map_or(0, Vec::len);
    if width == 0
        || grid
            .iter()
            .any(|row| row.len() != width || row.iter().any(|b| !matches!(b, b'@' | b'.')))
    {
        return Err("expected a rectangular grid of paper rolls".into());
    }

    let mut total = 0;
    loop {
        let mut accessible = Vec::new();
        for (r, row) in grid.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell != b'@' {
                    continue;
                }
                let mut rolls = 0;
                for neighbor_row in &grid[r.saturating_sub(1)..=(r + 1).min(grid.len() - 1)] {
                    for &neighbor in &neighbor_row[c.saturating_sub(1)..=(c + 1).min(width - 1)] {
                        rolls += usize::from(neighbor == b'@');
                    }
                }
                // The rectangle includes the roll itself, so at most four means
                // it has fewer than four neighbors.
                if rolls <= 4 {
                    accessible.push((r, c));
                }
            }
        }
        total += accessible.len();
        if !repeat || accessible.is_empty() {
            return Ok(total);
        }
        for (r, c) in accessible {
            grid[r][c] = b'.';
        }
    }
}

fn cafeteria(input: &str, count_ranges: bool) -> Result<u128, String> {
    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let mut ingredients = HashSet::new();
    for row in input.lines().map(str::trim).filter(|row| !row.is_empty()) {
        if let Some((start, end)) = row.split_once('-') {
            let start = ingredient_id(start)?;
            let end = ingredient_id(end)?;
            if start > end {
                return Err(format!("reversed ingredient ID range: {row}"));
            }
            ranges.push((start, end));
        } else {
            ingredients.insert(ingredient_id(row)?);
        }
    }

    ranges.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (start, end) in ranges {
        if let Some(last) = merged.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }

    if count_ranges {
        Ok(merged
            .into_iter()
            .map(|(start, end)| u128::from(end) - u128::from(start) + 1)
            .sum())
    } else {
        Ok(ingredients
            .into_iter()
            .filter(|&id| {
                let i = merged.partition_point(|&(start, _)| start <= id);
                i > 0 && id <= merged[i - 1].1
            })
            .count() as u128)
    }
}

fn ingredient_id(value: &str) -> Result<u64, String> {
    value
        .parse()
        .map_err(|_| format!("invalid ingredient ID: {value}"))
}

fn trash_compactor(input: &str, vertical: bool) -> Result<u128, String> {
    let rows: Vec<_> = input.lines().collect();
    let (operators, numbers) = rows
        .split_last()
        .ok_or("expected worksheet rows and operators")?;
    if numbers.is_empty() {
        return Err("expected at least one worksheet number row".into());
    }
    if vertical {
        vertical_worksheet(numbers, operators)
    } else {
        horizontal_worksheet(numbers, operators)
    }
}

fn horizontal_worksheet(rows: &[&str], operators: &str) -> Result<u128, String> {
    let operators: Vec<_> = operators.split_whitespace().collect();
    let rows: Vec<Vec<u128>> = rows
        .iter()
        .map(|row| {
            row.split_whitespace()
                .map(|value| {
                    value
                        .parse()
                        .map_err(|_| format!("invalid worksheet number: {value}"))
                })
                .collect()
        })
        .collect::<Result<_, String>>()?;
    if operators.is_empty() || rows.iter().any(|row| row.len() != operators.len()) {
        return Err("worksheet rows must have one number per operator".into());
    }
    let mut total = 0u128;
    for (col, op) in operators.into_iter().enumerate() {
        let op = match op {
            "+" => b'+',
            "*" => b'*',
            _ => return Err(format!("invalid worksheet operator: {op}")),
        };
        let result = worksheet_problem(op, rows.iter().map(|row| row[col]))?;
        total = total.checked_add(result).ok_or("worksheet total overflow")?;
    }
    Ok(total)
}

fn vertical_worksheet(rows: &[&str], operators: &str) -> Result<u128, String> {
    let width = rows
        .iter()
        .fold(operators.len(), |w, row| w.max(row.len()));
    let mut values = Vec::new();
    let mut total = 0u128;
    let mut found_operator = false;
    for col in (0..width).rev() {
        let mut number = None::<u128>;
        for row in rows {
            match row.as_bytes().get(col).copied().unwrap_or(b' ') {
                b' ' => {}
                digit @ b'0'..=b'9' => {
                    number = Some(
                        number
                            .unwrap_or(0)
                            .checked_mul(10)
                            .and_then(|n| n.checked_add(u128::from(digit - b'0')))
                            .ok_or("worksheet number overflow")?,
                    );
                }
                _ => {
                    return Err("expected only spaces and digits in worksheet number rows".into());
                }
            }
        }
        if let Some(number) = number {
            values.push(number);
        }
        match operators.as_bytes().get(col).copied().unwrap_or(b' ') {
            op @ (b'+' | b'*') if number.is_some() => {
                let result = worksheet_problem(op, values.drain(..))?;
                total = total.checked_add(result).ok_or("worksheet total overflow")?;
                found_operator = true;
            }
            b' ' if number.is_some() || values.is_empty() => {}
            b' ' => return Err("worksheet problem is missing its operator".into()),
            _ => return Err("invalid worksheet operator or position".into()),
        }
    }
    if !found_operator || !values.is_empty() {
        return Err("worksheet problem is missing its operator".into());
    }
    Ok(total)
}

fn worksheet_problem(op: u8, mut values: impl Iterator<Item = u128>) -> Result<u128, String> {
    let result = if op == b'+' {
        values.try_fold(0, u128::checked_add)
    } else {
        values.try_fold(1, u128::checked_mul)
    };
    result.ok_or_else(|| "worksheet calculation overflow".into())
}

#[cfg(test)]
mod tests {
    use super::solve;

    fn check(day: u8, input: &str, part1: &str, part2: &str) {
        assert_eq!(solve(day, 1, input).unwrap(), part1);
        assert_eq!(solve(day, 2, input).unwrap(), part2);
    }

    #[test]
    fn printing_department_example() {
        let input = "..@@.@@@@.\n\
                     @@@.@.@.@@\n\
                     @@@@@.@.@@\n\
                     @.@@@@..@.\n\
                     @@.@@@@.@@\n\
                     .@@@@@@@.@\n\
                     .@.@.@.@@@\n\
                     @.@@@.@@@@\n\
                     .@@@@@@@@.\n\
                     @.@.@@@.@.\n";
        check(4, input, "13", "43");
    }

    #[test]
    fn cafeteria_example() {
        check(5, "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32\n", "3", "14");
    }

    #[test]
    fn cafeteria_overlaps_and_inclusive_ends() {
        check(5, "8-10\r\n2-4\r\n3-8\r\n\r\n2\r\n10\r\n10\r\n11", "2", "9");
        check(5, "0-18446744073709551615\n", "0", "18446744073709551616");
    }

    #[test]
    fn trash_compactor_example() {
        let input = "123 328  51 64\n 45 64  387 23\n  6 98  215 314\n*   +   *   +\n";
        check(6, input, "4277556", "3263827");
    }

    #[test]
    fn trash_compactor_accounts_for_right_padding_and_crlf() {
        check(6, "12 3\r\n 4 56\r\n+  *\r\n", "184", "235");
    }

    #[test]
    fn invalid_inputs_return_errors() {
        assert!(solve(4, 1, "@@\n@").is_err());
        assert!(solve(5, 2, "4-3").is_err());
        assert!(solve(6, 1, "1 2\n+").is_err());
        assert!(solve(6, 2, "12 3\n   +").is_err());
        assert!(solve(7, 1, "").is_err());
    }

    #[test]
    fn bundled_inputs() {
        check(
            4,
            include_str!("data/2025_4_printing_department.txt"),
            "1344",
            "8112",
        );
        check(
            5,
            include_str!("data/2025_5_cafeteria.txt"),
            "511",
            "350939902751909",
        );
        check(
            6,
            include_str!("data/2025_6_trash_compactor.txt"),
            "5977759036837",
            "9630000828442",
        );
    }
}

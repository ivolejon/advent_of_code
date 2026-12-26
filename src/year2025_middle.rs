use std::collections::HashSet;

pub fn solve(day: u8, part: u8, input: &str) -> i128 {
    match (day, part) {
        (4, 1 | 2) => printing_department(input, part == 2),
        (5, 1 | 2) => cafeteria(input, part == 2),
        (6, 1) => trash_compactor_rows(input),
        (6, 2) => trash_compactor_columns(input),
        _ => panic!("unsupported 2025 puzzle: day {day}, part {part}"),
    }
}

fn printing_department(input: &str, repeat: bool) -> i128 {
    const NEIGHBORS: [(isize, isize); 8] = [
        (-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1),
    ];
    let mut grid: Vec<_> = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    let mut removable = Vec::new();
    let mut total = 0;
    loop {
        for (row, cells) in grid.iter().enumerate() {
            for (col, &cell) in cells.iter().enumerate() {
                if cell != b'@' {
                    continue;
                }
                let neighbors = NEIGHBORS.iter().filter(|&&(dr, dc)| {
                    let r = (row as isize + dr) as usize;
                    let c = (col as isize + dc) as usize;
                    grid.get(r).and_then(|line| line.get(c)) == Some(&b'@')
                });
                if neighbors.take(4).count() < 4 {
                    removable.push((row, col));
                }
            }
        }
        total += removable.len() as i128;
        if !repeat || removable.is_empty() {
            return total;
        }
        // A round sees the original adjacency until all its removals are known.
        for (row, col) in removable.drain(..) {
            grid[row][col] = b'.';
        }
    }
}

fn cafeteria(input: &str, count_ranges: bool) -> i128 {
    let mut ranges: Vec<(i128, i128)> = Vec::new();
    let mut ingredients = HashSet::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some((start, end)) = line.split_once('-') {
            ranges.push((start.parse().unwrap(), end.parse().unwrap()));
        } else if !count_ranges {
            ingredients.insert(line.parse::<i128>().unwrap());
        }
    }
    ranges.sort_unstable();
    let mut merged: Vec<(i128, i128)> = Vec::new();
    for (start, end) in ranges {
        if let Some((_, last_end)) = merged.last_mut() {
            if start <= *last_end {
                *last_end = (*last_end).max(end);
                continue;
            }
        }
        merged.push((start, end));
    }

    if count_ranges {
        merged.into_iter().map(|(start, end)| end - start + 1).sum()
    } else {
        ingredients
            .into_iter()
            .filter(|&id| {
                let index = merged.partition_point(|&(_, end)| end < id);
                merged.get(index).is_some_and(|&(start, _)| start <= id)
            })
            .count() as i128
    }
}

fn calculate(op: u8, numbers: impl Iterator<Item = i128>) -> i128 {
    match op {
        b'+' => numbers.sum(),
        b'*' => numbers.product(),
        _ => panic!("unknown worksheet operator"),
    }
}

fn trash_compactor_rows(input: &str) -> i128 {
    let mut rows: Vec<_> = input.lines().filter(|line| !line.is_empty()).collect();
    let Some(operators) = rows.pop() else {
        return 0;
    };
    let mut rows: Vec<_> = rows.into_iter().map(str::split_ascii_whitespace).collect();
    operators
        .split_ascii_whitespace()
        .map(|op| {
            calculate(
                op.as_bytes()[0],
                rows.iter_mut()
                    .map(|row| row.next().unwrap().parse().unwrap()),
            )
        })
        .sum()
}

fn trash_compactor_columns(input: &str) -> i128 {
    let mut rows: Vec<_> = input.lines().map(str::as_bytes).collect();
    let Some(operators) = rows.pop() else {
        return 0;
    };
    let width = rows
        .iter()
        .map(|row| row.len())
        .max()
        .unwrap_or(0)
        .max(operators.len());
    let mut numbers = Vec::new();
    let mut total = 0;
    for col in (0..width).rev() {
        let mut number = None;
        for row in &rows {
            if let Some(&digit @ b'0'..=b'9') = row.get(col) {
                number = Some(number.unwrap_or(0) * 10 + i128::from(digit - b'0'));
            }
        }
        if let Some(number) = number {
            numbers.push(number);
        }
        // Operators sit at the left edge of each right-to-left group.
        if let Some(&op @ (b'+' | b'*')) = operators.get(col) {
            total += calculate(op, numbers.drain(..));
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn printing_department_example() {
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
        assert_eq!(solve(4, 1, input), 13);
        assert_eq!(solve(4, 2, input), 43);
    }

    #[test]
    fn cafeteria_example() {
        let input = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32\n";
        assert_eq!(solve(5, 1, input), 3);
        assert_eq!(solve(5, 2, input), 14);
    }

    #[test]
    fn cafeteria_counts_distinct_ids_and_inclusive_endpoints() {
        let input = "8-10\r\n1-3\r\n2-8\r\n\r\n1\r\n10\r\n10\r\n11\r\n";
        assert_eq!(solve(5, 1, input), 2);
        assert_eq!(solve(5, 2, input), 10);
    }

    #[test]
    fn trash_compactor_example() {
        let input = concat!(
            "123 328  51 64\n",
            " 45 64  387 23\n",
            "  6 98  215 314\n",
            "*   +   *   +\n",
        );
        assert_eq!(solve(6, 1, input), 4_277_556);
        assert_eq!(solve(6, 2, input), 3_263_827);
    }

    #[test]
    fn trash_compactor_preserves_zero_columns() {
        assert_eq!(solve(6, 2, "10\n2\n*\n"), 0);
    }

    #[test]
    fn trash_compactor_reads_beyond_the_first_row_width() {
        assert_eq!(solve(6, 2, "1\n23\n+\n"), 15);
    }
}

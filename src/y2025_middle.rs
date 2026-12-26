use std::collections::HashSet;

pub fn solve(day: u8, part: u8, input: &str) -> String {
    match (day, part) {
        (4, 1..=2) => printing_department(input, part == 2).to_string(),
        (5, 1..=2) => cafeteria(input, part == 2).to_string(),
        (6, 1..=2) => trash_compactor(input, part == 2).to_string(),
        _ => panic!("unsupported 2025 day {day} part {part}"),
    }
}

fn printing_department(input: &str, repeat: bool) -> usize {
    let mut grid: Vec<_> = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    let mut removed = 0;
    loop {
        let mut accessible = Vec::new();
        for (row, cells) in grid.iter().enumerate() {
            for (col, &cell) in cells.iter().enumerate() {
                if cell != b'@' {
                    continue;
                }
                // The center is included, so at most four rolls means under four neighbors.
                let nearby = grid[row.saturating_sub(1)..(row + 2).min(grid.len())]
                    .iter()
                    .map(|line| {
                        let start = col.saturating_sub(1).min(line.len());
                        let end = (col + 2).min(line.len());
                        line[start..end].iter().filter(|&&c| c == b'@').count()
                    })
                    .sum::<usize>();
                if nearby <= 4 {
                    accessible.push((row, col));
                }
            }
        }
        removed += accessible.len();
        if !repeat || accessible.is_empty() {
            return removed;
        }
        for (row, col) in accessible {
            grid[row][col] = b'.';
        }
    }
}

fn cafeteria(input: &str, count_ranges: bool) -> u128 {
    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let mut ids = HashSet::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some((start, end)) = line.split_once('-') {
            ranges.push((start.parse().unwrap(), end.parse().unwrap()));
        } else if !count_ranges {
            ids.insert(line.parse::<u64>().unwrap());
        }
    }
    ranges.sort_unstable();

    let mut merged: Vec<(u64, u64)> = Vec::new();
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
        merged
            .into_iter()
            .map(|(start, end)| u128::from(end) - u128::from(start) + 1)
            .sum()
    } else {
        ids.into_iter()
            .filter(|&id| {
                let index = merged.partition_point(|&(_, end)| end < id);
                merged.get(index).is_some_and(|&(start, _)| start <= id)
            })
            .count() as u128
    }
}

fn arithmetic(operator: u8, numbers: impl Iterator<Item = u128>) -> u128 {
    match operator {
        b'+' => numbers.sum(),
        b'*' => numbers.product(),
        _ => panic!("invalid worksheet operator"),
    }
}

fn trash_compactor(input: &str, read_columns: bool) -> u128 {
    let mut lines: Vec<_> = input.lines().collect();
    let Some(operators) = lines.pop() else {
        return 0;
    };
    if !read_columns {
        let mut rows: Vec<_> = lines.iter().map(|line| line.split_whitespace()).collect();
        return operators
            .split_whitespace()
            .map(|operator| {
                arithmetic(
                    operator.as_bytes()[0],
                    rows.iter_mut()
                        .map(|row| row.next().unwrap().parse().unwrap()),
                )
            })
            .sum();
    }

    // Operators mark the left edge of each problem. Start with the widest row
    // so the rightmost number is not truncated when trailing spaces are absent.
    let mut end = lines.iter().map(|line| line.len()).max().unwrap_or(0);
    end = end.max(operators.len());
    let mut total = 0;
    for (start, operator) in operators.bytes().enumerate().rev() {
        if !matches!(operator, b'+' | b'*') {
            continue;
        }
        let numbers = (start..end).rev().filter_map(|column| {
            lines
                .iter()
                .filter_map(|line| line.as_bytes().get(column))
                .filter(|digit| digit.is_ascii_digit())
                .map(|&digit| u128::from(digit - b'0'))
                .reduce(|number, digit| number * 10 + digit)
        });
        total += arithmetic(operator, numbers);
        end = start;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn printing_department_sample() {
        let input = "..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n\
                     .@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.\n";
        assert_eq!(solve(4, 1, input), "13");
        assert_eq!(solve(4, 2, input), "43");
    }

    #[test]
    fn printing_department_uses_snapshot_per_round() {
        let input = "@@@\n@@@\n@@@\n";
        assert_eq!(solve(4, 1, input), "4");
        assert_eq!(solve(4, 2, input), "9");
    }

    #[test]
    fn cafeteria_sample() {
        let input = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32\n";
        assert_eq!(solve(5, 1, input), "3");
        assert_eq!(solve(5, 2, input), "14");
    }

    #[test]
    fn cafeteria_counts_distinct_ids_and_inclusive_range_endpoints() {
        let input = "5-7\n1-5\n2-3\n10-10\n\n1\n5\n5\n7\n8\n10\n";
        assert_eq!(solve(5, 1, input), "4");
        assert_eq!(solve(5, 2, input), "8");
    }

    #[test]
    fn trash_compactor_sample() {
        let input = "123 328  51 64\n 45 64  387 23\n  6 98  215 314\n*   +   *   +\n";
        assert_eq!(solve(6, 1, input), "4277556");
        assert_eq!(solve(6, 2, input), "3263827");
    }
}

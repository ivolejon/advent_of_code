const PRINTING_DEPARTMENT: &str = include_str!("data/2025_4_printing_department.txt");
const CAFETERIA: &str = include_str!("data/2025_5_cafeteria.txt");
const TRASH_COMPACTOR: &str = include_str!("data/2025_6_trash_compactor.txt");

pub fn solve(day: u8, part: u8) -> Option<String> {
    let answer = match (day, part) {
        (4, 1 | 2) => printing_department(PRINTING_DEPARTMENT, part == 2) as u64,
        (5, 1 | 2) => cafeteria(CAFETERIA, part == 2),
        (6, 1 | 2) => trash_compactor(TRASH_COMPACTOR, part == 2),
        _ => return None,
    };
    Some(answer.to_string())
}

fn printing_department(input: &str, remove: bool) -> usize {
    const OFFSETS: [(isize, isize); 8] = [
        (-1, -1),
        (-1, 0),
        (-1, 1),
        (0, -1),
        (0, 1),
        (1, -1),
        (1, 0),
        (1, 1),
    ];
    let mut grid: Vec<_> = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    let mut total = 0;
    loop {
        let mut accessible = Vec::new();
        for (row, cells) in grid.iter().enumerate() {
            for (col, &cell) in cells.iter().enumerate() {
                if cell != b'@' {
                    continue;
                }
                let neighbors = OFFSETS
                    .iter()
                    .filter_map(|&(dr, dc)| {
                        let r = row.checked_add_signed(dr)?;
                        let c = col.checked_add_signed(dc)?;
                        grid.get(r)?.get(c)
                    })
                    .filter(|&&neighbor| neighbor == b'@')
                    .count();
                if neighbors < 4 {
                    accessible.push((row, col));
                }
            }
        }
        total += accessible.len();
        if !remove || accessible.is_empty() {
            return total;
        }
        // Clear this entire round before deciding which rolls become accessible next.
        for (row, col) in accessible {
            grid[row][col] = b'.';
        }
    }
}

fn cafeteria(input: &str, count_ranges: bool) -> u64 {
    let mut lines = input.lines();
    let mut ranges: Vec<(u64, u64)> = lines
        .by_ref()
        .take_while(|line| !line.is_empty())
        .map(|line| {
            let (start, end) = line.split_once('-').expect("fresh ingredient range");
            (start.parse().unwrap(), end.parse().unwrap())
        })
        .collect();
    ranges.sort_unstable();

    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (start, end) in ranges {
        match merged.last_mut() {
            Some((_, last_end)) if start <= *last_end => *last_end = (*last_end).max(end),
            _ => merged.push((start, end)),
        }
    }
    if count_ranges {
        return merged.into_iter().map(|(start, end)| end - start + 1).sum();
    }

    lines
        .filter(|line| {
            let id: u64 = line.parse().expect("ingredient ID");
            let index = merged.partition_point(|&(_, end)| end < id);
            merged.get(index).is_some_and(|&(start, _)| start <= id)
        })
        .count() as u64
}

fn trash_compactor(input: &str, vertical: bool) -> u64 {
    let mut rows: Vec<_> = input.lines().collect();
    let operators = rows.pop().expect("worksheet operator row");
    let width = rows.iter().map(|row| row.len()).max().unwrap_or(0);
    // Each operator is at the left edge of its problem's columns. Any separator
    // before the next operator contains no digits and contributes no operand.
    let mut problems = operators
        .bytes()
        .enumerate()
        .filter(|&(_, ch)| matches!(ch, b'+' | b'*'))
        .peekable();
    let mut total = 0;
    while let Some((start, op)) = problems.next() {
        let end = problems.peek().map_or(width, |&(next, _)| next);
        let mut result = if op == b'*' { 1 } else { 0 };
        let mut accumulate = |value| {
            if op == b'*' {
                result *= value;
            } else {
                result += value;
            }
        };
        if vertical {
            for col in (start..end).rev() {
                let mut value = None;
                for row in &rows {
                    if let Some(&digit @ b'0'..=b'9') = row.as_bytes().get(col) {
                        value = Some(value.unwrap_or(0) * 10 + u64::from(digit - b'0'));
                    }
                }
                if let Some(value) = value {
                    accumulate(value);
                }
            }
        } else {
            for row in &rows {
                let value = row[start.min(row.len())..end.min(row.len())].trim();
                accumulate(value.parse::<u64>().expect("worksheet operand"));
            }
        }
        total += result;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printing_department_example() {
        let input = "..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n.@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.";
        assert_eq!(printing_department(input, false), 13);
        assert_eq!(printing_department(input, true), 43);
    }

    #[test]
    fn cafeteria_example() {
        let input = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32";
        assert_eq!(cafeteria(input, false), 3);
        assert_eq!(cafeteria(input, true), 14);
    }

    #[test]
    fn trash_compactor_example() {
        let input = "123 328  51 64\n 45 64  387 23\n  6 98  215 314\n*   +   *   +";
        assert_eq!(trash_compactor(input, false), 4_277_556);
        assert_eq!(trash_compactor(input, true), 3_263_827);
    }

    #[test]
    fn embedded_inputs() {
        for (day, first, second) in [
            (4, "1344", "8112"),
            (5, "511", "350939902751909"),
            (6, "5977759036837", "9630000828442"),
        ] {
            assert_eq!(solve(day, 1).as_deref(), Some(first));
            assert_eq!(solve(day, 2).as_deref(), Some(second));
        }
    }

    #[test]
    fn unsupported_puzzle() {
        assert_eq!(solve(3, 1), None);
        assert_eq!(solve(4, 3), None);
    }
}

use std::collections::{HashSet, VecDeque};

fn neighbors(row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> {
    (-1..=1).flat_map(move |dr| {
        (-1..=1).filter_map(move |dc| {
            if (dr, dc) == (0, 0) {
                return None;
            }
            Some((row.checked_add_signed(dr)?, col.checked_add_signed(dc)?))
        })
    })
}

pub fn day4(input: &str, part: u8) -> i128 {
    assert!(matches!(part, 1 | 2), "invalid part");
    let grid: Vec<&[u8]> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::as_bytes)
        .collect();
    let mut degrees: Vec<Vec<Option<usize>>> =
        grid.iter().map(|row| vec![None; row.len()]).collect();
    let mut accessible = VecDeque::new();

    for (row, cells) in grid.iter().enumerate() {
        for (col, &cell) in cells.iter().enumerate() {
            if cell == b'@' {
                let degree = neighbors(row, col)
                    .filter(|&(r, c)| grid.get(r).and_then(|line| line.get(c)) == Some(&b'@'))
                    .count();
                degrees[row][col] = Some(degree);
                if degree < 4 {
                    accessible.push_back((row, col));
                }
            }
        }
    }

    if part == 1 {
        return accessible.len() as i128;
    }

    let mut removed = 0;
    while let Some((row, col)) = accessible.pop_front() {
        degrees[row][col] = None;
        removed += 1;
        for (r, c) in neighbors(row, col) {
            if let Some(Some(degree)) = degrees.get_mut(r).and_then(|line| line.get_mut(c)) {
                *degree -= 1;
                // Only queue rolls that just crossed the accessibility threshold.
                if *degree == 3 {
                    accessible.push_back((r, c));
                }
            }
        }
    }
    removed
}

pub fn day5(input: &str, part: u8) -> i128 {
    assert!(matches!(part, 1 | 2), "invalid part");
    let parse_id = |s: &str| i128::from(s.trim().parse::<u64>().expect("invalid ingredient ID"));
    let mut ranges = Vec::new();
    // As in the original solver, count each fresh ID only once.
    let mut ids = HashSet::new();
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some((start, end)) = line.split_once('-') {
            let (start, end) = (parse_id(start), parse_id(end));
            assert!(start <= end, "range start exceeds end");
            ranges.push((start, end));
        } else if part == 1 {
            ids.insert(parse_id(line));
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

    if part == 1 {
        ids.into_iter()
            .filter(|&id| {
                let after = merged.partition_point(|&(start, _)| start <= id);
                after > 0 && id <= merged[after - 1].1
            })
            .count() as i128
    } else {
        merged.iter().map(|&(start, end)| end - start + 1).sum()
    }
}

fn calculate(op: u8, numbers: impl IntoIterator<Item = i128>) -> i128 {
    match op {
        b'+' => numbers.into_iter().sum(),
        b'*' => numbers.into_iter().product(),
        _ => panic!("invalid worksheet operator"),
    }
}

pub fn day6(input: &str, part: u8) -> i128 {
    assert!(matches!(part, 1 | 2), "invalid part");
    // Keep horizontal whitespace intact for part two, including leading spaces.
    let lines: Vec<&str> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let Some((&operators, rows)) = lines.split_last() else {
        return 0;
    };

    if part == 1 {
        let mut rows: Vec<_> = rows.iter().map(|line| line.split_whitespace()).collect();
        return operators
            .split_whitespace()
            .map(|op| {
                calculate(
                    op.as_bytes()[0],
                    rows.iter_mut().map(|row| {
                        row.next()
                            .expect("missing worksheet number")
                            .parse()
                            .expect("invalid worksheet number")
                    }),
                )
            })
            .sum();
    }

    let width = lines.iter().map(|line| line.len()).max().unwrap();
    let mut op = None;
    let mut numbers = Vec::new();
    let mut total = 0;
    // The final synthetic blank column flushes the leftmost problem.
    for col in (0..width).rev().map(Some).chain([None]) {
        let mut number = None;
        if let Some(col) = col {
            for row in rows {
                match row.as_bytes().get(col).copied() {
                    Some(digit @ b'0'..=b'9') => {
                        number = Some(number.unwrap_or(0) * 10 + i128::from(digit - b'0'));
                    }
                    Some(c) if !c.is_ascii_whitespace() => panic!("invalid worksheet digit"),
                    _ => {}
                }
            }
            if let Some(c @ (b'+' | b'*')) = operators.as_bytes().get(col).copied() {
                op = Some(c);
                if number.is_none() {
                    continue;
                }
            }
        }
        if let Some(value) = number {
            numbers.push(value);
        } else if let Some(operator) = op.take() {
            total += calculate(operator, numbers.drain(..));
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printing_department() {
        let grid = concat!(
            "..@@.@@@@.\n", "@@@.@.@.@@\n", "@@@@@.@.@@\n", "@.@@@@..@.\n", "@@.@@@@.@@\n",
            ".@@@@@@@.@\n", ".@.@.@.@@@\n", "@.@@@.@@@@\n", ".@@@@@@@@.\n", "@.@.@@@.@.\n",
        );
        assert_eq!(day4(grid, 1), 13);
        assert_eq!(day4(grid, 2), 43);
        assert_eq!(day4(" @@@ \r\n @@@ \r\n", 1), 4);
        assert_eq!(day4(" @@@ \r\n @@@ \r\n", 2), 6);
    }

    #[test]
    fn cafeteria() {
        let input = "3 - 5\r\n10-14\r\n16-20\r\n12-18\r\n  \r\n1\r\n 5\r\n8\r\n11\r\n17\r\n32\r\n";
        assert_eq!(day5(input, 1), 3);
        assert_eq!(day5(input, 2), 14);
        assert_eq!(day5("5-5\n\n5\n5", 1), 1);
        assert_eq!(day5("5-5\n\n5", 2), 1);
    }

    #[test]
    fn trash_compactor() {
        let input = "123 328  51 64\r\n 45 64  387 23\r\n  6 98  215 314\r\n*   +   *   +\r\n";
        assert_eq!(day6(input, 1), 4_277_556);
        assert_eq!(day6(input, 2), 3_263_827);
        assert_eq!(day6("  1  23  \n 45   6\n  +  *", 1), 184);
        assert_eq!(day6("  1  23  \n 45   6\n  +  *", 2), 91);
    }

    #[test]
    fn bundled_inputs() {
        let printing = include_str!("../data/2025_4_printing_department.txt");
        let cafeteria = include_str!("../data/2025_5_cafeteria.txt");
        let worksheet = include_str!("../data/2025_6_trash_compactor.txt");
        assert_eq!((day4(printing, 1), day4(printing, 2)), (1344, 8112));
        assert_eq!(
            (day5(cafeteria, 1), day5(cafeteria, 2)),
            (511, 350_939_902_751_909)
        );
        assert_eq!(
            (day6(worksheet, 1), day6(worksheet, 2)),
            (5_977_759_036_837, 9_630_000_828_442)
        );
    }
}

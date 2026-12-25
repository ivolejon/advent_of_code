use std::collections::HashSet;

pub fn solve(day: u32, part: u32, input: &str) -> Result<String, String> {
    match (day, part) {
        (5, 1 | 2) => cafeteria(part, input),
        (6, 1 | 2) => trash_compactor(part, input),
        _ => Err(format!("unsupported 2025 day {day} part {part}")),
    }
    .map(|answer| answer.to_string())
}

fn cafeteria(part: u32, input: &str) -> Result<u128, String> {
    let mut ranges = Vec::new();
    let mut ids = HashSet::new();
    let mut reading_ids = false;
    for line in input.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some((start, end)) = line.split_once('-').filter(|_| !reading_ids) {
            let start = ingredient_id(start)?;
            let end = ingredient_id(end)?;
            if start > end {
                return Err(format!("reversed ingredient range {line:?}"));
            }
            ranges.push((start, end));
        } else {
            reading_ids = true;
            ids.insert(ingredient_id(line)?);
        }
    }

    ranges.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (start, end) in ranges {
        if let Some((_, previous_end)) = merged.last_mut() {
            if start <= previous_end.saturating_add(1) {
                *previous_end = (*previous_end).max(end);
                continue;
            }
        }
        merged.push((start, end));
    }

    if part == 1 {
        // The original solver counts distinct ingredient IDs.
        Ok(ids
            .into_iter()
            .filter(|&id| {
                let index = merged.partition_point(|&(_, end)| end < id);
                merged.get(index).is_some_and(|&(start, _)| start <= id)
            })
            .count() as u128)
    } else {
        Ok(merged
            .into_iter()
            .map(|(start, end)| u128::from(end) - u128::from(start) + 1)
            .sum())
    }
}

fn ingredient_id(token: &str) -> Result<u64, String> {
    token
        .parse()
        .map_err(|_| format!("invalid ingredient ID {token:?}"))
}

#[derive(Clone, Copy)]
enum Operator {
    Add,
    Multiply,
}

impl Operator {
    fn parse(token: &[u8]) -> Result<Self, String> {
        match token {
            b"+" => Ok(Self::Add),
            b"*" => Ok(Self::Multiply),
            _ => Err("invalid worksheet operator".into()),
        }
    }

    fn identity(self) -> u128 {
        match self {
            Self::Add => 0,
            Self::Multiply => 1,
        }
    }

    fn apply(self, left: u128, right: u128) -> Result<u128, String> {
        match self {
            Self::Add => left.checked_add(right),
            Self::Multiply => left.checked_mul(right),
        }
        .ok_or_else(|| "worksheet arithmetic overflow".into())
    }
}

fn trash_compactor(part: u32, input: &str) -> Result<u128, String> {
    let lines: Vec<&str> = input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let (operators, rows) = lines
        .split_last()
        .filter(|(_, rows)| !rows.is_empty())
        .ok_or("worksheet needs number and operator rows")?;

    if part == 1 {
        let operators: Vec<_> = operators
            .split_ascii_whitespace()
            .map(|token| Operator::parse(token.as_bytes()))
            .collect::<Result<_, _>>()?;
        let mut totals: Vec<_> = operators.iter().map(|op| op.identity()).collect();
        for row in rows {
            let mut fields = row.split_ascii_whitespace();
            for (&operator, total) in operators.iter().zip(&mut totals) {
                let token = fields.next().ok_or("too few numbers in worksheet row")?;
                let value = token
                    .parse()
                    .map_err(|_| format!("invalid worksheet number {token:?}"))?;
                *total = operator.apply(*total, value)?;
            }
            if fields.next().is_some() {
                return Err("too many numbers in worksheet row".into());
            }
        }
        totals
            .into_iter()
            .try_fold(0, |sum, total| Operator::Add.apply(sum, total))
    } else {
        vertical_worksheet(rows, operators.as_bytes())
    }
}

fn vertical_worksheet(rows: &[&str], operators: &[u8]) -> Result<u128, String> {
    let width = rows
        .iter()
        .map(|row| row.len())
        .fold(operators.len(), usize::max);
    let mut total = 0;
    let mut operands = Vec::new();
    let mut operator = None;

    // Missing characters are spaces. An entirely blank column ends a problem;
    // one extra blank column flushes the leftmost problem.
    for column in (0..width).rev().chain(std::iter::once(width)) {
        let mut number: Option<u128> = None;
        for row in rows {
            match row.as_bytes().get(column).copied().unwrap_or(b' ') {
                digit @ b'0'..=b'9' => {
                    number = Some(
                        number
                            .unwrap_or(0)
                            .checked_mul(10)
                            .and_then(|prefix| prefix.checked_add(u128::from(digit - b'0')))
                            .ok_or("worksheet number overflow")?,
                    );
                }
                b' ' => {}
                _ => return Err("invalid digit in worksheet".into()),
            }
        }
        let token = operators.get(column).copied().unwrap_or(b' ');
        if let Some(number) = number {
            operands.push(number);
        }
        if token != b' ' {
            if operator.replace(Operator::parse(&[token])?).is_some() {
                return Err("multiple operators in one worksheet problem".into());
            }
        } else if number.is_none() && (!operands.is_empty() || operator.is_some()) {
            let op = operator.take().ok_or("missing worksheet operator")?;
            if operands.is_empty() {
                return Err("missing worksheet operands".into());
            }
            let value = operands
                .drain(..)
                .try_fold(op.identity(), |n, x| op.apply(n, x))?;
            total = Operator::Add.apply(total, value)?;
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn cafeteria_example() {
        let input = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32\n";
        assert_eq!(solve(5, 1, input).unwrap(), "3");
        assert_eq!(solve(5, 2, input).unwrap(), "14");
    }

    #[test]
    fn cafeteria_inclusive_ranges_and_distinct_ids() {
        let input = "6-8\r\n1-5\r\n2-4\r\n\r\n1\r\n1\r\n8\r\n9\r\n";
        assert_eq!(solve(5, 1, input).unwrap(), "2");
        assert_eq!(solve(5, 2, input).unwrap(), "8");
        assert_eq!(
            solve(5, 2, "0-18446744073709551615").unwrap(),
            "18446744073709551616"
        );
    }

    #[test]
    fn trash_compactor_example() {
        let input = "123 328  51 64\n 45 64  387 23\n  6 98  215 314\n*   +   *   +\n";
        assert_eq!(solve(6, 1, input).unwrap(), "4277556");
        assert_eq!(solve(6, 2, input).unwrap(), "3263827");
    }

    #[test]
    fn vertical_worksheet_uses_all_rows_for_width() {
        assert_eq!(solve(6, 2, "1\r\n22 3\r\n*  +\r\n").unwrap(), "27");
    }

    #[test]
    fn bundled_inputs() {
        let cafeteria = include_str!("data/2025_5_cafeteria.txt");
        let worksheet = include_str!("data/2025_6_trash_compactor.txt");
        assert_eq!(solve(5, 1, cafeteria).unwrap(), "511");
        assert_eq!(solve(5, 2, cafeteria).unwrap(), "350939902751909");
        assert_eq!(solve(6, 1, worksheet).unwrap(), "5977759036837");
        assert_eq!(solve(6, 2, worksheet).unwrap(), "9630000828442");
    }
}

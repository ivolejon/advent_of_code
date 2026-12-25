use std::collections::HashSet;

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    if !(1..=2).contains(&part) {
        return Err(format!("unsupported part {part}"));
    }
    match day {
        1 => not_quite_lisp(part, input),
        2 => wrapping(part, input).map(|total| total.to_string()),
        3 => deliveries(part, input).map(|total| total.to_string()),
        _ => Err(format!("unsupported 2015 day {day}")),
    }
}

fn not_quite_lisp(part: u8, input: &str) -> Result<String, String> {
    let mut floor = 0_i64;
    for (index, step) in input.trim().bytes().enumerate() {
        floor += match step {
            b'(' => 1,
            b')' => -1,
            _ => return Err(format!("invalid floor instruction at position {}", index + 1)),
        };
        if part == 2 && floor == -1 {
            return Ok((index + 1).to_string());
        }
    }
    if part == 1 {
        Ok(floor.to_string())
    } else {
        Err("Santa never enters the basement".into())
    }
}

fn wrapping(part: u8, input: &str) -> Result<u128, String> {
    let mut total = 0;
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let err = || format!("invalid dimensions on line {}", index + 1);
        let mut dims = [0; 3];
        let mut values = line.split('x');
        for dim in &mut dims {
            let value: u32 = values.next().ok_or_else(err)?.parse().map_err(|_| err())?;
            *dim = u128::from(value);
        }
        if values.next().is_some() {
            return Err(err());
        }
        dims.sort_unstable();
        let [a, b, c] = dims;
        total += if part == 1 {
            2 * (a * b + b * c + a * c) + a * b
        } else {
            2 * (a + b) + a * b * c
        };
    }
    Ok(total)
}

fn deliveries(part: u8, input: &str) -> Result<usize, String> {
    let mut positions = [(0_i64, 0_i64); 2];
    let mut visited = HashSet::from([(0, 0)]);
    for (index, step) in input.trim().bytes().enumerate() {
        let position = &mut positions[index % usize::from(part)];
        match step {
            b'^' => position.1 += 1,
            b'v' => position.1 -= 1,
            b'>' => position.0 += 1,
            b'<' => position.0 -= 1,
            _ => return Err(format!("invalid direction at position {}", index + 1)),
        }
        visited.insert(*position);
    }
    Ok(visited.len())
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn examples() {
        for (day, part, input, expected) in [
            (1, 1, "(())", "0"),
            (1, 1, "))(", "-1"),
            (1, 2, ")", "1"),
            (1, 2, "()())\n", "5"),
            (2, 1, "2x3x4\n1x1x10\n", "101"),
            (2, 2, "2x3x4\n1x1x10\n", "48"),
            (3, 1, "^>v<", "4"),
            (3, 2, "^v^v^v^v^v\n", "11"),
            (3, 2, "", "1"),
        ] {
            assert_eq!(solve(day, part, input).unwrap(), expected);
        }
    }

    #[test]
    fn bundled_inputs() {
        for (day, input, first, second) in [
            (1, include_str!("data/2015_1_not_quite_lisp.txt"), "138", "1771"),
            (
                2,
                include_str!("data/2015_2_i_was_told_there_would_be_no_math.txt"),
                "1586300",
                "3737498",
            ),
            (
                3,
                include_str!("data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt"),
                "2592",
                "2360",
            ),
        ] {
            assert_eq!(solve(day, 1, input).unwrap(), first);
            assert_eq!(solve(day, 2, input).unwrap(), second);
        }
    }

    #[test]
    fn invalid_inputs() {
        assert!(solve(1, 2, "()").is_err());
        assert!(solve(2, 1, "1x2x3x4").is_err());
        assert!(solve(3, 2, "^?").is_err());
        assert!(solve(3, 0, "^").is_err());
    }
}

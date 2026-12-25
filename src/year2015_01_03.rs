use std::collections::HashSet;

pub fn solve(day: u32, part: u32, input: &str) -> Result<String, String> {
    match (day, part) {
        (1, 1 | 2) => floors(part, input).map(|answer| answer.to_string()),
        (2, 1 | 2) => wrapping(part, input).map(|answer| answer.to_string()),
        (3, 1 | 2) => Ok(deliveries(part as usize, input).to_string()),
        _ => Err(format!("unsupported 2015 day {day} part {part}")),
    }
}

fn floors(part: u32, input: &str) -> Result<i64, String> {
    let mut floor = 0;
    for (index, byte) in input.bytes().enumerate() {
        match byte {
            b'(' => floor += 1,
            b')' => floor -= 1,
            _ => continue,
        }
        if part == 2 && floor == -1 {
            return Ok((index + 1) as i64);
        }
    }
    if part == 1 {
        Ok(floor)
    } else {
        Err("Santa never enters the basement".into())
    }
}

fn wrapping(part: u32, input: &str) -> Result<u128, String> {
    let mut total = 0_u128;
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let invalid = || format!("line {}: expected three dimensions LxWxH", index + 1);
        let mut fields = line.split('x');
        let mut dimensions = [0; 3];
        for dimension in &mut dimensions {
            *dimension = fields
                .next()
                .and_then(|field| field.parse::<u32>().ok())
                .map(u128::from)
                .ok_or_else(&invalid)?;
        }
        if fields.next().is_some() {
            return Err(invalid());
        }
        dimensions.sort_unstable();
        let [a, b, c] = dimensions;
        let amount = if part == 1 {
            2 * (a * b + b * c + a * c) + a * b
        } else {
            2 * (a + b) + a * b * c
        };
        total = total
            .checked_add(amount)
            .ok_or_else(|| "wrapping total is too large".to_string())?;
    }
    Ok(total)
}

fn deliveries(couriers: usize, input: &str) -> usize {
    let mut positions = [(0_i64, 0_i64); 2];
    let mut visited = HashSet::from([(0, 0)]);
    // Each byte consumes a turn, as in the Zig solver; other bytes do not move.
    for (index, byte) in input.bytes().enumerate() {
        let position = &mut positions[index % couriers];
        match byte {
            b'>' => position.0 += 1,
            b'<' => position.0 -= 1,
            b'^' => position.1 += 1,
            b'v' => position.1 -= 1,
            _ => continue,
        }
        visited.insert(*position);
    }
    visited.len()
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn floor_examples() {
        assert_eq!(solve(1, 1, "(())\n").unwrap(), "0");
        assert_eq!(solve(1, 1, "))(").unwrap(), "-1");
        assert_eq!(solve(1, 2, ")").unwrap(), "1");
        assert_eq!(solve(1, 2, "()())").unwrap(), "5");
        assert!(solve(1, 2, "()()").is_err());
    }

    #[test]
    fn wrapping_examples() {
        assert_eq!(solve(2, 1, "2x3x4").unwrap(), "58");
        assert_eq!(solve(2, 2, "2x3x4").unwrap(), "34");
        assert_eq!(solve(2, 1, "1x1x10").unwrap(), "43");
        assert_eq!(solve(2, 2, "1x1x10").unwrap(), "14");
        assert_eq!(solve(2, 1, "2x3x4\r\n1x1x10\r\n").unwrap(), "101");
        assert!(solve(2, 1, "2x3").is_err());
        assert!(solve(2, 1, "2x3x4x5").is_err());
    }

    #[test]
    fn delivery_examples() {
        assert_eq!(solve(3, 1, ">").unwrap(), "2");
        assert_eq!(solve(3, 1, "^>v<").unwrap(), "4");
        assert_eq!(solve(3, 1, "^v^v^v^v^v").unwrap(), "2");
        assert_eq!(solve(3, 2, "^v").unwrap(), "3");
        assert_eq!(solve(3, 2, "^>v<").unwrap(), "3");
        assert_eq!(solve(3, 2, "^v^v^v^v^v\n").unwrap(), "11");
        assert_eq!(solve(3, 2, "").unwrap(), "1");
    }

    #[test]
    fn bundled_inputs() {
        for (day, input, part_one, part_two) in [
            (1, include_str!("data/2015_1_not_quite_lisp.txt"), "138", "1771"),
            (2, include_str!("data/2015_2_i_was_told_there_would_be_no_math.txt"), "1586300", "3737498"),
            (3, include_str!("data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt"), "2592", "2360"),
        ] {
            assert_eq!(solve(day, 1, input).unwrap(), part_one);
            assert_eq!(solve(day, 2, input).unwrap(), part_two);
        }
    }
}

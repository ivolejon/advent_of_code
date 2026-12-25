use std::collections::HashSet;

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    match (day, part) {
        (1, 1..=2) => floor(part, input.trim()),
        (2, 1..=2) => wrapping(part, input).map(|total| total.to_string()),
        (3, 1..=2) => deliveries(usize::from(part), input.trim()).map(|count| count.to_string()),
        _ => Err(format!("unsupported 2015 day {day}, part {part}")),
    }
}

fn floor(part: u8, input: &str) -> Result<String, String> {
    let mut floor = 0i64;
    for (index, step) in input.bytes().enumerate() {
        floor += match step {
            b'(' => 1,
            b')' => -1,
            _ => {
                return Err(format!("invalid floor instruction at position {}", index + 1));
            }
        };
        if part == 2 && floor == -1 {
            return Ok((index + 1).to_string());
        }
    }
    if part == 1 {
        Ok(floor.to_string())
    } else {
        Err("Santa never enters the basement".to_owned())
    }
}

fn wrapping(part: u8, input: &str) -> Result<u128, String> {
    let mut total = 0u128;
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let invalid = || format!("invalid dimensions on line {}", index + 1);
        let mut fields = line.split('x');
        let mut dims = [0; 3];
        for dim in &mut dims {
            *dim = fields
                .next()
                .ok_or_else(invalid)?
                .parse::<u32>()
                .map_err(|_| invalid())?;
        }
        if fields.next().is_some() {
            return Err(invalid());
        }
        dims.sort_unstable();
        let [a, b, c] = dims.map(u128::from);
        let amount = if part == 1 {
            2 * (a * b + b * c + a * c) + a * b
        } else {
            2 * (a + b) + a * b * c
        };
        total = total
            .checked_add(amount)
            .ok_or("wrapping total is too large")?;
    }
    Ok(total)
}

fn deliveries(couriers: usize, input: &str) -> Result<usize, String> {
    let mut positions = [(0i64, 0i64); 2];
    let mut visited = HashSet::from([(0, 0)]);
    for (index, direction) in input.bytes().enumerate() {
        let position = &mut positions[index % couriers];
        match direction {
            b'>' => position.0 += 1,
            b'<' => position.0 -= 1,
            b'^' => position.1 += 1,
            b'v' => position.1 -= 1,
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
    fn floor_examples() {
        assert_eq!(solve(1, 1, "(())\n").unwrap(), "0");
        assert_eq!(solve(1, 1, "))(").unwrap(), "-1");
        assert_eq!(solve(1, 2, ")").unwrap(), "1");
        assert_eq!(solve(1, 2, "()())").unwrap(), "5");
        assert!(solve(1, 2, "(())").is_err());
    }

    #[test]
    fn wrapping_examples() {
        assert_eq!(solve(2, 1, "2x3x4").unwrap(), "58");
        assert_eq!(solve(2, 2, "2x3x4").unwrap(), "34");
        assert_eq!(solve(2, 1, "4x2x3\r\n1x1x10\r\n").unwrap(), "101");
        assert_eq!(solve(2, 2, "4x2x3\n1x1x10\n").unwrap(), "48");
        assert!(solve(2, 1, "2x3").is_err());
        assert!(solve(2, 2, "2x3x4x5").is_err());
    }

    #[test]
    fn delivery_examples() {
        assert_eq!(solve(3, 1, "^").unwrap(), "2");
        assert_eq!(solve(3, 1, "^>v<").unwrap(), "4");
        assert_eq!(solve(3, 2, "^>v<").unwrap(), "3");
        assert_eq!(solve(3, 1, "^v^v^v^v^v").unwrap(), "2");
        assert_eq!(solve(3, 2, "^v^v^v^v^v\n").unwrap(), "11");
        assert_eq!(solve(3, 2, "").unwrap(), "1");
    }

    #[test]
    fn rejects_invalid_instructions_and_selectors() {
        assert!(solve(1, 1, "x").is_err());
        assert!(solve(3, 2, "x").is_err());
        assert!(solve(4, 1, "").is_err());
        assert!(solve(1, 0, "").is_err());
    }
}

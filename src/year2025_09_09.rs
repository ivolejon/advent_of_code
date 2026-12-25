type Point = (i128, i128);

#[derive(Clone, Copy)]
struct Bounds {
    min: Point,
    max: Point,
}

impl Bounds {
    fn between(a: Point, b: Point) -> Self {
        Self {
            min: (a.0.min(b.0), a.1.min(b.1)),
            max: (a.0.max(b.0), a.1.max(b.1)),
        }
    }

    fn area(self) -> Result<u128, String> {
        let width = (self.max.0 - self.min.0 + 1) as u128;
        let height = (self.max.1 - self.min.1 + 1) as u128;
        width
            .checked_mul(height)
            .ok_or_else(|| "rectangle area exceeds u128".to_owned())
    }

    fn crosses_interior(self, edge: Self) -> bool {
        // The Zig solver rejects boundary segments that reach into the bounds
        // inset by one tile on each side. Contact on the perimeter is allowed.
        edge.max.0 > self.min.0
            && edge.min.0 < self.max.0
            && edge.max.1 > self.min.1
            && edge.min.1 < self.max.1
    }
}

fn parse(input: &str) -> Result<Vec<Point>, String> {
    let mut tiles = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let invalid = || format!("invalid coordinate on line {}", index + 1);
        let (x, y) = line.split_once(',').ok_or_else(invalid)?;
        let x = x.trim().parse::<i64>().map_err(|_| invalid())?;
        let y = y.trim().parse::<i64>().map_err(|_| invalid())?;
        tiles.push((i128::from(x), i128::from(y)));
    }
    Ok(tiles)
}

fn max_area(tiles: &[Point]) -> Result<u128, String> {
    // Part 1 also considers a tile paired with itself.
    let mut largest = u128::from(!tiles.is_empty());
    for (i, &a) in tiles.iter().enumerate() {
        for &b in &tiles[i + 1..] {
            largest = largest.max(Bounds::between(a, b).area()?);
        }
    }
    Ok(largest)
}

fn max_area_within_loop(tiles: &[Point]) -> Result<u128, String> {
    if tiles.len() < 2 {
        return Ok(0);
    }
    let edges: Vec<_> = tiles
        .iter()
        .zip(tiles.iter().cycle().skip(1))
        .map(|(&a, &b)| Bounds::between(a, b))
        .collect();
    let mut candidates = Vec::new();
    for (i, &a) in tiles.iter().enumerate() {
        for &b in &tiles[i + 1..] {
            let bounds = Bounds::between(a, b);
            candidates.push((bounds.area()?, bounds));
        }
    }
    candidates.sort_unstable_by_key(|&(area, _)| std::cmp::Reverse(area));
    for (area, bounds) in candidates {
        if !edges.iter().any(|&edge| bounds.crosses_interior(edge)) {
            return Ok(area);
        }
    }
    Ok(0)
}

pub fn solve(day: u32, part: u32, input: &str) -> Result<String, String> {
    if day != 9 || !matches!(part, 1 | 2) {
        return Err(format!("unsupported 2025 day {day}, part {part}"));
    }
    let tiles = parse(input)?;
    let area = if part == 1 {
        max_area(&tiles)?
    } else {
        max_area_within_loop(&tiles)?
    };
    Ok(area.to_string())
}

#[cfg(test)]
mod tests {
    use super::solve;

    const EXAMPLE: &str = "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3\n";

    #[test]
    fn movie_theater_example() {
        assert_eq!(solve(9, 1, EXAMPLE).unwrap(), "50");
        assert_eq!(solve(9, 2, EXAMPLE).unwrap(), "24");
    }

    #[test]
    fn inclusive_area_and_perimeter_contact() {
        let rectangle = "-2,-1\r\n1,-1\r\n1,0\r\n-2,0\r\n";
        assert_eq!(solve(9, 1, rectangle).unwrap(), "8");
        assert_eq!(solve(9, 2, rectangle).unwrap(), "8");
        assert_eq!(solve(9, 1, "1,2").unwrap(), "1");
        assert_eq!(solve(9, 2, "1,2").unwrap(), "0");
    }

    #[test]
    fn bundled_input_matches_zig() {
        let input = include_str!("data/2025_9_movie_theater.txt");
        assert_eq!(solve(9, 1, input).unwrap(), "4761736832");
        assert_eq!(solve(9, 2, input).unwrap(), "1452422268");
    }

    #[test]
    fn invalid_input_is_reported() {
        assert!(solve(9, 1, "1,2,3").is_err());
        assert!(solve(8, 1, EXAMPLE).is_err());
        assert!(solve(9, 3, EXAMPLE).is_err());
        let huge = "-9223372036854775808,-9223372036854775808\n9223372036854775807,9223372036854775807";
        assert!(solve(9, 1, huge).is_err());
    }
}

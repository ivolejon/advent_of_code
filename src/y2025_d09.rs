type Point = (i64, i64);

pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    if day != 9 || !matches!(part, 1 | 2) {
        return Err(format!("unsupported 2025 day {day}, part {part}"));
    }
    let points = input
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(i, line)| {
            let invalid = || format!("invalid coordinate on line {}", i + 1);
            let (x, y) = line.split_once(',').ok_or_else(invalid)?;
            Ok((
                x.trim().parse::<i64>().map_err(|_| invalid())?,
                y.trim().parse::<i64>().map_err(|_| invalid())?,
            ))
        })
        .collect::<Result<Vec<Point>, String>>()?;

    let answer = match part {
        1 => max_area(&points, |_, _| true),
        2 if points.len() < 2 => Ok(0),
        2 => {
            let theater = Theater::new(&points)?;
            max_area(&points, |i, j| i != j && theater.contains_rectangle(i, j))
        }
        _ => unreachable!(),
    }?;
    Ok(answer.to_string())
}

fn max_area(points: &[Point], allowed: impl Fn(usize, usize) -> bool) -> Result<u128, String> {
    let mut best = 0;
    for (i, &(ax, ay)) in points.iter().enumerate() {
        for (j, &(bx, by)) in points.iter().enumerate().skip(i) {
            if allowed(i, j) {
                let width = u128::from(ax.abs_diff(bx)) + 1;
                let height = u128::from(ay.abs_diff(by)) + 1;
                let area = width.checked_mul(height).ok_or("rectangle area overflow")?;
                best = best.max(area);
            }
        }
    }
    Ok(best)
}

// A polygon's tile classification can only change at a vertex coordinate.
// Keep those coordinates and one representative from each nonempty gap.
fn compressed_axis(values: impl Iterator<Item = i64>) -> Vec<i64> {
    let mut values: Vec<_> = values.collect();
    values.sort_unstable();
    values.dedup();
    let mut compressed = vec![values[0]];
    for pair in values.windows(2) {
        if pair[0] + 1 < pair[1] {
            compressed.push(pair[0] + 1);
        }
        compressed.push(pair[1]);
    }
    compressed
}

#[derive(Clone, Copy)]
struct Bounds {
    left: usize,
    right: usize,
    top: usize,
    bottom: usize,
}

impl Bounds {
    fn new((ax, ay): (usize, usize), (bx, by): (usize, usize)) -> Self {
        Self {
            left: ax.min(bx),
            right: ax.max(bx),
            top: ay.min(by),
            bottom: ay.max(by),
        }
    }
}

struct Theater {
    vertices: Vec<(usize, usize)>,
    exterior_prefix: Vec<Vec<usize>>,
}

impl Theater {
    fn new(points: &[Point]) -> Result<Self, String> {
        let xs = compressed_axis(points.iter().map(|p| p.0));
        let ys = compressed_axis(points.iter().map(|p| p.1));
        let vertices: Vec<_> = points
            .iter()
            .map(|(x, y)| (xs.binary_search(x).unwrap(), ys.binary_search(y).unwrap()))
            .collect();
        let edges: Vec<_> = vertices
            .iter()
            .zip(vertices.iter().cycle().skip(1))
            .map(|(&a, &b)| Bounds::new(a, b))
            .collect();
        if edges.iter().any(|e| e.left != e.right && e.top != e.bottom) {
            return Err("theater boundary must be axis-aligned".into());
        }

        let mut exterior_prefix = vec![vec![0; xs.len() + 1]; ys.len() + 1];
        let mut boundary = vec![false; xs.len()];
        let mut crossings = vec![false; xs.len()];
        for y in 0..ys.len() {
            boundary.fill(false);
            crossings.fill(false);
            for e in &edges {
                if !(e.top..=e.bottom).contains(&y) {
                    continue;
                }
                boundary[e.left..=e.right].fill(true);
                // Count vertical crossings half-open so shared endpoints do not
                // toggle twice. Edge tiles themselves are always inside.
                if e.left == e.right && y < e.bottom {
                    crossings[e.left] ^= true;
                }
            }
            let mut inside = false;
            let mut row_exterior = 0;
            for x in 0..xs.len() {
                inside ^= crossings[x];
                row_exterior += usize::from(!inside && !boundary[x]);
                exterior_prefix[y + 1][x + 1] = exterior_prefix[y][x + 1] + row_exterior;
            }
        }
        Ok(Self {
            vertices,
            exterior_prefix,
        })
    }

    fn contains_rectangle(&self, i: usize, j: usize) -> bool {
        let b = Bounds::new(self.vertices[i], self.vertices[j]);
        let p = &self.exterior_prefix;
        let below_left = p[b.bottom + 1][b.left] - p[b.top][b.left];
        let through_right = p[b.bottom + 1][b.right + 1] - p[b.top][b.right + 1];
        through_right == below_left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3\n";

    #[test]
    fn example_both_parts() {
        assert_eq!(solve(9, 1, EXAMPLE).unwrap(), "50");
        assert_eq!(solve(9, 2, EXAMPLE).unwrap(), "24");
    }

    #[test]
    fn real_input_matches_zig() {
        let input = include_str!("data/2025_9_movie_theater.txt");
        assert_eq!(solve(9, 1, input).unwrap(), "4761736832");
        assert_eq!(solve(9, 2, input).unwrap(), "1452422268");
    }

    #[test]
    fn concave_notch_rejects_even_a_single_row_across_the_exterior() {
        let points = [(0, 0), (6, 0), (6, 6), (4, 6), (4, 2), (2, 2), (2, 6), (0, 6)];
        let theater = Theater::new(&points).unwrap();
        assert!(!theater.contains_rectangle(2, 7));
        assert!(theater.contains_rectangle(4, 5));
        assert!(theater.contains_rectangle(1, 3));
    }

    #[test]
    fn coordinates_can_span_the_full_signed_range() {
        let input = "-9223372036854775808,0\n9223372036854775807,0\n";
        assert_eq!(solve(9, 1, input).unwrap(), "18446744073709551616");
        assert_eq!(solve(9, 2, input).unwrap(), "18446744073709551616");
    }

    #[test]
    fn invalid_input_is_reported() {
        assert!(solve(9, 1, "9,5,3").is_err());
        assert!(solve(9, 2, "0,0\n1,1").is_err());
        assert!(solve(8, 1, "").is_err());
        assert!(solve(9, 3, "").is_err());
    }
}

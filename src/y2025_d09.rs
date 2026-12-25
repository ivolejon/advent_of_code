type Point = (i128, i128);

pub fn solve(input: &str) -> (i128, i128) {
    let tiles: Vec<Point> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (x, y) = line.split_once(',').expect("expected x,y coordinates");
            (x.parse().unwrap(), y.parse().unwrap())
        })
        .collect();
    let edges: Vec<_> = tiles
        .iter()
        .copied()
        .zip(tiles.iter().copied().cycle().skip(1))
        .collect();
    let mut part1 = i128::from(!tiles.is_empty());
    let mut part2 = 0;

    for (i, &(x, y)) in tiles.iter().enumerate() {
        for &(u, v) in &tiles[i + 1..] {
            let (left, right) = (x.min(u), x.max(u));
            let (bottom, top) = (y.min(v), y.max(v));
            let area = (right - left + 1) * (top - bottom + 1);
            part1 = part1.max(area);

            // Match the Zig solver: polygon edges may touch the rectangle's
            // boundary, but must not cross its interior.
            if area > part2
                && edges.iter().all(|&((x1, y1), (x2, y2))| {
                    x1.max(x2) <= left
                        || x1.min(x2) >= right
                        || y1.max(y2) <= bottom
                        || y1.min(y2) >= top
                })
            {
                part2 = area;
            }
        }
    }

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example() {
        let input = "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3\n";
        assert_eq!(solve(input), (50, 24));
    }

    #[test]
    fn inclusive_area() {
        assert_eq!(solve("-1,-1\n1,-1\n1,0\n-1,0"), (6, 6));
        assert_eq!(solve("0,0"), (1, 0));
        assert_eq!(solve(""), (0, 0));
    }

    #[test]
    fn bundled_input() {
        let input = include_str!("data/2025_9_movie_theater.txt");
        assert_eq!(solve(input), (4_761_736_832, 1_452_422_268));
    }
}

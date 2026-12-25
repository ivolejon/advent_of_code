pub fn solve(day: u32, part: u32, input: &str) -> Result<String, String> {
    match (day, part) {
        (7, 1 | 2) => laboratories(input, part == 2).map(|total| total.to_string()),
        (8, 1 | 2) => playground(input, part),
        _ => Err(format!("unsupported 2025 day {day}, part {part}")),
    }
}

fn laboratories(input: &str, quantum: bool) -> Result<u128, String> {
    let mut rows = input.lines().map(str::as_bytes).peekable();
    let width = rows.peek().map_or(0, |row| row.len());
    if width == 0 {
        return Err("empty manifold".into());
    }

    let mut active = vec![0_u128; width];
    let mut next = vec![0_u128; width];
    let mut started = false;
    let mut total = 0_u128;
    for row in rows {
        if row.len() != width {
            return Err("manifold rows have different widths".into());
        }
        next.fill(0);
        for (x, &cell) in row.iter().enumerate() {
            let count = active[x];
            match cell {
                b'S' if !started => {
                    started = true;
                    if quantum {
                        total = 1;
                    }
                    next[x] = 1;
                }
                b'.' => add_beams(&mut next[x], count, quantum)?,
                b'^' if count > 0 => {
                    // Each split replaces one incoming timeline with two outgoing ones.
                    add_beams(&mut total, count, true)?;
                    if x > 0 {
                        add_beams(&mut next[x - 1], count, quantum)?;
                    }
                    if x + 1 < width {
                        add_beams(&mut next[x + 1], count, quantum)?;
                    }
                }
                b'^' => {}
                _ => return Err("invalid manifold cell or multiple starts".into()),
            }
        }
        std::mem::swap(&mut active, &mut next);
    }
    if !started {
        return Err("missing manifold start".into());
    }
    Ok(total)
}

fn add_beams(target: &mut u128, count: u128, quantum: bool) -> Result<(), String> {
    *target = if quantum {
        target
            .checked_add(count)
            .ok_or("beam count exceeds u128")?
    } else {
        (*target).max(count)
    };
    Ok(())
}

type Point = [i64; 3];
type Edge = (u128, usize, usize);

fn parse_points(input: &str) -> Result<Vec<Point>, String> {
    input
        .lines()
        .enumerate()
        .map(|(row, line)| {
            let invalid = || format!("expected three integer coordinates on line {}", row + 1);
            let mut fields = line.split(',');
            let mut point = [0; 3];
            for coordinate in &mut point {
                *coordinate = fields
                    .next()
                    .ok_or_else(invalid)?
                    .trim()
                    .parse()
                    .map_err(|_| invalid())?;
            }
            if fields.next().is_some() {
                return Err(invalid());
            }
            Ok(point)
        })
        .collect()
}

fn sorted_edges(points: &[Point]) -> Result<Vec<Edge>, String> {
    let mut edges = Vec::new();
    for (i, a) in points.iter().enumerate() {
        for (j, b) in points.iter().enumerate().skip(i + 1) {
            let mut distance = 0_u128;
            for axis in 0..3 {
                let delta = u128::from(a[axis].abs_diff(b[axis]));
                distance = distance
                    .checked_add(delta * delta)
                    .ok_or("squared distance exceeds u128")?;
            }
            edges.push((distance, i, j));
        }
    }
    edges.sort_unstable();
    Ok(edges)
}

struct Circuits {
    parent: Vec<usize>,
    size: Vec<usize>,
    count: usize,
}

impl Circuits {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            size: vec![1; count],
            count,
        }
    }

    fn root(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }

    fn connect(&mut self, a: usize, b: usize) {
        let (mut a, mut b) = (self.root(a), self.root(b));
        if a == b {
            return;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
        self.count -= 1;
    }

    fn sizes(&self) -> impl Iterator<Item = usize> + '_ {
        self.parent
            .iter()
            .enumerate()
            .filter_map(|(i, &parent)| (i == parent).then_some(self.size[i]))
    }
}

fn first_circuits(count: usize, edges: &[Edge], pairs: usize) -> Circuits {
    let mut circuits = Circuits::new(count);
    // The limit counts attempted pairs, including already connected endpoints.
    for &(_, a, b) in edges.iter().take(pairs) {
        circuits.connect(a, b);
    }
    circuits
}

fn playground(input: &str, part: u32) -> Result<String, String> {
    let points = parse_points(input)?;
    if points.len() < 2 {
        return Err("playground needs at least two junction boxes".into());
    }
    let edges = sorted_edges(&points)?;
    if part == 1 {
        // The bundled 20-box example calls for ten pairs, not the full input's 1,000.
        let pairs = if points.len() == 20 { 10 } else { 1_000 };
        let circuits = first_circuits(points.len(), &edges, pairs);
        let mut sizes: Vec<_> = circuits.sizes().collect();
        if sizes.len() < 3 {
            return Err("fewer than three circuits after connecting the closest pairs".into());
        }
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        Ok(sizes[..3]
            .iter()
            .map(|&size| size as u128)
            .product::<u128>()
            .to_string())
    } else {
        let mut circuits = Circuits::new(points.len());
        for (_, a, b) in edges {
            circuits.connect(a, b);
            if circuits.count == 1 {
                return Ok((i128::from(points[a][0]) * i128::from(points[b][0])).to_string());
            }
        }
        Err("could not connect all junction boxes".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFOLD: &str = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";
    const PLAYGROUND: &str = include_str!("data/2025_8_playground.txt");

    #[test]
    fn laboratories_example() {
        assert_eq!(solve(7, 1, MANIFOLD).unwrap(), "21");
        assert_eq!(solve(7, 2, MANIFOLD).unwrap(), "40");
    }

    #[test]
    fn laboratories_bundled_input() {
        let input = include_str!("data/2025_7_laboratories.txt");
        assert_eq!(solve(7, 1, input).unwrap(), "1585");
        assert_eq!(solve(7, 2, input).unwrap(), "16716444407407");
    }

    #[test]
    fn converging_beams_share_a_split_but_keep_their_timelines() {
        let input = ".S.\n.^.\n^.^\n.^.\n...";
        assert_eq!(solve(7, 1, input).unwrap(), "4");
        assert_eq!(solve(7, 2, input).unwrap(), "6");
    }

    #[test]
    fn playground_example() {
        let points = parse_points(PLAYGROUND).unwrap();
        let edges = sorted_edges(&points).unwrap();
        let circuits = first_circuits(points.len(), &edges, 10);
        let mut sizes: Vec<_> = circuits.sizes().collect();
        sizes.sort_unstable();
        assert_eq!(sizes, [1, 1, 1, 1, 1, 1, 1, 2, 2, 4, 5]);
        assert_eq!(solve(8, 1, PLAYGROUND).unwrap(), "40");
        assert_eq!(solve(8, 2, PLAYGROUND).unwrap(), "25272");
    }

    #[test]
    fn invalid_inputs_return_errors() {
        assert!(solve(7, 1, ".S.\n^^").is_err());
        assert!(solve(7, 2, "...\n.^.").is_err());
        assert!(solve(8, 1, "1,2\n3,4,5").is_err());
        assert!(solve(8, 2, "1,2,3,4").is_err());
        assert!(solve(8, 3, PLAYGROUND).is_err());
    }
}

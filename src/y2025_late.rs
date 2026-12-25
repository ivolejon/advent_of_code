const LABORATORIES: &str = include_str!("data/2025_7_laboratories.txt");
const PLAYGROUND: &str = include_str!("data/2025_8_playground.txt");
const MOVIE_THEATER: &str = include_str!("data/2025_9_movie_theater.txt");

pub fn solve(day: u8, part: u8) -> Option<String> {
    match (day, part) {
        (7, 1 | 2) => {
            let (splits, timelines) = laboratories(LABORATORIES);
            Some(if part == 1 { splits } else { timelines }.to_string())
        }
        // The repository ships the 20-box example, whose part-one limit is 10.
        (8, 1 | 2) => playground(PLAYGROUND, part, 10).map(|answer| answer.to_string()),
        (9, 1 | 2) => Some(movie_theater(MOVIE_THEATER, part == 2).to_string()),
        _ => None,
    }
}

fn laboratories(input: &str) -> (u64, u64) {
    let mut rows = input.lines();
    let top = rows.next().expect("missing manifold").as_bytes();
    let start = top
        .iter()
        .position(|&cell| cell == b'S')
        .expect("missing source");
    let mut beams = vec![0_u64; top.len()];
    let mut next = beams.clone();
    beams[start] = 1;
    let mut splits = 0;
    let mut exited = 0;

    for row in rows {
        next.fill(0);
        for (x, (cell, paths)) in row.bytes().zip(beams.iter().copied()).enumerate() {
            if cell == b'^' && paths > 0 {
                // A splitter counts once, but it branches every timeline reaching it.
                splits += 1;
                for neighbor in [x.checked_sub(1), Some(x + 1)] {
                    if let Some(slot) = neighbor.and_then(|i| next.get_mut(i)) {
                        *slot += paths;
                    } else {
                        exited += paths;
                    }
                }
            } else {
                next[x] += paths;
            }
        }
        std::mem::swap(&mut beams, &mut next);
    }
    (splits, exited + beams.iter().sum::<u64>())
}

fn coordinates<const N: usize>(input: &str) -> Vec<[i64; N]> {
    input
        .lines()
        .map(|line| {
            let mut fields = line.split(',');
            std::array::from_fn(|_| {
                fields
                    .next()
                    .expect("missing coordinate")
                    .parse()
                    .expect("invalid coordinate")
            })
        })
        .collect()
}

struct Circuits {
    parent: Vec<usize>,
    sizes: Vec<usize>,
    remaining: usize,
}

impl Circuits {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            sizes: vec![1; n],
            remaining: n,
        }
    }

    fn root(&mut self, mut node: usize) -> usize {
        while self.parent[node] != node {
            self.parent[node] = self.parent[self.parent[node]];
            node = self.parent[node];
        }
        node
    }

    fn connect(&mut self, i: usize, j: usize) {
        let (mut a, mut b) = (self.root(i), self.root(j));
        if a != b {
            if self.sizes[a] < self.sizes[b] {
                std::mem::swap(&mut a, &mut b);
            }
            self.parent[b] = a;
            self.sizes[a] += self.sizes[b];
            self.remaining -= 1;
        }
    }
}

fn playground(input: &str, part: u8, pair_limit: usize) -> Option<i64> {
    let boxes = coordinates::<3>(input);
    let mut edges = Vec::new();
    for (i, a) in boxes.iter().enumerate() {
        for (j, b) in boxes.iter().enumerate().skip(i + 1) {
            let squared: i64 = a.iter().zip(b).map(|(x, y)| (x - y).pow(2)).sum();
            edges.push((squared, i, j));
        }
    }
    edges.sort_unstable();

    let mut circuits = Circuits::new(boxes.len());
    if part == 1 {
        // Repeated connections within a circuit still consume one of the closest pairs.
        for (_, i, j) in edges.into_iter().take(pair_limit) {
            circuits.connect(i, j);
        }
        let mut sizes: Vec<_> = (0..boxes.len())
            .filter(|&i| circuits.parent[i] == i)
            .map(|i| circuits.sizes[i] as i64)
            .collect();
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        Some(sizes.into_iter().take(3).product())
    } else {
        for (_, i, j) in edges {
            circuits.connect(i, j);
            if circuits.remaining == 1 {
                return Some(boxes[i][0] * boxes[j][0]);
            }
        }
        None
    }
}

// Each axis is partitioned at every vertex coordinate and immediately after it.
// A compressed cell can stand for many tiles, but all are inside or all are outside.
struct GreenTiles {
    xs: Vec<i64>,
    ys: Vec<i64>,
    outside_prefix: Vec<Vec<usize>>,
}

impl GreenTiles {
    fn new(vertices: &[[i64; 2]]) -> Self {
        fn cuts(vertices: &[[i64; 2]], axis: usize) -> Vec<i64> {
            let mut cuts: Vec<_> = vertices
                .iter()
                .flat_map(|p| [p[axis], p[axis] + 1])
                .collect();
            cuts.sort_unstable();
            cuts.dedup();
            cuts
        }

        let xs = cuts(vertices, 0);
        let ys = cuts(vertices, 1);
        let (width, height) = (xs.len() - 1, ys.len() - 1);
        let mut allowed = vec![vec![false; width]; height];
        let mut crossings = vec![Vec::new(); height];
        let indexes: Vec<_> = vertices
            .iter()
            .map(|&[x, y]| (xs.binary_search(&x).unwrap(), ys.binary_search(&y).unwrap()))
            .collect();
        for (&(x1, y1), &(x2, y2)) in indexes.iter().zip(indexes.iter().cycle().skip(1)) {
            if y1 == y2 {
                allowed[y1][x1.min(x2)..=x1.max(x2)].fill(true);
            } else {
                let (bottom, top) = (y1.min(y2), y1.max(y2));
                // Include every boundary tile, but count a vertical crossing only
                // on its half-open y range to avoid counting the same corner twice.
                for row in &mut allowed[bottom..=top] {
                    row[x1] = true;
                }
                for row in &mut crossings[bottom..top] {
                    row.push(x1);
                }
            }
        }
        let mut outside_prefix = vec![vec![0; width + 1]; height + 1];
        for (y, (row, crossing)) in allowed.iter_mut().zip(&mut crossings).enumerate() {
            crossing.sort_unstable();
            // Between successive entry and exit crossings the row is inside.
            for pair in crossing.chunks_exact(2) {
                row[pair[0]..=pair[1]].fill(true);
            }
            let mut outside = 0;
            for (x, &inside) in row.iter().enumerate() {
                outside += usize::from(!inside);
                outside_prefix[y + 1][x + 1] = outside_prefix[y][x + 1] + outside;
            }
        }
        Self {
            xs,
            ys,
            outside_prefix,
        }
    }

    fn contains_rectangle(&self, a: [i64; 2], b: [i64; 2]) -> bool {
        let x1 = self.xs.binary_search(&a[0].min(b[0])).unwrap();
        let x2 = self.xs.binary_search(&a[0].max(b[0])).unwrap() + 1;
        let y1 = self.ys.binary_search(&a[1].min(b[1])).unwrap();
        let y2 = self.ys.binary_search(&a[1].max(b[1])).unwrap() + 1;
        let prefix = &self.outside_prefix;
        prefix[y2][x2] - prefix[y1][x2] == prefix[y2][x1] - prefix[y1][x1]
    }
}

fn movie_theater(input: &str, require_green: bool) -> u64 {
    let tiles = coordinates::<2>(input);
    if tiles.len() < 2 {
        return 0;
    }
    let green = require_green.then(|| GreenTiles::new(&tiles));
    let mut best = 0;
    for (i, &a) in tiles.iter().enumerate() {
        for &b in &tiles[i + 1..] {
            let area = (a[0].abs_diff(b[0]) + 1) * (a[1].abs_diff(b[1]) + 1);
            if area > best && green.as_ref().map_or(true, |g| g.contains_rectangle(a, b)) {
                best = area;
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laboratories_example() {
        let example = ".......S.......\n...............\n.......^.......\n...............\n......^.^......\n...............\n.....^.^.^.....\n...............\n....^.^...^....\n...............\n...^.^...^.^...\n...............\n..^...^.....^..\n...............\n.^.^.^.^.^...^.\n...............";
        assert_eq!(laboratories(example), (21, 40));
    }

    #[test]
    fn playground_example() {
        assert_eq!(solve(8, 1).as_deref(), Some("40"));
        assert_eq!(solve(8, 2).as_deref(), Some("25272"));
    }

    #[test]
    fn movie_theater_example() {
        let example = "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3";
        assert_eq!(movie_theater(example, false), 50);
        assert_eq!(movie_theater(example, true), 24);
    }

    #[test]
    fn movie_theater_checks_the_entire_rectangle_even_if_one_tile_high() {
        let theater = GreenTiles::new(&[
            [0, 0],
            [5, 0],
            [5, 5],
            [4, 5],
            [4, 1],
            [1, 1],
            [1, 5],
            [0, 5],
        ]);
        assert!(theater.contains_rectangle([0, 0], [5, 0]));
        assert!(!theater.contains_rectangle([1, 5], [4, 5]));
    }

    #[test]
    fn embedded_inputs_and_dispatch() {
        for (day, first, second) in [
            (7, "1585", "16716444407407"),
            (9, "4761736832", "1452422268"),
        ] {
            assert_eq!(solve(day, 1).as_deref(), Some(first));
            assert_eq!(solve(day, 2).as_deref(), Some(second));
        }
        assert_eq!(solve(7, 0), None);
        assert_eq!(solve(10, 1), None);
    }
}

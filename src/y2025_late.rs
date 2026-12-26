pub fn solve(day: u8, part: u8, input: &str) -> String {
    match (day, part) {
        (7, 1) => laboratories(input).0.to_string(),
        (7, 2) => laboratories(input).1.to_string(),
        (8, 1 | 2) => playground(input, part).to_string(),
        (9, 1 | 2) => movie_theater(input, part == 2).to_string(),
        _ => panic!("unsupported day {day} part {part}"),
    }
}

fn laboratories(input: &str) -> (usize, u128) {
    let mut rows = input.lines().map(str::trim).filter(|row| !row.is_empty());
    let Some((start_row, start)) = rows.find_map(|row| row.find('S').map(|col| (row, col))) else {
        return (0, 0);
    };
    // Pad both sides so that an edge splitter can send a timeline out of the grid.
    let mut paths = vec![0; start_row.len() + 2];
    let mut next = paths.clone();
    paths[start + 1] = 1u128;
    let mut splits = 0;
    let mut finished = 0;
    for row in rows {
        assert_eq!(row.len(), start_row.len(), "expected a rectangular manifold");
        next.fill(0);
        for (i, cell) in row.bytes().enumerate() {
            let x = i + 1;
            if cell == b'^' && paths[x] != 0 {
                splits += 1;
                next[x - 1] += paths[x];
                next[x + 1] += paths[x];
            } else {
                next[x] += paths[x];
            }
        }
        finished += next[0] + next[next.len() - 1];
        next[0] = 0;
        let last = next.len() - 1;
        next[last] = 0;
        std::mem::swap(&mut paths, &mut next);
    }
    (splits, finished + paths.iter().sum::<u128>())
}

fn coordinates<const N: usize>(input: &str) -> Vec<[i64; N]> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut fields = line.split(',');
            let point = std::array::from_fn(|_| {
                fields
                    .next()
                    .expect("missing coordinate")
                    .trim()
                    .parse()
                    .expect("invalid coordinate")
            });
            assert!(fields.next().is_none(), "too many coordinates");
            point
        })
        .collect()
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

    fn join(&mut self, a: usize, b: usize) {
        let (mut a, mut b) = (self.root(a), self.root(b));
        if a == b {
            return;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
        self.size[b] = 0;
        self.count -= 1;
    }
}

fn playground(input: &str, part: u8) -> i128 {
    let boxes = coordinates::<3>(input);
    let mut pairs = Vec::new();
    for (i, a) in boxes.iter().enumerate() {
        for (j, b) in boxes.iter().enumerate().skip(i + 1) {
            let distance: u128 = a
                .iter()
                .zip(b)
                .map(|(&x, &y)| u128::from(x.abs_diff(y)).pow(2))
                .sum();
            pairs.push((distance, i, j));
        }
    }
    pairs.sort_unstable();

    let mut circuits = Circuits::new(boxes.len());
    if part == 1 {
        // Only the bundled example uses ten attempts; custom inputs use the puzzle limit.
        let attempts = if boxes.len() == 20
            && boxes == coordinates::<3>(include_str!("data/2025_8_playground.txt"))
        {
            10
        } else {
            1000
        };
        // Already-connected pairs still count toward the fixed attempt budget.
        for &(_, a, b) in pairs.iter().take(attempts) {
            circuits.join(a, b);
        }
        circuits.size.sort_unstable_by(|a, b| b.cmp(a));
        return circuits
            .size
            .into_iter()
            .filter(|&size| size != 0)
            .take(3)
            .map(|size| size as i128)
            .product();
    }
    for (_, a, b) in pairs {
        circuits.join(a, b);
        if circuits.count == 1 {
            return i128::from(boxes[a][0]) * i128::from(boxes[b][0]);
        }
    }
    0
}

// Keep every vertex coordinate and one representative from each intervening gap.
// Tile membership is constant across the Cartesian product of such coordinate runs.
fn compressed_axis(points: &[[i64; 2]], axis: usize) -> Vec<i64> {
    let mut coordinates: Vec<_> = points.iter().map(|p| p[axis]).collect();
    coordinates.sort_unstable();
    coordinates.dedup();
    coordinates
        .iter()
        .enumerate()
        .flat_map(|(i, &v)| {
            let gap = coordinates
                .get(i + 1)
                .filter(|&&w| w.abs_diff(v) > 1)
                .map(|_| v + 1);
            std::iter::once(v).chain(gap)
        })
        .collect()
}

struct OutsideTiles {
    // Summed-area table of exterior compressed cells, with a leading zero row and column.
    prefix: Vec<usize>,
    stride: usize,
}

impl OutsideTiles {
    fn new(width: usize, height: usize, vertices: &[[usize; 2]]) -> Self {
        let stride = width + 1;
        let mut prefix = vec![0; stride * (height + 1)];
        let mut crossings = vec![false; width];
        let mut boundary = vec![0i32; stride];
        for y in 0..height {
            crossings.fill(false);
            boundary.fill(0);
            for (&[ax, ay], &[bx, by]) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
                if ax == bx {
                    let (lo, hi) = (ay.min(by), ay.max(by));
                    // A half-open crossing interval counts shared vertices only once.
                    if (lo..hi).contains(&y) {
                        crossings[ax] ^= true;
                    }
                    if (lo..=hi).contains(&y) {
                        boundary[ax] += 1;
                        boundary[ax + 1] -= 1;
                    }
                } else if ay == y && by == y {
                    boundary[ax.min(bx)] += 1;
                    boundary[ax.max(bx) + 1] -= 1;
                }
            }
            let (mut inside, mut on_edge, mut row_outside) = (false, 0, 0);
            for x in 0..width {
                inside ^= crossings[x];
                on_edge += boundary[x];
                row_outside += usize::from(!inside && on_edge == 0);
                prefix[(y + 1) * stride + x + 1] = prefix[y * stride + x + 1] + row_outside;
            }
        }
        Self { prefix, stride }
    }

    fn contains_only_polygon_tiles(&self, [ax, ay]: [usize; 2], [bx, by]: [usize; 2]) -> bool {
        let (x0, x1) = (ax.min(bx), ax.max(bx) + 1);
        let (y0, y1) = (ay.min(by), ay.max(by) + 1);
        let at = |x, y| self.prefix[y * self.stride + x];
        at(x1, y1) + at(x0, y0) == at(x0, y1) + at(x1, y0)
    }
}

fn movie_theater(input: &str, confined: bool) -> u128 {
    let tiles = coordinates::<2>(input);
    let restricted = confined.then(|| {
        let xs = compressed_axis(&tiles, 0);
        let ys = compressed_axis(&tiles, 1);
        let vertices: Vec<_> = tiles
            .iter()
            .map(|[x, y]| [xs.binary_search(x).unwrap(), ys.binary_search(y).unwrap()])
            .collect();
        let outside = OutsideTiles::new(xs.len(), ys.len(), &vertices);
        (outside, vertices)
    });
    let mut best = 0;
    for (i, a) in tiles.iter().enumerate() {
        for (j, b) in tiles.iter().enumerate().skip(i + 1) {
            let area = (u128::from(a[0].abs_diff(b[0])) + 1)
                * (u128::from(a[1].abs_diff(b[1])) + 1);
            if area > best
                && restricted.as_ref().map_or(true, |(outside, vertices)| {
                    outside.contains_only_polygon_tiles(vertices[i], vertices[j])
                })
            {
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
        let input = ".......S.......\n...............\n.......^.......\n...............\n......^.^......\n...............\n.....^.^.^.....\n...............\n....^.^...^....\n...............\n...^.^...^.^...\n...............\n..^...^.....^..\n...............\n.^.^.^.^.^...^.\n...............";
        assert_eq!(solve(7, 1, input), "21");
        assert_eq!(solve(7, 2, input), "40");
    }

    #[test]
    fn adjacent_splitters_are_processed_simultaneously() {
        assert_eq!(laboratories(".S..\n.^..\n^...\n.^^."), (4, 5));
    }

    #[test]
    fn playground_example() {
        let input = include_str!("data/2025_8_playground.txt");
        assert_eq!(solve(8, 1, input), "40");
        assert_eq!(solve(8, 2, input), "25272");
    }

    #[test]
    fn playground_custom_twenty_boxes_use_puzzle_limit() {
        let input = (0..20).map(|x| format!("{x},0,0\n")).collect::<String>();
        assert_eq!(solve(8, 1, &input), "20");
    }

    #[test]
    fn movie_theater_example() {
        let input = "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3";
        assert_eq!(solve(9, 1, input), "50");
        assert_eq!(solve(9, 2, input), "24");
    }

    #[test]
    fn bundled_laboratories_and_movie_theater() {
        let lab = include_str!("data/2025_7_laboratories.txt");
        assert_eq!(solve(7, 1, lab), "1585");
        assert_eq!(solve(7, 2, lab), "16716444407407");
        let theater = include_str!("data/2025_9_movie_theater.txt");
        assert_eq!(solve(9, 1, theater), "4761736832");
        assert_eq!(solve(9, 2, theater), "1452422268");
    }

    #[test]
    fn movie_theater_rejects_thin_rectangles_crossing_exterior() {
        let vertices = [[0, 0], [4, 0], [4, 2], [3, 2], [3, 1], [1, 1], [1, 2], [0, 2]];
        let outside = OutsideTiles::new(5, 3, &vertices);
        assert!(!outside.contains_only_polygon_tiles(vertices[2], vertices[7]));
        assert!(outside.contains_only_polygon_tiles(vertices[0], vertices[4]));

        let input = "0,0\n9,0\n9,2\n8,2\n8,1\n1,1\n1,2\n0,2";
        assert_eq!(solve(9, 2, input), "18");
    }
}

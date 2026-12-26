/// Count reached splitters (part 1) or all resulting timelines (part 2).
pub fn day7(input: &str, part: u8) -> i128 {
    assert!(matches!(part, 1 | 2), "invalid part");
    let rows: Vec<_> = input.lines().collect();
    let width = rows.iter().map(|row| row.len()).max().unwrap_or(0);
    let (start_row, start_col) = rows
        .iter()
        .enumerate()
        .find_map(|(y, row)| row.find('S').map(|x| (y, x)))
        .expect("missing beam source");

    // Padding keeps timelines that leave the grid at a side.
    let mut beams = vec![0; width + 2];
    let mut next = beams.clone();
    beams[start_col + 1] = 1;
    let mut splits = 0;
    for row in &rows[start_row + 1..] {
        next.fill(0);
        for (x, &count) in beams.iter().enumerate() {
            if count == 0 {
                continue;
            }
            if x > 0 && row.as_bytes().get(x - 1) == Some(&b'^') {
                splits += 1;
                next[x - 1] += count;
                next[x + 1] += count;
            } else {
                next[x] += count;
            }
        }
        std::mem::swap(&mut beams, &mut next);
    }

    if part == 1 {
        splits
    } else {
        beams.iter().sum()
    }
}

fn points<const N: usize>(input: &str) -> Vec<[i64; N]> {
    input
        .lines()
        .filter(|row| !row.trim().is_empty())
        .map(|row| {
            let mut fields = row.split(',');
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
    remaining: usize,
}

impl Circuits {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            size: vec![1; count],
            remaining: count,
        }
    }

    fn root(&mut self, mut node: usize) -> usize {
        while self.parent[node] != node {
            self.parent[node] = self.parent[self.parent[node]];
            node = self.parent[node];
        }
        node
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
        self.remaining -= 1;
    }
}

/// Connect junction boxes in order of increasing squared distance.
pub fn day8(input: &str, part: u8) -> i128 {
    assert!(matches!(part, 1 | 2), "invalid part");
    let boxes = points::<3>(input);
    // The bundled 20-box example uses 10 pairs; the full puzzle uses 1,000.
    let pair_limit = if boxes.len() == 20 { 10 } else { 1000 };
    playground(&boxes, part, pair_limit)
}

fn playground(boxes: &[[i64; 3]], part: u8, pair_limit: usize) -> i128 {
    let mut pairs = Vec::new();
    for (a, first) in boxes.iter().enumerate() {
        for (b, second) in boxes.iter().enumerate().skip(a + 1) {
            let distance: i128 = first
                .iter()
                .zip(second)
                .map(|(&x, &y)| (i128::from(x) - i128::from(y)).pow(2))
                .sum();
            pairs.push((distance, a, b));
        }
    }
    pairs.sort_unstable();

    let mut circuits = Circuits::new(boxes.len());
    if part == 1 {
        // Pairs already in the same circuit still count toward the limit.
        for (_, a, b) in pairs.into_iter().take(pair_limit) {
            circuits.join(a, b);
        }
        circuits.size.retain(|&size| size != 0);
        circuits.size.sort_unstable_by(|a, b| b.cmp(a));
        if circuits.size.is_empty() {
            return 0;
        }
        circuits
            .size
            .into_iter()
            .take(3)
            .map(|size| size as i128)
            .product()
    } else {
        for (_, a, b) in pairs {
            circuits.join(a, b);
            if circuits.remaining == 1 {
                return i128::from(boxes[a][0]) * i128::from(boxes[b][0]);
            }
        }
        0
    }
}

/// Find the largest inclusive tile rectangle between two red tiles.
pub fn day9(input: &str, part: u8) -> i128 {
    assert!(matches!(part, 1 | 2), "invalid part");
    let tiles = points::<2>(input);
    if tiles.len() < 2 {
        return 0;
    }
    let polygon = (part == 2).then(|| TilePolygon::new(&tiles));
    let mut best = 0;
    for (i, &[x1, y1]) in tiles.iter().enumerate() {
        for (j, &[x2, y2]) in tiles.iter().enumerate().skip(i + 1) {
            let area = (i128::from(x1.abs_diff(x2)) + 1) * (i128::from(y1.abs_diff(y2)) + 1);
            if area > best && polygon.as_ref().is_none_or(|p| p.contains_rectangle(i, j)) {
                best = area;
            }
        }
    }
    best
}

struct TilePolygon {
    vertices: Vec<[usize; 2]>,
    stride: usize,
    outside: Vec<usize>,
}

impl TilePolygon {
    fn new(tiles: &[[i64; 2]]) -> Self {
        let [xs, ys] = std::array::from_fn(|axis| compressed_axis(tiles, axis));
        let vertices: Vec<_> = tiles
            .iter()
            .map(|[x, y]| [xs.binary_search(x).unwrap(), ys.binary_search(y).unwrap()])
            .collect();
        let stride = xs.len() + 1;
        let mut outside = vec![0; stride * (ys.len() + 1)];
        let mut boundary = vec![false; xs.len()];
        let mut crossings = boundary.clone();
        for y in 0..ys.len() {
            boundary.fill(false);
            crossings.fill(false);
            for i in 0..vertices.len() {
                let [x1, y1] = vertices[i];
                let [x2, y2] = vertices[(i + 1) % vertices.len()];
                if y1 == y2 {
                    if y == y1 {
                        boundary[x1.min(x2)..=x1.max(x2)].fill(true);
                    }
                } else {
                    assert_eq!(x1, x2, "expected an axis-aligned polygon");
                    let (top, bottom) = (y1.min(y2), y1.max(y2));
                    if (top..=bottom).contains(&y) {
                        boundary[x1] = true;
                    }
                    // Use half-open edge ranges to handle parity at horizontal edges.
                    if (top..bottom).contains(&y) {
                        crossings[x1] = !crossings[x1];
                    }
                }
            }

            let mut inside = false;
            let mut row_outside = 0;
            for x in 0..xs.len() {
                row_outside += usize::from(!boundary[x] && !inside);
                inside ^= crossings[x];
                outside[(y + 1) * stride + x + 1] = outside[y * stride + x + 1] + row_outside;
            }
        }
        Self {
            vertices,
            stride,
            outside,
        }
    }

    fn contains_rectangle(&self, a: usize, b: usize) -> bool {
        let [x1, y1] = self.vertices[a];
        let [x2, y2] = self.vertices[b];
        let (left, right) = (x1.min(x2), x1.max(x2) + 1);
        let (top, bottom) = (y1.min(y2), y1.max(y2) + 1);
        let prefix = |x, y| self.outside[y * self.stride + x];
        // No exterior tiles were added within the inclusive rectangle.
        prefix(right, bottom) - prefix(right, top) == prefix(left, bottom) - prefix(left, top)
    }
}

fn compressed_axis(tiles: &[[i64; 2]], axis: usize) -> Vec<i64> {
    let mut coords: Vec<_> = tiles.iter().map(|p| p[axis]).collect();
    coords.sort_unstable();
    coords.dedup();
    let mut compressed = vec![coords[0]];
    for pair in coords.windows(2) {
        // Tile membership is constant across the open gap between vertex coordinates.
        if pair[0] + 1 < pair[1] {
            compressed.push(pair[0] + 1);
        }
        compressed.push(pair[1]);
    }
    compressed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laboratories_example() {
        let input = ".......S.......\n...............\n.......^.......\n...............\n\
                     ......^.^......\n...............\n.....^.^.^.....\n...............\n\
                     ....^.^...^....\n...............\n...^.^...^.^...\n...............\n\
                     ..^...^.....^..\n...............\n.^.^.^.^.^...^.\n...............";
        assert_eq!(day7(input, 1), 21);
        assert_eq!(day7(input, 2), 40);
    }

    #[test]
    fn laboratories_adjacent_splitters_do_not_chain_in_one_row() {
        assert_eq!(day7("S..\n^^.\n...", 1), 1);
        assert_eq!(day7("S..\n^^.\n...", 2), 2);
    }

    #[test]
    fn playground_example_is_bundled_input() {
        let input = include_str!("../data/2025_8_playground.txt");
        assert_eq!(day8(input, 1), 40);
        assert_eq!(day8(input, 2), 25272);
    }

    #[test]
    fn playground_pair_budget_includes_redundant_connections() {
        let boxes = [[0, 0, 0], [1, 0, 0], [2, 0, 0], [8, 0, 0], [20, 0, 0]];
        assert_eq!(playground(&boxes, 1, 3), 3);
        assert_eq!(playground(&boxes, 1, 4), 4);
        assert_eq!(playground(&boxes, 2, 3), 160);
    }

    #[test]
    fn movie_theater_example() {
        let input = "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3";
        assert_eq!(day9(input, 1), 50);
        assert_eq!(day9(input, 2), 24);
    }

    #[test]
    fn movie_theater_rejects_rectangles_across_a_notch() {
        let input = "0,0\n8,0\n8,8\n6,8\n6,2\n2,2\n2,8\n0,8";
        assert_eq!(day9(input, 1), 81);
        assert_eq!(day9(input, 2), 27);
        let polygon = TilePolygon::new(&points(input));
        assert!(!polygon.contains_rectangle(2, 7)); // Even a single row can cross the notch.
        assert!(polygon.contains_rectangle(0, 1)); // A rectangle may lie on the boundary.
    }

    #[test]
    fn bundled_laboratories_and_movie_theater_answers() {
        let labs = include_str!("../data/2025_7_laboratories.txt");
        assert_eq!(day7(labs, 1), 1585);
        assert_eq!(day7(labs, 2), 16_716_444_407_407);
        let theater = include_str!("../data/2025_9_movie_theater.txt");
        assert_eq!(day9(theater, 1), 4_761_736_832);
        assert_eq!(day9(theater, 2), 1_452_422_268);
    }
}

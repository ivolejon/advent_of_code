pub fn solve(day: u8, part: u8, input: &str) -> i128 {
    match (day, part) {
        (7, 1 | 2) => laboratories(input, part),
        (8, 1 | 2) => playground(input, part),
        (9, 1 | 2) => movie_theater(input, part),
        _ => panic!("unsupported day/part: {day}/{part}"),
    }
}

fn laboratories(input: &str, part: u8) -> i128 {
    let mut rows = input.trim().lines().peekable();
    let width = rows.peek().map_or(0, |row| row.len());
    let mut incoming = vec![0i128; width];
    let mut outgoing = vec![0i128; width];
    let mut splits = 0;
    let mut finished = 0;

    for row in rows {
        assert_eq!(row.len(), width, "expected a rectangular manifold");
        for (x, cell) in row.bytes().enumerate() {
            let ways = incoming[x];
            match cell {
                b'S' => outgoing[x] += 1,
                b'^' if ways > 0 => {
                    splits += 1;
                    for neighbor in [x.checked_sub(1), (x + 1 < width).then_some(x + 1)] {
                        if let Some(neighbor) = neighbor {
                            outgoing[neighbor] += ways;
                        } else {
                            finished += ways;
                        }
                    }
                }
                _ => outgoing[x] += ways,
            }
        }
        // Split beams leave this row together; even adjacent splitters only see incoming beams.
        std::mem::swap(&mut incoming, &mut outgoing);
        outgoing.fill(0);
        if part == 1 {
            incoming.iter_mut().for_each(|ways| *ways = (*ways).min(1));
        }
    }

    if part == 1 {
        splits
    } else {
        finished + incoming.iter().sum::<i128>()
    }
}

fn points<const N: usize>(input: &str) -> Vec<[i128; N]> {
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

    fn root(&mut self, mut node: usize) -> usize {
        while self.parent[node] != node {
            self.parent[node] = self.parent[self.parent[node]];
            node = self.parent[node];
        }
        node
    }

    fn connect(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.root(a), self.root(b));
        if a == b {
            return false;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
        self.count -= 1;
        true
    }
}

fn playground(input: &str, part: u8) -> i128 {
    let boxes = points::<3>(input);
    if boxes.is_empty() {
        return 0;
    }
    let mut edges = Vec::new();
    for (i, a) in boxes.iter().enumerate() {
        for (j, b) in boxes.iter().enumerate().skip(i + 1) {
            let squared_distance = (0..3).map(|k| (a[k] - b[k]).pow(2)).sum::<i128>();
            edges.push((squared_distance, i, j));
        }
    }
    edges.sort_unstable();
    let mut circuits = Circuits::new(boxes.len());

    if part == 1 {
        // The small example uses ten pairs; the full puzzle uses one thousand.
        let pairs = if boxes.len() <= 20 { 10 } else { 1000 };
        // A pair inside the same circuit still counts toward the limit.
        for (_, a, b) in edges.into_iter().take(pairs) {
            circuits.connect(a, b);
        }
        let mut sizes: Vec<_> = circuits
            .size
            .iter()
            .enumerate()
            .filter_map(|(i, &size)| (circuits.parent[i] == i).then_some(size))
            .collect();
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        sizes.into_iter().take(3).map(|size| size as i128).product()
    } else {
        for (_, a, b) in edges {
            if circuits.connect(a, b) && circuits.count == 1 {
                return boxes[a][0] * boxes[b][0];
            }
        }
        0
    }
}

// Keep every vertex coordinate and one representative from each nonempty integer gap.
// On each axis there is no polygon boundary in the interior of a gap.
fn compress_axis(mut axis: Vec<i128>) -> Vec<i128> {
    axis.sort_unstable();
    axis.dedup();
    let mut compressed = Vec::new();
    for x in axis {
        if let Some(&previous) = compressed.last() {
            if previous + 1 < x {
                compressed.push(previous + 1);
            }
        }
        compressed.push(x);
    }
    compressed
}

fn exterior_prefix(vertices: &[[usize; 2]], width: usize, height: usize) -> Vec<usize> {
    const BOUNDARY: u8 = 1;
    const CROSSING: u8 = 2;
    let mut marks = vec![0; width * height];
    for i in 0..vertices.len() {
        let [x1, y1] = vertices[i];
        let [x2, y2] = vertices[(i + 1) % vertices.len()];
        if x1 == x2 {
            let (top, bottom) = (y1.min(y2), y1.max(y2));
            for y in top..=bottom {
                let tile = &mut marks[y * width + x1];
                *tile |= BOUNDARY;
                // Count a vertex at only one end of the edge in the parity test.
                if y < bottom {
                    *tile ^= CROSSING;
                }
            }
        } else {
            assert_eq!(y1, y2, "expected axis-aligned polygon edges");
            for x in x1.min(x2)..=x1.max(x2) {
                marks[y1 * width + x] |= BOUNDARY;
            }
        }
    }

    let stride = width + 1;
    let mut prefix = vec![0; (height + 1) * stride];
    for y in 0..height {
        let mut inside = false;
        let mut row_exterior = 0;
        for x in 0..width {
            let tile = marks[y * width + x];
            inside ^= tile & CROSSING != 0;
            row_exterior += usize::from(!inside && tile & BOUNDARY == 0);
            prefix[(y + 1) * stride + x + 1] = prefix[y * stride + x + 1] + row_exterior;
        }
    }
    prefix
}

fn contains_exterior(
    prefix: &[usize],
    stride: usize,
    [x1, y1]: [usize; 2],
    [x2, y2]: [usize; 2],
) -> bool {
    let (left, right) = (x1.min(x2), x1.max(x2) + 1);
    let (top, bottom) = (y1.min(y2), y1.max(y2) + 1);
    let count = |x, y| prefix[y * stride + x];
    count(right, bottom) - count(right, top) > count(left, bottom) - count(left, top)
}

fn movie_theater(input: &str, part: u8) -> i128 {
    let tiles = points::<2>(input);
    let (compressed_tiles, width, exterior) = if part == 2 {
        let xs = compress_axis(tiles.iter().map(|tile| tile[0]).collect());
        let ys = compress_axis(tiles.iter().map(|tile| tile[1]).collect());
        let indices: Vec<_> = tiles
            .iter()
            .map(|[x, y]| [xs.binary_search(x).unwrap(), ys.binary_search(y).unwrap()])
            .collect();
        let exterior = exterior_prefix(&indices, xs.len(), ys.len());
        (indices, xs.len(), exterior)
    } else {
        (Vec::new(), 0, Vec::new())
    };

    let mut best = 0;
    for (i, &[x1, y1]) in tiles.iter().enumerate() {
        for (j, &[x2, y2]) in tiles.iter().enumerate().skip(i + 1) {
            let area = ((x2 - x1).abs() + 1) * ((y2 - y1).abs() + 1);
            if area > best
                && (part == 1
                    || !contains_exterior(
                        &exterior,
                        width + 1,
                        compressed_tiles[i],
                        compressed_tiles[j],
                    ))
            {
                best = area;
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn laboratories_example() {
        let input = ".......S.......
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
        assert_eq!(solve(7, 1, input), 21);
        assert_eq!(solve(7, 2, input), 40);
    }

    #[test]
    fn merging_timelines_share_one_split() {
        let input = ".S.\n.^.\n^.^\n.^.";
        assert_eq!(solve(7, 1, input), 4);
        assert_eq!(solve(7, 2, input), 6);
    }

    #[test]
    fn playground_example() {
        let input = "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";
        assert_eq!(solve(8, 1, input), 40);
        assert_eq!(solve(8, 2, input), 25272);
    }

    #[test]
    fn movie_theater_example() {
        let input = "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3";
        assert_eq!(solve(9, 1, input), 50);
        assert_eq!(solve(9, 2, input), 24);
    }

    #[test]
    fn concavity_excludes_rectangles_that_cross_the_notch() {
        let input = "0,0\n6,0\n6,6\n5,6\n5,1\n1,1\n1,6\n0,6";
        assert_eq!(solve(9, 1, input), 49);
        assert_eq!(solve(9, 2, input), 14);
    }
}

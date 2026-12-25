pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    if !(1..=2).contains(&part) {
        return Err(format!("unsupported part {part}"));
    }
    match day {
        7 => laboratories(input, part == 2).map(|answer| answer.to_string()),
        8 => playground(input, part == 2),
        9 => movie_theater(input, part == 2).map(|answer| answer.to_string()),
        _ => Err(format!("unsupported day {day}")),
    }
}

fn laboratories(input: &str, quantum: bool) -> Result<u128, String> {
    let rows: Vec<_> = input.lines().map(str::as_bytes).collect();
    let width = rows.first().map_or(0, |row| row.len());
    if width == 0 || rows.iter().any(|row| row.len() != width) {
        return Err("expected a nonempty rectangular manifold".into());
    }

    let mut beams = vec![0_u128; width];
    let mut next = vec![0_u128; width];
    let mut started = false;
    let mut splits = 0;
    let mut exited = 0;
    for row in rows {
        for (x, &cell) in row.iter().enumerate() {
            match cell {
                b'S' if !started => {
                    started = true;
                    accumulate(&mut next[x], 1, quantum)?;
                }
                b'^' if beams[x] != 0 => {
                    splits += 1;
                    for target in [x.checked_sub(1), (x + 1 < width).then_some(x + 1)] {
                        if let Some(target) = target {
                            accumulate(&mut next[target], beams[x], quantum)?;
                        } else if quantum {
                            accumulate(&mut exited, beams[x], true)?;
                        }
                    }
                }
                b'.' => accumulate(&mut next[x], beams[x], quantum)?,
                b'^' => {}
                _ => return Err(format!("invalid manifold cell {:?}", char::from(cell))),
            }
        }
        // Do not feed outgoing branches back into the current row. Only the
        // quantum count preserves multiplicity when beams share a column.
        std::mem::swap(&mut beams, &mut next);
        next.fill(0);
    }
    if !started {
        return Err("manifold has no start".into());
    }
    if !quantum {
        return Ok(splits);
    }
    for beam in beams {
        accumulate(&mut exited, beam, true)?;
    }
    Ok(exited)
}

fn accumulate(to: &mut u128, count: u128, quantum: bool) -> Result<(), String> {
    if quantum {
        *to = to.checked_add(count).ok_or("timeline count overflow")?;
    } else if count != 0 {
        *to = 1;
    }
    Ok(())
}

fn points<const N: usize>(input: &str) -> Result<Vec<[i64; N]>, String> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut fields = line.split(',');
            let mut point = [0; N];
            for coordinate in &mut point {
                *coordinate = fields
                    .next()
                    .and_then(|field| field.trim().parse().ok())
                    .ok_or_else(|| format!("invalid coordinate line: {line}"))?;
            }
            if fields.next().is_some() {
                return Err(format!("too many coordinates: {line}"));
            }
            Ok(point)
        })
        .collect()
}

struct Circuits {
    parent: Vec<usize>,
    sizes: Vec<usize>,
    count: usize,
}

impl Circuits {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            sizes: vec![1; count],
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

    fn connect(&mut self, a: usize, b: usize) {
        let (mut a, mut b) = (self.root(a), self.root(b));
        if a == b {
            return;
        }
        if self.sizes[a] < self.sizes[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.sizes[a] += self.sizes[b];
        self.sizes[b] = 0;
        self.count -= 1;
    }
}

fn playground(input: &str, all_connected: bool) -> Result<String, String> {
    let boxes = points::<3>(input)?;
    if boxes.len() < 2 {
        return Err("expected at least two junction boxes".into());
    }
    let mut edges = Vec::new();
    for (i, a) in boxes.iter().enumerate() {
        for (j, b) in boxes.iter().enumerate().skip(i + 1) {
            let mut distance = 0_u128;
            for axis in 0..3 {
                let delta = u128::from(a[axis].abs_diff(b[axis]));
                distance = distance
                    .checked_add(delta * delta)
                    .ok_or("distance overflow")?;
            }
            edges.push((distance, i, j));
        }
    }
    edges.sort_unstable();
    let mut circuits = Circuits::new(boxes.len());
    if all_connected {
        for (_, a, b) in edges {
            circuits.connect(a, b);
            if circuits.count == 1 {
                return Ok((i128::from(boxes[a][0]) * i128::from(boxes[b][0])).to_string());
            }
        }
        return Err("junction boxes did not form one circuit".into());
    }

    // The puzzle specifies 10 pairs for the bundled 20-box example and
    // 1,000 for the full input. A pair counts even if already connected.
    let connections = if boxes.len() == 20 { 10 } else { 1000 };
    for (_, a, b) in edges.into_iter().take(connections) {
        circuits.connect(a, b);
    }
    circuits.sizes.sort_unstable_by(|a, b| b.cmp(a));
    Ok(circuits
        .sizes
        .into_iter()
        .filter(|&size| size > 0)
        .take(3)
        .product::<usize>()
        .to_string())
}

struct Theater {
    vertices: Vec<[usize; 2]>,
    stride: usize,
    outside_prefix: Vec<usize>,
}

impl Theater {
    fn new(tiles: &[[i64; 2]]) -> Result<Self, String> {
        if tiles.len() < 4 {
            return Err("expected at least four polygon vertices".into());
        }
        let mut xs: Vec<_> = tiles.iter().map(|p| p[0]).collect();
        let mut ys: Vec<_> = tiles.iter().map(|p| p[1]).collect();
        xs.sort_unstable();
        xs.dedup();
        ys.sort_unstable();
        ys.dedup();

        // Odd positions represent vertex coordinates. Even positions are
        // intervals between them (or padding outside the polygon). Keep
        // intervals even when they contain no integer tile, so flood fill
        // can still reach the exterior through a narrow channel.
        let vertices: Vec<_> = tiles
            .iter()
            .map(|[x, y]| {
                [
                    2 * xs.binary_search(x).unwrap() + 1,
                    2 * ys.binary_search(y).unwrap() + 1,
                ]
            })
            .collect();
        let (width, height) = (2 * xs.len() + 1, 2 * ys.len() + 1);
        // Cell states: 0 = unreached, 1 = polygon boundary, 2 = exterior.
        let mut grid = vec![0_u8; width * height];
        for (i, &[ax, ay]) in vertices.iter().enumerate() {
            let [bx, by] = vertices[(i + 1) % vertices.len()];
            if ax != bx && ay != by {
                return Err("polygon edges must be axis-aligned".into());
            }
            for y in ay.min(by)..=ay.max(by) {
                for x in ax.min(bx)..=ax.max(bx) {
                    grid[y * width + x] = 1;
                }
            }
        }
        grid[0] = 2;
        let mut flood = vec![0_usize];
        while let Some(cell) = flood.pop() {
            let (x, y) = (cell % width, cell / width);
            for adjacent in [
                (x > 0).then(|| cell - 1),
                (x + 1 < width).then_some(cell + 1),
                (y > 0).then(|| cell - width),
                (y + 1 < height).then(|| cell + width),
            ]
            .into_iter()
            .flatten()
            {
                if grid[adjacent] == 0 {
                    grid[adjacent] = 2;
                    flood.push(adjacent);
                }
            }
        }

        // A summed-area table only counts exterior intervals that contain
        // at least one integer tile, allowing each rectangle query in O(1).
        fn has_tile(axis: &[i64], index: usize) -> bool {
            index % 2 == 1
                || (index > 0
                    && index < 2 * axis.len()
                    && axis[index / 2].abs_diff(axis[index / 2 - 1]) > 1)
        }
        let stride = width + 1;
        let mut outside_prefix = vec![0; stride * (height + 1)];
        for y in 0..height {
            let mut row_count = 0;
            for x in 0..width {
                if grid[y * width + x] == 2 && has_tile(&xs, x) && has_tile(&ys, y) {
                    row_count += 1;
                }
                let above = outside_prefix[y * stride + x + 1];
                outside_prefix[(y + 1) * stride + x + 1] = above + row_count;
            }
        }
        Ok(Self {
            vertices,
            stride,
            outside_prefix,
        })
    }

    fn contains_rectangle(&self, a: usize, b: usize) -> bool {
        let [ax, ay] = self.vertices[a];
        let [bx, by] = self.vertices[b];
        let (left, right) = (ax.min(bx), ax.max(bx) + 1);
        let (top, bottom) = (ay.min(by), ay.max(by) + 1);
        let prefix = |x, y| self.outside_prefix[y * self.stride + x];
        prefix(right, bottom) - prefix(right, top) == prefix(left, bottom) - prefix(left, top)
    }
}

fn movie_theater(input: &str, restricted: bool) -> Result<u128, String> {
    let tiles = points::<2>(input)?;
    if tiles.len() < 2 {
        return Err("expected at least two red tiles".into());
    }
    let theater = if restricted {
        Some(Theater::new(&tiles)?)
    } else {
        None
    };
    let mut largest = 0;
    for (i, a) in tiles.iter().enumerate() {
        for (j, b) in tiles.iter().enumerate().skip(i + 1) {
            let width = u128::from(a[0].abs_diff(b[0])) + 1;
            let height = u128::from(a[1].abs_diff(b[1])) + 1;
            if theater
                .as_ref()
                .map_or(true, |theater| theater.contains_rectangle(i, j))
            {
                let area = width.checked_mul(height).ok_or("rectangle area overflow")?;
                largest = largest.max(area);
            }
        }
    }
    Ok(largest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laboratories_example() {
        let input = ".......S.......\n...............\n.......^.......\n...............\n......^.^......\n...............\n.....^.^.^.....\n...............\n....^.^...^....\n...............\n...^.^...^.^...\n...............\n..^...^.....^..\n...............\n.^.^.^.^.^...^.\n...............";
        assert_eq!(solve(7, 1, input).unwrap(), "21");
        assert_eq!(solve(7, 2, input).unwrap(), "40");
    }

    #[test]
    fn laboratories_adjacent_splitters_and_edge() {
        let input = "S.\n^^";
        assert_eq!(solve(7, 1, input).unwrap(), "1");
        assert_eq!(solve(7, 2, input).unwrap(), "2");
        assert!(solve(7, 1, "S.\n^").is_err());
    }

    #[test]
    fn playground_example() {
        let input = "162,817,812\n57,618,57\n906,360,560\n592,479,940\n352,342,300\n466,668,158\n542,29,236\n431,825,988\n739,650,466\n52,470,668\n216,146,977\n819,987,18\n117,168,530\n805,96,715\n346,949,466\n970,615,88\n941,993,340\n862,61,35\n984,92,344\n425,690,689";
        assert_eq!(solve(8, 1, input).unwrap(), "40");
        assert_eq!(solve(8, 2, input).unwrap(), "25272");
    }

    #[test]
    fn theater_example() {
        let input = "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3";
        assert_eq!(solve(9, 1, input).unwrap(), "50");
        assert_eq!(solve(9, 2, input).unwrap(), "24");
    }

    #[test]
    fn theater_notch_and_narrow_channel() {
        let input = "0,0\n8,0\n8,5\n5,5\n5,2\n3,2\n3,5\n0,5";
        assert_eq!(solve(9, 1, input).unwrap(), "54");
        assert_eq!(solve(9, 2, input).unwrap(), "24");
        let narrow = "0,0\n8,0\n8,5\n5,5\n5,2\n4,2\n4,5\n0,5";
        assert_eq!(solve(9, 2, narrow).unwrap(), "54");
    }
}

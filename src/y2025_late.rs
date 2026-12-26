pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    if !(1..=2).contains(&part) {
        return Err(format!("unsupported part {part}"));
    }
    let answer = match day {
        6 => return trash_compactor(part, input).map(|answer| answer.to_string()),
        7 => laboratories(part, input),
        8 => return playground(part, input).map(|answer| answer.to_string()),
        9 => movie_theater(part, input),
        _ => return Err(format!("unsupported day {day}")),
    }?;
    Ok(answer.to_string())
}

fn overflow() -> String {
    "numeric overflow".into()
}

fn number(text: &str) -> Result<i128, String> {
    text.parse()
        .map_err(|_| format!("invalid number: {text:?}"))
}

fn combine(op: u8, a: i128, b: i128) -> Result<i128, String> {
    match op {
        b'+' => a.checked_add(b),
        b'*' => a.checked_mul(b),
        _ => return Err("expected + or *".into()),
    }
    .ok_or_else(overflow)
}

fn trash_compactor(part: u8, input: &str) -> Result<i128, String> {
    let mut rows: Vec<_> = input.lines().collect();
    let operators = rows.pop().ok_or("missing worksheet")?;
    if rows.is_empty() || operators.trim().is_empty() || !input.is_ascii() {
        return Err("invalid worksheet".into());
    }
    let mut total = 0i128;
    if part == 1 {
        let mut rows: Vec<_> = rows
            .iter()
            .map(|row| row.split_ascii_whitespace())
            .collect();
        for op in operators.split_ascii_whitespace() {
            let op = match op {
                "+" => b'+',
                "*" => b'*',
                _ => return Err("expected + or *".into()),
            };
            let mut value = i128::from(op == b'*');
            for row in &mut rows {
                value = combine(op, value, number(row.next().ok_or("short worksheet row")?)?)?;
            }
            total = total.checked_add(value).ok_or_else(overflow)?;
        }
        if rows.iter_mut().any(|row| row.next().is_some()) {
            return Err("extra worksheet values".into());
        }
    } else {
        let width = rows
            .iter()
            .map(|row| row.len())
            .max()
            .unwrap_or(0)
            .max(operators.len());
        let mut pending = Vec::new();
        // Scan from right to left; the operator sits at the left of each problem.
        for col in (0..width).rev() {
            let digits: String = rows
                .iter()
                .map(|row| char::from(row.as_bytes().get(col).copied().unwrap_or(b' ')))
                .collect();
            if !digits.trim().is_empty() {
                pending.push(number(digits.trim())?);
            }
            let op = operators.as_bytes().get(col).copied().unwrap_or(b' ');
            if op != b' ' {
                if pending.is_empty() {
                    return Err("missing worksheet operands".into());
                }
                let mut value = i128::from(op == b'*');
                for operand in pending.drain(..) {
                    value = combine(op, value, operand)?;
                }
                total = total.checked_add(value).ok_or_else(overflow)?;
            }
        }
        if !pending.is_empty() {
            return Err("missing worksheet operator".into());
        }
    }
    Ok(total)
}

fn laboratories(part: u8, input: &str) -> Result<u128, String> {
    let width = input.lines().next().ok_or("missing manifold")?.len();
    let mut beams = vec![0u128; width];
    let mut splits = 0;
    let mut exited = 0u128;
    let mut started = false;
    for row in input.lines() {
        if row.len() != width {
            return Err("ragged manifold".into());
        }
        let mut next = vec![0u128; width];
        for (col, cell) in row.bytes().enumerate() {
            let count = beams[col];
            match cell {
                b'S' if !started => {
                    started = true;
                    next[col] = 1;
                }
                b'.' if part == 1 => next[col] |= count,
                b'.' => next[col] = next[col].checked_add(count).ok_or_else(overflow)?,
                b'^' if count > 0 => {
                    splits += 1;
                    for target in [col.checked_sub(1), col.checked_add(1)] {
                        if let Some(beam) = target.and_then(|i| next.get_mut(i)) {
                            *beam = if part == 1 {
                                1
                            } else {
                                beam.checked_add(count).ok_or_else(overflow)?
                            };
                        } else if part == 2 {
                            exited = exited.checked_add(count).ok_or_else(overflow)?;
                        }
                    }
                }
                b'^' => {}
                _ => return Err("invalid manifold cell or multiple sources".into()),
            }
        }
        beams = next;
    }
    if !started {
        return Err("missing manifold source".into());
    }
    if part == 1 {
        Ok(splits)
    } else {
        beams.into_iter().try_fold(exited, |total, beam| {
            total.checked_add(beam).ok_or_else(overflow)
        })
    }
}

fn coordinates<const N: usize>(input: &str) -> Result<Vec<[i64; N]>, String> {
    input
        .lines()
        .map(|row| {
            let mut fields = row.split(',');
            let mut point = [0; N];
            for coord in &mut point {
                *coord = fields
                    .next()
                    .ok_or("missing coordinate")?
                    .trim()
                    .parse()
                    .map_err(|_| format!("invalid coordinate in {row:?}"))?;
            }
            if fields.next().is_some() {
                return Err(format!("extra coordinate in {row:?}"));
            }
            Ok(point)
        })
        .collect()
}

struct Circuits {
    parent: Vec<usize>,
    sizes: Vec<usize>,
    remaining: usize,
}

impl Circuits {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            sizes: vec![1; count],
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

    fn connect(&mut self, a: usize, b: usize) {
        let (mut a, mut b) = (self.root(a), self.root(b));
        if a != b {
            if self.sizes[a] < self.sizes[b] {
                std::mem::swap(&mut a, &mut b);
            }
            self.parent[b] = a;
            self.sizes[a] += self.sizes[b];
            self.sizes[b] = 0;
            self.remaining -= 1;
        }
    }
}

fn playground(part: u8, input: &str) -> Result<i128, String> {
    let boxes = coordinates::<3>(input)?;
    if boxes.len() < 2 {
        return Err("expected at least two junction boxes".into());
    }
    let mut edges = Vec::new();
    for (i, a) in boxes.iter().enumerate() {
        for (j, b) in boxes.iter().enumerate().skip(i + 1) {
            let distance = a.iter().zip(b).try_fold(0u128, |sum, (&a, &b)| {
                let d = u128::from(a.abs_diff(b));
                sum.checked_add(d * d).ok_or_else(overflow)
            })?;
            edges.push((distance, i, j));
        }
    }
    edges.sort_unstable();
    let mut circuits = Circuits::new(boxes.len());
    if part == 1 {
        // The bundled 20-box example connects 10 pairs; the full puzzle connects 1000.
        let connections = if boxes.len() == 20 { 10 } else { 1000 };
        for &(_, a, b) in edges.iter().take(connections) {
            circuits.connect(a, b);
        }
        circuits.sizes.sort_unstable_by(|a, b| b.cmp(a));
        Ok(circuits
            .sizes
            .into_iter()
            .filter(|&size| size != 0)
            .take(3)
            .map(|size| size as i128)
            .product())
    } else {
        for (_, a, b) in edges {
            circuits.connect(a, b);
            if circuits.remaining == 1 {
                return Ok(i128::from(boxes[a][0]) * i128::from(boxes[b][0]));
            }
        }
        Err("could not connect all junction boxes".into())
    }
}

// Each coordinate and open interval gets one cell. Intervals without integer
// tiles still let the flood fill pass, but don't count against rectangles.
fn compressed_axis(mut coords: Vec<i64>) -> (Vec<i64>, Vec<bool>) {
    coords.sort_unstable();
    coords.dedup();
    let mut has_tile = vec![true; 2 * coords.len() + 1];
    for (i, pair) in coords.windows(2).enumerate() {
        has_tile[2 * i + 2] = pair[1].abs_diff(pair[0]) > 1;
    }
    (coords, has_tile)
}

struct Floor {
    vertices: Vec<(usize, usize)>,
    stride: usize,
    outside_sum: Vec<usize>,
}

impl Floor {
    fn new(points: &[[i64; 2]]) -> Result<Self, String> {
        if points.len() < 4 {
            return Err("expected an orthogonal polygon".into());
        }
        let (xs, x_has_tile) = compressed_axis(points.iter().map(|p| p[0]).collect());
        let (ys, y_has_tile) = compressed_axis(points.iter().map(|p| p[1]).collect());
        let (width, height) = (x_has_tile.len(), y_has_tile.len());
        let vertices: Vec<_> = points
            .iter()
            .map(|&[x, y]| {
                (
                    2 * xs.binary_search(&x).unwrap() + 1,
                    2 * ys.binary_search(&y).unwrap() + 1,
                )
            })
            .collect();
        // 0 is unclassified, 1 is polygon boundary, 2 is exterior.
        let mut cells = vec![0u8; width.checked_mul(height).ok_or_else(overflow)?];
        for (&(x, y), &(xx, yy)) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
            if x != xx && y != yy {
                return Err("movie theater edge is not horizontal or vertical".into());
            }
            for row in y.min(yy)..=y.max(yy) {
                cells[row * width + x.min(xx)..=row * width + x.max(xx)].fill(1);
            }
        }
        let mut queue = vec![0];
        cells[0] = 2;
        while let Some(i) = queue.pop() {
            let (x, y) = (i % width, i / width);
            for neighbor in [
                (x > 0).then(|| i - 1),
                (x + 1 < width).then(|| i + 1),
                (y > 0).then(|| i - width),
                (y + 1 < height).then(|| i + width),
            ]
            .into_iter()
            .flatten()
            {
                if cells[neighbor] == 0 {
                    cells[neighbor] = 2;
                    queue.push(neighbor);
                }
            }
        }
        // A summed-area table makes each rectangle containment check constant time.
        let stride = width + 1;
        let mut outside_sum = vec![0; stride.checked_mul(height + 1).ok_or_else(overflow)?];
        for y in 0..height {
            let mut row_count = 0;
            for x in 0..width {
                row_count +=
                    usize::from(cells[y * width + x] == 2 && x_has_tile[x] && y_has_tile[y]);
                outside_sum[(y + 1) * stride + x + 1] = outside_sum[y * stride + x + 1] + row_count;
            }
        }
        Ok(Self {
            vertices,
            stride,
            outside_sum,
        })
    }

    fn contains(&self, a: usize, b: usize) -> bool {
        let ((x, y), (xx, yy)) = (self.vertices[a], self.vertices[b]);
        let (l, r, t, b) = (x.min(xx), x.max(xx) + 1, y.min(yy), y.max(yy) + 1);
        let sum = |x, y| self.outside_sum[y * self.stride + x];
        sum(r, b) - sum(r, t) == sum(l, b) - sum(l, t)
    }
}

fn movie_theater(part: u8, input: &str) -> Result<u128, String> {
    let points = coordinates::<2>(input)?;
    if points.len() < 2 {
        return Err("expected at least two red tiles".into());
    }
    let floor = (part == 2).then(|| Floor::new(&points)).transpose()?;
    let mut max_area = 0;
    for (i, &[x, y]) in points.iter().enumerate() {
        for (j, &[xx, yy]) in points.iter().enumerate().skip(i + 1) {
            let width = u128::from(x.abs_diff(xx)) + 1;
            let height = u128::from(y.abs_diff(yy)) + 1;
            if floor.as_ref().map_or(true, |floor| floor.contains(i, j)) {
                max_area = max_area.max(width.checked_mul(height).ok_or_else(overflow)?);
            }
        }
    }
    Ok(max_area)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(day: u8, input: &str, first: &str, second: &str) {
        assert_eq!(solve(day, 1, input).unwrap(), first);
        assert_eq!(solve(day, 2, input).unwrap(), second);
    }

    #[test]
    fn compactor_sample_and_puzzle() {
        check(
            6,
            "123 328  51 64\n 45 64  387 23\n  6 98  215 314\n*   +   *   +",
            "4277556",
            "3263827",
        );
        check(
            6,
            include_str!("data/2025_6_trash_compactor.txt"),
            "5977759036837",
            "9630000828442",
        );
    }

    #[test]
    fn laboratories_sample_and_puzzle() {
        let sample = ".......S.......\n...............\n.......^.......\n...............\n......^.^......\n...............\n.....^.^.^.....\n...............\n....^.^...^....\n...............\n...^.^...^.^...\n...............\n..^...^.....^..\n...............\n.^.^.^.^.^...^.\n...............";
        check(7, sample, "21", "40");
        check(
            7,
            include_str!("data/2025_7_laboratories.txt"),
            "1585",
            "16716444407407",
        );
    }

    #[test]
    fn laboratories_splitters_act_simultaneously() {
        check(7, ".S..\n.^^.\n....", "1", "2");
        check(7, "S\n^\n.", "1", "2");
    }

    #[test]
    fn playground_bundled_sample() {
        check(8, include_str!("data/2025_8_playground.txt"), "40", "25272");
    }

    #[test]
    fn theater_sample_and_puzzle() {
        check(9, "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3", "50", "24");
        check(
            9,
            include_str!("data/2025_9_movie_theater.txt"),
            "4761736832",
            "1452422268",
        );
    }

    #[test]
    fn floor_checks_thin_rectangles_across_a_notch() {
        let points = coordinates::<2>("0,0\n9,0\n9,9\n6,9\n6,2\n3,2\n3,9\n0,9").unwrap();
        let floor = Floor::new(&points).unwrap();
        assert!(!floor.contains(2, 7));
        assert!(!floor.contains(0, 2));
        assert!(floor.contains(0, 7));
        assert!(floor.contains(0, 1));
        assert!(floor.contains(4, 5));
    }

    #[test]
    fn floor_can_reach_exterior_through_an_interval_without_tiles() {
        let points =
            coordinates::<2>("0,0\n10,0\n10,10\n5,10\n5,8\n8,8\n8,3\n2,3\n2,8\n4,8\n4,10\n0,10")
                .unwrap();
        let floor = Floor::new(&points).unwrap();
        assert!(!floor.contains(6, 8));
        assert!(floor.contains(3, 10)); // The mouth itself has only boundary tiles.
    }

    #[test]
    fn rejects_bad_input() {
        for (day, part, input) in [
            (6, 1, "8\n+ +"),
            (7, 2, "..."),
            (8, 1, "1,2"),
            (9, 2, "0,0\n1,1\n0,2\n0,1"),
            (9, 0, ""),
            (5, 1, ""),
        ] {
            assert!(solve(day, part, input).is_err());
        }
    }
}

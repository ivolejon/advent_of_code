pub fn solve(day: u8, part: u8, input: &str) -> Result<String, String> {
    match (day, part) {
        (7, 1 | 2) => laboratories(input, part == 2),
        (8, 1 | 2) => playground(input, part),
        _ => Err(format!("unsupported 2025 day {day}, part {part}")),
    }
}

fn laboratories(input: &str, count_timelines: bool) -> Result<String, String> {
    let mut rows = input.lines();
    let first = rows.next().ok_or("missing manifold")?;
    let width = first.len();
    let start = first.find('S').ok_or("missing beam source")?;
    if first
        .bytes()
        .enumerate()
        .any(|(i, b)| i != start && b != b'.')
    {
        return Err("expected one source and empty space on the first row".into());
    }

    // Padding acts as a sink for timelines that leave the sides of the grid.
    let mut beams = vec![0_u128; width + 2];
    let mut next = beams.clone();
    beams[start + 1] = 1;
    let mut splits = 0;
    let add = |dest: &mut u128, value: u128| -> Result<(), String> {
        if count_timelines {
            *dest = dest.checked_add(value).ok_or("timeline count exceeds u128")?;
        } else {
            *dest = 1;
        }
        Ok(())
    };
    for (row_index, row) in rows.enumerate() {
        if row.len() != width || row.bytes().any(|b| !matches!(b, b'.' | b'^')) {
            return Err(format!("invalid manifold row {}", row_index + 2));
        }
        next.fill(0);
        next[0] = beams[0];
        next[width + 1] = beams[width + 1];
        // Read from the previous row only: a splitter emits into the next
        // row, and overlapping beams occupy the same column for part one.
        for (index, cell) in row.bytes().enumerate() {
            let col = index + 1;
            let beam = beams[col];
            if beam == 0 {
                continue;
            }
            if cell == b'^' {
                splits += 1;
                add(&mut next[col - 1], beam)?;
                add(&mut next[col + 1], beam)?;
            } else {
                add(&mut next[col], beam)?;
            }
        }
        std::mem::swap(&mut beams, &mut next);
    }
    if !count_timelines {
        return Ok(splits.to_string());
    }
    let total = beams
        .into_iter()
        .try_fold(0_u128, u128::checked_add)
        .ok_or("timeline count exceeds u128")?;
    Ok(total.to_string())
}

fn playground(input: &str, part: u8) -> Result<String, String> {
    let mut boxes = Vec::new();
    for (i, line) in input.lines().enumerate() {
        let error = || format!("expected three integer coordinates on line {}", i + 1);
        let mut fields = line.split(',');
        let mut point = [0_i32; 3];
        for coordinate in &mut point {
            *coordinate = fields
                .next()
                .ok_or_else(error)?
                .trim()
                .parse()
                .map_err(|_| error())?;
        }
        if fields.next().is_some() {
            return Err(error());
        }
        boxes.push(point);
    }
    if boxes.len() < 2 {
        return Err("expected at least two junction boxes".into());
    }

    let mut edges = Vec::new();
    for (i, a) in boxes.iter().enumerate() {
        for (j, b) in boxes.iter().enumerate().skip(i + 1) {
            let squared: i128 = (0..3)
                .map(|axis| (i128::from(a[axis]) - i128::from(b[axis])).pow(2))
                .sum();
            edges.push((squared, i, j));
        }
    }
    // Squared integer distances preserve order exactly. Ties use input order.
    edges.sort_unstable();
    let mut circuits = Circuits::new(boxes.len());
    if part == 1 {
        // The bundled 20-box AoC example asks for 10 pairs. Full inputs
        // ask for 1000. A pair counts even if its boxes are already joined.
        let pairs = if boxes.len() == 20 { 10 } else { 1000 };
        for (_, a, b) in edges.into_iter().take(pairs) {
            circuits.join(a, b);
        }
        let mut sizes = circuits.sizes;
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        let product: u128 = sizes
            .into_iter()
            .filter(|&size| size != 0)
            .take(3)
            .map(|size| size as u128)
            .product();
        return Ok(product.to_string());
    }

    for (_, a, b) in edges {
        circuits.join(a, b);
        if circuits.count == 1 {
            return Ok((i64::from(boxes[a][0]) * i64::from(boxes[b][0])).to_string());
        }
    }
    Err("junction boxes did not form one circuit".into())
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

    fn join(&mut self, a: usize, b: usize) {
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

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn laboratories_example() {
        let input = ".......S.......\n...............\n.......^.......\n...............\n......^.^......\n...............\n.....^.^.^.....\n...............\n....^.^...^....\n...............\n...^.^...^.^...\n...............\n..^...^.....^..\n...............\n.^.^.^.^.^...^.\n...............";
        assert_eq!(solve(7, 1, input).unwrap(), "21");
        assert_eq!(solve(7, 2, input).unwrap(), "40");
    }

    #[test]
    fn laboratories_fixture() {
        let input = include_str!("data/2025_7_laboratories.txt");
        assert_eq!(solve(7, 1, input).unwrap(), "1585");
        assert_eq!(solve(7, 2, input).unwrap(), "16716444407407");
    }

    #[test]
    fn laboratories_adjacent_splitters_and_side_exit() {
        let input = "S..\n^^.\n.^^";
        assert_eq!(solve(7, 1, input).unwrap(), "2");
        assert_eq!(solve(7, 2, input).unwrap(), "3");
    }

    #[test]
    fn playground_example_is_the_bundled_fixture() {
        let input = include_str!("data/2025_8_playground.txt");
        assert_eq!(solve(8, 1, input).unwrap(), "40");
        assert_eq!(solve(8, 2, input).unwrap(), "25272");
    }

    #[test]
    fn playground_full_pair_budget() {
        // The first 990 pairs are internal to the 45-box cluster. The next
        // 10 involve box 100, leaving box 200 in its own circuit for part 1.
        let mut input: String = (0..45).map(|x| format!("{x},0,0\n")).collect();
        input.push_str("100,0,0\n200,0,0");
        assert_eq!(solve(8, 1, &input).unwrap(), "46");
        assert_eq!(solve(8, 2, &input).unwrap(), "20000");
    }

    #[test]
    fn invalid_input() {
        assert!(solve(7, 1, "S..\n..").is_err());
        assert!(solve(8, 1, "1,2,3,4\n5,6,7").is_err());
        assert!(solve(8, 3, "").is_err());
    }
}

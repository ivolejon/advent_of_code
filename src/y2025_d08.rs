struct Circuits {
    parents: Vec<usize>,
    sizes: Vec<usize>,
    count: usize,
}

impl Circuits {
    fn new(count: usize) -> Self {
        Self {
            parents: (0..count).collect(),
            sizes: vec![1; count],
            count,
        }
    }

    fn root(&mut self, mut node: usize) -> usize {
        while self.parents[node] != node {
            let parent = self.parents[node];
            self.parents[node] = self.parents[parent];
            node = self.parents[node];
        }
        node
    }

    fn join(&mut self, a: usize, b: usize) -> bool {
        let (mut a, mut b) = (self.root(a), self.root(b));
        if a == b {
            return false;
        }
        if self.sizes[a] < self.sizes[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parents[b] = a;
        self.sizes[a] += self.sizes[b];
        self.sizes[b] = 0;
        self.count -= 1;
        true
    }

    fn largest_product(&self) -> i128 {
        let mut largest = [0; 3];
        for size in self.sizes.iter().copied() {
            if size > largest[0] {
                largest[0] = size;
                largest.sort_unstable();
            }
        }
        largest
            .into_iter()
            .filter(|&size| size != 0)
            .map(|size| size as i128)
            .product()
    }
}

type Point = [i128; 3];

fn connect(boxes: &[Point], attempts: usize) -> (i128, i128) {
    if boxes.is_empty() {
        return (0, 0);
    }
    let mut edges = Vec::new();
    for (a, first) in boxes.iter().enumerate() {
        for (b, second) in boxes.iter().enumerate().skip(a + 1) {
            let distance: i128 = first
                .iter()
                .zip(second)
                .map(|(x, y)| (x - y).pow(2))
                .sum();
            edges.push((distance, a, b));
        }
    }
    edges.sort_unstable();

    let mut circuits = Circuits::new(boxes.len());
    let mut part1 = (attempts == 0).then(|| circuits.largest_product());
    let mut part2 = None;
    for (i, &(_, a, b)) in edges.iter().enumerate() {
        if circuits.join(a, b) && circuits.count == 1 {
            part2 = Some(boxes[a][0] * boxes[b][0]);
        }
        // Every pair encountered counts against the part 1 limit, even if its
        // boxes already belong to the same circuit.
        if i + 1 == attempts {
            part1 = Some(circuits.largest_product());
        }
        if part1.is_some() && part2.is_some() {
            break;
        }
    }
    (
        part1.unwrap_or_else(|| circuits.largest_product()),
        part2.unwrap_or(0),
    )
}

pub fn solve(input: &str) -> (i128, i128) {
    let boxes: Vec<Point> = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut fields = line.split(',');
            let point = std::array::from_fn(|_| fields.next().unwrap().parse().unwrap());
            assert!(fields.next().is_none(), "expected x,y,z coordinates");
            point
        })
        .collect();
    // The puzzle's bundled 20-box example uses 10 pairs; the full-size input
    // uses 1,000.
    let attempts = if boxes.len() == 20 { 10 } else { 1_000 };
    connect(&boxes, attempts)
}

#[cfg(test)]
mod tests {
    use super::{connect, solve};

    #[test]
    fn bundled_example() {
        let input = include_str!("data/2025_8_playground.txt");
        assert_eq!(solve(input), (40, 25_272));
    }

    #[test]
    fn counts_redundant_connections_as_attempts() {
        let boxes = [0, 1, 3, 100, 110, 130].map(|x| [x, 0, 0]);
        assert_eq!(connect(&boxes, 3), (3, 300));
        assert_eq!(connect(&boxes, 4), (6, 300));
    }
}

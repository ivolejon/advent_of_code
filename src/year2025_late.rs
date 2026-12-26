//! Advent of Code 2025, days 6–9.

/// Trash Compactor: evaluate each worksheet problem in both reading directions.
pub fn day6(input: &str) -> (u128, u128) {
    let mut rows: Vec<_> = input.lines().collect();
    let Some(operators) = rows.pop() else {
        return (0, 0);
    };
    let operators: Vec<_> = operators
        .bytes()
        .enumerate()
        .filter(|&(_, ch)| matches!(ch, b'+' | b'*'))
        .collect();
    let width = rows.iter().map(|row| row.len()).max().unwrap_or(0);
    let mut numbers: Vec<_> = rows
        .iter()
        .map(|row| row.split_ascii_whitespace())
        .collect();
    let mut horizontal = 0;
    let mut vertical = 0;
    for (i, &(start, op)) in operators.iter().enumerate() {
        let end = operators.get(i + 1).map_or(width, |&(col, _)| col);
        let row_values = numbers
            .iter_mut()
            .map(|row| row.next().unwrap().parse().unwrap());
        let col_values = (start..end).rev().filter_map(|col| {
            let digits = rows
                .iter()
                .filter_map(|row| row.as_bytes().get(col).copied().filter(u8::is_ascii_digit));
            digits.fold(None, |value, digit| {
                Some(value.unwrap_or(0) * 10 + u128::from(digit - b'0'))
            })
        });
        horizontal += evaluate(op, row_values);
        vertical += evaluate(op, col_values);
    }
    (horizontal, vertical)
}

fn evaluate(op: u8, values: impl Iterator<Item = u128>) -> u128 {
    if op == b'*' {
        values.product()
    } else {
        values.sum()
    }
}

/// Laboratories: track the number of timelines reaching each beam position.
pub fn day7(input: &str) -> (u128, u128) {
    let rows: Vec<_> = input.lines().map(str::as_bytes).collect();
    let width = rows.iter().map(|row| row.len()).max().unwrap_or(0);
    let mut paths = vec![0; width];
    let mut next = vec![0; width];
    let mut splits = 0;
    let mut exited = 0;
    for row in rows {
        next.fill(0);
        for (x, &count) in paths.iter().enumerate() {
            match row.get(x) {
                Some(b'S') => next[x] += 1,
                Some(b'^') if count != 0 => {
                    splits += 1;
                    if x > 0 {
                        next[x - 1] += count;
                    } else {
                        exited += count;
                    }
                    if x + 1 < width {
                        next[x + 1] += count;
                    } else {
                        exited += count;
                    }
                }
                _ => next[x] += count,
            }
        }
        std::mem::swap(&mut paths, &mut next);
    }
    (splits, exited + paths.iter().sum::<u128>())
}

fn coordinates<const N: usize>(input: &str) -> Vec<[i64; N]> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut fields = line.split(',');
            std::array::from_fn(|_| fields.next().unwrap().trim().parse().unwrap())
        })
        .collect()
}

/// Playground: connect junction boxes in order of squared Euclidean distance.
pub fn day8(input: &str) -> (usize, i64) {
    let points = coordinates::<3>(input);
    // The checked-in input is the 20-box example, which asks for ten pairs.
    let limit = if points.len() == 20 { 10 } else { 1000 };
    playground(&points, limit)
}

fn playground(points: &[[i64; 3]], limit: usize) -> (usize, i64) {
    let mut edges = Vec::new();
    for (i, a) in points.iter().enumerate() {
        for (j, b) in points.iter().enumerate().skip(i + 1) {
            let distance: u128 = a
                .iter()
                .zip(b)
                .map(|(&x, &y)| u128::from(x.abs_diff(y)).pow(2))
                .sum();
            edges.push((distance, i, j));
        }
    }
    edges.sort_unstable();

    let mut circuits = Circuits {
        parent: (0..points.len()).collect(),
        size: vec![1; points.len()],
    };
    let mut part1 = None;
    let mut part2 = 0;
    let mut remaining = points.len();
    for (index, &(_, i, j)) in edges.iter().enumerate() {
        if index == limit {
            part1 = Some(circuits.largest_three());
        }
        if circuits.join(i, j) {
            remaining -= 1;
            if remaining == 1 {
                part2 = points[i][0] * points[j][0];
                // The circuit sizes can no longer change, even if the cutoff
                // for part one has not yet been reached.
                break;
            }
        }
    }
    (part1.unwrap_or_else(|| circuits.largest_three()), part2)
}

struct Circuits {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Circuits {
    fn root(&mut self, mut box_id: usize) -> usize {
        while self.parent[box_id] != box_id {
            let parent = self.parent[box_id];
            self.parent[box_id] = self.parent[parent];
            box_id = self.parent[box_id];
        }
        box_id
    }

    fn join(&mut self, i: usize, j: usize) -> bool {
        let (mut a, mut b) = (self.root(i), self.root(j));
        if a == b {
            return false;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
        self.size[b] = 0;
        true
    }

    fn largest_three(&self) -> usize {
        let mut sizes: Vec<_> = self
            .size
            .iter()
            .copied()
            .filter(|&size| size != 0)
            .collect();
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        if sizes.is_empty() {
            0
        } else {
            sizes.iter().take(3).product()
        }
    }
}

/// Movie Theater: find the largest red-corner rectangle, first unrestricted
/// and then among those containing only red and green tiles.
pub fn day9(input: &str) -> (u64, u64) {
    let tiles = coordinates::<2>(input);
    if tiles.len() < 2 {
        return (0, 0);
    }
    let xs = compressed_axis(tiles.iter().map(|tile| tile[0]));
    let ys = compressed_axis(tiles.iter().map(|tile| tile[1]));
    let indexed: Vec<_> = tiles
        .iter()
        .map(|[x, y]| [xs.binary_search(x).unwrap(), ys.binary_search(y).unwrap()])
        .collect();
    let edges: Vec<_> = indexed
        .iter()
        .zip(indexed.iter().cycle().skip(1))
        .map(|(&[x1, y1], &[x2, y2])| (x1.min(x2), x1.max(x2), y1.min(y2), y1.max(y2)))
        .collect();

    // Scan each compressed row. Vertical edges toggle inside/outside using
    // half-open intervals to avoid counting a vertex twice. Boundary tiles
    // are always allowed. The prefix table counts forbidden representatives.
    let stride = xs.len() + 1;
    let mut prefix = vec![0usize; stride * (ys.len() + 1)];
    let mut crossings = vec![false; xs.len()];
    let mut boundary = vec![false; xs.len()];
    for y in 0..ys.len() {
        crossings.fill(false);
        boundary.fill(false);
        for &(left, right, top, bottom) in &edges {
            if (top..=bottom).contains(&y) {
                boundary[left..=right].fill(true);
                if y < bottom {
                    crossings[left] ^= true;
                }
            }
        }
        let mut inside = false;
        let mut forbidden = 0;
        for x in 0..xs.len() {
            inside ^= crossings[x];
            forbidden += usize::from(!inside && !boundary[x]);
            prefix[(y + 1) * stride + x + 1] = prefix[y * stride + x + 1] + forbidden;
        }
    }

    let mut part1 = 0;
    let mut part2 = 0;
    for (i, &[x1, y1]) in indexed.iter().enumerate() {
        for &[x2, y2] in &indexed[i + 1..] {
            let area = (xs[x1].abs_diff(xs[x2]) + 1) * (ys[y1].abs_diff(ys[y2]) + 1);
            part1 = part1.max(area);
            if area > part2 {
                let (left, right) = (x1.min(x2), x1.max(x2) + 1);
                let (top, bottom) = (y1.min(y2) * stride, (y1.max(y2) + 1) * stride);
                if prefix[bottom + right] - prefix[bottom + left]
                    == prefix[top + right] - prefix[top + left]
                {
                    part2 = area;
                }
            }
        }
    }
    (part1, part2)
}

fn compressed_axis(values: impl Iterator<Item = i64>) -> Vec<i64> {
    let mut vertices: Vec<_> = values.collect();
    vertices.sort_unstable();
    vertices.dedup();
    let mut axis = Vec::new();
    for (i, &vertex) in vertices.iter().enumerate() {
        axis.push(vertex);
        // Between consecutive vertices, all integer coordinates share the
        // same tile classification, so one representative is enough.
        if vertices
            .get(i + 1)
            .is_some_and(|&next| vertex.abs_diff(next) > 1)
        {
            axis.push(vertex + 1);
        }
    }
    axis
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trash_compactor_example() {
        let input = concat!(
            "123 328  51 64\n",
            " 45 64  387 23\n",
            "  6 98  215 314\n",
            "*   +   *   +\n"
        );
        assert_eq!(day6(input), (4_277_556, 3_263_827));
    }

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
        assert_eq!(day7(input), (21, 40));
    }

    #[test]
    fn playground_example() {
        // The repository's input is the original puzzle example.
        assert_eq!(
            day8(include_str!("data/2025_8_playground.txt")),
            (40, 25_272)
        );
    }

    #[test]
    fn playground_counts_redundant_pairs_toward_the_cutoff() {
        let points = [0, 1, 3, 10, 20, 40].map(|x| [x, 0, 0]);
        assert_eq!(playground(&points, 3), (3, 800));
        assert_eq!(playground(&points, 4), (4, 800));
    }

    #[test]
    fn movie_theater_example() {
        let input = "7,1\n11,1\n11,7\n9,7\n9,5\n2,5\n2,3\n7,3\n";
        assert_eq!(day9(input), (50, 24));
    }

    #[test]
    fn movie_theater_rejects_rectangles_spanning_a_notch() {
        let input = "0,0\n4,0\n4,9\n3,9\n3,2\n1,2\n1,9\n0,9\n";
        assert_eq!(day9(input), (50, 20));
    }
}

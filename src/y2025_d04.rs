//! 2025 Day 4: Printing Department.

/// Count initially accessible rolls and all rolls that can be removed.
pub fn solve(input: &str) -> (i128, i128) {
    let mut grid: Vec<Vec<u8>> = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    let height = grid.len();
    let width = grid.first().map_or(0, Vec::len);
    let mut removable = Vec::new();
    let mut first_round = None;
    let mut total = 0;

    loop {
        for (row, cells) in grid.iter().enumerate() {
            for (col, &cell) in cells.iter().enumerate() {
                if cell != b'@' {
                    continue;
                }
                let mut neighbors = 0;
                for nearby in &grid[row.saturating_sub(1)..=(row + 1).min(height - 1)] {
                    neighbors += nearby[col.saturating_sub(1)..=(col + 1).min(width - 1)]
                        .iter()
                        .filter(|&&cell| cell == b'@')
                        .count();
                }
                if neighbors <= 4 {
                    // The window includes the roll itself, so at most three others.
                    removable.push((row, col));
                }
            }
        }

        let count = removable.len() as i128;
        let first = *first_round.get_or_insert(count);
        if count == 0 {
            return (first, total);
        }
        total += count;
        // Apply the whole batch after measuring availability on the unchanged grid.
        for (row, col) in removable.drain(..) {
            grid[row][col] = b'.';
        }
    }
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example() {
        let input = "..@@.@@@@.\n\
                     @@@.@.@.@@\n\
                     @@@@@.@.@@\n\
                     @.@@@@..@.\n\
                     @@.@@@@.@@\n\
                     .@@@@@@@.@\n\
                     .@.@.@.@@@\n\
                     @.@@@.@@@@\n\
                     .@@@@@@@@.\n\
                     @.@.@@@.@.\n";
        assert_eq!(solve(input), (13, 43));
    }

    #[test]
    fn batches_are_simultaneous() {
        assert_eq!(solve("@@@\n@@@\n"), (4, 6));
    }

    #[test]
    fn bundled_input() {
        assert_eq!(
            solve(include_str!("data/2025_4_printing_department.txt")),
            (1344, 8112)
        );
    }
}

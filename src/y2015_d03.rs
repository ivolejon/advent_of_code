use std::collections::HashSet;

/// Returns the number of unique houses visited by Santa alone and by the pair.
pub fn solve(input: &str) -> (i128, i128) {
    let mut solo = (0_i64, 0_i64);
    let mut team = [solo; 2];
    let mut solo_visits = HashSet::from([solo]);
    let mut team_visits = HashSet::from([solo]);
    let mut turn = 0;

    for direction in input.bytes() {
        let (dx, dy) = match direction {
            b'>' => (1, 0),
            b'<' => (-1, 0),
            b'^' => (0, 1),
            b'v' => (0, -1),
            _ => continue,
        };
        solo.0 += dx;
        solo.1 += dy;
        solo_visits.insert(solo);

        team[turn].0 += dx;
        team[turn].1 += dy;
        team_visits.insert(team[turn]);
        turn = 1 - turn;
    }
    (solo_visits.len() as i128, team_visits.len() as i128)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn examples() {
        assert_eq!(solve(""), (1, 1));
        assert_eq!(solve(">"), (2, 2));
        assert_eq!(solve("^v"), (2, 3));
        assert_eq!(solve("^>v<"), (4, 3));
        assert_eq!(solve("^v^v^v^v^v\r\n"), (2, 11));
    }

    #[test]
    fn bundled_input() {
        assert_eq!(
            solve(include_str!("data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt")),
            (2592, 2360)
        );
    }
}

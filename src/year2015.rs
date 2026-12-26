use std::collections::HashSet;
use std::fmt::Write;

pub fn day1(input: &str) -> (i64, Option<usize>) {
    let mut floor = 0;
    let mut first_basement = None;
    for (i, byte) in input.bytes().enumerate() {
        match byte {
            b'(' => floor += 1,
            b')' => floor -= 1,
            _ => continue,
        }
        if floor == -1 {
            first_basement.get_or_insert(i + 1);
        }
    }
    (floor, first_basement)
}

pub fn day2(input: &str) -> (u64, u64) {
    let (mut paper, mut ribbon) = (0, 0);
    for line in input.lines().filter(|line| !line.is_empty()) {
        let mut sides = line.split('x');
        let mut dims = [0_u64; 3];
        for dim in &mut dims {
            *dim = sides
                .next()
                .expect("missing box dimension")
                .parse()
                .expect("invalid box dimension");
        }
        assert!(sides.next().is_none(), "too many box dimensions");
        dims.sort_unstable();
        let [a, b, c] = dims;
        paper += 2 * (a * b + b * c + a * c) + a * b;
        ribbon += 2 * (a + b) + a * b * c;
    }
    (paper, ribbon)
}

pub fn day3(input: &str) -> (usize, usize) {
    fn houses(input: &str, couriers: usize) -> usize {
        let mut positions = vec![(0, 0); couriers];
        let mut visited = HashSet::from([(0, 0)]);
        for (i, dir) in input
            .bytes()
            .filter(|b| !b.is_ascii_whitespace())
            .enumerate()
        {
            let (x, y) = &mut positions[i % couriers];
            match dir {
                b'>' => *x += 1,
                b'<' => *x -= 1,
                b'^' => *y += 1,
                b'v' => *y -= 1,
                _ => panic!("invalid delivery direction"),
            }
            visited.insert((*x, *y));
        }
        visited.len()
    }
    (houses(input, 1), houses(input, 2))
}

pub fn day4() -> (u64, u64) {
    // The puzzle supplies a fixed key; find the first nonce for each prefix.
    let key = "ckczppom";
    let mut candidate = String::new();
    let mut first = None;
    for nonce in 0.. {
        candidate.clear();
        write!(candidate, "{key}{nonce}").unwrap();
        let [a, b, c, ..] = md5::compute(candidate.as_bytes()).0;
        if a == 0 && b == 0 && c < 0x10 {
            let first = *first.get_or_insert(nonce);
            if c == 0 {
                return (first, nonce);
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elevator() {
        assert_eq!(day1("(())"), (0, None));
        assert_eq!(day1("()())"), (-1, Some(5)));
    }

    #[test]
    fn wrapping() {
        assert_eq!(day2("2x3x4"), (58, 34));
        assert_eq!(day2("1x1x10\r\n"), (43, 14));
    }

    #[test]
    fn delivery() {
        assert_eq!(day3("^>v<"), (4, 3));
        assert_eq!(day3("^v^v^v^v^v\n"), (2, 11));
    }
}

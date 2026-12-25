/// Sum IDs made of exactly two equal blocks, and IDs made of any number
/// (at least two) of equal blocks, counting each ID once per input range.
pub fn solve(input: &str) -> (i128, i128) {
    let mut twice = 0;
    let mut repeated = 0;
    let mut buffer = [0; 39]; // Maximum decimal length of a nonnegative i128.
    for range in input.trim().split(',').filter(|range| !range.is_empty()) {
        let (start, end) = range.split_once('-').expect("invalid ID range");
        let start = start.trim().parse().expect("invalid first ID");
        let end = end.trim().parse().expect("invalid last ID");
        for id in start..=end {
            let digits = decimal_digits(id, &mut buffer);
            let len = digits.len();
            if len % 2 == 0 && digits[..len / 2] == digits[len / 2..] {
                twice += id;
                repeated += id;
            } else if (1..=len / 2).any(|width| {
                len % width == 0
                    && digits.chunks_exact(width).all(|part| part == &digits[..width])
            }) {
                repeated += id;
            }
        }
    }
    (twice, repeated)
}

fn decimal_digits(mut id: i128, buffer: &mut [u8; 39]) -> &[u8] {
    let mut start = buffer.len();
    loop {
        start -= 1;
        buffer[start] = (id % 10) as u8;
        id /= 10;
        if id == 0 {
            return &buffer[start..];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example() {
        let ranges = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
                      1698522-1698528,446443-446449,38593856-38593862,\
                      565653-565659,824824821-824824827,2121212118-2121212124";
        assert_eq!(solve(ranges), (1227775554, 4174379265));
    }

    #[test]
    fn count_ids_not_pattern_widths() {
        assert_eq!(solve("1-9, 1111-1111, 123123123-123123123\r\n"), (1111, 123124234));
    }

    #[test]
    fn bundled_input() {
        assert_eq!(
            solve(include_str!("data/2025_2_solution1_solution2_gift_shop.txt")),
            (38310256125, 58961152806)
        );
    }
}

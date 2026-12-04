fn find_shortest_length(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&period| {
            (0..period).all(|offset| {
                let mut known = barcode[offset..]
                    .iter()
                    .step_by(period)
                    .filter(|&&c| c != b'?');
                known.next().is_none_or(|first| known.all(|c| c == first))
            })
        })
        .unwrap_or(0)
}

pub fn part1(input: &str) -> usize {
    input
        .lines()
        .map(str::as_bytes)
        .map(find_shortest_length)
        .sum()
}

pub fn part2(input: &str) -> usize {
    let mut barcode: Vec<u8> = Vec::with_capacity(input.len());
    barcode.extend(input.bytes().filter(|b| !b.is_ascii_whitespace()));

    find_shortest_length(&barcode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        let part1_result = part1(input);

        assert_eq!(part1_result, 16);
    }

    #[test]
    fn test_part2_example() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        let part2_result = part2(input);

        assert_eq!(part2_result, 16);
    }
}

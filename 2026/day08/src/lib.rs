#[derive(Debug)]
struct Params {
    seed: String,
    pw_start: usize,
    pw_len: usize,
}

fn parse(input: &str) -> Params {
    let mut seed: Option<String> = None;
    let mut pw_start: Option<usize> = None;
    let mut pw_len: Option<usize> = None;

    for line in input.lines() {
        match line.split_once(": ").unwrap() {
            ("Seed", seed_str) => {
                seed = Some(seed_str.to_string());
            }
            ("Password start", pw_start_str) => {
                pw_start = Some(pw_start_str.parse().unwrap());
            }
            ("Password length", pw_len_str) => {
                pw_len = Some(pw_len_str.parse().unwrap());
            }
            _ => panic!("invalid input"),
        }
    }

    Params {
        seed: seed.unwrap(),
        pw_start: pw_start.unwrap(),
        pw_len: pw_len.unwrap(),
    }
}

pub fn part1(input: &str) -> String {
    let params = parse(input);

    let target_length = params.pw_start + params.pw_len;
    let mut str = Vec::from(params.seed.as_bytes());
    let mut step = 0;

    while str.len() < target_length {
        let new_part = Vec::from(&str[step..(2 * step + 1)]);
        str.extend(new_part.iter().rev());
        step += 1;
    }

    let pw = Vec::from(&str[params.pw_start - 1..params.pw_start + params.pw_len - 1]);
    String::from_utf8(pw).unwrap()
}

pub fn part2(_input: &str) -> String {
    "".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part1_example() {
        let part1_result = part1(&INPUT);

        assert_eq!(part1_result, "dceacbed");
    }

    #[test]
    fn test_part2_example() {
        let part2_result = part2(&INPUT);

        assert_eq!(part2_result, "edebcaac");
    }
}

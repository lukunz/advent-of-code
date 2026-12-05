use std::collections::HashSet;

#[derive(Debug)]
enum Op {
    Add(u64),
    Mul(u64),
    Div(u64),
    Swp(u64, u64),
    Oct,
    Bksp,
}

fn swap(from: u64, to: u64, value: u64) -> u64 {
    format!("{value}")
        .chars()
        .map(|c| c.to_digit(10).unwrap() as u64)
        .map(|d| if d == from { to } else { d })
        .fold(0, |v, d| v * 10 + d)
}

fn apply_op(op: &Op, value: u64) -> u64 {
    match op {
        Op::Add(n) => value * 10 + n,
        Op::Mul(n) => value * n,
        Op::Div(n) => value / n,
        Op::Swp(a, b) => swap(*a, *b, value),
        Op::Oct => format!("{value:o}").parse().unwrap(),
        Op::Bksp => value / 10,
    }
}

fn parse(input: &str) -> Vec<Op> {
    input
        .trim()
        .split(" ")
        .map(|s| s.trim_matches(['[', ']']))
        .map(|code| match code.chars().next() {
            Some('*') => Op::Mul(code[1..].parse().unwrap()),
            Some('/') => Op::Div(code[1..].parse().unwrap()),
            Some('o') => Op::Oct,
            Some('b') => Op::Bksp,
            Some(_) if code.len() == 1 => Op::Add(code.parse().unwrap()),
            Some(_) => {
                let (first, last) = code.split_once("->").unwrap();
                Op::Swp(first.parse().unwrap(), last.parse().unwrap())
            }
            None => panic!("unknown operation"),
        })
        .collect()
}

pub fn part1(input: &str) -> usize {
    let buttons = parse(input);

    let mut values: HashSet<u64> = HashSet::new();
    let mut new_values: HashSet<u64> = HashSet::new();
    values.insert(0);

    for _ in 0..3 {
        for op in buttons.iter() {
            for value in values.iter() {
                new_values.insert(apply_op(op, *value));
            }
        }

        values.extend(new_values.drain());
    }

    values.into_iter().sum::<u64>() as usize
}

pub fn part2(input: &str) -> usize {
    let buttons = parse(input);

    let mut values: HashSet<u64> = HashSet::new();
    let mut last_values: HashSet<u64> = HashSet::new();
    let mut new_values: HashSet<u64> = HashSet::new();
    last_values.insert(0);

    loop {
        for op in buttons.iter() {
            for value in last_values.iter() {
                let new_value = apply_op(op, *value);

                if new_value < 10000 {
                    new_values.insert(new_value);
                }
            }
        }

        if new_values.is_empty() {
            break;
        }

        last_values.clear();

        for value in new_values.drain() {
            if values.insert(value) {
                last_values.insert(value);
            }
        }
    }

    values.into_iter().sum::<u64>() as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let part1_result = part1(input);

        assert_eq!(part1_result, 4268);
    }

    #[test]
    fn test_part2_example() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let part2_result = part2(input);

        assert_eq!(part2_result, 35332647);
    }
}

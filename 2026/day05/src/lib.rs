use std::mem;

#[derive(Debug)]
enum Op {
    Add(u64),
    Mul(u64),
    Div(u64),
    Swp(u64, u64),
    Oct,
    Bksp,
}

fn oct(value: u64) -> u64 {
    let mut value = value;
    let mut new_value = 0;
    let mut place = 1;

    while value > 0 {
        new_value += (value % 8) * place;
        value /= 8;
        place *= 10;
    }

    new_value
}

fn swap(from: u64, to: u64, value: u64) -> u64 {
    let mut value = value;
    let mut new_value = 0;
    let mut place = 1;

    if value == from {
        return to;
    }

    while value > 0 {
        let digit = match value % 10 {
            d if d == from => to,
            d => d,
        };

        new_value += digit * place;
        value /= 10;
        place *= 10;
    }

    new_value
}

fn apply_op(op: &Op, value: u64) -> u64 {
    match op {
        Op::Add(n) => value * 10 + n,
        Op::Mul(n) => value * n,
        Op::Div(n) => value / n,
        Op::Swp(a, b) => swap(*a, *b, value),
        Op::Oct => oct(value),
        Op::Bksp => value / 10,
    }
}

fn parse(input: &str) -> Vec<Op> {
    let mut buttons: Vec<Op> = Vec::with_capacity(32);

    buttons.extend(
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
            }),
    );

    buttons
}

pub fn part1(input: &str) -> usize {
    let buttons = parse(input);

    let mut values = [false; 10000];
    let mut value_queue: Vec<u64> = Vec::with_capacity(1024);
    let mut new_values: Vec<u64> = Vec::with_capacity(1024);
    values[0] = true;
    value_queue.push(0);

    for _ in 0..3 {
        while let Some(value) = value_queue.pop() {
            for op in buttons.iter() {
                let new_value = apply_op(op, value);
                if new_value < 10000 && !values[new_value as usize] {
                    new_values.push(new_value);
                    values[new_value as usize] = true;
                }
            }
        }

        mem::swap(&mut value_queue, &mut new_values);
    }

    (0..values.len()).filter(|&i| values[i]).sum()
}

pub fn part2(input: &str) -> usize {
    let buttons = parse(input);

    let mut values = [false; 10000];
    let mut value_queue: Vec<u64> = Vec::with_capacity(4096);
    values[0] = true;
    value_queue.push(0);

    while let Some(value) = value_queue.pop() {
        for op in buttons.iter() {
            let new_value = apply_op(op, value);

            if new_value < 10000 && !values[new_value as usize] {
                value_queue.push(new_value);
                values[new_value as usize] = true;
            }
        }
    }

    (0..values.len()).filter(|&i| values[i]).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oct() {
        assert_eq!(oct(123), 173);
        assert_eq!(oct(173), 255);
    }

    #[test]
    fn test_swap() {
        assert_eq!(swap(1, 8, 101), 808);
        assert_eq!(swap(0, 8, 0), 8);
    }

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

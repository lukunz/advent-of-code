fn parse(input: &str) -> Vec<i64> {
    let mut data = Vec::new();

    for c in input.trim().chars() {
        data.push(match c {
            'o' => 0,
            'y' => 1,
            'g' => 2,
            'b' => 3,
            'v' => 4,
            'r' => 5,
            e => panic!("unknown input '{}'", e),
        });
    }

    data
}

fn distance(a: i64, b: i64) -> i64 {
    match (b + 6 - a) % 6 {
        0 => 6,
        d => d,
    }
}

fn calculate_distance(program: &[i64]) -> i64 {
    let mut start = 5;
    let mut total_distance = 0;

    for &i in program.iter() {
        total_distance += distance(start, i);
        start = i;
    }

    total_distance
}

fn main() {
    let data = aoc::input(2026, 2);
    let data = data.as_str();

    let mut program = parse(data);

    println!("Part 1: {}", calculate_distance(&program));

    program.sort_unstable_by(|a, b| b.cmp(a));

    println!("Part 2: {}", calculate_distance(&program));
}

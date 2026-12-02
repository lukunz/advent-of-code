fn parse(input: &str) -> Vec<i64> {
    let mut data = Vec::new();

    for c in input.trim().chars() {
        data.push(match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            e => panic!("unknown input '{}'", e)
        });
    }

    data
}

fn distance(a: i64, b: i64) -> i64 {
    let dist = b - a % 6;

    if dist < 0 {
        dist + 6
    } else if dist == 0 {
        6
    } else {
        dist
    }
}

fn main() {
    let data = include_str!("../../../inputs/2026/day02.txt");

    let program = parse(data);

    let mut start = 0;
    let mut total_distance = 0;

    for &i in program.iter() {
        total_distance += distance(start, i);
        start = i;
    }

    println!("Part 1: {}", total_distance);
}

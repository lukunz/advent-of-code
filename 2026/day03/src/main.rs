use std::collections::HashSet;

fn parse(input: &str) -> (HashSet<(usize, usize)>, usize) {
    let mut map = HashSet::new();
    let mut width = 0;

    for (y, row) in input.lines().enumerate() {
        width = row.len();
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                map.insert((x, y));
            }
        }
    }

    (map, width)
}

fn part1(map: &HashSet<(usize, usize)>, width: usize) -> usize {
    let mut count = 0;

    for &(start_x, start_y) in map.iter() {
        let test_width = width - start_x;

        for x in 1..=test_width {
            if map.contains(&(start_x + x, start_y))
                && map.contains(&(start_x, start_y + x))
                && map.contains(&(start_x + x, start_y + x))
            {
                count += 1;
            }
        }
    }

    count
}

fn part2(map: &HashSet<(usize, usize)>, width: usize) -> usize {
    let mut count = 0;

    for &(start_x, start_y) in map.iter() {
        let test_width = width - start_x;
        let test_offset = width - start_y;

        for x in 1..=test_width {
            for offset in 0..=test_offset {
                if start_x >= offset
                    && map.contains(&(start_x + x, start_y + offset))
                    && map.contains(&(start_x - offset, start_y + x))
                    && map.contains(&(start_x + x - offset, start_y + x + offset))
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn main() {
    let input = include_str!("../../../inputs/2026/day03.txt");

    let (map, size) = parse(input);

    println!("Part 1: {}", part1(&map, size));
    println!("Part 2: {}", part2(&map, size));
}

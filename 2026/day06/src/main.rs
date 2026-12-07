use aoc2026_day06::{ANCHORS, TARGET_NODE_ID, part1, part2};

fn main() {
    let input = aoc::input(2026, 6);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input, &ANCHORS, TARGET_NODE_ID));
}

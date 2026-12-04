use std::collections::HashMap;

fn main() {
    let data = aoc::input(2026, 1);

    let mut counts: HashMap<u64, usize> = HashMap::new();

    for line in data.lines().map(str::trim).filter(|l| !l.is_empty()) {
        *counts
            .entry(line.parse().expect("invalid number"))
            .or_default() += 1;
    }

    let mut by_count: Vec<_> = counts.into_iter().collect();
    by_count.sort_unstable_by_key(|&(n, c)| (c, n));

    assert!(by_count.len() >= 3, "need at least 3 numbers");

    let part1: u64 = by_count[by_count.len() - 3..]
        .iter()
        .map(|&(n, _)| n)
        .product();
    let part2: u64 = by_count[..3].iter().map(|&(n, _)| n).product();

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

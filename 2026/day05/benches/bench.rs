use aoc2026_day05::{part1, part2};
use divan::black_box;
use std::sync::LazyLock;

#[global_allocator]
static ALLOC: divan::AllocProfiler = divan::AllocProfiler::system();

static INPUT: LazyLock<String> = LazyLock::new(|| aoc::input(2026, 5));

fn main() {
    LazyLock::force(&INPUT);
    divan::main();
}

#[divan::bench]
fn bench_part1() -> usize {
    part1(black_box(&INPUT))
}

#[divan::bench]
fn bench_part2() -> usize {
    part2(black_box(&INPUT))
}

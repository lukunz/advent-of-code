use aoc2026_day06::{ANCHORS, Graph, Map, TEST_TARGET_NODE_ID, build_map, parse, part1, part2};
use divan::black_box;
use std::sync::LazyLock;

#[global_allocator]
static ALLOC: divan::AllocProfiler = divan::AllocProfiler::system();

static INPUT: LazyLock<String> = LazyLock::new(|| aoc::input(2026, 6));
static GRAPH: LazyLock<Graph> = LazyLock::new(|| parse(&INPUT));

fn main() {
    LazyLock::force(&INPUT);
    divan::main();
}

#[divan::bench]
fn bench_parse() -> Graph {
    parse(black_box(&INPUT))
}

#[divan::bench]
fn bench_build_map() -> Map {
    build_map(black_box(&GRAPH))
}

#[divan::bench]
fn bench_part1() -> usize {
    part1(black_box(&INPUT))
}

#[divan::bench]
fn bench_part2() -> String {
    part2(black_box(&INPUT), &ANCHORS, TEST_TARGET_NODE_ID)
}

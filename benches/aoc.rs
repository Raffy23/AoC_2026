use aoc_2026::*;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

criterion_group!(
    benches,
    day01_benchmark,
    // day02_benchmark,
    // day03_benchmark,
    // day04_benchmark,
    // day05_benchmark,
    // day06_benchmark,
    // day07_benchmark,
    // day08_benchmark,
    // day09_benchmark,
    // day10_benchmark,
    // day11_benchmark,
    // day12_benchmark,
);
criterion_main!(benches);

fn day01_benchmark(c: &mut Criterion) {
    let input = read_input(1).expect("Unable to read input file!");

    c.bench_function("Day01 Part1", |b| {
        b.iter(|| day01::solve1(black_box(&mut input.as_str())))
    });

    c.bench_function("Day01 Part1 unsafe", |b| {
        b.iter(|| day01::solve_unsafe(black_box(&mut input.as_str()), 100, 999, 0, |a, b| a > b))
    });

    c.bench_function("Day01 Part2", |b| {
        b.iter(|| day01::solve2(black_box(&mut input.as_str())))
    });
}

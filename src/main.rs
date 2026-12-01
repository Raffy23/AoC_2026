use aoc_2026::*;
use clap::Parser;

/// Simple runner for AoC 2025
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct RunnerArgs {
    /// The day that should be run (1 - 12)
    #[arg(short, long)]
    day: u8,

    /// Part that should be run (1,2)
    #[arg(short, long)]
    part: u8,
}

fn main() {
    let args = RunnerArgs::parse();
    run_day(args.day, args.part);
}

fn run_day(day: u8, part: u8) {
    let input = read_input(day).expect("unable to read input file");

    print!("Day {:0>2} Part {}: ", day, part);

    match (day, part) {
        (1, 1) => println!("{:?}", day01::solve1(&input)),
        (1, 2) => println!("{:?}", day01::solve2(&input)),
        // (2, 1) => println!("{:?}", day02::solve1(input.as_str())),
        // (2, 2) => println!("{:?}", day02::solve2(input.as_str())),
        // (3, 1) => println!("{:?}", day03::solve1(input.as_str())),
        // (3, 2) => println!("{:?}", day03::solve2(input.as_str())),
        // (4, 1) => println!("{:?}", day04::solve1(input.as_str())),
        // (4, 2) => println!("{:?}", day04::solve2(input.as_str())),
        // (5, 1) => println!("{:?}", day05::solve1(input.as_str())),
        // (5, 2) => println!("{:?}", day05::solve2(input.as_str())),
        // (6, 1) => println!("{:?}", day06::solve1(input.as_str())),
        // (6, 2) => println!("{:?}", day06::solve2(input.as_str())),
        // (7, 1) => println!("{:?}", day07::solve1(input.as_str())),
        // (7, 2) => println!("{:?}", day07::solve2(input.as_str())),
        // (8, 1) => println!("{:?}", day08::solve1(input.as_str())),
        // (8, 2) => println!("{:?}", day08::solve2(input.as_str())),
        // (9, 1) => println!("{:?}", day09::solve1(input.as_str())),
        // (9, 2) => println!("{:?}", day09::solve2(input.as_str())),
        // (10, 1) => println!("{:?}", day10::solve1(input.as_str())),
        // (10, 2) => println!("{:?}", day10::solve2(input.as_str())),
        // (11, 1) => println!("{:?}", day11::solve1(input.as_str())),
        // (11, 2) => println!("{:?}", day11::solve2(input.as_str())),
        // (12, 1) => println!("{:?}", day12::solve1(&mut input.as_str())),
        _ => todo!(),
    }
}

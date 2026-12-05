use clap::Parser;

mod aoc2023;
mod aoc2024;
mod aoc2025;
mod aoc2026;

#[derive(Parser, Debug)]
struct Args {
    /// Which year to select
    #[arg(short, long, default_value_t = 2026)]
    year: usize,
    /// Which day to run
    #[arg(short, long)]
    day: Option<usize>,
    /// Runs all days for the selected year
    #[arg(short, long)]
    all: bool,
    /// Benchmarks the selected day's solution
    #[arg(short, long)]
    bench: bool,
    /// How many iterations to average over in the benchmark
    #[arg(short, long, default_value_t = 10)]
    count: usize,
}

fn main() {
    let args = Args::parse();
    let years = &[aoc2023::DAYS, aoc2024::DAYS, aoc2025::DAYS, aoc2026::DAYS];
    let days = years[args.year - 2023];

    if args.all {
        for (index, day) in days.iter().enumerate() {
            println!("\n======= {} Day {:0>2} =======", args.year, index + 1);
            day(false);
        }
        return;
    }

    let day = args.day.unwrap_or(days.len());
    if args.bench {
        // Warm-up runs, to get the cache hot and ready
        for _ in 0..3 {
            days[day - 1](true);
        }
        let count = (args.count as u32).max(1);
        let times: Vec<_> = (0..count).map(|_| days[day - 1](true).unwrap()).collect();
        let mut parse: Vec<_> = times.iter().map(|(p, _, _)| p).collect();
        let mut a: Vec<_> = times.iter().map(|(_, a, _)| a).collect();
        let mut b: Vec<_> = times.iter().map(|(_, _, b)| b).collect();
        let mid = (count as usize - 1) / 2;
        let parse = *parse.select_nth_unstable(mid).1;
        let a = *a.select_nth_unstable(mid).1;
        let b = *b.select_nth_unstable(mid).1;
        println!("======= {} Day {day:0>2} =======", args.year);
        println!("(median over {count} runs)");
        println!("parse :\t{parse:?}");
        println!("part_a:\t{a:?}");
        println!("part_b:\t{b:?}");
        return;
    }

    println!("===== {} Day {day:0>2} =====", args.year);
    days[day - 1](false);
}

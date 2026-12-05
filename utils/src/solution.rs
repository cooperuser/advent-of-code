use std::rc::Rc;

pub type Run = Option<(
    std::time::Duration,
    std::time::Duration,
    std::time::Duration,
)>;

pub trait Solution<T: std::fmt::Display + Eq, U: std::fmt::Display + Eq> {
    fn meta() -> Meta<T, U>
    where
        Self: Sized;
    fn new(raw: Vec<Rc<str>>) -> Self
    where
        Self: Sized;
    fn part_a(&self) -> Option<T>;
    fn part_b(&self) -> Option<U>;
    fn run(silenced: bool) -> Run
    where
        Self: Sized,
    {
        let meta = Self::meta();
        let input = std::hint::black_box(split(meta.input));
        let start = std::time::Instant::now();
        let real = std::hint::black_box(Self::new(input));
        let duration = start.elapsed();

        if silenced {
            let start = std::time::Instant::now();
            std::hint::black_box(real.part_a());
            let a = start.elapsed();
            let start = std::time::Instant::now();
            std::hint::black_box(real.part_b());
            let b = start.elapsed();
            return Some((duration, a, b));
        }

        let sample_a = Self::new(split(meta.sample_a));
        let sample_b = Self::new(split(meta.sample_b));
        println!("parse :\t{duration:?}\n");
        match sample_a.part_a() {
            Some(received) if received == meta.answer_a => {
                let start = std::time::Instant::now();
                let answer = real.part_a();
                let duration = start.elapsed();
                println!("part_a:\t{}", answer.unwrap());
                println!(" ** in:\t{duration:?}");
            }
            Some(received) => {
                println!("part_a: failed!");
                println!("\texpected: {}", meta.answer_a);
                println!("\treceived: {received}");
            }
            None => {
                println!("part_a: unsolved!");
            }
        }

        match sample_b.part_b() {
            Some(received) if received == meta.answer_b => {
                let start = std::time::Instant::now();
                let answer = real.part_b();
                let duration = start.elapsed();
                println!("part_b:\t{}", answer.unwrap());
                println!(" ** in:\t{duration:?}");
            }
            Some(received) => {
                println!("part_b: failed!");
                println!("\texpected: {}", meta.answer_b);
                println!("\treceived: {received}");
            }
            None => {
                println!("part_b: unsolved!");
            }
        }

        None
    }
}

pub fn split(input: String) -> Vec<Rc<str>> {
    input.trim_end().split('\n').map(Rc::from).collect()
}

#[derive(Clone)]
pub struct Meta<T, U> {
    pub input: String,
    pub sample_a: String,
    pub sample_b: String,
    pub answer_a: T,
    pub answer_b: U,
}

#[macro_export]
macro_rules! test_solution {
    ($year:ident, $day:ident) => {
        #[cfg(test)]
        mod $year {
            mod $day {
                use super::super::*;
                use $crate::solution::Solution;

                #[test]
                fn part_a() {
                    let meta = Day::meta();
                    let solution = Day::new($crate::solution::split(meta.sample_a));
                    assert_eq!(solution.part_a(), Some(meta.answer_a));
                }

                #[test]
                fn part_b() {
                    let meta = Day::meta();
                    let solution = Day::new($crate::solution::split(meta.sample_b));
                    assert_eq!(solution.part_b(), Some(meta.answer_b));
                }
            }
        }
    };
}

pub use test_solution;

/// Builds a day's `Meta`, embedding its input files at compile time.
///
/// - `meta!(a, b)` uses `input_sample.txt` for both parts.
/// - `meta!(a, b, split)` uses `input_sample_a.txt` and `input_sample_b.txt`.
#[macro_export]
macro_rules! meta {
    ($a:expr, $b:expr, split) => {
        Meta {
            input: include_str!("input.txt").to_string(),
            sample_a: include_str!("input_sample_a.txt").to_string(),
            sample_b: include_str!("input_sample_b.txt").to_string(),
            answer_a: $a,
            answer_b: $b,
        }
    };
    ($a:expr, $b:expr) => {
        Meta {
            input: include_str!("input.txt").to_string(),
            sample_a: include_str!("input_sample.txt").to_string(),
            sample_b: include_str!("input_sample.txt").to_string(),
            answer_a: $a,
            answer_b: $b,
        }
    };
}

pub use meta;

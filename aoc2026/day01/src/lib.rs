use std::collections::HashMap;

use utils::{bucketable::Bucketable, highest_lowest::HighestLowest, prelude::*};

pub struct Day {
    numbers: HashMap<u32, u32>,
}

impl Solution<u32, u32> for Day {
    fn meta() -> Meta<u32, u32> {
        Meta::<u32, u32> {
            input: include_str!("input.txt").to_string(),
            sample_a: include_str!("input_sample.txt").to_string(),
            sample_b: include_str!("input_sample.txt").to_string(),
            answer_a: 186276,
            answer_b: 193050,
        }
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        Self {
            numbers: raw.iter().map(|n| n.parse().unwrap()).bucket(),
        }
    }

    fn part_a(&self) -> Option<u32> {
        Some(self.numbers.get_highest_n(3).iter().cloned().product())
    }

    fn part_b(&self) -> Option<u32> {
        Some(self.numbers.get_lowest_n(3).iter().cloned().product())
    }
}

utils::solution::test_solution!(aoc2026, day01);

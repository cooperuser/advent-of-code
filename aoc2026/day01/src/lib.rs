use std::collections::HashMap;

use utils::{bucketable::Bucketable, highest_lowest::HighestLowest, prelude::*};

pub struct Day {
    numbers: HashMap<u32, u32>,
}

impl Solution<u32, u32> for Day {
    fn meta() -> Meta<u32, u32> {
        utils::solution::meta!(186276, 193050)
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

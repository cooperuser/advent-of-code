use utils::prelude::*;

pub struct Day {
    #[allow(dead_code)]
    raw: Vec<Rc<str>>,
}

impl Solution<i64, i64> for Day {
    fn meta() -> Meta<i64, i64> {
        utils::solution::meta!(0, 0)
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        Self { raw }
    }

    fn part_a(&self) -> Option<i64> {
        None
    }

    fn part_b(&self) -> Option<i64> {
        None
    }
}

utils::solution::test_solution!(aoc2026, day03);

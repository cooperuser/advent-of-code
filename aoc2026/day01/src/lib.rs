use std::collections::HashMap;

use utils::prelude::*;

pub struct Day {
    #[allow(dead_code)]
    raw: Vec<Rc<str>>,
    #[allow(dead_code)]
    numbers: HashMap<i64, i64>,
    ordered: Vec<i64>,
}

impl Solution<i64, i64> for Day {
    fn meta() -> Meta<i64, i64> {
        Meta::<i64, i64> {
            input: include_str!("input.txt").to_string(),
            sample_a: include_str!("input_sample.txt").to_string(),
            sample_b: include_str!("input_sample.txt").to_string(),
            answer_a: 186276,
            answer_b: 193050,
        }
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let mut numbers = HashMap::new();
        for n in raw.iter().map(|n| n.parse().unwrap()) {
            *numbers.entry(n).or_insert(0) += 1;
        }
        let mut ordered: Vec<(i64, i64)> = numbers.iter().map(|(&k, &v)| (k, v)).collect();
        ordered.sort_by_key(|pair| pair.1);

        Self {
            raw,
            numbers,
            ordered: ordered.iter().map(|(k, _)| *k).collect(),
        }
    }

    fn part_a(&self) -> Option<i64> {
        let length = self.ordered.len();
        Some(self.ordered[length - 3..length].iter().product())
    }

    fn part_b(&self) -> Option<i64> {
        Some(self.ordered[0..3].iter().product())
    }
}

utils::solution::test_solution!(aoc2025, day00);

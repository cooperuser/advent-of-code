use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use utils::prelude::*;

pub struct Day {
    #[allow(dead_code)]
    raw: Vec<Rc<str>>,
    numbers: HashMap<u64, u64>,
}

impl Solution<u64, u64> for Day {
    fn meta() -> Meta<u64, u64> {
        Meta::<u64, u64> {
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

        Self { raw, numbers }
    }

    fn part_a(&self) -> Option<u64> {
        let mut heap: BinaryHeap<Reverse<(u64, u64)>> = BinaryHeap::new();
        for (&k, &v) in &self.numbers {
            heap.push(Reverse((v, k)));
            if heap.len() > 3 {
                heap.pop();
            }
        }
        Some(heap.iter().map(|pair| pair.0.1).product())
    }

    fn part_b(&self) -> Option<u64> {
        let mut heap: BinaryHeap<(u64, u64)> = BinaryHeap::new();
        for (&k, &v) in &self.numbers {
            heap.push((v, k));
            if heap.len() > 3 {
                heap.pop();
            }
        }
        Some(heap.iter().map(|pair| pair.1).product())
    }
}

utils::solution::test_solution!(aoc2026, day01);

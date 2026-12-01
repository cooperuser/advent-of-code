use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use utils::{bucketable::Bucketable, prelude::*};

pub struct Day {
    #[allow(dead_code)]
    raw: Vec<Rc<str>>,
    numbers: HashMap<u32, usize>,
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
        let numbers = raw.iter().map(|n| n.parse().unwrap()).bucket();
        Self { raw, numbers }
    }

    fn part_a(&self) -> Option<u32> {
        let mut heap: BinaryHeap<Reverse<(usize, u32)>> = BinaryHeap::new();
        for (&k, &v) in &self.numbers {
            heap.push(Reverse((v, k)));
            if heap.len() > 3 {
                heap.pop();
            }
        }
        Some(heap.iter().map(|pair| pair.0.1).product())
    }

    fn part_b(&self) -> Option<u32> {
        let mut heap: BinaryHeap<(usize, u32)> = BinaryHeap::new();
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

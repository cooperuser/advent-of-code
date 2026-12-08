use utils::prelude::*;

pub struct Day {
    seed: String,
    start: usize,
    length: usize,
}

impl Solution<String, String> for Day {
    fn meta() -> Meta<String, String> {
        utils::solution::meta!("dceacbed".to_string(), "edebcaac".to_string())
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        Self {
            seed: raw[0].trim_prefix("Seed: ").to_string(),
            start: raw[1].trim_prefix("Password start: ").parse().unwrap(),
            length: raw[2].trim_prefix("Password length: ").parse().unwrap(),
        }
    }

    fn part_a(&self) -> Option<String> {
        Some(self.solve(0))
    }

    fn part_b(&self) -> Option<String> {
        Some(self.solve(100_000_000_000_000))
    }
}

impl Day {
    fn solve(&self, offset: usize) -> String {
        ((self.start + offset)..(self.start + offset + self.length))
            .map(|i| self.letter_at(i - 1))
            .collect()
    }

    fn letter_at(&self, mut index: usize) -> char {
        if index < self.seed.len() {
            return self.seed.chars().nth(index).unwrap();
        }

        index -= self.seed.len();
        // https://en.wikipedia.org/wiki/Triangular_number#Triangular_roots_and_tests_for_triangular_numbers
        let triangular_root = ((8 * index + 1).isqrt() - 1) / 2;
        let triangular_num = triangular_root * (triangular_root + 1) / 2;
        self.letter_at(2 * triangular_root - (index - triangular_num))
    }
}

utils::solution::test_solution!(aoc2026, day08);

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
        let password = (self.start..(self.start + self.length))
            .map(|i| self.letter_at(i))
            .collect();
        Some(password)
    }

    fn part_b(&self) -> Option<String> {
        let offset: usize = 100_000_000_000_000;
        let password = ((self.start + offset)..(self.start + offset + self.length))
            .map(|i| self.letter_at(i))
            .collect();
        Some(password)
    }
}

impl Day {
    fn letter_at(&self, mut index: usize) -> char {
        if index <= self.seed.len() {
            return self.seed.chars().nth(index - 1).unwrap();
        }

        index -= self.seed.len();
        let chunk = get_chunk(index);
        let offset = ((chunk * (chunk + 1.0)) / 2.0).floor() as usize - index;
        self.letter_at(chunk as usize + offset)
    }
}

fn get_chunk(value: usize) -> f64 {
    ((2.0 * value as f64 + 0.25).sqrt() - 0.5).ceil()
}

utils::solution::test_solution!(aoc2026, day08);

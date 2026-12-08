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
        let mut password = self.seed.clone();
        let mut i = 0;
        while password.len() < self.start + self.length {
            let sub = &password[i..=(2 * i)].to_string();
            password.extend(sub.chars().rev());
            i += 1;
        }
        Some(password[(self.start - 1)..(self.start + self.length - 1)].to_string())
    }

    fn part_b(&self) -> Option<String> {
        let offset: usize = 100_000_000_000_000;
        None
    }
}

utils::solution::test_solution!(aoc2026, day08);

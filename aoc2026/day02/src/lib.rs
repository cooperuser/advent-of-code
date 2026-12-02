use std::collections::HashMap;

use utils::{bucketable::Bucketable, prelude::*};

pub struct Day {
    instructions: Vec<Color>,
}

#[derive(Clone, Eq, PartialEq, Hash, PartialOrd, Ord)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    const fn value(&self) -> u8 {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }

    const fn ordered() -> [Color; 6] {
        [
            Color::Red,
            Color::Violet,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Orange,
        ]
    }
}

impl Solution<u16, u16> for Day {
    fn meta() -> Meta<u16, u16> {
        utils::solution::meta!(16, 32, split)
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let instructions = raw[0]
            .chars()
            .map(|c| match c {
                'r' => Color::Red,
                'o' => Color::Orange,
                'y' => Color::Yellow,
                'g' => Color::Green,
                'b' => Color::Blue,
                'v' => Color::Violet,
                _ => unreachable!(),
            })
            .collect();
        Self { instructions }
    }

    fn part_a(&self) -> Option<u16> {
        let mut moves = 0;
        let mut last = 0;
        for i in &self.instructions {
            let value = i.value() as u16;
            let offset = 6 * u16::from(value <= last);
            moves += value - last + offset;
            last = value;
        }
        Some(moves)
    }

    fn part_b(&self) -> Option<u16> {
        let insts: HashMap<Color, u16> = self.instructions.iter().cloned().bucket();
        let mut moves = 0;
        let mut last = 0;
        for k in Color::ordered() {
            let Some(count) = insts.get(&k) else {
                continue;
            };

            let value = k.value() as u16;
            let offset = u16::from(value <= last);
            moves += value - last + 6 * (count + offset - 1);
            last = value;
        }
        Some(moves)
    }
}

utils::solution::test_solution!(aoc2026, day02);

use std::collections::HashSet;

use utils::prelude::*;

pub struct Day {
    barcodes: Vec<Barcode>,
    full: Barcode,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

struct Barcode(Vec<Option<Color>>);

impl Barcode {
    fn new(colors: &[Option<Color>]) -> Self {
        Self(colors.to_vec())
    }

    fn find_stamp(&self) -> usize {
        let unique: HashSet<_> = self.0.iter().flatten().collect();
        if unique.len() < 2 {
            return 1;
        }

        'stamp: for stamp_size in unique.len().. {
            for i in 0..stamp_size {
                let mut found = None;
                // Get around needing .chunks() by using .step_by()
                // .flatten() skips the ? slots, and makes c a plain Color.
                for &c in self.0.iter().skip(i).step_by(stamp_size).flatten() {
                    if found.is_some_and(|f| f != c) {
                        continue 'stamp;
                    }
                    found = Some(c);
                }
            }
            return stamp_size;
        }

        unreachable!()
    }
}

impl Solution<usize, usize> for Day {
    fn meta() -> Meta<usize, usize> {
        utils::solution::meta!(16, 16, split)
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let mut barcodes = Vec::new();
        for line in &raw {
            let barcode: Vec<_> = line
                .chars()
                .map(|c| match c {
                    'r' => Some(Color::Red),
                    'o' => Some(Color::Orange),
                    'y' => Some(Color::Yellow),
                    'g' => Some(Color::Green),
                    'b' => Some(Color::Blue),
                    'v' => Some(Color::Violet),
                    '?' => None,
                    c => unreachable!("Unexpected character: `{c}`"),
                })
                .collect();
            barcodes.push(barcode);
        }

        Self {
            barcodes: barcodes.iter().map(|b| Barcode::new(b)).collect(),
            full: Barcode::new(&barcodes.iter().flatten().cloned().collect::<Vec<_>>()),
        }
    }

    fn part_a(&self) -> Option<usize> {
        Some(self.barcodes.iter().map(Barcode::find_stamp).sum())
    }

    fn part_b(&self) -> Option<usize> {
        Some(self.full.find_stamp())
    }
}

utils::solution::test_solution!(aoc2026, day04);

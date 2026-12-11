use utils::prelude::*;

pub struct Day {
    instructions: Vec<Instruction>,
}

type Range = (i128, i128);

#[derive(Debug, Clone, Copy)]
enum Operation {
    Add(i128),
    Sub(i128),
}

impl Operation {
    fn shift_range(&self, range: Range) -> Range {
        match self {
            Operation::Add(value) => (range.0 + *value, range.1 + *value),
            Operation::Sub(value) => (value - range.1, value - range.0),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    operation: Operation,
    filter: Option<(bool, i128)>,
}

impl Instruction {
    fn perform(&self, acc: i128) -> i128 {
        if let Some((less, limit)) = self.filter
            && ((less && acc >= limit) || (!less && acc <= limit))
        {
            return acc;
        }

        match self.operation {
            Operation::Add(value) => value + acc,
            Operation::Sub(value) => value - acc,
        }
    }

    fn shift_range(&self, range: Range) -> Vec<Range> {
        let Some((less, limit)) = self.filter else {
            return vec![self.operation.shift_range(range)];
        };
        match less {
            true => vec![
                self.operation
                    .shift_range((range.0, range.1.min(limit - 1))),
                (range.0.max(limit), range.1),
            ],
            false => vec![
                (range.0, range.1.min(limit)),
                self.operation
                    .shift_range((range.0.max(limit + 1), range.1)),
            ],
        }
    }
}

impl Solution<i128, usize> for Day {
    fn meta() -> Meta<i128, usize> {
        utils::solution::meta!(3545, 40)
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let mut instructions = Vec::new();
        for line in raw {
            let parts: Vec<_> = line.trim_prefix("acc = ").split_whitespace().collect();
            let filter = (parts.len() > 3)
                .then(|| parts[5] == "<")
                .map(|less| (less, parts[6].parse().unwrap()));
            instructions.push(if parts[0] == "acc" {
                Instruction {
                    operation: Operation::Add(parts[2].parse().unwrap()),
                    filter,
                }
            } else {
                Instruction {
                    operation: Operation::Sub(parts[0].parse().unwrap()),
                    filter,
                }
            });
        }
        Self { instructions }
    }

    fn part_a(&self) -> Option<i128> {
        let mut acc = 2026;
        for instruction in &self.instructions {
            acc = instruction.perform(acc);
        }
        Some(acc)
    }

    fn part_b(&self) -> Option<usize> {
        let mut ranges: Vec<(Range, usize)> =
            Vec::from([((i64::MIN as i128, i64::MAX as i128), 1)]);

        for instruction in &self.instructions {
            let mut next: Vec<(Range, usize)> = Vec::new();
            while let Some((range, count)) = ranges.pop() {
                for shift in instruction.shift_range(range) {
                    if shift.0 > shift.1 {
                        continue;
                    }
                    next.push((shift, count));
                }
            }

            let mut boundaries: Vec<(i128, i128)> = Vec::new();
            for (range, count) in next {
                boundaries.push((range.0, count as i128));
                boundaries.push((range.1 + 1, -(count as i128)));
            }
            boundaries.sort();

            let mut current = 0;
            let mut index = 0;
            while index < boundaries.len() {
                let start = boundaries[index].0;
                while index < boundaries.len() && boundaries[index].0 == start {
                    current += boundaries[index].1;
                    index += 1;
                }
                if index == boundaries.len() {
                    break;
                }
                let end = boundaries[index].0 - 1;
                if current > 0 {
                    match ranges.last_mut() {
                        Some((r, n)) if *n == current as usize && r.1 + 1 == start => r.1 = end,
                        _ => ranges.push(((start, end), current as usize)),
                    }
                }
            }
        }

        ranges
            .iter()
            .find(|(range, _)| range.0 <= 2026 && 2026 <= range.1)
            .map(|&(_, count)| count)
    }
}

utils::solution::test_solution!(aoc2026, day11);

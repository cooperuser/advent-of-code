use std::collections::HashSet;

use utils::prelude::*;

pub struct Day {
    instructions: Vec<Instruction>,
}

#[derive(Debug, Clone, Copy)]
enum Operation {
    Add(i64),
    Sub(i64),
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    operation: Operation,
    filter: Option<(bool, i64)>,
}

impl Instruction {
    fn perform(&self, acc: i64) -> i64 {
        if let Some((less, limit)) = self.filter
            && ((less && acc >= limit) || (!less && acc <= limit))
        {
            return acc;
        }

        match self.operation {
            Operation::Add(value) => value.wrapping_add(acc),
            Operation::Sub(value) => value.wrapping_sub(acc),
        }
    }

    fn undo(&self, state: i64) -> Vec<i64> {
        let undone = self.shift(state);
        if self.filter.is_none() {
            return vec![undone];
        };
        match (self.perform(state) == state, self.perform(undone) == state) {
            (true, true) => vec![state, undone],
            (true, false) => vec![state],
            (false, true) => vec![undone],
            _ => vec![],
        }
    }

    fn shift(&self, state: i64) -> i64 {
        match self.operation {
            Operation::Add(value) => state.wrapping_sub(value),
            Operation::Sub(value) => value.wrapping_sub(state),
        }
    }
}

impl Solution<i64, i64> for Day {
    fn meta() -> Meta<i64, i64> {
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

    fn part_a(&self) -> Option<i64> {
        let mut acc = 2026;
        for instruction in &self.instructions {
            acc = instruction.perform(acc);
        }
        Some(acc)
    }

    fn part_b(&self) -> Option<i64> {
        let mut states: HashSet<i64> = HashSet::from([2026]);
        for (i, instruction) in self.instructions.iter().rev().enumerate() {
            let mut next = HashSet::new();
            for state in states {
                let undone = instruction.undo(state);
                next.extend(undone);
            }
            states = next;
            println!("{}/{}", i + 1, self.instructions.len());
        }
        if states.len() < 1000 {
            println!("{:?}", states);
        }
        Some(states.len() as i64)
    }
}

utils::solution::test_solution!(aoc2026, day11);

#[cfg(test)]
mod tests {
    use super::*;

    fn test(instruction: Instruction, values: &[i64], range: i64) {
        for &test in values {
            let results = instruction.undo(test);
            let shift = instruction.shift(test);
            for &result in &results {
                let performed = instruction.perform(result);
                assert_eq!(
                    performed, test,
                    "\n\nTesting: {instruction:?}:\n- Undoing {test}:\n  Undoes to {result} \n  Performs to {performed}\n  Shifts to: {shift}\n- (Other results: {results:?})\n"
                );
            }
            for acc in -range..=range {
                if instruction.perform(acc) == test {
                    assert!(
                        results.contains(&acc),
                        "Test {test} is missing {acc}\n- Only contains: {results:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn undo_basic_add() {
        let instruction = Instruction {
            operation: Operation::Add(1),
            filter: None,
        };

        test(instruction, &[-2, -1, 0, 1, 2, i64::MAX, i64::MIN], 10);
    }

    #[test]
    fn undo_basic_sub() {
        let instruction = Instruction {
            operation: Operation::Sub(1),
            filter: None,
        };

        test(instruction, &[-2, -1, 0, 1, 2, i64::MAX, i64::MIN], 10);
    }

    #[test]
    fn undo_less_than_add() {
        let instruction = Instruction {
            operation: Operation::Add(1),
            filter: Some((true, 0)),
        };

        test(instruction, &[-2, -1, 0, 1, 2], 10);
    }

    #[test]
    fn undo_less_than_sub() {
        let instruction = Instruction {
            operation: Operation::Sub(1),
            filter: Some((true, 0)),
        };

        test(instruction, &[-2, -1, 0, 1, 2], 10);
    }

    #[test]
    fn undo_greater_than_add() {
        let instruction = Instruction {
            operation: Operation::Add(1),
            filter: Some((false, 0)),
        };

        test(instruction, &[-2, -1, 0, 1, 2], 10);
    }

    #[test]
    fn undo_greater_than_sub() {
        let instruction = Instruction {
            operation: Operation::Sub(1),
            filter: Some((false, 0)),
        };

        test(instruction, &[-2, -1, 0, 1, 2], 10);
    }
}

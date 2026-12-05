use std::collections::{HashSet, VecDeque};

use utils::{digits::Digits, prelude::*};

pub struct Day {
    buttons: Vec<Button>,
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, display: usize) -> usize {
        let pressed = match *self {
            Button::Append(num) => display * 10 + num,
            Button::Multiply(num) => display * num,
            Button::Divide(num) => display / num,
            Button::Replace(a, b) => {
                let len = display.checked_ilog10().unwrap_or(0) + 1;
                display
                    .digits()
                    .map(|n| if n == a { b } else { n })
                    .enumerate()
                    .map(|(i, n)| n * 10usize.pow(len - i as u32 - 1))
                    .sum()
            }
            Button::Octal => Day::to_octal(display),
            Button::Backspace => display / 10,
        };

        if pressed > 9999 {
            return display;
        }
        pressed
    }
}

impl Solution<usize, usize> for Day {
    fn meta() -> Meta<usize, usize> {
        utils::solution::meta!(4268, 35332647)
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let mut buttons = Vec::new();
        for line in raw[0].split_whitespace() {
            let line = line.strip_prefix('[').unwrap();
            let line = line.strip_suffix(']').unwrap();
            buttons.push(match line {
                "bksp" => Button::Backspace,
                "oct" => Button::Octal,
                other => {
                    if let Some((a, b)) = other.split_once("->") {
                        Button::Replace(a.parse().unwrap(), b.parse().unwrap())
                    } else if let Some(num) = other.strip_prefix('*') {
                        Button::Multiply(num.parse().unwrap())
                    } else if let Some(num) = other.strip_prefix('/') {
                        Button::Divide(num.parse().unwrap())
                    } else {
                        Button::Append(other.parse().unwrap())
                    }
                }
            });
        }
        Self { buttons }
    }

    fn part_a(&self) -> Option<usize> {
        let mut possible: [bool; 1000] = [false; 1000];
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        queue.push_back((0, 0));
        while let Some((presses, display)) = queue.pop_front() {
            possible[display] = true;
            if presses == 3 {
                continue;
            }

            for &b in &self.buttons {
                queue.push_back((presses + 1, b.press(display)));
            }
        }

        Some(
            possible
                .iter()
                .enumerate()
                .filter(|&(_, &p)| p)
                .map(|(i, _)| i)
                .sum(),
        )
    }

    fn part_b(&self) -> Option<usize> {
        let mut possible: [bool; 10000] = [false; 10000];
        let mut unseen: HashSet<usize> = HashSet::from([0]);
        while !unseen.is_empty() {
            let mut next = HashSet::new();
            for &display in &unseen {
                if possible[display] {
                    continue;
                }
                possible[display] = true;

                for &b in &self.buttons {
                    let pressed = b.press(display);
                    if !possible[pressed] {
                        next.insert(pressed);
                    }
                }
            }
            unseen = next;
        }

        Some(
            possible
                .iter()
                .enumerate()
                .filter(|&(_, &p)| p)
                .map(|(i, _)| i)
                .sum(),
        )
    }
}

impl Day {
    fn to_octal(value: usize) -> usize {
        let mut octal = Vec::new();
        let mut value = value;
        while value > 0 {
            octal.push(value % 8);
            value /= 8;
        }

        let len = octal.len() as u32;
        octal
            .iter()
            .rev()
            .enumerate()
            .map(|(i, o)| o * 10usize.pow(len - i as u32 - 1))
            .sum()
    }
}

utils::solution::test_solution!(aoc2026, day05);

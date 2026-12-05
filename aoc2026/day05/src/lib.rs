use std::collections::{HashSet, VecDeque};

use utils::prelude::*;

pub struct Day {
    #[allow(dead_code)]
    raw: Vec<Rc<str>>,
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
                if display == a {
                    return b;
                }
                let mut numbers = Vec::new();
                let mut display = display;
                while display != 0 {
                    let number = display % 10;
                    numbers.push(number);
                    display /= 10
                }
                numbers.reverse();
                let numbers: Vec<_> = numbers
                    .iter()
                    .map(|&n| if n == a { b } else { n })
                    .collect();
                collapse(&numbers)
            }
            Button::Octal => format!("{display:o}").parse().unwrap(),
            Button::Backspace => display / 10,
        };
        if pressed > 9999 {
            return display;
        }
        pressed
    }
}

fn collapse(display: &[usize]) -> usize {
    let mut value = 0;
    let length = display.len();
    for (i, d) in display.iter().enumerate() {
        value += 10_usize.pow((length - i - 1) as u32) * d;
    }
    value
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
            let button = match line {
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
            };
            buttons.push(button);
        }
        Self { raw, buttons }
    }

    fn part_a(&self) -> Option<usize> {
        let mut possible: HashSet<usize> = HashSet::new();
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        queue.push_back((0, 0));
        while let Some((presses, display)) = queue.pop_front() {
            possible.insert(display);
            if presses == 3 {
                continue;
            }
            for &b in &self.buttons {
                queue.push_back((presses + 1, b.press(display)));
            }
        }
        Some(possible.iter().sum())
    }

    fn part_b(&self) -> Option<usize> {
        let mut possible: HashSet<usize> = HashSet::new();
        let mut unseen: HashSet<usize> = HashSet::from([0]);
        while !unseen.is_empty() {
            let mut next = HashSet::new();
            for &display in &unseen {
                if !possible.insert(display) {
                    continue;
                }
                for &b in &self.buttons {
                    let pressed = b.press(display);
                    if !possible.contains(&pressed) {
                        next.insert(pressed);
                    }
                }
            }
            unseen = next;
        }
        Some(possible.iter().sum())
    }
}

utils::solution::test_solution!(aoc2026, day05);

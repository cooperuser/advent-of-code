use utils::prelude::*;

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
                if display == 0 {
                    if a == 0 { b } else { 0 }
                } else {
                    map_digits(display, 10, |n| if n == a { b } else { n })
                }
            }
            Button::Octal => map_digits(display, 8, |d| d),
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
        Some(self.reachable(3))
    }

    fn part_b(&self) -> Option<usize> {
        Some(self.reachable(usize::MAX))
    }
}

impl Day {
    fn reachable(&self, max_presses: usize) -> usize {
        let mut seen = [false; 10000];
        seen[0] = true;
        let mut frontier = vec![0];
        for _ in 0..max_presses {
            let mut next = Vec::new();
            for &display in &frontier {
                for b in &self.buttons {
                    let pressed = b.press(display);
                    if !seen[pressed] {
                        seen[pressed] = true;
                        next.push(pressed);
                    }
                }
            }

            if next.is_empty() {
                break;
            }
            frontier = next;
        }

        seen.iter()
            .enumerate()
            .filter(|&(_, &s)| s)
            .map(|(i, _)| i)
            .sum()
    }
}

/// Reads a number's digits in some base, starting from the lowest one.
/// It changes each digit with `f` and writes the result back out as a decimal-looking number.
fn map_digits(mut value: usize, base: usize, f: impl Fn(usize) -> usize) -> usize {
    let mut result = 0;
    let mut place = 1;
    while value > 0 {
        // take lowest digit, transform it, put it in the current slot
        result += f(value % base) * place;
        // next output slot is one decimal place higher
        place *= 10;
        // drop the digit that was just used
        value /= base;
    }
    result
}

utils::solution::test_solution!(aoc2026, day05);

use utils::{
    prelude::*,
    vector::{Vector, VectorSet},
};

pub struct Day {
    #[allow(dead_code)]
    raw: Vec<Rc<str>>,
    map: VectorSet,
    points: Vec<Vector>,
}

impl Solution<i64, i64> for Day {
    fn meta() -> Meta<i64, i64> {
        utils::solution::meta!(1, 196, split)
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let map = VectorSet::from_grid(&raw, '#');
        let points = map.into_iter().collect();
        Self { raw, map, points }
    }

    fn part_a(&self) -> Option<i64> {
        let mut squares = 0;
        for (i, a) in self.points.iter().enumerate() {
            for d in self.points.iter().skip(i + 1) {
                if a.x == d.x || a.y == d.y {
                    continue;
                }
                let x = d.x - a.x;
                let y = d.y - a.y;
                if x != y {
                    continue;
                }
                let b = Vector::new(d.x, a.y);
                let c = Vector::new(a.x, d.y);
                if self.map.contains(b) && self.map.contains(c) {
                    squares += 1;
                }
            }
        }
        Some(squares)
    }

    fn part_b(&self) -> Option<i64> {
        let mut squares = 0;
        for (i, &a) in self.points.iter().enumerate() {
            for &d in self.points.iter().skip(i + 1) {
                let center = a + d;
                let offset = d - a;
                let offset = Vector::new(offset.y, -offset.x);
                let b = center + offset;
                let c = center - offset;
                if b.x % 2 != 0 || b.y % 2 != 0 || c.x % 2 != 0 || c.y % 2 != 0 {
                    continue;
                }

                if self.map.contains(b / 2) && self.map.contains(c / 2) {
                    squares += 1;
                }
            }
        }
        Some(squares / 2)
    }
}

utils::solution::test_solution!(aoc2026, day03);

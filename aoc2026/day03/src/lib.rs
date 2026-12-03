use utils::{
    prelude::*,
    vector::{Vector, VectorSet},
};

pub struct Day {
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
        Self { map, points }
    }

    fn part_a(&self) -> Option<i64> {
        let mut squares = 0;
        for (i, &a) in self.points.iter().enumerate() {
            for &b in self.points.iter().skip(i + 1) {
                if a.y != b.y {
                    break;
                }
                let offset = Vector::new(0, b.x - a.x);
                let c = a + offset;
                let d = b + offset;

                if self.map.contains(c) && self.map.contains(d) {
                    squares += 1;
                }
            }
        }
        Some(squares)
    }

    fn part_b(&self) -> Option<i64> {
        let mut squares = 0;
        for (i, &a) in self.points.iter().enumerate() {
            for &b in self.points.iter().skip(i + 1) {
                if b.x <= a.x {
                    continue;
                }
                let offset = b - a;
                let flipped = Vector::new(offset.y, -offset.x);
                let c = a + flipped;
                let d = b + flipped;

                if self.map.contains(c) && self.map.contains(d) {
                    squares += 1;
                }
            }
        }
        Some(squares)
    }
}

utils::solution::test_solution!(aoc2026, day03);

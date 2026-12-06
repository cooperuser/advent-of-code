use std::collections::{HashMap, HashSet, VecDeque};

use utils::{prelude::*, vector::Vector};

pub struct Day {
    map: HashMap<usize, HashSet<usize>>,
}

impl Solution<usize, String> for Day {
    fn meta() -> Meta<usize, String> {
        utils::solution::meta!(6, "12,22".to_string())
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
        for line in &raw {
            let (light, links) = line.split_once('-').unwrap();
            let light = light.parse().unwrap();
            for link in links.split(',') {
                let link = link.parse().unwrap();
                map.entry(light).or_default().insert(link);
                map.entry(link).or_default().insert(light);
            }
        }
        Self { map }
    }

    fn part_a(&self) -> Option<usize> {
        let mut distances: HashMap<usize, usize> = HashMap::new();
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        for (&corner, _) in self.map.iter().filter(|(_, links)| links.len() == 2) {
            queue.push_back((corner, 0));
        }

        while let Some((light, distance)) = queue.pop_front() {
            if distances.contains_key(&light) {
                continue;
            }
            distances.insert(light, distance);
            for &link in self.map.get(&light).unwrap() {
                queue.push_back((link, distance + 1));
            }
        }

        Some(*distances.iter().max_by_key(|a| a.1).unwrap().0)
    }

    fn part_b(&self) -> Option<String> {
        let size = self.map.len().isqrt() - 1;
        let (pos1, pos2, pos3, target) = self.get_target();
        let mut adjusted_positions: HashMap<usize, Vector> = HashMap::new();
        adjusted_positions.insert(1, pos1);
        adjusted_positions.insert(2, pos2);
        adjusted_positions.insert(3, pos3);

        let mut distances: [HashMap<usize, usize>; 4] = [
            HashMap::new(),
            HashMap::new(),
            HashMap::new(),
            HashMap::new(),
        ];
        let mut corners = Vec::new();
        let mut queue: VecDeque<(usize, usize, usize)> = VecDeque::new();
        for (i, (&corner, _)) in self
            .map
            .iter()
            .filter(|(_, links)| links.len() == 2)
            .enumerate()
        {
            queue.push_back((corner, 0, i));
            corners.push(corner);
        }

        while let Some((light, distance, i)) = queue.pop_front() {
            if distances[i].contains_key(&light) {
                continue;
            }
            distances[i].insert(light, distance);
            for &link in self.map.get(&light).unwrap() {
                queue.push_back((link, distance + 1, i));
            }
        }

        let opposite = corners
            .iter()
            .enumerate()
            .max_by_key(|&(_, corner)| distances[0].get(corner))
            .unwrap()
            .0;
        let mut others = (1..4).filter(|&i| i != opposite);
        let (north_east, south_west) = (others.next().unwrap(), others.next().unwrap());
        let mut positions: HashMap<usize, Vector> = HashMap::new();
        let a = Vector::zero();
        let b = Vector::new_usize(0, size);
        positions.insert(corners[0], a);
        positions.insert(corners[opposite], Vector::new_usize(size, size));
        positions.insert(corners[north_east], Vector::new_usize(size, 0));
        positions.insert(corners[south_west], b);

        for &light in self.map.keys() {
            if positions.contains_key(&light) {
                continue;
            }

            let &nw = distances[0].get(&light).unwrap();
            let &sw = distances[south_west].get(&light).unwrap();
            positions.insert(light, Self::bounded_manhatten_triangulation(a, b, nw, sw));
        }

        let expected = pos2 - pos1;
        let actual = *positions.get(&2).unwrap() - *positions.get(&1).unwrap();
        if expected.x == actual.x && expected.y == -actual.y {
            positions = positions
                .iter()
                .map(|(&l, &p)| (l, Vector::new(p.x, -p.y)))
                .collect();
        } else if expected.x == -actual.x && expected.y == actual.y {
            positions = positions
                .iter()
                .map(|(&l, &p)| (l, Vector::new(-p.x, p.y)))
                .collect();
        } else if expected.x == -actual.x && expected.y == -actual.y {
            positions = positions
                .iter()
                .map(|(&l, &p)| (l, Vector::new(-p.x, -p.y)))
                .collect();
        } else if expected.x == actual.y && expected.y == actual.x {
            positions = positions
                .iter()
                .map(|(&l, &p)| (l, Vector::new(p.y, p.x)))
                .collect();
        } else if expected.x == actual.y && expected.y == -actual.x {
            positions = positions
                .iter()
                .map(|(&l, &p)| (l, Vector::new(p.y, -p.x)))
                .collect();
        } else if expected.x == -actual.y && expected.y == actual.x {
            positions = positions
                .iter()
                .map(|(&l, &p)| (l, Vector::new(-p.y, p.x)))
                .collect();
        } else if expected.x == -actual.y && expected.y == -actual.x {
            positions = positions
                .iter()
                .map(|(&l, &p)| (l, Vector::new(-p.y, -p.x)))
                .collect();
        }

        let offset = pos1 - *positions.get(&1).unwrap();
        let target = *positions.get(&target)? + offset;
        Some(format!("{},{}", target.x, target.y))
    }
}

impl Day {
    fn get_target(&self) -> (Vector, Vector, Vector, usize) {
        if self.map.len() < 10 {
            (
                Vector::new(11, 20),
                Vector::new(10, 22),
                Vector::new(12, 20),
                7,
            )
        } else {
            (
                Vector::new(47, 30),
                Vector::new(29, 59),
                Vector::new(56, 35),
                2026,
            )
        }
    }

    fn bounded_manhatten_triangulation(a: Vector, b: Vector, nw: usize, sw: usize) -> Vector {
        let nw = nw as i64;
        let sw = sw as i64;
        Vector::new(a.x + (nw + sw - (b.y - a.y)) / 2, (nw - sw + a.y + b.y) / 2)
    }
}

utils::solution::test_solution!(aoc2026, day06);

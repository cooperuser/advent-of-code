use std::collections::{HashMap, HashSet, VecDeque};

use utils::{prelude::*, vector::Vector};

pub struct Day {
    map: HashMap<usize, HashSet<usize>>,
    lights: Vec<Vec<usize>>,
    num_lights: usize,
}

impl Solution<usize, String> for Day {
    fn meta() -> Meta<usize, String> {
        utils::solution::meta!(6, "12,22".to_string())
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();
        let mut num_lights = 0;
        for line in &raw {
            let (light, links) = line.split_once('-').unwrap();
            let light = light.parse().unwrap();
            if light > num_lights {
                num_lights = light;
            }
            for link in links.split(',') {
                let link = link.parse().unwrap();
                map.entry(light).or_default().insert(link);
                map.entry(link).or_default().insert(light);
            }
        }

        let mut lights = vec![vec![]; num_lights + 1];
        for (light, links) in &map {
            lights[*light] = links.iter().cloned().collect();
        }

        Self {
            map,
            lights,
            num_lights,
        }
    }

    fn part_a(&self) -> Option<usize> {
        let mut distances: Vec<usize> = vec![usize::MAX; self.num_lights + 1];
        let mut queue: VecDeque<usize> = VecDeque::new();
        for (&corner, _) in self.map.iter().filter(|(_, links)| links.len() == 2) {
            distances[corner] = 0;
            queue.push_back(corner);
        }

        while let Some(light) = queue.pop_front() {
            let distance = distances[light] + 1;
            for &link in &self.lights[light] {
                if distances[link] != usize::MAX {
                    continue;
                }
                distances[link] = distance;
                queue.push_back(link);
            }
        }

        Some(
            distances
                .iter()
                .enumerate()
                .skip(1)
                .max_by_key(|&(_, &d)| d)
                .unwrap()
                .0,
        )
    }

    fn part_b(&self) -> Option<String> {
        let size = self.map.len().isqrt() - 1;
        let (pos1, pos2, _, target) = self.get_target();

        let mut distances_nw: Vec<usize> = vec![usize::MAX; self.num_lights + 1];
        let mut distances_sw: Vec<usize> = vec![usize::MAX; self.num_lights + 1];
        let mut corners = Vec::new();

        let mut queue: VecDeque<usize> = VecDeque::new();
        for (&corner, _) in self.map.iter().filter(|(_, links)| links.len() == 2) {
            if queue.is_empty() {
                distances_nw[corner] = 0;
                queue.push_back(corner);
            }
            corners.push(corner);
        }

        while let Some(light) = queue.pop_front() {
            let distance = distances_nw[light] + 1;
            for &link in &self.lights[light] {
                if distances_nw[link] != usize::MAX {
                    continue;
                }
                distances_nw[link] = distance;
                queue.push_back(link);
            }
        }

        let south_west = (1..3).min_by_key(|&i| distances_nw[corners[i]]).unwrap();
        distances_sw[corners[south_west]] = 0;
        queue.push_back(corners[south_west]);
        while let Some(light) = queue.pop_front() {
            let distance = distances_sw[light] + 1;
            for &link in &self.lights[light] {
                if distances_sw[link] != usize::MAX {
                    continue;
                }
                distances_sw[link] = distance;
                queue.push_back(link);
            }
        }

        let mut positions: HashMap<usize, Vector> = HashMap::new();
        let a = Vector::zero();
        let b = Vector::new_usize(0, size);

        for light in [1, 2, 3, target] {
            let nw = distances_nw[light];
            let sw = distances_sw[light];
            positions.insert(light, Self::bounded_manhatten_triangulation(a, b, nw, sw));
        }

        let expected = pos2 - pos1;
        let mut anchor = *positions.get(&1).unwrap();
        let mut target = *positions.get(&target).unwrap();
        let actual = *positions.get(&2).unwrap() - anchor;
        if expected.x == actual.x && expected.y == -actual.y {
            anchor = Vector::new(anchor.x, -anchor.y);
            target = Vector::new(target.x, -target.y);
        } else if expected.x == -actual.x && expected.y == actual.y {
            anchor = Vector::new(-anchor.x, anchor.y);
            target = Vector::new(-target.x, target.y);
        } else if expected.x == -actual.x && expected.y == -actual.y {
            anchor = Vector::new(-anchor.x, -anchor.y);
            target = Vector::new(-target.x, -target.y);
        } else if expected.x == actual.y && expected.y == actual.x {
            anchor = Vector::new(anchor.y, anchor.x);
            target = Vector::new(target.y, target.x);
        } else if expected.x == actual.y && expected.y == -actual.x {
            anchor = Vector::new(anchor.y, -anchor.x);
            target = Vector::new(target.y, -target.x);
        } else if expected.x == -actual.y && expected.y == actual.x {
            anchor = Vector::new(-anchor.y, anchor.x);
            target = Vector::new(-target.y, target.x);
        } else if expected.x == -actual.y && expected.y == -actual.x {
            anchor = Vector::new(-anchor.y, -anchor.x);
            target = Vector::new(-target.y, -target.x);
        }

        let offset = pos1 - anchor;
        target += offset;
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

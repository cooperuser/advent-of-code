use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
};

use utils::{
    direction::{DIRS, Direction},
    prelude::*,
    vector::{Vector, VectorMap, VectorSet},
};

pub struct Day {
    regions: Vec<Region>,
}

struct Region {
    map: VectorSet,
    robots: Vec<Vector>,
    shelters: Vec<Vector>,
    distances: VectorMap<usize>,
}

impl Region {
    fn new(map: VectorSet, robots: &[Vector], shelters: &[Vector]) -> Self {
        let mut distances = VectorMap::new(map.size());
        let mut queue: VecDeque<(Vector, usize, Direction)> = VecDeque::from(
            shelters
                .iter()
                .map(|&shelter| (shelter, 0, Direction::North))
                .collect::<Vec<_>>(),
        );

        for &shelter in shelters {
            distances.insert(shelter, 0);
        }

        while let Some((pos, moves, going)) = queue.pop_front() {
            for dir in DIRS {
                if dir == going.flip() {
                    continue;
                }
                let pos = pos + dir;
                if !distances.contains(pos) && map.contains(pos) {
                    distances.insert(pos, moves + 1);
                    queue.push_back((pos, moves + 1, dir));
                }
            }
        }

        Self {
            map,
            robots: robots.to_vec(),
            shelters: shelters.to_vec(),
            distances,
        }
    }

    fn hash(seed: usize, robots: &[Vector]) -> Vec<u16> {
        robots
            .iter()
            .map(|&robot| robot.y as usize * seed + robot.x as usize)
            .map(|hash| hash as u16)
            .collect()
    }

    fn priority(&self, robots: &[Vector]) -> usize {
        robots
            .iter()
            .map(|&robot| *self.distances.get(robot).unwrap())
            .max()
            .unwrap()
    }

    fn bfs(&self) -> usize {
        let mut heap: BinaryHeap<(Reverse<usize>, usize, Vec<Vector>)> =
            BinaryHeap::from([(Reverse(self.priority(&self.robots)), 0, self.robots.clone())]);
        let seed = self.map.size().x as usize;
        let mut seen: HashSet<Vec<u16>> = HashSet::new();

        while let Some((_, moves, robots)) = heap.pop() {
            if !seen.insert(Self::hash(seed, &robots)) {
                continue;
            } else if robots == self.shelters {
                return moves;
            }

            for dir in DIRS {
                let next: Vec<_> = robots
                    .iter()
                    .map(|&robot| {
                        if self.map.contains(robot + dir) {
                            robot + dir
                        } else {
                            robot
                        }
                    })
                    .collect();
                let priority = self.priority(&next);
                heap.push((Reverse(moves + priority), moves + 1, next));
            }
        }

        0
    }
}

impl Solution<usize, usize> for Day {
    fn meta() -> Meta<usize, usize> {
        utils::solution::meta!(48384, 11424)
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let mut regions = Vec::new();
        for block in raw.split(|line| line.is_empty()) {
            let size = Vector::new_usize(block[0].len(), block.len());
            let mut map = VectorSet::new(size);
            let mut robots = Vec::new();
            let mut shelters = Vec::new();
            for (y, line) in block.iter().enumerate() {
                for (x, c) in line.chars().enumerate() {
                    let pos = Vector::new_usize(x, y);
                    match c {
                        '.' => {
                            map.insert(pos);
                        }
                        '@' => {
                            robots.push(pos);
                            map.insert(pos);
                        }
                        'S' => {
                            shelters.push(pos);
                            map.insert(pos);
                        }
                        _ => {}
                    }
                }
            }

            regions.push(Region::new(map, &robots, &shelters));
        }
        Self { regions }
    }

    fn part_a(&self) -> Option<usize> {
        let mut total = 1;
        for region in &self.regions {
            let mut moves = 0;
            for (&robot, &shelter) in region.robots.iter().zip(&region.shelters) {
                moves += bfs(&region.map, robot, shelter);
            }
            total *= moves;
        }
        Some(total)
    }

    fn part_b(&self) -> Option<usize> {
        let mut total = 1;
        for region in &self.regions {
            total *= region.bfs();
        }
        Some(total)
    }
}

fn bfs(map: &VectorSet, robot: Vector, shelter: Vector) -> usize {
    let mut queue: VecDeque<(Vector, usize, Direction)> =
        VecDeque::from([(robot, 0, Direction::South)]);
    while let Some((pos, moves, going)) = queue.pop_front() {
        if pos == shelter {
            return moves;
        }

        for dir in DIRS {
            if dir == going.flip() {
                continue;
            }
            let pos = pos + dir;
            if map.contains(pos) {
                queue.push_back((pos, moves + 1, dir));
            }
        }
    }
    0
}

utils::solution::test_solution!(aoc2026, day10);

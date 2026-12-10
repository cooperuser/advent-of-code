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
    /// The grid of tiles the robots are able to move on
    map: VectorSet,
    /// The placement of the robots
    robots: Vec<Vector>,
    /// The placement of the shelters
    shelters: Vec<Vector>,
    /// The minimum distance from each position to the shelter
    distances: VectorMap<usize>,
    /// Unique index for each tile on each maze
    indices: VectorMap<usize>,
    /// The minimum number of bits to identify a robot's position
    min_bits: usize,
}

impl Region {
    fn new(map: VectorSet, robots: &[Vector], shelters: &[Vector]) -> Self {
        let mut distances = VectorMap::new(map.size());
        let mut indices = VectorMap::new(map.size());
        let mut counts = vec![1; robots.len()];
        let mut queue: VecDeque<(Vector, usize, Direction, usize)> = VecDeque::from(
            shelters
                .iter()
                .enumerate()
                .map(|(i, &shelter)| (shelter, 0, Direction::North, i))
                .collect::<Vec<_>>(),
        );

        for &shelter in shelters {
            distances.insert(shelter, 0);
            indices.insert(shelter, 0);
        }

        while let Some((pos, moves, going, i)) = queue.pop_front() {
            for dir in DIRS {
                if dir == going.flip() {
                    continue;
                }
                let pos = pos + dir;
                if !distances.contains(pos) && map.contains(pos) {
                    distances.insert(pos, moves + 1);
                    queue.push_back((pos, moves + 1, dir, i));
                    indices.insert(pos, counts[i]);
                    counts[i] += 1;
                }
            }
        }

        let largest_maze: usize = *counts.iter().max().unwrap();
        let min_bits = largest_maze.bit_width() as usize;
        assert!(min_bits * robots.len() <= 64);
        Self {
            map,
            robots: robots.to_vec(),
            shelters: shelters.to_vec(),
            distances,
            indices,
            min_bits,
        }
    }

    /// Get a hash for the robot state via bit-packing
    fn hash(&self, robots: &[Vector]) -> u64 {
        robots
            .iter()
            .map(|&robot| self.indices.get(robot).unwrap())
            .enumerate()
            .map(|(i, hash)| (hash << (i * self.min_bits)) as u64)
            .sum()
    }

    /// Get each robot's individual priority to be used in A*
    fn priority(&self, robots: &[Vector]) -> usize {
        robots
            .iter()
            .map(|&robot| *self.distances.get(robot).unwrap())
            .max()
            .unwrap()
    }

    /// Reuse the BFS that was already calculated in `new`.
    fn bfs(&self) -> usize {
        self.robots
            .iter()
            .map(|&robot| *self.distances.get(robot).unwrap())
            .sum()
    }

    /// Run A* to broadcast over all the robots at the same time.
    fn a_star(&self) -> usize {
        let mut heap: BinaryHeap<(Reverse<usize>, usize, Vec<Vector>)> =
            BinaryHeap::from([(Reverse(self.priority(&self.robots)), 0, self.robots.clone())]);
        let mut seen: HashSet<u64> = HashSet::new();

        while let Some((_, moves, robots)) = heap.pop() {
            if !seen.insert(self.hash(&robots)) {
                continue;
            } else if robots == self.shelters {
                return moves;
            }

            for dir in DIRS {
                let mut moved = false;
                let next: Vec<_> = robots
                    .iter()
                    .map(|&robot| {
                        if self.map.contains(robot + dir) {
                            moved = true;
                            robot + dir
                        } else {
                            robot
                        }
                    })
                    .collect();
                if !moved {
                    continue;
                }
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
        Some(self.regions.iter().map(|region| region.bfs()).product())
    }

    fn part_b(&self) -> Option<usize> {
        Some(self.regions.iter().map(|region| region.a_star()).product())
    }
}

utils::solution::test_solution!(aoc2026, day10);

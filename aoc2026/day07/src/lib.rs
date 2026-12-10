use std::collections::{HashMap, HashSet};

use utils::{gaussjordan::GaussJordan, prelude::*, vector::Vector};

type Key = Rc<str>;

pub struct Day {
    map: HashMap<Key, Location>,
    keys: Vec<Key>,
    rows: Vec<(Key, Location)>,
}

#[derive(Debug, Clone)]
enum Location {
    At(Vector),
    Offset(Key, Vector),
    Between(Key, Key),
}

impl Solution<String, String> for Day {
    fn meta() -> Meta<String, String> {
        utils::solution::meta!("10185,13797".to_string(), "10185,13797".to_string())
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let mut map: HashMap<Key, Location> = HashMap::new();
        let mut keys: HashSet<Key> = HashSet::new();
        let mut rows = Vec::new();
        for line in raw {
            let parts: Vec<_> = line.split_whitespace().collect();
            let location = match parts[2] {
                "at" => {
                    let position = str_to_vec(parts[3]);
                    keys.insert(parts[0].into());
                    Location::At(position)
                }
                "between" => {
                    keys.insert(parts[0].into());
                    keys.insert(parts[3].into());
                    keys.insert(parts[5].into());
                    Location::Between(parts[3].into(), parts[5].into())
                }
                offset => {
                    let offset = str_to_vec(offset);
                    keys.insert(parts[0].into());
                    keys.insert(parts[4].into());
                    Location::Offset(parts[4].into(), offset)
                }
            };
            map.insert(parts[0].into(), location.clone());
            rows.push((parts[0].into(), location));
        }

        let mut keys: Vec<_> = keys.into_iter().collect();
        keys.sort();
        Self { map, keys, rows }
    }

    fn part_a(&self) -> Option<String> {
        let mut known: HashMap<Key, Vector> = HashMap::new();
        let position = self.locate("SHOVEL".into(), &mut known).unwrap();
        Some(format!("{},{}", position.x, position.y))
    }

    fn part_b(&self) -> Option<String> {
        let target = if self.map.len() < 10 { "SHOVEL" } else { "X" };
        let column = self.keys.len();
        let indices: HashMap<_, _> = self
            .keys
            .iter()
            .enumerate()
            .map(|(i, key)| (key.clone(), i))
            .collect();

        let mut matrix_x = GaussJordan::new(self.rows.len(), column + 1);
        let mut matrix_y = GaussJordan::new(self.rows.len(), column + 1);
        for (row, (key, location)) in self.rows.iter().enumerate() {
            let key = *indices.get(key).unwrap();
            let row_x = &mut matrix_x.matrix[row];
            let row_y = &mut matrix_y.matrix[row];
            match location {
                Location::At(position) => {
                    row_x[key] = 1.0;
                    row_y[key] = 1.0;
                    row_x[column] = position.x as f64;
                    row_y[column] = position.y as f64;
                }
                Location::Offset(from, offset) => {
                    let from = *indices.get(from).unwrap();
                    row_x[key] = 1.0;
                    row_y[key] = 1.0;
                    row_x[from] = -1.0;
                    row_y[from] = -1.0;
                    row_x[column] = offset.x as f64;
                    row_y[column] = offset.y as f64;
                }
                Location::Between(a, b) => {
                    let a = *indices.get(a).unwrap();
                    let b = *indices.get(b).unwrap();
                    row_x[key] = 2.0;
                    row_y[key] = 2.0;
                    row_x[a] = -1.0;
                    row_y[a] = -1.0;
                    row_x[b] = -1.0;
                    row_y[b] = -1.0;
                }
            }
        }

        let index = *indices.get(target).unwrap();
        let pivot_x = matrix_x.solve_reduce();
        let pivot_y = matrix_y.solve_reduce();
        let x = matrix_x.solved_value(&pivot_x, index).unwrap();
        let y = matrix_y.solved_value(&pivot_y, index).unwrap();
        Some(format!("{},{}", x.round(), y.round()))
    }
}

impl Day {
    fn locate(&self, key: Key, known: &mut HashMap<Key, Vector>) -> Option<Vector> {
        if let Some(&position) = known.get(&key) {
            return Some(position);
        }

        let location = self.map.get(&key).unwrap();
        match location.clone() {
            Location::At(position) => {
                known.insert(key, position);
                Some(position)
            }
            Location::Offset(from, offset) => {
                let from = self.locate(from, known).unwrap();
                known.insert(key, from + offset);
                Some(from + offset)
            }
            Location::Between(a, b) => {
                let a = self.locate(a, known).unwrap();
                let b = self.locate(b, known).unwrap();
                known.insert(key, (a + b) / 2);
                Some((a + b) / 2)
            }
        }
    }
}

fn str_to_vec(s: &str) -> Vector {
    let (x, y) = s.split_once(',').unwrap();
    let x = x.parse().unwrap();
    let y = y.parse().unwrap();
    Vector::new(x, y)
}

utils::solution::test_solution!(aoc2026, day07);

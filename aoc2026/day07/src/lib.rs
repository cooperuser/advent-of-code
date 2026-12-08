use std::collections::{BTreeSet, HashMap, HashSet};

use utils::{gaussjordan::GaussJordan, prelude::*, vector::Vector};

type Key = Rc<str>;

pub struct Day {
    map: HashMap<Key, Location>,
    keys: HashSet<Key>,
    knowns: HashMap<Key, Vector>,
    offsets: HashMap<Key, HashMap<Key, Vector>>,
    betweens: HashMap<Key, HashSet<(Key, Key)>>,
    distances: HashMap<Key, HashSet<(Key, Key)>>,
    rows: Vec<(Key, Location)>,
}

#[derive(Debug, Clone)]
enum Location {
    At(Vector),
    Offset(Key, Vector),
    Between(Key, Key),
    // Distance(Key, Key),
}

impl Solution<String, String> for Day {
    fn meta() -> Meta<String, String> {
        utils::solution::meta!("10185,13797".to_string(), "10185,13797".to_string())
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let mut map: HashMap<Key, Location> = HashMap::new();
        let mut keys: HashSet<Key> = HashSet::new();
        let mut knowns: HashMap<Key, Vector> = HashMap::new();
        let mut offsets: HashMap<Key, HashMap<Key, Vector>> = HashMap::new();
        let mut betweens: HashMap<Key, HashSet<(Key, Key)>> = HashMap::new();
        let mut distances: HashMap<Key, HashSet<(Key, Key)>> = HashMap::new();
        let mut rows = Vec::new();
        for line in raw {
            let parts: Vec<_> = line.split_whitespace().collect();
            let location = match parts[2] {
                "at" => {
                    let position = str_to_vec(parts[3]);
                    keys.insert(parts[0].into());
                    knowns.insert(parts[0].into(), position);
                    Location::At(position)
                }
                "between" => {
                    keys.insert(parts[0].into());
                    keys.insert(parts[3].into());
                    keys.insert(parts[5].into());
                    betweens
                        .entry(parts[0].into())
                        .or_default()
                        .insert((parts[3].into(), parts[5].into()));
                    distances
                        .entry(parts[3].into())
                        .or_default()
                        .insert((parts[0].into(), parts[5].into()));
                    distances
                        .entry(parts[5].into())
                        .or_default()
                        .insert((parts[0].into(), parts[3].into()));
                    Location::Between(parts[3].into(), parts[5].into())
                }
                offset => {
                    let offset = str_to_vec(offset);
                    keys.insert(parts[0].into());
                    keys.insert(parts[4].into());
                    offsets
                        .entry(parts[0].into())
                        .or_default()
                        .insert(parts[4].into(), offset);
                    offsets
                        .entry(parts[4].into())
                        .or_default()
                        .insert(parts[0].into(), Vector::zero() - offset);
                    Location::Offset(parts[4].into(), offset)
                }
            };
            map.insert(parts[0].into(), location.clone());
            rows.push((parts[0].into(), location));
        }

        let mut collisions: HashMap<(Key, Vector), Vec<Key>> = HashMap::new();
        let mut equals: HashSet<BTreeSet<Key>> = HashSet::new();
        for offset in &offsets {
            for o in offset.1 {
                collisions
                    .entry((o.0.clone(), *o.1))
                    .or_default()
                    .push(offset.0.clone());
            }
        }
        for collision in collisions.iter().filter(|a| a.1.len() > 1).map(|a| a.1) {
            for (i, a) in collision.iter().enumerate() {
                for b in collision.iter().skip(i + 1) {
                    offsets
                        .entry(a.clone())
                        .or_default()
                        .insert(b.clone(), Vector::zero());
                    offsets
                        .entry(b.clone())
                        .or_default()
                        .insert(a.clone(), Vector::zero());
                    equals.insert(BTreeSet::from([a.clone(), b.clone()]));
                }
            }
        }
        let mut b_collisions: HashMap<BTreeSet<Key>, HashSet<Key>> = HashMap::new();
        for between in &betweens {
            for b in between.1 {
                b_collisions
                    .entry(BTreeSet::from([b.0.clone(), b.1.clone()]))
                    .or_default()
                    .insert(between.0.clone());
            }
        }
        for collision in b_collisions.iter().filter(|a| a.1.len() > 1).map(|a| a.1) {
            for (i, a) in collision.iter().enumerate() {
                for b in collision.iter().skip(i + 1) {
                    offsets
                        .entry(a.clone())
                        .or_default()
                        .insert(b.clone(), Vector::zero());
                    offsets
                        .entry(b.clone())
                        .or_default()
                        .insert(a.clone(), Vector::zero());
                    equals.insert(BTreeSet::from([a.clone(), b.clone()]));
                }
            }
        }

        for equal in equals {
            for (i, a) in equal.iter().enumerate() {
                for b in equal.iter().skip(i + 1) {
                    rows.push((a.clone(), Location::Offset(b.clone(), Vector::zero())));
                }
            }
        }

        Self {
            map,
            keys,
            knowns,
            offsets,
            betweens,
            distances,
            rows,
        }
    }

    fn part_a(&self) -> Option<String> {
        let mut known: HashMap<Key, Vector> = HashMap::new();
        let position = self.locate("SHOVEL".into(), &mut known).unwrap();
        Some(format!("{},{}", position.x, position.y))
    }

    fn part_b(&self) -> Option<String> {
        let target = if self.map.len() < 10 { "SHOVEL" } else { "X" };
        let mut keys: Vec<_> = self.keys.iter().cloned().collect();
        keys.sort();

        let indices: HashMap<_, _> = keys
            .iter()
            .enumerate()
            .map(|(i, key)| (key.clone(), i))
            .collect();

        let column = keys.len();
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

        matrix_x.solve_reduce();
        matrix_y.solve_reduce();
        // matrix_x.pretty_print();
        // matrix_y.pretty_print();
        let index = *indices.get(target).unwrap();
        let x = matrix_x
            .matrix
            .iter()
            .enumerate()
            .find(|(_, row)| {
                row.iter()
                    .enumerate()
                    .filter(|&(i, _)| i != index && i != column)
                    .all(|(_, &v)| v == 0.0)
            })
            .unwrap()
            .0;
        let y = matrix_y
            .matrix
            .iter()
            .enumerate()
            .find(|(_, row)| {
                row.iter()
                    .enumerate()
                    .filter(|&(i, _)| i != index && i != column)
                    .all(|(_, &v)| v == 0.0)
            })
            .unwrap()
            .0;
        let x_coeff = matrix_x.matrix[x][index];
        let y_coeff = matrix_x.matrix[y][index];
        let x = matrix_x.matrix[x][keys.len()];
        let y = matrix_y.matrix[y][keys.len()];
        Some(format!("{},{}", x / x_coeff, y / y_coeff))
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
            _ => unreachable!(),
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

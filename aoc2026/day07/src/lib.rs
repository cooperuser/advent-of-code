use std::collections::{BTreeMap, HashMap, HashSet};

use utils::{bucketable::Bucketable, prelude::*, vector::Vector};

type Key = Rc<str>;

pub struct Day {
    map: HashMap<Key, Location>,
    knowns: HashMap<Key, Vector>,
    offsets: HashMap<Key, HashMap<Key, Vector>>,
    betweens: HashMap<Key, HashSet<(Key, Key)>>,
    distances: HashMap<Key, HashSet<(Key, Key)>>,
}

#[derive(Debug, Clone)]
enum Location {
    At(Vector),
    Offset(Key, Vector),
    Between(Key, Key),
    Distance(Key, Key),
}

impl Solution<String, String> for Day {
    fn meta() -> Meta<String, String> {
        utils::solution::meta!("10185,13797".to_string(), "".to_string())
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let mut map: HashMap<Key, Location> = HashMap::new();
        let mut knowns: HashMap<Key, Vector> = HashMap::new();
        let mut offsets: HashMap<Key, HashMap<Key, Vector>> = HashMap::new();
        let mut betweens: HashMap<Key, HashSet<(Key, Key)>> = HashMap::new();
        let mut distances: HashMap<Key, HashSet<(Key, Key)>> = HashMap::new();
        for line in raw {
            let parts: Vec<_> = line.split_whitespace().collect();
            let location = match parts[2] {
                "at" => {
                    let position = str_to_vec(parts[3]);
                    knowns.insert(parts[0].into(), position);
                    Location::At(position)
                }
                "between" => {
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
            map.insert(parts[0].into(), location);
        }

        let mut collisions: HashMap<(Key, Vector), Vec<Key>> = HashMap::new();
        for offset in &offsets {
            for o in offset.1 {
                collisions
                    .entry((o.0.clone(), *o.1))
                    .or_default()
                    .push(offset.0.clone());
            }
        }
        // for between in &betweens {
        //     for b in between.1 {
        //         b
        //     }
        // }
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
                }
            }
        }

        Self {
            map,
            knowns,
            offsets,
            betweens,
            distances,
        }
    }

    fn part_a(&self) -> Option<String> {
        let mut known: HashMap<Key, Vector> = HashMap::new();
        let position = self.locate("SHOVEL".into(), &mut known).unwrap();
        Some(format!("{},{}", position.x, position.y))
    }

    fn part_b(&self) -> Option<String> {
        if self.map.len() < 10 {
            return Some("".to_string());
        }

        let mut known: HashMap<Key, Vector> = HashMap::new();

        println!("{:?}", self.knowns.get("X"));
        println!("{:?}", self.offsets.get("X"));
        println!("{:?}", self.betweens.get("X"));
        println!("{:?}", self.distances.get("X"));

        let position = self
            .deep_locate("X".into(), &mut known, &mut HashSet::new(), 0)
            .unwrap();
        Some(format!("{},{}", position.x, position.y))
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

    fn deep_locate(
        &self,
        key: Key,
        known: &mut HashMap<Key, Vector>,
        // checked: &mut HashSet<Key>,
        path: &mut HashSet<Key>,
        depth: usize,
    ) -> Option<Vector> {
        if let Some(&position) = known.get(&key) {
            return Some(position);
        } else if path.contains(&key) {
            return None;
        }
        path.insert(key.clone());
        let indent = "| ".repeat(depth);

        if let Some(&position) = self.knowns.get(&key) {
            println!("{indent}found {key}");
            known.insert(key, position);
            return Some(position);
        }
        let mut possibilities: Vec<Location> = Vec::new();
        if let Some(offsets) = self.offsets.get(&key) {
            for (from, offset) in offsets {
                possibilities.push(Location::Offset(from.clone(), *offset));
            }
        }
        if let Some(betweens) = self.betweens.get(&key) {
            for (a, b) in betweens {
                possibilities.push(Location::Between(a.clone(), b.clone()));
            }
        }
        if let Some(distances) = self.distances.get(&key) {
            for (a, b) in distances {
                possibilities.push(Location::Distance(a.clone(), b.clone()));
            }
        }

        println!("{indent}{:?}", key);
        println!("{:?}", path);
        for p in possibilities {
            match p {
                Location::Offset(from, offset) => {
                    println!("{indent}  offset {from:?} {offset:?}");
                    let Some(from) = self.deep_locate(from, known, &mut path.clone(), depth + 1)
                    else {
                        continue;
                    };
                    known.insert(key, from + offset);
                    // checked.clear();
                    return Some(from + offset);
                }
                Location::Between(a, b) => {
                    println!("{indent}  between {a:?} {b:?}");
                    let Some(a) = self.deep_locate(a, known, &mut path.clone(), depth + 1) else {
                        continue;
                    };
                    let Some(b) = self.deep_locate(b, known, &mut path.clone(), depth + 1) else {
                        continue;
                    };
                    known.insert(key, (a + b) / 2);
                    // checked.clear();
                    return Some((a + b) / 2);
                }
                Location::Distance(a, b) => {
                    println!("{indent}  distance {a:?} {b:?}");
                    let Some(a) = self.deep_locate(a, known, &mut path.clone(), depth + 1) else {
                        continue;
                    };
                    let Some(b) = self.deep_locate(b, known, &mut path.clone(), depth + 1) else {
                        continue;
                    };
                    known.insert(key, b + (b - a));
                    // checked.clear();
                    return Some(b + (b - a));
                }
                _ => unreachable!(),
            }
        }

        None
    }
}

fn str_to_vec(s: &str) -> Vector {
    let (x, y) = s.split_once(',').unwrap();
    let x = x.parse().unwrap();
    let y = y.parse().unwrap();
    Vector::new(x, y)
}

utils::solution::test_solution!(aoc2026, day07);

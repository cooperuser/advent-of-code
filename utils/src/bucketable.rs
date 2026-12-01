use std::{collections::HashMap, hash::Hash};

pub trait Bucketable: Iterator {
    fn bucket(self) -> HashMap<Self::Item, usize>
    where
        Self: Sized,
        Self::Item: Hash + Eq,
    {
        let mut map = HashMap::new();
        for line in self {
            *map.entry(line).or_default() += 1;
        }
        map
    }
}

impl<I: Iterator> Bucketable for I {}

use std::{collections::HashMap, hash::Hash, ops::AddAssign};

pub trait Bucketable<V>: Iterator {
    fn bucket(self) -> HashMap<Self::Item, V>
    where
        Self: Sized,
        Self::Item: Hash + Eq,
        V: Default + AddAssign + From<u8>,
    {
        let mut map = HashMap::new();
        for line in self {
            *map.entry(line).or_default() += V::from(1);
        }
        map
    }
}

impl<I: Iterator, V> Bucketable<V> for I {}

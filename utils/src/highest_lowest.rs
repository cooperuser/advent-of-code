use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

pub trait HighestLowest<K, V> {
    fn get_lowest_n(&self, n: usize) -> Vec<&K>;
    fn get_highest_n(&self, n: usize) -> Vec<&K>;
}

impl<K, V> HighestLowest<K, V> for HashMap<K, V>
where
    V: Ord,
{
    fn get_lowest_n(&self, n: usize) -> Vec<&K> {
        let mut heap: BinaryHeap<Pair<&K, &V>> = BinaryHeap::new();
        for (k, v) in self.iter() {
            heap.push(Pair { key: k, value: v });
            if heap.len() > n {
                heap.pop();
            }
        }
        heap.into_sorted_vec().iter().map(|pair| pair.key).collect()
    }

    fn get_highest_n(&self, n: usize) -> Vec<&K> {
        let mut heap: BinaryHeap<Reverse<Pair<&K, &V>>> = BinaryHeap::new();
        for (k, v) in self.iter() {
            heap.push(Reverse(Pair { key: k, value: v }));
            if heap.len() > n {
                heap.pop();
            }
        }
        heap.into_sorted_vec()
            .iter()
            .map(|pair| pair.0.key)
            .collect()
    }
}

/// Orders solely by `value`; `key` is carried along but never compared,
/// so `K` needs no trait bounds.
struct Pair<K, V> {
    key: K,
    value: V,
}

impl<K, V: Ord> PartialEq for Pair<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<K, V: Ord> Eq for Pair<K, V> {}

impl<K, V: Ord> PartialOrd for Pair<K, V> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<K, V: Ord> Ord for Pair<K, V> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.value.cmp(&other.value)
    }
}

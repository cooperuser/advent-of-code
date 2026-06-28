use super::{Vector3, Vector3Map, vectormap::Vector3MapIterator};

/// A `Set` that uses a 3d-array to track whether a `Vector3` is contained.
/// It is technically a wrapper around a `Vector3Map<()>` with some utilities.
#[derive(Clone)]
pub struct Vector3Set {
    map: Vector3Map<()>,
}

impl Vector3Set {
    /// Initialize a new empty `Vector3Set` with a given `size`.
    #[allow(dead_code)]
    pub fn new(size: Vector3) -> Self {
        Self {
            map: Vector3Map::new(size),
        }
    }

    /// Initialize a new full `Vector3Set` with a given `size`.
    #[allow(dead_code)]
    pub fn filled(size: Vector3) -> Self {
        Self {
            map: Vector3Map::filled_with_value(size, ()),
        }
    }

    /// Insert a single position into the `Vector3Set`.
    #[allow(dead_code)]
    pub fn insert(&mut self, pos: Vector3) -> Option<bool> {
        self.map.insert(pos, ())
    }

    /// Remove a single position from the `Vector3Set`.
    /// If the position is out of bounds, it returns `None`.
    /// Otherwise, it returns `Some` of whether the position was present.
    #[allow(dead_code)]
    pub fn remove(&mut self, pos: Vector3) -> Option<bool> {
        if !pos.contained_in(Vector3::zero(), self.map.size()) {
            return None;
        }
        Some(self.map.remove(pos).is_some())
    }

    /// Test whether a position is present in the `Vector3Set`.
    #[allow(dead_code)]
    pub fn contains(&self, pos: Vector3) -> bool {
        self.map.get(pos).is_some()
    }

    /// Get the dimensions of the `Vector3Set`.
    pub const fn size(&self) -> Vector3 {
        self.map.size()
    }

    /// Get the number of positions in the `Vector3Set`.
    #[allow(dead_code)]
    pub const fn len(&self) -> usize {
        self.map.len()
    }

    /// Test whether there are no positions in the `Vector3Set`.
    #[allow(dead_code)]
    pub const fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Test whether there are no vacancies in the `Vector3Set`.
    #[allow(dead_code)]
    pub const fn is_full(&self) -> bool {
        self.map.is_full()
    }

    /// Add all positions from a second `Vector3Set` to this one.
    #[allow(dead_code)]
    pub fn extend(&mut self, other: &Vector3Set) {
        for v in other {
            self.insert(v);
        }
    }
}

pub struct Vector3SetIterator<'a> {
    iter: Vector3MapIterator<'a, ()>,
}

impl<'a> Iterator for Vector3SetIterator<'a> {
    type Item = Vector3;

    fn next(&mut self) -> Option<Self::Item> {
        Some(self.iter.next()?.0)
    }
}

impl<'a> IntoIterator for &'a Vector3Set {
    type Item = Vector3;
    type IntoIter = Vector3SetIterator<'a>;

    fn into_iter(self) -> Self::IntoIter {
        Self::IntoIter {
            iter: self.map.into_iter(),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn one_by_one_empty() {
        let set = Vector3Set::new(Vector3::new(1, 1, 1));
        assert_eq!(set.into_iter().next(), None);
    }

    #[test]
    fn one_by_one_filled() {
        let mut set = Vector3Set::new(Vector3::new(1, 1, 1));
        set.insert(Vector3::new(0, 0, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(0, 0, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_empty() {
        let set = Vector3Set::new(Vector3::new(2, 2, 1));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_1() {
        let mut set = Vector3Set::new(Vector3::new(2, 2, 1));
        set.insert(Vector3::new(0, 0, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(0, 0, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_2() {
        let mut set = Vector3Set::new(Vector3::new(2, 2, 1));
        set.insert(Vector3::new(1, 0, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(1, 0, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_3() {
        let mut set = Vector3Set::new(Vector3::new(2, 2, 1));
        set.insert(Vector3::new(0, 1, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(0, 1, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_4() {
        let mut set = Vector3Set::new(Vector3::new(2, 2, 1));
        set.insert(Vector3::new(1, 1, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(1, 1, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_1() {
        let mut set = Vector3Set::new(Vector3::new(2, 2, 1));
        set.insert(Vector3::new(0, 0, 0));
        set.insert(Vector3::new(1, 0, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(0, 0, 0)));
        assert_eq!(iter.next(), Some(Vector3::new(1, 0, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_2() {
        let mut set = Vector3Set::new(Vector3::new(2, 2, 1));
        set.insert(Vector3::new(0, 0, 0));
        set.insert(Vector3::new(0, 1, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(0, 0, 0)));
        assert_eq!(iter.next(), Some(Vector3::new(0, 1, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_3() {
        let mut set = Vector3Set::new(Vector3::new(2, 2, 1));
        set.insert(Vector3::new(0, 0, 0));
        set.insert(Vector3::new(1, 1, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(0, 0, 0)));
        assert_eq!(iter.next(), Some(Vector3::new(1, 1, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_4() {
        let mut set = Vector3Set::new(Vector3::new(2, 2, 1));
        set.insert(Vector3::new(1, 0, 0));
        set.insert(Vector3::new(0, 1, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(1, 0, 0)));
        assert_eq!(iter.next(), Some(Vector3::new(0, 1, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_5() {
        let mut set = Vector3Set::new(Vector3::new(2, 2, 1));
        set.insert(Vector3::new(1, 0, 0));
        set.insert(Vector3::new(1, 1, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(1, 0, 0)));
        assert_eq!(iter.next(), Some(Vector3::new(1, 1, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_6() {
        let mut set = Vector3Set::new(Vector3::new(2, 2, 1));
        set.insert(Vector3::new(0, 1, 0));
        set.insert(Vector3::new(1, 1, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(0, 1, 0)));
        assert_eq!(iter.next(), Some(Vector3::new(1, 1, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_filled() {
        let mut set = Vector3Set::new(Vector3::new(2, 2, 1));
        set.insert(Vector3::new(0, 0, 0));
        set.insert(Vector3::new(0, 1, 0));
        set.insert(Vector3::new(1, 0, 0));
        set.insert(Vector3::new(1, 1, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector3::new(0, 0, 0)));
        assert_eq!(iter.next(), Some(Vector3::new(1, 0, 0)));
        assert_eq!(iter.next(), Some(Vector3::new(0, 1, 0)));
        assert_eq!(iter.next(), Some(Vector3::new(1, 1, 0)));
        assert_eq!(iter.next(), None);
    }
}

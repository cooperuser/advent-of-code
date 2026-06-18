use crate::vector::Vector;
use crate::vector_new::vectormap::{VectorMap, VectorMapIterator};

/// A `Set` that uses a 2d-array to track whether a `Vector` is contained.
/// It is technically a wrapper around a `VectorMap<()>` with some utilities.
#[derive(Clone)]
pub struct VectorSet {
    map: VectorMap<()>,
}

impl VectorSet {
    /// Initialize a new empty `VectorSet` with a given `size`.
    #[allow(dead_code)]
    pub fn new(size: Vector) -> Self {
        Self {
            map: VectorMap::new(size),
        }
    }

    /// Initialize a new full `VectorSet` with a given `size`.
    #[allow(dead_code)]
    pub fn filled(size: Vector) -> Self {
        Self {
            map: VectorMap::filled_with_value(size, ()),
        }
    }

    /// Quickly create a new `VectorSet` using a character `ch`.
    #[allow(dead_code)]
    pub fn from_grid(grid: &[std::rc::Rc<str>], ch: char) -> VectorSet {
        let size = Vector::new_usize(grid[0].len(), grid.len());
        let mut set = VectorSet::new(size);

        for (y, line) in grid.iter().enumerate() {
            for (x, c) in line.chars().enumerate() {
                if c == ch {
                    set.insert(Vector::new_usize(x, y));
                }
            }
        }

        set
    }

    /// Insert a single position into the `VectorSet`.
    #[allow(dead_code)]
    pub fn insert(&mut self, pos: Vector) -> Option<bool> {
        self.map.insert(pos, ())
    }

    /// Remove a single position from the `VectorSet`.
    /// If the position is out of bounds, it returns `None`.
    /// Otherwise, it returns `Some` of whether the position was present.
    #[allow(dead_code)]
    pub fn remove(&mut self, pos: Vector) -> Option<bool> {
        if !pos.contained_in(Vector::zero(), self.map.size()) {
            return None;
        }
        Some(self.map.remove(pos).is_some())
    }

    /// Test whether a position is present in the `VectorSet`.
    #[allow(dead_code)]
    pub fn contains(&self, pos: Vector) -> bool {
        self.map.get(pos).is_some()
    }

    /// Get the dimensions of the `VectorSet`.
    pub const fn size(&self) -> Vector {
        self.map.size()
    }

    /// Get the number of positions in the `VectorSet`.
    #[allow(dead_code)]
    pub const fn len(&self) -> usize {
        self.map.len()
    }

    /// Test whether there are no positions in the `VectorSet`.
    #[allow(dead_code)]
    pub const fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Test whether there are no vacancies in the `VectorSet`.
    #[allow(dead_code)]
    pub const fn is_full(&self) -> bool {
        self.map.is_full()
    }

    /// Add all positions from a second `VectorSet` to this one.
    #[allow(dead_code)]
    pub fn extend(&mut self, other: &VectorSet) {
        for v in other {
            self.insert(v);
        }
    }
}

impl std::fmt::Display for VectorSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let size = self.map.size();
        for y in 0..size.y {
            for x in 0..size.x {
                write!(
                    f,
                    "{}",
                    match self.contains(Vector::new(x, y)) {
                        true => '#',
                        false => '.',
                    }
                )?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

pub struct VectorSetIterator<'a> {
    iter: VectorMapIterator<'a, ()>,
}

impl<'a> Iterator for VectorSetIterator<'a> {
    type Item = Vector;

    fn next(&mut self) -> Option<Self::Item> {
        Some(self.iter.next()?.0)
    }
}

impl<'a> IntoIterator for &'a VectorSet {
    type Item = Vector;
    type IntoIter = VectorSetIterator<'a>;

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
        let set = VectorSet::new(Vector::new(1, 1));
        assert_eq!(set.into_iter().next(), None);
    }

    #[test]
    fn one_by_one_filled() {
        let mut set = VectorSet::new(Vector::new(1, 1));
        set.insert(Vector::new(0, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(0, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_empty() {
        let set = VectorSet::new(Vector::new(2, 2));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_1() {
        let mut set = VectorSet::new(Vector::new(2, 2));
        set.insert(Vector::new(0, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(0, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_2() {
        let mut set = VectorSet::new(Vector::new(2, 2));
        set.insert(Vector::new(1, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(1, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_3() {
        let mut set = VectorSet::new(Vector::new(2, 2));
        set.insert(Vector::new(0, 1));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(0, 1)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_4() {
        let mut set = VectorSet::new(Vector::new(2, 2));
        set.insert(Vector::new(1, 1));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(1, 1)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_1() {
        let mut set = VectorSet::new(Vector::new(2, 2));
        set.insert(Vector::new(0, 0));
        set.insert(Vector::new(1, 0));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(0, 0)));
        assert_eq!(iter.next(), Some(Vector::new(1, 0)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_2() {
        let mut set = VectorSet::new(Vector::new(2, 2));
        set.insert(Vector::new(0, 0));
        set.insert(Vector::new(0, 1));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(0, 0)));
        assert_eq!(iter.next(), Some(Vector::new(0, 1)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_3() {
        let mut set = VectorSet::new(Vector::new(2, 2));
        set.insert(Vector::new(0, 0));
        set.insert(Vector::new(1, 1));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(0, 0)));
        assert_eq!(iter.next(), Some(Vector::new(1, 1)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_4() {
        let mut set = VectorSet::new(Vector::new(2, 2));
        set.insert(Vector::new(1, 0));
        set.insert(Vector::new(0, 1));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(1, 0)));
        assert_eq!(iter.next(), Some(Vector::new(0, 1)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_5() {
        let mut set = VectorSet::new(Vector::new(2, 2));
        set.insert(Vector::new(1, 0));
        set.insert(Vector::new(1, 1));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(1, 0)));
        assert_eq!(iter.next(), Some(Vector::new(1, 1)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_6() {
        let mut set = VectorSet::new(Vector::new(2, 2));
        set.insert(Vector::new(0, 1));
        set.insert(Vector::new(1, 1));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(0, 1)));
        assert_eq!(iter.next(), Some(Vector::new(1, 1)));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_filled() {
        let mut set = VectorSet::new(Vector::new(2, 2));
        set.insert(Vector::new(0, 0));
        set.insert(Vector::new(0, 1));
        set.insert(Vector::new(1, 0));
        set.insert(Vector::new(1, 1));
        let mut iter = set.into_iter();
        assert_eq!(iter.next(), Some(Vector::new(0, 0)));
        assert_eq!(iter.next(), Some(Vector::new(1, 0)));
        assert_eq!(iter.next(), Some(Vector::new(0, 1)));
        assert_eq!(iter.next(), Some(Vector::new(1, 1)));
        assert_eq!(iter.next(), None);
    }
}

use crate::vector::Vector;

/// A `Map` that uses a 2d-array to track whether a `(Vector, T)` key-value pair is contained.
#[derive(Clone)]
pub struct VectorMap<T> {
    grid: Vec<Vec<Option<T>>>,
    size: Vector,
    count: usize,
}

impl<T> VectorMap<T> {
    /// Initialize a new empty `VectorMap` with a given `size`.
    #[allow(dead_code)]
    pub fn new(size: Vector) -> Self {
        let mut grid = Vec::new();
        for _ in 0..size.y {
            let mut row = Vec::new();
            for _ in 0..size.x {
                row.push(None);
            }
            grid.push(row);
        }
        Self {
            grid,
            size,
            count: 0,
        }
    }

    /// Initialize a new `VectorMap` with a given `size`.
    /// Specify the generating function `func` to control what goes into each position.
    #[allow(dead_code)]
    pub fn filled_with(size: Vector, func: fn(Vector) -> Option<T>) -> Self {
        let mut grid = Vec::new();
        let mut count = 0;
        for y in 0..size.y {
            let mut row = Vec::new();
            for x in 0..size.x {
                let value = func(Vector::new(x, y));
                if value.is_some() {
                    count += 1;
                }
                row.push(value);
            }
            grid.push(row);
        }
        Self { grid, size, count }
    }

    /// Insert a single key-value pair into the `VectorMap`.
    #[allow(dead_code)]
    pub fn insert(&mut self, pos: Vector, value: T) -> Option<bool> {
        if !pos.contained_in(Vector::zero(), self.size) {
            return None;
        }
        let empty = self.grid[pos.y as usize][pos.x as usize].is_none();
        self.grid[pos.y as usize][pos.x as usize] = Some(value);
        if empty {
            self.count += 1;
        }
        Some(empty)
    }

    /// Get the value at a given position in the `VectorMap`.
    #[allow(dead_code)]
    pub fn get(&self, pos: Vector) -> Option<&T> {
        if !pos.contained_in(Vector::zero(), self.size) {
            return None;
        }
        self.grid[pos.y as usize][pos.x as usize].as_ref()
    }

    /// Get the mutable value at a given position in the `VectorMap`.
    #[allow(dead_code)]
    pub fn get_mut(&mut self, pos: Vector) -> Option<&mut T> {
        if !pos.contained_in(Vector::zero(), self.size) {
            return None;
        }
        self.grid[pos.y as usize][pos.x as usize].as_mut()
    }

    /// Test whether a position is present in the `VectorMap`.
    #[allow(dead_code)]
    pub fn contains(&self, pos: Vector) -> bool {
        if !pos.contained_in(Vector::zero(), self.size) {
            return false;
        }

        self.grid[pos.y as usize][pos.x as usize].is_some()
    }

    /// Get the dimensions of the `VectorMap`.
    #[allow(dead_code)]
    pub const fn size(&self) -> Vector {
        self.size
    }

    /// Get the number of entries in the `VectorMap`.
    #[allow(dead_code)]
    pub const fn len(&self) -> usize {
        self.count
    }

    /// Test whether there are no entries in the `VectorMap`.
    #[allow(dead_code)]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Test whether there are no vacancies in the `VectorMap`.
    #[allow(dead_code)]
    pub const fn is_full(&self) -> bool {
        self.len() == self.size.area() as usize
    }
}

impl<T> VectorMap<T>
where
    T: Clone,
{
    /// Initialize a new full `VectorMap` with a given `size` and `T` instance.
    #[allow(dead_code)]
    pub fn filled_with_value(size: Vector, value: T) -> Self {
        let mut grid = Vec::new();
        for _ in 0..size.y {
            let mut row = Vec::new();
            for _ in 0..size.x {
                row.push(Some(value.clone()));
            }
            grid.push(row);
        }
        Self {
            grid,
            size,
            count: size.x as usize * size.y as usize,
        }
    }

    /// Remove a single key-value pair from the `VectorMap`.
    /// If out of bounds or the key is not present, it returns `None`.
    /// Otherwise, it returns `Some` of the value before it was removed.
    #[allow(dead_code)]
    pub fn remove(&mut self, pos: Vector) -> Option<T> {
        if !pos.contained_in(Vector::zero(), self.size) {
            return None;
        }

        let value = self.grid[pos.y as usize][pos.x as usize].clone();
        if value.is_some() {
            self.count -= 1;
        }
        self.grid[pos.y as usize][pos.x as usize] = None;
        value
    }
}

pub struct VectorMapIterator<'a, T> {
    map: &'a VectorMap<T>,
    index: i64,
    found: usize,
}

impl<'a, T> Iterator for VectorMapIterator<'a, T> {
    type Item = (Vector, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.found >= self.map.len() || self.index > self.map.size.area() {
                return None;
            }
            let pos = Vector::new(self.index % self.map.size.x, self.index / self.map.size.x);
            self.index += 1;
            if let Some(value) = self.map.get(pos) {
                self.found += 1;
                return Some((pos, value));
            }
        }
    }
}

impl<'a, T> IntoIterator for &'a VectorMap<T> {
    type Item = (Vector, &'a T);
    type IntoIter = VectorMapIterator<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        Self::IntoIter {
            map: self,
            index: 0,
            found: 0,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn one_by_one_empty() {
        let map: VectorMap<()> = VectorMap::new(Vector::new(1, 1));
        assert_eq!(map.into_iter().next(), None);
    }

    #[test]
    fn one_by_one_filled() {
        let mut map: VectorMap<()> = VectorMap::new(Vector::new(1, 1));
        map.insert(Vector::new(0, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(0, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_empty() {
        let map: VectorMap<()> = VectorMap::new(Vector::new(2, 2));
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_1() {
        let mut map: VectorMap<()> = VectorMap::new(Vector::new(2, 2));
        map.insert(Vector::new(0, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(0, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_2() {
        let mut map = VectorMap::new(Vector::new(2, 2));
        map.insert(Vector::new(1, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(1, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_3() {
        let mut map = VectorMap::new(Vector::new(2, 2));
        map.insert(Vector::new(0, 1), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(0, 1), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_4() {
        let mut map = VectorMap::new(Vector::new(2, 2));
        map.insert(Vector::new(1, 1), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(1, 1), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_1() {
        let mut map = VectorMap::new(Vector::new(2, 2));
        map.insert(Vector::new(0, 0), ());
        map.insert(Vector::new(1, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(0, 0), &())));
        assert_eq!(iter.next(), Some((Vector::new(1, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_2() {
        let mut map = VectorMap::new(Vector::new(2, 2));
        map.insert(Vector::new(0, 0), ());
        map.insert(Vector::new(0, 1), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(0, 0), &())));
        assert_eq!(iter.next(), Some((Vector::new(0, 1), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_3() {
        let mut map = VectorMap::new(Vector::new(2, 2));
        map.insert(Vector::new(0, 0), ());
        map.insert(Vector::new(1, 1), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(0, 0), &())));
        assert_eq!(iter.next(), Some((Vector::new(1, 1), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_4() {
        let mut map = VectorMap::new(Vector::new(2, 2));
        map.insert(Vector::new(1, 0), ());
        map.insert(Vector::new(0, 1), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(1, 0), &())));
        assert_eq!(iter.next(), Some((Vector::new(0, 1), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_5() {
        let mut map = VectorMap::new(Vector::new(2, 2));
        map.insert(Vector::new(1, 0), ());
        map.insert(Vector::new(1, 1), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(1, 0), &())));
        assert_eq!(iter.next(), Some((Vector::new(1, 1), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_6() {
        let mut map = VectorMap::new(Vector::new(2, 2));
        map.insert(Vector::new(0, 1), ());
        map.insert(Vector::new(1, 1), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(0, 1), &())));
        assert_eq!(iter.next(), Some((Vector::new(1, 1), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_filled() {
        let mut map = VectorMap::new(Vector::new(2, 2));
        map.insert(Vector::new(0, 0), ());
        map.insert(Vector::new(0, 1), ());
        map.insert(Vector::new(1, 0), ());
        map.insert(Vector::new(1, 1), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector::new(0, 0), &())));
        assert_eq!(iter.next(), Some((Vector::new(1, 0), &())));
        assert_eq!(iter.next(), Some((Vector::new(0, 1), &())));
        assert_eq!(iter.next(), Some((Vector::new(1, 1), &())));
        assert_eq!(iter.next(), None);
    }
}

use super::Vector3;

/// A `Map` that uses a 3d-array to track whether a `(Vector3, T)` key-value pair is contained.
#[derive(Clone)]
pub struct Vector3Map<T> {
    grid: Vec<Vec<Vec<Option<T>>>>,
    size: Vector3,
    count: usize,
}

impl<T> Vector3Map<T> {
    /// Initialize a new empty `Vector3Map` with a given `size`.
    #[allow(dead_code)]
    pub fn new(size: Vector3) -> Self {
        let mut grid = Vec::new();
        for _ in 0..size.z {
            let mut layer = Vec::new();
            for _ in 0..size.y {
                let mut row = Vec::new();
                for _ in 0..size.x {
                    row.push(None);
                }
                layer.push(row);
            }
            grid.push(layer);
        }
        Self {
            grid,
            size,
            count: 0,
        }
    }

    /// Initialize a new `Vector3Map` with a given `size`.
    /// Specify the generating function `func` to control what goes into each position.
    #[allow(dead_code)]
    pub fn filled_with(size: Vector3, func: fn(Vector3) -> Option<T>) -> Self {
        let mut grid = Vec::new();
        let mut count = 0;
        for z in 0..size.z {
            let mut layer = Vec::new();
            for y in 0..size.y {
                let mut row = Vec::new();
                for x in 0..size.x {
                    let value = func(Vector3::new(x, y, z));
                    if value.is_some() {
                        count += 1;
                    }
                    row.push(value);
                }
                layer.push(row);
            }
            grid.push(layer);
        }
        Self { grid, size, count }
    }

    /// Insert a single key-value pair into the `Vector3Map`.
    #[allow(dead_code)]
    pub fn insert(&mut self, pos: Vector3, value: T) -> Option<bool> {
        if !pos.contained_in(Vector3::zero(), self.size) {
            return None;
        }
        let empty = self.grid[pos.z as usize][pos.y as usize][pos.x as usize].is_none();
        self.grid[pos.z as usize][pos.y as usize][pos.x as usize] = Some(value);
        if empty {
            self.count += 1;
        }
        Some(empty)
    }

    /// Remove a single key-value pair from the `Vector3Map`.
    /// If out of bounds or the key is not present, it returns `None`.
    /// Otherwise, it returns `Some` of the value before it was removed.
    #[allow(dead_code)]
    pub fn remove(&mut self, pos: Vector3) -> Option<T> {
        if !pos.contained_in(Vector3::zero(), self.size) {
            return None;
        }

        let value = self.grid[pos.z as usize][pos.y as usize][pos.x as usize].take();
        if value.is_some() {
            self.count -= 1;
        }
        value
    }

    /// Get the value at a given position in the `Vector3Map`.
    #[allow(dead_code)]
    pub fn get(&self, pos: Vector3) -> Option<&T> {
        if !pos.contained_in(Vector3::zero(), self.size) {
            return None;
        }
        self.grid[pos.z as usize][pos.y as usize][pos.x as usize].as_ref()
    }

    /// Get the mutable value at a given position in the `Vector3Map`.
    #[allow(dead_code)]
    pub fn get_mut(&mut self, pos: Vector3) -> Option<&mut T> {
        if !pos.contained_in(Vector3::zero(), self.size) {
            return None;
        }
        self.grid[pos.z as usize][pos.y as usize][pos.x as usize].as_mut()
    }

    /// Test whether a position is present in the `Vector3Map`.
    #[allow(dead_code)]
    pub fn contains(&self, pos: Vector3) -> bool {
        if !pos.contained_in(Vector3::zero(), self.size) {
            return false;
        }

        self.grid[pos.z as usize][pos.y as usize][pos.x as usize].is_some()
    }

    /// Get the dimensions of the `Vector3Map`.
    #[allow(dead_code)]
    pub const fn size(&self) -> Vector3 {
        self.size
    }

    /// Get the number of entries in the `Vector3Map`.
    #[allow(dead_code)]
    pub const fn len(&self) -> usize {
        self.count
    }

    /// Test whether there are no entries in the `Vector3Map`.
    #[allow(dead_code)]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Test whether there are no vacancies in the `Vector3Map`.
    #[allow(dead_code)]
    pub const fn is_full(&self) -> bool {
        self.len() == self.size.volume() as usize
    }
}

impl<T> Vector3Map<T>
where
    T: Clone,
{
    /// Initialize a new full `Vector3Map` with a given `size` and `T` instance.
    #[allow(dead_code)]
    pub fn filled_with_value(size: Vector3, value: T) -> Self {
        let mut grid = Vec::new();
        for _ in 0..size.z {
            let mut layer = Vec::new();
            for _ in 0..size.y {
                let mut row = Vec::new();
                for _ in 0..size.x {
                    row.push(Some(value.clone()));
                }
                layer.push(row);
            }
            grid.push(layer);
        }
        Self {
            grid,
            size,
            count: size.x as usize * size.y as usize * size.z as usize,
        }
    }
}

pub struct Vector3MapIterator<'a, T> {
    map: &'a Vector3Map<T>,
    index: i64,
    found: usize,
}

impl<'a, T> Iterator for Vector3MapIterator<'a, T> {
    type Item = (Vector3, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.found >= self.map.len() || self.index > self.map.size.volume() {
                return None;
            }
            let xy = self.map.size.x * self.map.size.y;
            let index = self.index % xy;
            let pos = Vector3::new(
                index % self.map.size.x,
                index / self.map.size.x,
                self.index / xy,
            );
            self.index += 1;
            if let Some(value) = self.map.get(pos) {
                self.found += 1;
                return Some((pos, value));
            }
        }
    }
}

impl<'a, T> IntoIterator for &'a Vector3Map<T> {
    type Item = (Vector3, &'a T);
    type IntoIter = Vector3MapIterator<'a, T>;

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
        let map: Vector3Map<()> = Vector3Map::new(Vector3::new(1, 1, 1));
        assert_eq!(map.into_iter().next(), None);
    }

    #[test]
    fn one_by_one_filled() {
        let mut map: Vector3Map<()> = Vector3Map::new(Vector3::new(1, 1, 1));
        map.insert(Vector3::new(0, 0, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(0, 0, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_empty() {
        let map: Vector3Map<()> = Vector3Map::new(Vector3::new(2, 2, 1));
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_1() {
        let mut map: Vector3Map<()> = Vector3Map::new(Vector3::new(2, 2, 1));
        map.insert(Vector3::new(0, 0, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(0, 0, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_2() {
        let mut map = Vector3Map::new(Vector3::new(2, 2, 1));
        map.insert(Vector3::new(1, 0, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(1, 0, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_3() {
        let mut map = Vector3Map::new(Vector3::new(2, 2, 1));
        map.insert(Vector3::new(0, 1, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(0, 1, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_one_4() {
        let mut map = Vector3Map::new(Vector3::new(2, 2, 1));
        map.insert(Vector3::new(1, 1, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(1, 1, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_1() {
        let mut map = Vector3Map::new(Vector3::new(2, 2, 1));
        map.insert(Vector3::new(0, 0, 0), ());
        map.insert(Vector3::new(1, 0, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(0, 0, 0), &())));
        assert_eq!(iter.next(), Some((Vector3::new(1, 0, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_2() {
        let mut map = Vector3Map::new(Vector3::new(2, 2, 1));
        map.insert(Vector3::new(0, 0, 0), ());
        map.insert(Vector3::new(0, 1, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(0, 0, 0), &())));
        assert_eq!(iter.next(), Some((Vector3::new(0, 1, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_3() {
        let mut map = Vector3Map::new(Vector3::new(2, 2, 1));
        map.insert(Vector3::new(0, 0, 0), ());
        map.insert(Vector3::new(1, 1, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(0, 0, 0), &())));
        assert_eq!(iter.next(), Some((Vector3::new(1, 1, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_4() {
        let mut map = Vector3Map::new(Vector3::new(2, 2, 1));
        map.insert(Vector3::new(1, 0, 0), ());
        map.insert(Vector3::new(0, 1, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(1, 0, 0), &())));
        assert_eq!(iter.next(), Some((Vector3::new(0, 1, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_5() {
        let mut map = Vector3Map::new(Vector3::new(2, 2, 1));
        map.insert(Vector3::new(1, 0, 0), ());
        map.insert(Vector3::new(1, 1, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(1, 0, 0), &())));
        assert_eq!(iter.next(), Some((Vector3::new(1, 1, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_with_two_6() {
        let mut map = Vector3Map::new(Vector3::new(2, 2, 1));
        map.insert(Vector3::new(0, 1, 0), ());
        map.insert(Vector3::new(1, 1, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(0, 1, 0), &())));
        assert_eq!(iter.next(), Some((Vector3::new(1, 1, 0), &())));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn two_by_two_filled() {
        let mut map = Vector3Map::new(Vector3::new(2, 2, 1));
        map.insert(Vector3::new(0, 0, 0), ());
        map.insert(Vector3::new(0, 1, 0), ());
        map.insert(Vector3::new(1, 0, 0), ());
        map.insert(Vector3::new(1, 1, 0), ());
        let mut iter = map.into_iter();
        assert_eq!(iter.next(), Some((Vector3::new(0, 0, 0), &())));
        assert_eq!(iter.next(), Some((Vector3::new(1, 0, 0), &())));
        assert_eq!(iter.next(), Some((Vector3::new(0, 1, 0), &())));
        assert_eq!(iter.next(), Some((Vector3::new(1, 1, 0), &())));
        assert_eq!(iter.next(), None);
    }
}

use utils::{
    countable::Countable,
    direction::{DIRS, Direction},
    disjointset::{self, DisjointSet},
    prelude::*,
    vector::{Vector, VectorMap, VectorSet},
};

pub struct Day {
    board: VectorMap<Tile>,
    size: Vector,
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum Tile {
    Obstruction,
    Horizontal,
    Vertical,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone)]
struct Connections {
    north: bool,
    south: bool,
    east: bool,
    west: bool,
}

impl Connections {
    fn count(&self) -> usize {
        self.north as usize + self.south as usize + self.east as usize + self.west as usize
    }
}

impl Tile {
    fn print_time(&self, pos: Vector) -> usize {
        let base = match self {
            Tile::Obstruction => 0,
            Tile::Horizontal => 3,
            Tile::Vertical => 2,
            Tile::TopLeft => 5,
            Tile::TopRight => 7,
            Tile::BottomLeft => 11,
            Tile::BottomRight => 13,
        };
        base * (1 + pos.y as usize + pos.x as usize * 1000)
    }

    fn get(&self, dir: Direction) -> bool {
        match dir {
            Direction::North => self.north(),
            Direction::South => self.south(),
            Direction::East => self.east(),
            Direction::West => self.west(),
        }
    }

    fn north(&self) -> bool {
        matches!(self, Tile::Vertical | Tile::BottomLeft | Tile::BottomRight)
    }

    fn south(&self) -> bool {
        matches!(self, Tile::Vertical | Tile::TopLeft | Tile::TopRight)
    }

    fn east(&self) -> bool {
        matches!(self, Tile::Horizontal | Tile::TopLeft | Tile::BottomLeft)
    }

    fn west(&self) -> bool {
        matches!(self, Tile::Horizontal | Tile::TopRight | Tile::BottomRight)
    }
}

impl Solution<usize, usize> for Day {
    fn meta() -> Meta<usize, usize> {
        utils::solution::meta!(1853455, 2663193)
    }

    fn new(raw: Vec<Rc<str>>) -> Self {
        let size = Vector::new_usize(raw[0].len(), raw.len());
        let mut board: VectorMap<Tile> = VectorMap::new(size);
        for (y, line) in raw.iter().enumerate() {
            for (x, c) in line.chars().enumerate() {
                let pos = Vector::new_usize(x, y);
                match c {
                    '#' => board.insert(pos, Tile::Obstruction),
                    '-' => board.insert(pos, Tile::Horizontal),
                    '|' => board.insert(pos, Tile::Vertical),
                    'F' => board.insert(pos, Tile::TopLeft),
                    '7' => board.insert(pos, Tile::TopRight),
                    'L' => board.insert(pos, Tile::BottomLeft),
                    'J' => board.insert(pos, Tile::BottomRight),
                    _ => continue,
                };
            }
        }
        Self { board, size }
    }

    fn part_a(&self) -> Option<usize> {
        let mut board = self.board.clone();
        self.fill_corners(&mut board);
        self.fill_simple(&mut board);
        Some(self.get_print_time(&board))
    }

    fn part_b(&self) -> Option<usize> {
        let filled = self.size.area() as usize;
        let mut board = self.board.clone();
        self.fill_corners(&mut board);
        self.fill_simple(&mut board);
        let (mut set, indices) = self.build_disjoint_set(&board);
        print!("{:?}", set.sizes());

        // while board.len() != filled {
        //     self.fill_complex(&mut board, &mut set);
        //     self.fill_simple(&mut board);
        // }
        Some(self.get_print_time(&board))
    }
}

impl Day {
    fn contains(&self, pos: Vector) -> bool {
        pos.contained_in(Vector::zero(), self.size)
    }

    fn still_open(&self, board: &VectorMap<Tile>, pos: Vector) -> bool {
        if board.get(pos).is_some() {
            return false;
        }

        DIRS.iter()
            .filter(|&&dir| {
                let side = pos + dir;
                board.get(side).is_none_or(|c| c.get(-dir))
            })
            .has_at_least(2)
    }

    fn fill_corners(&self, board: &mut VectorMap<Tile>) {
        for (trace, pos) in [
            (Tile::TopLeft, Vector::new(0, 0)),
            (Tile::BottomLeft, Vector::new(0, self.size.y - 1)),
            (Tile::TopRight, Vector::new(self.size.x - 1, 0)),
            (Tile::BottomRight, self.size - Vector::new(1, 1)),
        ] {
            if board.get(pos).is_none() {
                board.insert(pos, trace);
            }
        }
    }

    fn fill_simple(&self, board: &mut VectorMap<Tile>) {
        let debug = false;

        // Find starting solvable traces
        let mut unconnected = Vec::new();
        for pos in self.size.iter() {
            if self.still_open(board, pos) {
                unconnected.push(pos);
            }
        }

        let mut changes: Vec<Vector> = Vec::new();
        while !unconnected.is_empty() {
            if debug {
                debug_print_vec(&unconnected, self.size);
            }
            while let Some(pos) = unconnected.pop() {
                if board.get(pos).is_some() {
                    continue;
                }

                let north = pos + Direction::North;
                let south = pos + Direction::South;
                let east = pos + Direction::East;
                let west = pos + Direction::West;
                let connections = Connections {
                    north: board.get(north).is_some_and(|c| c.south()),
                    south: board.get(south).is_some_and(|c| c.north()),
                    east: board.get(east).is_some_and(|c| c.west()),
                    west: board.get(west).is_some_and(|c| c.east()),
                };
                let open = Connections {
                    north: self.contains(north) && board.get(north).is_none(),
                    south: self.contains(south) && board.get(south).is_none(),
                    east: self.contains(east) && board.get(east).is_none(),
                    west: self.contains(west) && board.get(west).is_none(),
                };

                if connections.count() == 2 {
                    let trace = match (
                        connections.north,
                        connections.south,
                        connections.east,
                        connections.west,
                    ) {
                        (true, true, false, false) => Tile::Vertical,
                        (false, false, true, true) => Tile::Horizontal,
                        (true, false, true, false) => Tile::BottomLeft,
                        (true, false, false, true) => Tile::BottomRight,
                        (false, true, true, false) => Tile::TopLeft,
                        (false, true, false, true) => Tile::TopRight,
                        _ => unreachable!(),
                    };
                    board.insert(pos, trace);
                    changes.push(pos);
                } else if connections.count() == 1 && open.count() == 1 {
                    let trace = if connections.north {
                        match (open.south, open.east, open.west) {
                            (true, false, false) => Tile::Vertical,
                            (false, true, false) => Tile::BottomLeft,
                            (false, false, true) => Tile::BottomRight,
                            _ => unreachable!(),
                        }
                    } else if connections.south {
                        match (open.north, open.east, open.west) {
                            (true, false, false) => Tile::Vertical,
                            (false, true, false) => Tile::TopLeft,
                            (false, false, true) => Tile::TopRight,
                            _ => unreachable!(),
                        }
                    } else if connections.east {
                        match (open.north, open.south, open.west) {
                            (true, false, false) => Tile::BottomLeft,
                            (false, true, false) => Tile::TopLeft,
                            (false, false, true) => Tile::Horizontal,
                            _ => unreachable!(),
                        }
                    } else {
                        match (open.north, open.south, open.east) {
                            (true, false, false) => Tile::BottomRight,
                            (false, true, false) => Tile::TopRight,
                            (false, false, true) => Tile::Horizontal,
                            _ => unreachable!(),
                        }
                    };
                    board.insert(pos, trace);
                    changes.push(pos);
                } else if connections.count() == 0 && open.count() == 2 {
                    let trace = match (open.north, open.south, open.east, open.west) {
                        (true, true, false, false) => Tile::Vertical,
                        (false, false, true, true) => Tile::Horizontal,
                        (true, false, true, false) => Tile::BottomLeft,
                        (true, false, false, true) => Tile::BottomRight,
                        (false, true, true, false) => Tile::TopLeft,
                        (false, true, false, true) => Tile::TopRight,
                        _ => unreachable!(),
                    };
                    board.insert(pos, trace);
                    changes.push(pos);
                }
            }

            while let Some(remove) = changes.pop() {
                for dir in DIRS {
                    let side = remove + dir;
                    if self.still_open(board, side) {
                        unconnected.push(side);
                    }
                }
            }

            if debug {
                debug_print(board);
            }
        }

        if debug {
            debug_print(board);
        }
    }

    fn fill_complex(&self, board: &mut VectorMap<Tile>, set: &mut DisjointSet) {
        let mut unconnected = Vec::new();
        for pos in self.size.iter() {
            if self.still_open(board, pos) {
                unconnected.push(pos);
            }
        }
        debug_print_vec(&unconnected, self.size);
    }

    fn build_disjoint_set(&self, board: &VectorMap<Tile>) -> (DisjointSet, VectorMap<usize>) {
        let mut indices: VectorMap<usize> = VectorMap::new(self.size);
        for (index, pos) in board
            .size()
            .iter()
            .filter(|&pos| {
                board
                    .get(pos)
                    .is_none_or(|trace| !matches!(trace, Tile::Obstruction))
            })
            .enumerate()
        {
            indices.insert(pos, index);
        }
        let mut set = DisjointSet::new(indices.len());

        for (pos, &a) in indices.into_iter() {
            let Some(trace) = board.get(pos) else {
                continue;
            };
            let dirs = match trace {
                Tile::Horizontal => [Direction::East, Direction::West],
                Tile::Vertical => [Direction::North, Direction::South],
                Tile::TopLeft => [Direction::South, Direction::East],
                Tile::TopRight => [Direction::South, Direction::West],
                Tile::BottomLeft => [Direction::North, Direction::East],
                Tile::BottomRight => [Direction::North, Direction::West],
                _ => unreachable!(),
            };
            for dir in dirs {
                if board.get(pos + dir).is_none() {
                    continue;
                }
                set.union(a, *indices.get(pos + dir).unwrap());
            }
        }

        (set, indices)
    }

    fn get_print_time(&self, board: &VectorMap<Tile>) -> usize {
        board
            .into_iter()
            .map(|(pos, tile)| tile.print_time(pos))
            .sum()
    }
}

fn debug_print(board: &VectorMap<Tile>) {
    for y in 0..board.size().y {
        for x in 0..board.size().x {
            if let Some(tile) = board.get(Vector::new(x, y)) {
                let c = match tile {
                    Tile::Obstruction => ' ',
                    Tile::Horizontal => '─',
                    Tile::Vertical => '│',
                    Tile::TopLeft => '┌',
                    Tile::TopRight => '┐',
                    Tile::BottomLeft => '└',
                    Tile::BottomRight => '┘',
                };
                print!("{c}");
            } else {
                print!("·");
            }
        }
        println!();
    }
    println!();
}

fn debug_print_vec(points: &[Vector], size: Vector) {
    let mut set = VectorSet::new(size);
    for &pos in points {
        set.insert(pos);
    }
    println!("{}\n{}", points.len(), set);
}

utils::solution::test_solution!(aoc2026, day09);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn print_times() {
        let solution = Day::new(Vec::from(["F-7".into(), "|#|".into(), "L-J".into()]));
        let actual = solution.part_a().unwrap();
        assert_eq!(actual, 50104);
    }
}

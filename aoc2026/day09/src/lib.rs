use utils::{
    direction::Direction,
    prelude::*,
    vector::{Vector, VectorMap},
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
        Some(self.solve(false))
    }

    fn part_b(&self) -> Option<usize> {
        None
    }
}

impl Day {
    fn is_border(&self, pos: Vector) -> Connections {
        Connections {
            north: pos.y == 0,
            south: pos.y == self.size.y - 1,
            east: pos.x == self.size.x - 1,
            west: pos.x == 0,
        }
    }

    fn contains(&self, pos: Vector) -> bool {
        pos.contained_in(Vector::zero(), self.size)
    }

    fn solve(&self, full: bool) -> usize {
        let mut board = self.board.clone();
        let mut changed = true;
        while changed {
            changed = false;
            for pos in self.size.iter() {
                if board.get(pos).is_some() {
                    continue;
                }

                let is_border = self.is_border(pos);
                if is_border.north && is_border.west {
                    board.insert(pos, Tile::TopLeft);
                    changed = true;
                } else if is_border.north && is_border.east {
                    board.insert(pos, Tile::TopRight);
                    changed = true;
                } else if is_border.south && is_border.west {
                    board.insert(pos, Tile::BottomLeft);
                    changed = true;
                } else if is_border.south && is_border.east {
                    board.insert(pos, Tile::BottomRight);
                    changed = true;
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
                    changed = true;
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
                    changed = true;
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
                    changed = true;
                }
            }
        }

        debug_print(&board);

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
                    Tile::Obstruction => '#',
                    Tile::Horizontal => '-',
                    Tile::Vertical => '|',
                    Tile::TopLeft => 'F',
                    Tile::TopRight => '7',
                    Tile::BottomLeft => 'L',
                    Tile::BottomRight => 'J',
                };
                print!("{c}");
            } else {
                print!(".");
            }
        }
        println!();
    }
    println!();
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

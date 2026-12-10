use crate::{direction::Direction, vector::Vector};

/// Triangulate a positition within a rectangle given:
/// - The known positions of two adjacent corners
/// - The Manhantten distances from said two corners
/// - The direction pointing to the center of the rectangle
///
/// # Parameters
/// - `a` is any corner on the rectangle
/// - `b` is either corner adjacent to the first
/// - `dist_a` is the distance from point `a`
/// - `dist_b` is the distance from point `b`
/// - `inward` points towards the inside of the rectangle
///
/// # Returns
/// The unique `Vector` that satisfies the distances
///
/// # Panics
/// - If `a` and `b` are equal
/// - If `a` and `b` are not adjacent (they share neither an x nor a y)
/// - If `|dist_a - dist_b|` exceeds the edge length, placing the point beyond
///   the ends of the edge `a`-`b`
/// - If `dist_a + dist_b` is less than the edge length, placing the point
///   outside the edge `a`-`b`
/// - If `dist_a + dist_b` minus the edge length is odd, so no grid point
///   matches both distances
pub fn bounded_manhatten_triangulation(
    a: Vector,
    b: Vector,
    dist_a: i64,
    dist_b: i64,
    inward: Direction,
) -> Vector {
    assert_ne!(a, b, "Corners `a` and `b` are equal.");
    assert!(
        a.x == b.x || a.y == b.y,
        "Corners `a` and `b` are not adjacent."
    );
    let length = (b - a).abs().sum();
    assert!(
        (dist_a - dist_b).abs() <= length,
        "Point lies beyond the ends of edge `a`-`b`."
    );
    assert!(
        dist_a + dist_b >= length,
        "Point lies outside the edge `a`-`b`."
    );
    assert!(
        (dist_a + dist_b - length) % 2 == 0,
        "Distances have mismatched parity."
    );
    let parallel = (dist_a - dist_b + length) / 2;
    let perpendicular = (dist_a + dist_b - length) / 2;
    a + parallel * (b - a) / length + inward.to_vec() * perpendicular
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manhattan(a: Vector, b: Vector) -> i64 {
        (b - a).abs().sum()
    }

    /// Checks every point in the rectangle `min..=max` against the given edge.
    fn check_edge(min: Vector, max: Vector, a: Vector, b: Vector, inward: Direction) {
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                let p = Vector::new(x, y);
                let found =
                    bounded_manhatten_triangulation(a, b, manhattan(a, p), manhattan(b, p), inward);
                assert_eq!(found, p, "a={a:?} b={b:?} inward={inward:?}");
            }
        }
    }

    /// Checks all four edges in both orders. The rectangle is offset from the
    /// origin and non-square to catch swapped or dropped coordinates.
    #[test]
    fn all_edges_both_orders() {
        let min = Vector::new(2, 3);
        let max = Vector::new(7, 5);
        let nw = min;
        let ne = Vector::new(max.x, min.y);
        let se = max;
        let sw = Vector::new(min.x, max.y);

        let edges = [
            (nw, ne, Direction::South),
            (ne, se, Direction::West),
            (se, sw, Direction::North),
            (sw, nw, Direction::East),
        ];
        for (a, b, inward) in edges {
            check_edge(min, max, a, b, inward);
            check_edge(min, max, b, a, inward);
        }
    }

    #[test]
    fn original_northwest_southwest() {
        let size = 4;
        let a = Vector::zero();
        let b = Vector::new(0, size);
        check_edge(a, Vector::new(size, size), a, b, Direction::East);
    }

    #[test]
    #[should_panic(expected = "not adjacent")]
    fn diagonal_corners_panic() {
        bounded_manhatten_triangulation(
            Vector::new(0, 0),
            Vector::new(3, 3),
            1,
            1,
            Direction::East,
        );
    }

    #[test]
    #[should_panic(expected = "are equal")]
    fn equal_corners_panic() {
        bounded_manhatten_triangulation(
            Vector::new(2, 2),
            Vector::new(2, 2),
            1,
            1,
            Direction::East,
        );
    }

    #[test]
    #[should_panic(expected = "beyond the ends")]
    fn beyond_edge_ends_panic() {
        bounded_manhatten_triangulation(
            Vector::new(0, 0),
            Vector::new(0, 4),
            6,
            0,
            Direction::East,
        );
    }

    #[test]
    #[should_panic(expected = "outside the edge")]
    fn outside_edge_panic() {
        bounded_manhatten_triangulation(
            Vector::new(0, 0),
            Vector::new(0, 4),
            1,
            1,
            Direction::East,
        );
    }

    #[test]
    #[should_panic(expected = "mismatched parity")]
    fn mismatched_parity_panic() {
        bounded_manhatten_triangulation(
            Vector::new(0, 0),
            Vector::new(0, 4),
            3,
            2,
            Direction::East,
        );
    }
}

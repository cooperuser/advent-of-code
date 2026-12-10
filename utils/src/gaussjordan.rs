// Inspired by https://github.com/burakemir/gauss-jordan-elimination

/// Values with an absolute value below this are treated as zero.
const EPSILON: f64 = 1e-9;

/// An augmented matrix `[A | b]`: every row is one equation, the last column
/// holds the constants.
pub struct GaussJordan {
    pub matrix: Vec<Vec<f64>>,
}

impl GaussJordan {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            matrix: vec![vec![0.0; cols]; rows],
        }
    }

    pub fn from_matrix(matrix: &[Vec<f64>]) -> Self {
        Self {
            matrix: matrix.to_vec(),
        }
    }

    #[allow(dead_code)]
    pub fn insert(&mut self, row: usize, col: usize, value: f64) {
        self.matrix[row][col] = value;
    }

    pub fn pretty_print(&self) {
        for row in &self.matrix {
            println!("{:?}", row);
        }

        for row in &self.matrix {
            for (col, v) in row.iter().enumerate() {
                if col == row.len() - 1 {
                    println!("{}", v);
                    continue;
                }
                let c = if v.abs() < EPSILON {
                    ' '
                } else if (v - 1.0).abs() < EPSILON {
                    'x'
                } else {
                    '?'
                };
                print!("{c} ");
            }
        }
    }

    /// Number of variables (columns excluding the augmented column).
    fn variables(&self) -> usize {
        self.matrix
            .first()
            .map_or(0, |row| row.len().saturating_sub(1))
    }

    /// Brings the matrix into row echelon form (forward elimination only).
    ///
    /// Returns the pivot columns; any other variable column is free.
    pub fn solve_echelon(&mut self) -> Vec<usize> {
        self.eliminate(false)
    }

    /// Brings the matrix into reduced row echelon form: every pivot is 1 and
    /// is the only non-zero entry in its column.
    ///
    /// Returns the pivot columns; any other variable column is free. A row
    /// that is all zeros except for its last entry means the system has no
    /// solution.
    pub fn solve_reduce(&mut self) -> Vec<usize> {
        self.eliminate(true)
    }

    fn eliminate(&mut self, reduce: bool) -> Vec<usize> {
        let rows = self.matrix.len();
        let cols = self.variables();
        let mut pivot_row = 0;
        let mut pivot_cols = Vec::new();

        for c in 0..cols {
            if pivot_row >= rows {
                break;
            }

            // Partial pivoting: use the largest magnitude for stability.
            let best = (pivot_row..rows)
                .max_by(|&a, &b| self.matrix[a][c].abs().total_cmp(&self.matrix[b][c].abs()))
                .unwrap();
            if self.matrix[best][c].abs() < EPSILON {
                continue; // no pivot in this column: free variable
            }
            self.matrix.swap(pivot_row, best);

            if reduce {
                let p = self.matrix[pivot_row][c];
                for v in &mut self.matrix[pivot_row][c..] {
                    *v /= p;
                }
            }

            let pivot = self.matrix[pivot_row].clone();
            let targets = if reduce { 0..rows } else { pivot_row + 1..rows };
            for r in targets {
                if r == pivot_row {
                    continue;
                }
                let factor = self.matrix[r][c] / pivot[c];
                if factor.abs() < EPSILON {
                    continue;
                }
                for (v, p) in self.matrix[r][c..].iter_mut().zip(&pivot[c..]) {
                    *v -= factor * p;
                    if v.abs() < EPSILON {
                        *v = 0.0;
                    }
                }
                self.matrix[r][c] = 0.0;
            }

            pivot_cols.push(c);
            pivot_row += 1;
        }

        pivot_cols
    }

    /// Value of variable `var` after [`solve_reduce`](Self::solve_reduce),
    /// given the pivot columns it returned.
    ///
    /// Returns `None` if `var` is not uniquely determined: either it is a
    /// free variable, or its row still depends on a free variable.
    pub fn solved_value(&self, pivots: &[usize], var: usize) -> Option<f64> {
        let row = pivots.iter().position(|&c| c == var)?;
        let (constant, coeffs) = self.matrix[row].split_last()?;
        let determined = coeffs
            .iter()
            .enumerate()
            .all(|(c, &v)| c == var || pivots.contains(&c) || v == 0.0);
        determined.then_some(*constant)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: &[Vec<f64>], expected: &[Vec<f64>]) {
        assert_eq!(actual.len(), expected.len());
        for (a, e) in actual.iter().zip(expected) {
            assert_eq!(a.len(), e.len());
            for (x, y) in a.iter().zip(e) {
                assert!((x - y).abs() < 1e-9, "{actual:?} != {expected:?}");
            }
        }
    }

    fn example() -> Vec<Vec<f64>> {
        vec![
            vec![1.0, 2.0, 1.0, 10.0],
            vec![2.0, 3.0, 2.0, 12.0],
            vec![3.0, 1.0, 4.0, 11.0],
        ]
    }

    #[test]
    fn gauss_elimination_echelon() {
        let mut gauss = GaussJordan::from_matrix(&example());
        let pivots = gauss.solve_echelon();
        assert_eq!(pivots, vec![0, 1, 2]);

        // Upper triangular
        let m = &gauss.matrix;
        assert_eq!((m[1][0], m[2][0], m[2][1]), (0.0, 0.0, 0.0));

        // Back substitution yields the solution
        let z = m[2][3] / m[2][2];
        let y = (m[1][3] - m[1][2] * z) / m[1][1];
        let x = (m[0][3] - m[0][1] * y - m[0][2] * z) / m[0][0];
        assert_close(&[vec![x, y, z]], &[vec![-27.0, 8.0, 21.0]]);
    }

    #[test]
    fn gauss_elimination_reduce() {
        let mut gauss = GaussJordan::from_matrix(&example());
        let pivots = gauss.solve_reduce();
        assert_eq!(pivots, vec![0, 1, 2]);
        assert_close(
            &gauss.matrix,
            &[
                vec![1.0, 0.0, 0.0, -27.0],
                vec![0.0, 1.0, 0.0, 8.0],
                vec![0.0, 0.0, 1.0, 21.0],
            ],
        );
    }

    #[test]
    fn skips_columns_without_pivot() {
        let mut gauss = GaussJordan::from_matrix(&[vec![0.0, 1.0, 1.0], vec![0.0, 1.0, 2.0]]);
        let pivots = gauss.solve_reduce();
        assert_eq!(pivots, vec![1]);
        // Second row reveals the inconsistency 0 = 1
        assert_close(&gauss.matrix, &[vec![0.0, 1.0, 2.0], vec![0.0, 0.0, -1.0]]);
    }

    #[test]
    fn underdetermined() {
        // x + y + z = 6, y - z = 0 → z is free
        let mut gauss =
            GaussJordan::from_matrix(&[vec![1.0, 1.0, 1.0, 6.0], vec![0.0, 1.0, -1.0, 0.0]]);
        let pivots = gauss.solve_reduce();
        assert_eq!(pivots, vec![0, 1]);
        assert_close(
            &gauss.matrix,
            &[vec![1.0, 0.0, 2.0, 6.0], vec![0.0, 1.0, -1.0, 0.0]],
        );
    }

    #[test]
    fn solved_values() {
        let mut gauss = GaussJordan::from_matrix(&example());
        let pivots = gauss.solve_reduce();
        let values: Vec<_> = (0..3).map(|v| gauss.solved_value(&pivots, v)).collect();
        assert_eq!(values.len(), 3);
        for (value, expected) in values.iter().zip([-27.0, 8.0, 21.0]) {
            assert!((value.unwrap() - expected).abs() < 1e-9);
        }
    }

    #[test]
    fn solved_values_with_free_variable() {
        // x + y = 3, y + z = 2 reduces to x - z = 1, y + z = 2: z is free,
        // and x and y both depend on it, so nothing is determined...
        let mut gauss =
            GaussJordan::from_matrix(&[vec![1.0, 1.0, 0.0, 3.0], vec![0.0, 1.0, 1.0, 2.0]]);
        let pivots = gauss.solve_reduce();
        assert_eq!(gauss.solved_value(&pivots, 0), None);
        assert_eq!(gauss.solved_value(&pivots, 1), None);
        assert_eq!(gauss.solved_value(&pivots, 2), None); // free

        // ...but adding w = 5 (unrelated to z) determines w
        let mut gauss = GaussJordan::from_matrix(&[
            vec![1.0, 1.0, 0.0, 0.0, 3.0],
            vec![0.0, 1.0, 1.0, 0.0, 2.0],
            vec![0.0, 0.0, 0.0, 1.0, 5.0],
        ]);
        let pivots = gauss.solve_reduce();
        assert_eq!(gauss.solved_value(&pivots, 3), Some(5.0));
        assert_eq!(gauss.solved_value(&pivots, 0), None);
    }

    #[test]
    fn overdetermined() {
        // More equations than variables must not panic or pivot on constants
        let mut gauss = GaussJordan::from_matrix(&[
            vec![1.0, 1.0, 3.0],
            vec![1.0, -1.0, 1.0],
            vec![2.0, 0.0, 4.0],
            vec![0.0, 2.0, 2.0],
        ]);
        let pivots = gauss.solve_reduce();
        assert_eq!(pivots, vec![0, 1]);
        assert_close(
            &gauss.matrix,
            &[
                vec![1.0, 0.0, 2.0],
                vec![0.0, 1.0, 1.0],
                vec![0.0, 0.0, 0.0],
                vec![0.0, 0.0, 0.0],
            ],
        );
    }
}

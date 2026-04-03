/// # Matrix Kata
///
/// Implement a Matrix struct with core linear algebra operations needed for
/// machine learning: creation, element access, transpose, multiplication,
/// addition, scaling, and dot product.
///
/// ## Type:
/// ```
/// struct Matrix { rows: usize, cols: usize, data: Vec<f64> }
/// ```
///
/// ## Functions to implement:
/// - `Matrix::new(rows, cols) -> Matrix` -- filled with zeros
/// - `Matrix::from_vec(rows, cols, data) -> Matrix`
/// - `Matrix::get(&self, r, c) -> f64`
/// - `Matrix::set(&mut self, r, c, val)`
/// - `Matrix::transpose(&self) -> Matrix`
/// - `Matrix::multiply(&self, other: &Matrix) -> Matrix`
/// - `Matrix::add(&self, other: &Matrix) -> Matrix`
/// - `Matrix::scale(&self, scalar: f64) -> Matrix`
/// - `Matrix::dot_vec(a: &[f64], b: &[f64]) -> f64` -- associated function
///
/// ## Hints:
/// - Row-major layout: element (r, c) is at index r * cols + c
/// - Transpose: swap rows and cols, element (r, c) becomes (c, r)
/// - Multiply: A (m x n) * B (n x p) = C (m x p), each C[i][j] is dot product
/// - For f64 comparisons in tests, use approximate equality
///
/// ## Tests: 12

use kata_harness::run_tests;

#[derive(Debug, Clone, PartialEq)]
struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

impl Matrix {
    /// Create a new matrix filled with zeros.
    fn new(_rows: usize, _cols: usize) -> Matrix {
        // TODO: allocate a Vec of size rows * cols filled with 0.0
        todo!()
    }

    /// Create a matrix from a flat Vec of data in row-major order.
    fn from_vec(_rows: usize, _cols: usize, _data: Vec<f64>) -> Matrix {
        // TODO: assert data.len() == rows * cols, then store
        todo!()
    }

    /// Get the element at row r, column c.
    fn get(&self, _r: usize, _c: usize) -> f64 {
        // TODO: return self.data[r * self.cols + c]
        todo!()
    }

    /// Set the element at row r, column c.
    fn set(&mut self, _r: usize, _c: usize, _val: f64) {
        // TODO: self.data[r * self.cols + c] = val
        todo!()
    }

    /// Return the transpose of this matrix.
    fn transpose(&self) -> Matrix {
        // TODO: create new matrix with swapped rows/cols
        // new[c][r] = old[r][c]
        todo!()
    }

    /// Multiply this matrix by another: self (m x n) * other (n x p) = result (m x p).
    fn multiply(&self, _other: &Matrix) -> Matrix {
        // TODO: assert self.cols == other.rows
        // For each (i, j) in result, compute dot product of row i from self
        // and column j from other
        todo!()
    }

    /// Add another matrix element-wise.
    fn add(&self, _other: &Matrix) -> Matrix {
        // TODO: assert same dimensions, add corresponding elements
        todo!()
    }

    /// Scale every element by a scalar.
    fn scale(&self, _scalar: f64) -> Matrix {
        // TODO: multiply each element by scalar
        todo!()
    }

    /// Dot product of two vectors (associated function, no &self).
    fn dot_vec(_a: &[f64], _b: &[f64]) -> f64 {
        // TODO: assert same length, sum a[i] * b[i]
        todo!()
    }
}

/// Helper: check if two f64 values are approximately equal.
fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// Helper: check if two matrices are approximately equal.
fn mat_approx_eq(a: &Matrix, b: &Matrix) -> bool {
    a.rows == b.rows
        && a.cols == b.cols
        && a.data.iter().zip(b.data.iter()).all(|(x, y)| approx_eq(*x, *y))
}

// --- Tests ---

run_tests! {
    "Matrix",

    "new creates zero matrix" => {
        let m = Matrix::new(2, 3);
        assert_eq!(m.rows, 2);
        assert_eq!(m.cols, 3);
        assert_eq!(m.data, vec![0.0; 6]);
    },

    "from_vec and get" => {
        let m = Matrix::from_vec(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert!(approx_eq(m.get(0, 0), 1.0));
        assert!(approx_eq(m.get(0, 2), 3.0));
        assert!(approx_eq(m.get(1, 1), 5.0));
    },

    "set modifies element" => {
        let mut m = Matrix::new(2, 2);
        m.set(0, 1, 42.0);
        m.set(1, 0, -3.5);
        assert!(approx_eq(m.get(0, 1), 42.0));
        assert!(approx_eq(m.get(1, 0), -3.5));
        assert!(approx_eq(m.get(0, 0), 0.0));
    },

    "transpose 2x3 -> 3x2" => {
        let m = Matrix::from_vec(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let t = m.transpose();
        let expected = Matrix::from_vec(3, 2, vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0]);
        assert!(mat_approx_eq(&t, &expected));
    },

    "transpose 1x4 -> 4x1" => {
        let m = Matrix::from_vec(1, 4, vec![10.0, 20.0, 30.0, 40.0]);
        let t = m.transpose();
        assert_eq!(t.rows, 4);
        assert_eq!(t.cols, 1);
        assert!(approx_eq(t.get(2, 0), 30.0));
    },

    "multiply 2x2 * 2x2" => {
        let a = Matrix::from_vec(2, 2, vec![1.0, 2.0, 3.0, 4.0]);
        let b = Matrix::from_vec(2, 2, vec![5.0, 6.0, 7.0, 8.0]);
        let c = a.multiply(&b);
        let expected = Matrix::from_vec(2, 2, vec![19.0, 22.0, 43.0, 50.0]);
        assert!(mat_approx_eq(&c, &expected));
    },

    "multiply 2x3 * 3x1" => {
        let a = Matrix::from_vec(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        let b = Matrix::from_vec(3, 1, vec![1.0, 0.0, -1.0]);
        let c = a.multiply(&b);
        assert_eq!(c.rows, 2);
        assert_eq!(c.cols, 1);
        assert!(approx_eq(c.get(0, 0), -2.0));  // 1*1 + 2*0 + 3*(-1)
        assert!(approx_eq(c.get(1, 0), -2.0));  // 4*1 + 5*0 + 6*(-1)
    },

    "add two matrices" => {
        let a = Matrix::from_vec(2, 2, vec![1.0, 2.0, 3.0, 4.0]);
        let b = Matrix::from_vec(2, 2, vec![10.0, 20.0, 30.0, 40.0]);
        let c = a.add(&b);
        let expected = Matrix::from_vec(2, 2, vec![11.0, 22.0, 33.0, 44.0]);
        assert!(mat_approx_eq(&c, &expected));
    },

    "scale matrix" => {
        let m = Matrix::from_vec(2, 2, vec![1.0, 2.0, 3.0, 4.0]);
        let s = m.scale(3.0);
        let expected = Matrix::from_vec(2, 2, vec![3.0, 6.0, 9.0, 12.0]);
        assert!(mat_approx_eq(&s, &expected));
    },

    "scale by zero" => {
        let m = Matrix::from_vec(1, 3, vec![5.0, 10.0, 15.0]);
        let s = m.scale(0.0);
        assert!(mat_approx_eq(&s, &Matrix::new(1, 3)));
    },

    "dot_vec basic" => {
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![4.0, 5.0, 6.0];
        assert!(approx_eq(Matrix::dot_vec(&a, &b), 32.0));
    },

    "dot_vec orthogonal vectors" => {
        let a = vec![1.0, 0.0];
        let b = vec![0.0, 1.0];
        assert!(approx_eq(Matrix::dot_vec(&a, &b), 0.0));
    },
}

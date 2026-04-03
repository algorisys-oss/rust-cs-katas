/// # Matrix Kata -- Solution
///
/// Core linear algebra operations for machine learning.

use kata_harness::run_tests;

#[derive(Debug, Clone, PartialEq)]
struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

impl Matrix {
    fn new(rows: usize, cols: usize) -> Matrix {
        Matrix {
            rows,
            cols,
            data: vec![0.0; rows * cols],
        }
    }

    fn from_vec(rows: usize, cols: usize, data: Vec<f64>) -> Matrix {
        assert_eq!(data.len(), rows * cols, "data length must equal rows * cols");
        Matrix { rows, cols, data }
    }

    fn get(&self, r: usize, c: usize) -> f64 {
        self.data[r * self.cols + c]
    }

    fn set(&mut self, r: usize, c: usize, val: f64) {
        self.data[r * self.cols + c] = val;
    }

    fn transpose(&self) -> Matrix {
        let mut result = Matrix::new(self.cols, self.rows);
        for r in 0..self.rows {
            for c in 0..self.cols {
                result.set(c, r, self.get(r, c));
            }
        }
        result
    }

    fn multiply(&self, other: &Matrix) -> Matrix {
        assert_eq!(self.cols, other.rows, "incompatible dimensions for multiply");
        let mut result = Matrix::new(self.rows, other.cols);
        for i in 0..self.rows {
            for j in 0..other.cols {
                let mut sum = 0.0;
                for k in 0..self.cols {
                    sum += self.get(i, k) * other.get(k, j);
                }
                result.set(i, j, sum);
            }
        }
        result
    }

    fn add(&self, other: &Matrix) -> Matrix {
        assert_eq!(self.rows, other.rows);
        assert_eq!(self.cols, other.cols);
        let data: Vec<f64> = self.data.iter().zip(other.data.iter()).map(|(a, b)| a + b).collect();
        Matrix { rows: self.rows, cols: self.cols, data }
    }

    fn scale(&self, scalar: f64) -> Matrix {
        let data: Vec<f64> = self.data.iter().map(|x| x * scalar).collect();
        Matrix { rows: self.rows, cols: self.cols, data }
    }

    fn dot_vec(a: &[f64], b: &[f64]) -> f64 {
        assert_eq!(a.len(), b.len(), "vectors must have same length");
        a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
    }
}

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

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
        assert!(approx_eq(c.get(0, 0), -2.0));
        assert!(approx_eq(c.get(1, 0), -2.0));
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

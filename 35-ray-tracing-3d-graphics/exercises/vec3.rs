/// # Vec3 Kata
///
/// Implement a 3D vector type with all standard operations and Rust operator
/// overloading via the Add, Sub, Mul, and Neg traits.
///
/// ## Type:
/// ```
/// #[derive(Debug, Clone, Copy, PartialEq)]
/// struct Vec3 { x: f64, y: f64, z: f64 }
/// ```
///
/// ## Functions to implement:
/// - `Vec3::new(x, y, z) -> Vec3`
/// - `Vec3::zero() -> Vec3`
/// - `Vec3::dot(self, other) -> f64`
/// - `Vec3::cross(self, other) -> Vec3`
/// - `Vec3::length(self) -> f64`
/// - `Vec3::normalize(self) -> Vec3`
/// - `Vec3::scale(self, s: f64) -> Vec3`
/// - Implement Add, Sub, Mul<f64>, Neg traits
///
/// ## Hints:
/// - dot product: a.x*b.x + a.y*b.y + a.z*b.z
/// - cross product: (a.y*b.z - a.z*b.y, a.z*b.x - a.x*b.z, a.x*b.y - a.y*b.x)
/// - length: sqrt(dot(self, self))
/// - normalize: self / length
///
/// ## Tests: 12

use kata_harness::run_tests;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec3 {
    x: f64,
    y: f64,
    z: f64,
}

impl Vec3 {
    /// Create a new vector.
    fn new(_x: f64, _y: f64, _z: f64) -> Self {
        // TODO: construct Vec3
        todo!()
    }

    /// Zero vector (0, 0, 0).
    fn zero() -> Self {
        // TODO: return the zero vector
        todo!()
    }

    /// Dot product: a.x*b.x + a.y*b.y + a.z*b.z.
    fn dot(self, _other: Vec3) -> f64 {
        // TODO: compute dot product
        todo!()
    }

    /// Cross product: perpendicular vector.
    fn cross(self, _other: Vec3) -> Vec3 {
        // TODO: compute cross product
        todo!()
    }

    /// Length (magnitude) of the vector.
    fn length(self) -> f64 {
        // TODO: sqrt(x^2 + y^2 + z^2)
        todo!()
    }

    /// Normalize to unit length.
    fn normalize(self) -> Vec3 {
        // TODO: divide each component by length
        todo!()
    }

    /// Scale the vector by a scalar.
    fn scale(self, _s: f64) -> Vec3 {
        // TODO: multiply each component by s
        todo!()
    }
}

/// Add two vectors: (a.x+b.x, a.y+b.y, a.z+b.z)
impl std::ops::Add for Vec3 {
    type Output = Vec3;
    fn add(self, _rhs: Vec3) -> Vec3 {
        // TODO: component-wise addition
        todo!()
    }
}

/// Subtract two vectors: (a.x-b.x, a.y-b.y, a.z-b.z)
impl std::ops::Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, _rhs: Vec3) -> Vec3 {
        // TODO: component-wise subtraction
        todo!()
    }
}

/// Multiply vector by scalar: (v.x*s, v.y*s, v.z*s)
impl std::ops::Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, _rhs: f64) -> Vec3 {
        // TODO: scale each component
        todo!()
    }
}

/// Negate a vector: (-v.x, -v.y, -v.z)
impl std::ops::Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        // TODO: negate each component
        todo!()
    }
}

// --- Tests ---

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn vec_approx_eq(a: Vec3, b: Vec3) -> bool {
    approx_eq(a.x, b.x) && approx_eq(a.y, b.y) && approx_eq(a.z, b.z)
}

run_tests! {
    "Vec3",

    "new and zero" => {
        let v = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(v.x, 1.0);
        assert_eq!(v.y, 2.0);
        assert_eq!(v.z, 3.0);
        let z = Vec3::zero();
        assert_eq!(z, Vec3::new(0.0, 0.0, 0.0));
    },

    "add operator" => {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, 5.0, 6.0);
        let c = a + b;
        assert_eq!(c, Vec3::new(5.0, 7.0, 9.0));
    },

    "sub operator" => {
        let a = Vec3::new(5.0, 7.0, 9.0);
        let b = Vec3::new(1.0, 2.0, 3.0);
        let c = a - b;
        assert_eq!(c, Vec3::new(4.0, 5.0, 6.0));
    },

    "mul scalar operator" => {
        let v = Vec3::new(1.0, 2.0, 3.0);
        let scaled = v * 2.0;
        assert_eq!(scaled, Vec3::new(2.0, 4.0, 6.0));
    },

    "neg operator" => {
        let v = Vec3::new(1.0, -2.0, 3.0);
        let n = -v;
        assert_eq!(n, Vec3::new(-1.0, 2.0, -3.0));
    },

    "scale method" => {
        let v = Vec3::new(1.0, 2.0, 3.0);
        let s = v.scale(3.0);
        assert_eq!(s, Vec3::new(3.0, 6.0, 9.0));
    },

    "dot product" => {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, 5.0, 6.0);
        assert!(approx_eq(a.dot(b), 32.0)); // 1*4 + 2*5 + 3*6 = 32
    },

    "dot product perpendicular" => {
        let a = Vec3::new(1.0, 0.0, 0.0);
        let b = Vec3::new(0.0, 1.0, 0.0);
        assert!(approx_eq(a.dot(b), 0.0));
    },

    "cross product" => {
        let a = Vec3::new(1.0, 0.0, 0.0);
        let b = Vec3::new(0.0, 1.0, 0.0);
        let c = a.cross(b);
        assert!(vec_approx_eq(c, Vec3::new(0.0, 0.0, 1.0)));
    },

    "cross product anti-commutative" => {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, 5.0, 6.0);
        let ab = a.cross(b);
        let ba = b.cross(a);
        assert!(vec_approx_eq(ab, -ba));
    },

    "length" => {
        let v = Vec3::new(3.0, 4.0, 0.0);
        assert!(approx_eq(v.length(), 5.0));
    },

    "normalize" => {
        let v = Vec3::new(3.0, 4.0, 0.0);
        let n = v.normalize();
        assert!(approx_eq(n.length(), 1.0));
        assert!(vec_approx_eq(n, Vec3::new(0.6, 0.8, 0.0)));
    },
}

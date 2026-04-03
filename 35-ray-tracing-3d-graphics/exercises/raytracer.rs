/// # Raytracer Kata
///
/// Implement ray-sphere intersection and Phong lighting -- the core building
/// blocks of a ray tracer.
///
/// ## Types:
/// - `Vec3 { x: f64, y: f64, z: f64 }` -- reused from vec3 exercise
/// - `Ray { origin: Vec3, direction: Vec3 }`
/// - `Sphere { center: Vec3, radius: f64 }`
///
/// ## Functions to implement:
/// - `Ray::new(origin, direction) -> Ray`
/// - `Ray::at(t) -> Vec3` -- point along ray at parameter t
/// - `Sphere::intersect(ray) -> Option<f64>` -- returns t of closest hit
/// - `reflect(incident, normal) -> Vec3`
/// - `phong_lighting(normal, light_dir, view_dir, ambient, diffuse_coeff, specular_coeff, shininess) -> f64`
///
/// ## Hints:
/// - Ray::at: origin + direction * t
/// - Sphere intersect: solve quadratic from |origin + t*dir - center|^2 = r^2
/// - Reflect: incident - normal * 2.0 * dot(incident, normal)
/// - Phong: ambient + diffuse * max(0, dot(N,L)) + specular * max(0, dot(R,V))^shininess
///
/// ## Tests: 8

use kata_harness::run_tests;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec3 {
    x: f64,
    y: f64,
    z: f64,
}

impl Vec3 {
    fn new(x: f64, y: f64, z: f64) -> Self {
        Vec3 { x, y, z }
    }

    fn zero() -> Self {
        Vec3 { x: 0.0, y: 0.0, z: 0.0 }
    }

    fn dot(self, other: Vec3) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    fn normalize(self) -> Vec3 {
        let len = self.length();
        Vec3::new(self.x / len, self.y / len, self.z / len)
    }
}

impl std::ops::Add for Vec3 {
    type Output = Vec3;
    fn add(self, rhs: Vec3) -> Vec3 {
        Vec3::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl std::ops::Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, rhs: Vec3) -> Vec3 {
        Vec3::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl std::ops::Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, rhs: f64) -> Vec3 {
        Vec3::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl std::ops::Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

struct Ray {
    origin: Vec3,
    direction: Vec3,
}

struct Sphere {
    center: Vec3,
    radius: f64,
}

impl Ray {
    /// Create a new ray with the given origin and direction.
    fn new(_origin: Vec3, _direction: Vec3) -> Self {
        // TODO: store origin and direction
        todo!()
    }

    /// Compute the point along the ray at parameter t: origin + direction * t.
    fn at(&self, _t: f64) -> Vec3 {
        // TODO: origin + direction * t
        todo!()
    }
}

impl Sphere {
    /// Test if a ray intersects this sphere. Returns the parameter t of the
    /// closest intersection point (t > 0), or None if no intersection.
    fn intersect(&self, _ray: &Ray) -> Option<f64> {
        // TODO: solve quadratic equation
        // oc = ray.origin - self.center
        // a = dot(ray.direction, ray.direction)
        // b = 2 * dot(oc, ray.direction)
        // c = dot(oc, oc) - self.radius^2
        // discriminant = b^2 - 4*a*c
        // If discriminant < 0: None
        // Else: t = (-b - sqrt(discriminant)) / (2*a)
        // Return Some(t) if t > 0, else try the other root
        todo!()
    }
}

/// Compute the reflection of `incident` vector off a surface with given `normal`.
/// Both vectors should be unit vectors. Result: incident - 2 * dot(incident, normal) * normal
fn reflect(_incident: Vec3, _normal: Vec3) -> Vec3 {
    // TODO: incident - normal * 2.0 * dot(incident, normal)
    todo!()
}

/// Compute Phong lighting intensity.
/// - `normal`: surface normal (unit vector)
/// - `light_dir`: direction toward the light (unit vector)
/// - `view_dir`: direction toward the camera (unit vector)
/// - `ambient`: ambient light intensity
/// - `diffuse_coeff`: diffuse reflection coefficient
/// - `specular_coeff`: specular reflection coefficient
/// - `shininess`: specular exponent (higher = tighter highlight)
///
/// Returns: total lighting intensity clamped to [0.0, 1.0].
fn phong_lighting(
    _normal: Vec3,
    _light_dir: Vec3,
    _view_dir: Vec3,
    _ambient: f64,
    _diffuse_coeff: f64,
    _specular_coeff: f64,
    _shininess: f64,
) -> f64 {
    // TODO:
    // diffuse = diffuse_coeff * max(0, dot(normal, light_dir))
    // reflect_dir = reflect(-light_dir, normal)
    // specular = specular_coeff * max(0, dot(reflect_dir, view_dir))^shininess
    // total = ambient + diffuse + specular
    // clamp to [0.0, 1.0]
    todo!()
}

// --- Tests ---

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn vec_approx_eq(a: Vec3, b: Vec3) -> bool {
    approx_eq(a.x, b.x) && approx_eq(a.y, b.y) && approx_eq(a.z, b.z)
}

run_tests! {
    "Raytracer",

    "ray new and at" => {
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let p = ray.at(5.0);
        assert!(vec_approx_eq(p, Vec3::new(5.0, 0.0, 0.0)));
    },

    "ray at origin" => {
        let ray = Ray::new(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 1.0, 0.0));
        let p = ray.at(0.0);
        assert!(vec_approx_eq(p, Vec3::new(1.0, 2.0, 3.0)));
    },

    "sphere intersect hit" => {
        let sphere = Sphere { center: Vec3::new(0.0, 0.0, 5.0), radius: 1.0 };
        let ray = Ray::new(Vec3::zero(), Vec3::new(0.0, 0.0, 1.0));
        let t = sphere.intersect(&ray);
        assert!(t.is_some());
        assert!(approx_eq(t.unwrap(), 4.0)); // hits front of sphere at z=4
    },

    "sphere intersect miss" => {
        let sphere = Sphere { center: Vec3::new(0.0, 0.0, 5.0), radius: 1.0 };
        let ray = Ray::new(Vec3::zero(), Vec3::new(0.0, 1.0, 0.0)); // pointing up
        let t = sphere.intersect(&ray);
        assert!(t.is_none());
    },

    "sphere intersect from inside" => {
        let sphere = Sphere { center: Vec3::zero(), radius: 5.0 };
        let ray = Ray::new(Vec3::zero(), Vec3::new(1.0, 0.0, 0.0));
        let t = sphere.intersect(&ray);
        assert!(t.is_some());
        assert!(approx_eq(t.unwrap(), 5.0));
    },

    "reflect off horizontal surface" => {
        // Light coming down at 45 degrees, reflecting off horizontal surface
        let incident = Vec3::new(1.0, -1.0, 0.0).normalize();
        let normal = Vec3::new(0.0, 1.0, 0.0);
        let reflected = reflect(incident, normal);
        let expected = Vec3::new(1.0, 1.0, 0.0).normalize();
        assert!(vec_approx_eq(reflected, expected));
    },

    "phong lighting ambient only" => {
        let normal = Vec3::new(0.0, 1.0, 0.0);
        let light_dir = Vec3::new(0.0, -1.0, 0.0); // light from below (no contribution)
        let view_dir = Vec3::new(0.0, 1.0, 0.0);
        let result = phong_lighting(normal, light_dir, view_dir, 0.1, 0.7, 0.3, 32.0);
        assert!(approx_eq(result, 0.1)); // only ambient since light is behind surface
    },

    "phong lighting full illumination" => {
        let normal = Vec3::new(0.0, 1.0, 0.0);
        let light_dir = Vec3::new(0.0, 1.0, 0.0); // light directly above
        let view_dir = Vec3::new(0.0, 1.0, 0.0);   // viewing from above
        let result = phong_lighting(normal, light_dir, view_dir, 0.1, 0.5, 0.4, 32.0);
        // ambient(0.1) + diffuse(0.5 * 1.0) + specular(0.4 * 1.0^32) = 1.0
        assert!(approx_eq(result, 1.0));
    },
}

/// # Raytracer Kata -- Solution
///
/// Ray-sphere intersection and Phong lighting.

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
    fn new(origin: Vec3, direction: Vec3) -> Self {
        Ray { origin, direction }
    }

    fn at(&self, t: f64) -> Vec3 {
        self.origin + self.direction * t
    }
}

impl Sphere {
    fn intersect(&self, ray: &Ray) -> Option<f64> {
        let oc = ray.origin - self.center;
        let a = ray.direction.dot(ray.direction);
        let b = 2.0 * oc.dot(ray.direction);
        let c = oc.dot(oc) - self.radius * self.radius;
        let discriminant = b * b - 4.0 * a * c;

        if discriminant < 0.0 {
            return None;
        }

        let sqrt_disc = discriminant.sqrt();
        let t1 = (-b - sqrt_disc) / (2.0 * a);
        let t2 = (-b + sqrt_disc) / (2.0 * a);

        if t1 > 0.0 {
            Some(t1)
        } else if t2 > 0.0 {
            Some(t2)
        } else {
            None
        }
    }
}

fn reflect(incident: Vec3, normal: Vec3) -> Vec3 {
    incident - normal * 2.0 * incident.dot(normal)
}

fn phong_lighting(
    normal: Vec3,
    light_dir: Vec3,
    view_dir: Vec3,
    ambient: f64,
    diffuse_coeff: f64,
    specular_coeff: f64,
    shininess: f64,
) -> f64 {
    let n_dot_l = normal.dot(light_dir).max(0.0);
    let diffuse = diffuse_coeff * n_dot_l;

    let reflect_dir = reflect(-light_dir, normal);
    let r_dot_v = reflect_dir.dot(view_dir).max(0.0);
    let specular = specular_coeff * r_dot_v.powf(shininess);

    (ambient + diffuse + specular).clamp(0.0, 1.0)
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
        assert!(approx_eq(t.unwrap(), 4.0));
    },

    "sphere intersect miss" => {
        let sphere = Sphere { center: Vec3::new(0.0, 0.0, 5.0), radius: 1.0 };
        let ray = Ray::new(Vec3::zero(), Vec3::new(0.0, 1.0, 0.0));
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
        let incident = Vec3::new(1.0, -1.0, 0.0).normalize();
        let normal = Vec3::new(0.0, 1.0, 0.0);
        let reflected = reflect(incident, normal);
        let expected = Vec3::new(1.0, 1.0, 0.0).normalize();
        assert!(vec_approx_eq(reflected, expected));
    },

    "phong lighting ambient only" => {
        let normal = Vec3::new(0.0, 1.0, 0.0);
        let light_dir = Vec3::new(0.0, -1.0, 0.0);
        let view_dir = Vec3::new(0.0, 1.0, 0.0);
        let result = phong_lighting(normal, light_dir, view_dir, 0.1, 0.7, 0.3, 32.0);
        assert!(approx_eq(result, 0.1));
    },

    "phong lighting full illumination" => {
        let normal = Vec3::new(0.0, 1.0, 0.0);
        let light_dir = Vec3::new(0.0, 1.0, 0.0);
        let view_dir = Vec3::new(0.0, 1.0, 0.0);
        let result = phong_lighting(normal, light_dir, view_dir, 0.1, 0.5, 0.4, 32.0);
        assert!(approx_eq(result, 1.0));
    },
}

# Module 35: Ray Tracing and 3D Graphics

## What is Ray Tracing?

Ray tracing simulates how light works to create photorealistic images. For each
pixel on the screen, we shoot a ray from the camera into the scene and ask:
"What does this ray hit?"

```
Ray Tracing: Eye -> Screen -> Scene

       Screen (image plane)
         |
  Eye    |    Scene
   *-----|------> . (sphere)
   |     |   /
   *-----|---> . (sphere)
   |     |
   *-----|--->  (miss -- background)
   |     |

For each pixel in the screen:
  1. Create a ray from the eye through the pixel
  2. Check what objects the ray intersects
  3. At the closest intersection, compute lighting
  4. Set the pixel color
```

## 3D Vectors: The Language of 3D Graphics

Everything in 3D graphics is described with vectors: positions, directions,
colors, normals, velocities. A 3D vector has three components: x, y, z.

```
Vec3 { x, y, z }

Key operations:
  add:       (a.x+b.x, a.y+b.y, a.z+b.z)
  subtract:  (a.x-b.x, a.y-b.y, a.z-b.z)
  scale:     (v.x*s, v.y*s, v.z*s)
  dot:       a.x*b.x + a.y*b.y + a.z*b.z    (scalar result)
  cross:     (a.y*b.z - a.z*b.y,
              a.z*b.x - a.x*b.z,
              a.x*b.y - a.y*b.x)              (vector result)
  length:    sqrt(x^2 + y^2 + z^2)
  normalize: v / length(v)                     (unit vector)
```

### Operator Overloading in Rust

Rust lets you implement traits like `Add`, `Sub`, `Mul`, and `Neg` so that your
`Vec3` type works with natural mathematical syntax:

```rust
// Instead of: vec3_add(vec3_sub(a, b), vec3_scale(c, 2.0))
// You write:  (a - b) + c * 2.0

impl std::ops::Add for Vec3 {
    type Output = Vec3;
    fn add(self, rhs: Vec3) -> Vec3 {
        Vec3::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}
```

This is one of Rust's most elegant features -- the compiler generates the same
efficient code as manual function calls.

## Ray-Sphere Intersection

A ray is defined as `P(t) = origin + t * direction` where `t >= 0`.

A sphere is all points at distance `r` from center `C`:
`|P - C|^2 = r^2`

Substituting the ray equation:
`|origin + t*dir - C|^2 = r^2`

This expands to a quadratic equation in `t`:
```
oc = origin - center
a = dot(dir, dir)
b = 2 * dot(oc, dir)
c = dot(oc, oc) - r^2

discriminant = b^2 - 4*a*c

If discriminant < 0:  no intersection (ray misses)
If discriminant >= 0: t = (-b - sqrt(discriminant)) / (2*a)
                      (take smaller positive t for closest hit)
```

## Phong Lighting Model

The Phong model approximates how surfaces reflect light using three components:

```
Phong Lighting = Ambient + Diffuse + Specular

  Ambient:   constant base illumination (simulates indirect light)
             I_a = ambient_coefficient

  Diffuse:   light scattered equally in all directions (matte surfaces)
             I_d = diffuse_coeff * max(0, dot(normal, light_dir))

  Specular:  bright highlight from mirror-like reflection (shiny surfaces)
             reflect = 2 * dot(normal, light_dir) * normal - light_dir
             I_s = specular_coeff * max(0, dot(reflect, view_dir))^shininess

             +         +  light
             |  normal /
             |   |   /
             |   |  /          Shininess controls
             |   | /           how tight the highlight is:
  ===========*===*==========     low (10)  = broad, plastic
             |\                  high (100) = tight, metallic
             | \  reflected
             |  \ ray
             +   +

Total = ambient + diffuse + specular  (clamped to 0.0-1.0)
```

## Reflection

When a ray hits a surface, the reflected direction is:

```
reflect(incident, normal) = incident - 2 * dot(incident, normal) * normal

         normal
           |
  incident |  reflected
    \      |      /
     \     |     /
      \    |    /
       \   |   /
  ------*--*--*------  surface
```

## Exercises

| Exercise | Binary | What you'll build |
|----------|--------|-------------------|
| `vec3.rs` | `ex-vec3` | 3D vector with operator overloading |
| `raytracer.rs` | `ex-raytracer` | Ray-sphere intersection and Phong lighting |

Run an exercise:
```bash
cargo run --bin ex-vec3 -p kata-35-ray-tracing-3d-graphics
```

Run the solution:
```bash
cargo run --bin sol-vec3 -p kata-35-ray-tracing-3d-graphics
```

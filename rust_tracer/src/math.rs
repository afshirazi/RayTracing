mod frame;
mod matrix;
mod transform;
mod vec3;

use std::f32;

pub use frame::Frame;
use num::complex::Complex32;
pub use transform::Transform;
pub use vec3::Vec3;
pub use vec3::reflect;

use crate::sampler::Sample2d;

pub fn sample_uniform_disk_concentric(u: (f32, f32)) -> (f32, f32) {
    let u_offset = (2.0 * u.0 - 1.0, 2.0 * u.1 - 1.0); // map to [-1, 1]^2
    if u_offset == (0.0, 0.0) {
        return u_offset;
    }

    let (r, theta) = if u_offset.0.abs() > u_offset.1.abs() {
        (
            u_offset.0,
            f32::consts::FRAC_PI_4 * (u_offset.1 / u_offset.0),
        )
    } else {
        (
            u_offset.1,
            f32::consts::FRAC_PI_4 * (u_offset.0 / u_offset.1),
        )
    };
    (r * theta.cos(), r * theta.sin())
}

pub fn sample_cosine_hemisphere(u: (f32, f32)) -> Vec3 {
    let d = sample_uniform_disk_concentric(u);
    let z = (1.0 - d.0 * d.0 - d.1 * d.1).sqrt().max(0.0);
    Vec3::new(d.0, d.1, z)
}

pub fn cosine_hemisphere_pdf(cos_theta: f32) -> f32 {
    cos_theta * f32::consts::FRAC_1_PI
}

pub fn lerp(x: f32, a: f32, b: f32) -> f32 {
    (1.0 - x) * a + x * b
}

/// computes `a*b - c*d` with error propagation
pub fn difference_of_products(a: f32, b: f32, c: f32, d: f32) -> f32 {
    let cd = c * d;
    let diff_of_prods = f32::mul_add(a, b, -cd);
    let error = f32::mul_add(-c, d, cd);
    diff_of_prods + error
}

/// maps `u` (which is in [0, 1]^2) to barycentric coordinates for a triangle
pub fn sample_uniform_triangle(u: Sample2d) -> [f32; 3] {
    let (b0, b1) = if u.0 < u.1 {
        let t = u.0 / 2.0;
        (t, u.1 - t)
    } else {
        let t = u.1 / 2.0;
        (u.0 - t, t)
    };

    [b0, b1, 1.0 - b0 - b1]
}

/////////////// CONVENIENCE EXTENSIONS /////////////////////

pub trait NumExtensions {
    type Output;
    fn safe_sqrt(self) -> Self::Output;
    fn sqr(self) -> Self::Output;
}

impl NumExtensions for f64 {
    type Output = f64;
    fn safe_sqrt(self) -> Self::Output {
        self.sqrt().max(0.0)
    }

    fn sqr(self) -> Self::Output {
        self * self
    }
}

impl NumExtensions for f32 {
    type Output = f32;
    fn safe_sqrt(self) -> Self::Output {
        self.sqrt().max(0.0)
    }

    fn sqr(self) -> Self::Output {
        self * self
    }
}

impl NumExtensions for Complex32 {
    type Output = Complex32;

    fn safe_sqrt(self) -> Self::Output {
        unimplemented!()
    }

    fn sqr(self) -> Self::Output {
        self * self
    }
}

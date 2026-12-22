//! Night studies. All scenery, lights, atmosphere and lens diffusion are procedural.
use super::*;
use std::f64::consts::{PI, TAU};
mod aphelion;
mod floodline;
mod ghost_frequency;
mod iris_assembly;
mod last_exit;
mod mirage_club;
mod night_shift;
mod polar_relay;
mod seed_vault;
mod spin_cycle;
pub fn scene(name: &str) -> Option<(World, Camera)> {
    Some(match name {
        "last-exit" => last_exit::build(),
        "polar-relay" => polar_relay::build(),
        "mirage-club" => mirage_club::build(),
        "iris-assembly" => iris_assembly::build(),
        "night-shift" => night_shift::build(),
        "spin-cycle" => spin_cycle::build(),
        "aphelion" => aphelion::build(),
        "seed-vault" => seed_vault::build(),
        "floodline" => floodline::build(),
        "ghost-frequency" => ghost_frequency::build(),
        _ => return None,
    })
}
#[derive(Clone, Copy)]
pub struct Air {
    pub horizon: V,
    pub high: V,
    pub density: f64,
    pub sun: Option<(V, f64)>,
    pub aurora: bool,
}
impl Air {
    pub fn sky(self, d: V) -> V {
        let y = (d.y + 0.04).max(0.);
        let mut sky = self.high.lerp(self.horizon, (-y * 7.).exp());
        if self.aurora && d.y > 0. {
            let a = d.x.atan2(d.z);
            for k in [0., 1., 2.] {
                let x = a + 0.07 * k;
                let path = 0.25 + 0.09 * k + 0.11 * (x * 5.).sin() + 0.03 * (x * 17.).cos();
                let h = d.y - path;
                let ray = 0.62
                    + 0.17 * (x * 157.).sin()
                    + 0.12 * (x * 221.).sin()
                    + 0.09 * (x * 613.).sin();
                let falloff = if h < 0. {
                    (h * 95.).exp()
                } else {
                    (-h * 12.).exp()
                };
                sky += v(0.012, 1.12, 0.44).lerp(v(0.48, 0.012, 1.2), (h * 6.).clamp(0., 1.))
                    * ray
                    * falloff;
            }
        }
        if let Some((dir, r)) = self.sun {
            let dist = d.distance(dir);
            let h = (d.y - dir.y) / r;
            sky += self.horizon * 1.6 * (-dist * 4.).exp();
            if dist < r && (h > 0.15 || ((h + 1.) * 7.).fract() > 0.13 - 0.25 * h) {
                sky = v(5., 0.04, 0.12).lerp(v(10., 6., 0.38), ((h + 1.) * 0.5).powi(3))
            }
        }
        sky
    }
    pub fn haze(self, c: V, t: f64) -> V {
        c.lerp(self.horizon, 1. - (-t * self.density).exp())
    }
}
fn t(p: V) -> M {
    M::from_translation(p)
}
fn sc(x: f64, y: f64, z: f64) -> M {
    M::from_scale(v(x, y, z))
}
fn rz(a: f64) -> M {
    M::from_rotation_z(a)
}
fn ry(a: f64) -> M {
    M::from_rotation_y(a)
}
fn rx(a: f64) -> M {
    M::from_rotation_x(a)
}
const I: M = M::IDENTITY;
const CYL: Shape = Shape::Axial {
    cone: false,
    min: 0.,
    max: 1.,
    closed: true,
};
fn matte(color: V) -> Material {
    Material {
        color,
        ambient: 0.12,
        diffuse: 0.63,
        specular: 0.22,
        shine: 55.,
        ..Default::default()
    }
}
fn dark() -> Material {
    matte(v(0.012, 0.017, 0.041))
}
fn chrome() -> Material {
    Material {
        mirror: 0.78,
        specular: 1.,
        shine: 150.,
        ..dark()
    }
}
fn glass(index: f64) -> Material {
    Material {
        transparency: 0.96,
        index,
        mirror: 1.,
        diffuse: 0.03,
        specular: 0.9,
        shine: 200.,
        ..dark()
    }
}
fn neon(color: V) -> Material {
    Material {
        color,
        ambient: 1.,
        diffuse: 0.,
        specular: 0.,
        ..Default::default()
    }
}
fn box_at(w: &mut World, m: M, p: V, half: V, mat: Material) {
    w.add(Shape::Cube, m * t(p) * M::from_scale(half), mat)
}
fn ball(w: &mut World, m: M, p: V, r: V, mat: Material) {
    w.add(Shape::Sphere, m * t(p) * M::from_scale(r), mat)
}
fn rod(w: &mut World, m: M, a: V, b: V, r: f64, mat: Material) {
    let d = b - a;
    let q = glam::DQuat::from_rotation_arc(V::Y, d.normalize());
    w.add(CYL, m * t(a) * M::from_quat(q) * sc(r, d.length(), r), mat)
}
fn quad(w: &mut World, m: M, [a, b, c, d]: [V; 4], mat: Material) {
    for pts in [[a, b, c], [a, c, d]] {
        w.add(Shape::Face(Triangle::new(pts, None)), m, mat)
    }
}
fn ring(w: &mut World, m: M, r: f64, width: f64, mat: Material, n: usize) {
    let da = TAU / n as f64;
    for j in 0..n {
        box_at(
            w,
            m * rz(j as f64 * da),
            V::X * r,
            v(width, (r + width) * (da / 2.).tan(), width),
            mat,
        )
    }
}
fn wire(w: &mut World, a: V, b: V, sag: f64, r: f64, mat: Material) {
    let at = |i: f64| a.lerp(b, i) - V::Y * (4. * sag * i * (1. - i));
    for j in 0..12 {
        rod(w, I, at(j as f64 / 12.), at((j + 1) as f64 / 12.), r, mat)
    }
}
fn wet(w: &mut World, k: f64) {
    w.add(
        Shape::Plane,
        I,
        Material {
            mirror: k,
            pattern: Pattern::Wet,
            shine: 80.,
            specular: 0.6,
            ..dark()
        },
    )
}
fn hash(x: f64) -> f64 {
    ((x * 43.357).sin() * 43758.5453).fract().abs()
}
pub(super) fn ripple(p: V, n: V) -> V {
    let x = p.x;
    let z = p.z;
    let a = (x * 9. + (z * 13.).sin()).sin() * (z * 45. + 3. * (x * 5.).sin()).cos();
    let b = (z * 89. + x * 3.).sin() * (z * 58. - x * 7.).cos();
    (n + v(a * 0.004, 0., 0.011 * b + 0.007 * a)).normalize()
}
fn setup(horizon: V, high: V, density: f64) -> World {
    World {
        air: Some(Air {
            horizon,
            high,
            density,
            sun: None,
            aurora: false,
        }),
        ..Default::default()
    }
}
fn camera(eye: V, target: V, fov: f64) -> Camera {
    Camera { eye, target, fov }
}
/// Separable box passes approximate optical diffusion on linear HDR samples.
pub fn diffuse(frame: &mut [V], width: usize) {
    let height = frame.len() / width;
    let mut a: Vec<_> = frame
        .iter()
        .map(|&c| c * (1. - 0.85 / c.max_element().max(0.85)))
        .collect();
    let mut b = vec![V::ZERO; a.len()];
    fn pass(a: &[V], b: &mut [V], w: usize, h: usize, r: usize) {
        for y in 0..h {
            let line = &a[y * w..(y + 1) * w];
            let mut sum = line[..r.min(w)].iter().copied().sum::<V>();
            for x in 0..w {
                if x + r < w {
                    sum += line[x + r]
                }
                if x > r {
                    sum -= line[x - r - 1]
                }
                b[x * h + y] = sum / (2 * r + 1) as f64
            }
        }
    }
    for (scale, amount) in [(240, 0.26), (65, 0.22), (19, 0.13)] {
        let r = (width / scale).max(1);
        for _ in 0..2 {
            pass(&a, &mut b, width, height, r);
            pass(&b, &mut a, height, width, r)
        }
        for (p, &blur) in frame.iter_mut().zip(&a) {
            *p += amount * blur
        }
    }
}
/// Five-column display cells, from the top scanline down.
fn sign(w: &mut World, m: M, label: &str, pitch: f64, mat: Material) {
    for (i, ch) in label.chars().enumerate() {
        let bits = match ch {
            'A' => [14, 17, 17, 31, 17, 17, 17],
            'B' => [30, 17, 17, 30, 17, 17, 30],
            'C' => [15, 16, 16, 16, 16, 16, 15],
            'D' => [30, 17, 17, 17, 17, 17, 30],
            'E' => [31, 16, 16, 30, 16, 16, 31],
            'F' => [31, 16, 16, 30, 16, 16, 16],
            'G' => [15, 16, 16, 23, 17, 17, 14],
            'H' => [17, 17, 17, 31, 17, 17, 17],
            'I' => [31, 4, 4, 4, 4, 4, 31],
            'J' => [7, 2, 2, 2, 2, 18, 12],
            'K' => [17, 18, 20, 24, 20, 18, 17],
            'L' => [16, 16, 16, 16, 16, 16, 31],
            'M' => [17, 27, 21, 21, 17, 17, 17],
            'N' => [17, 25, 25, 21, 19, 19, 17],
            'O' | '0' => [14, 17, 17, 17, 17, 17, 14],
            'P' => [30, 17, 17, 30, 16, 16, 16],
            'Q' => [14, 17, 17, 17, 21, 18, 13],
            'R' => [30, 17, 17, 30, 20, 18, 17],
            'S' => [15, 16, 16, 14, 1, 1, 30],
            'T' => [31, 4, 4, 4, 4, 4, 4],
            'U' => [17, 17, 17, 17, 17, 17, 14],
            'V' => [17, 17, 17, 17, 17, 10, 4],
            'W' => [17, 17, 17, 21, 21, 21, 10],
            'X' => [17, 17, 10, 4, 10, 17, 17],
            'Y' => [17, 17, 10, 4, 4, 4, 4],
            'Z' => [31, 1, 2, 4, 8, 16, 31],
            '1' => [4, 12, 4, 4, 4, 4, 14],
            '2' => [14, 17, 1, 2, 4, 8, 31],
            '3' => [30, 1, 1, 14, 1, 1, 30],
            '4' => [2, 6, 10, 18, 31, 2, 2],
            '5' => [31, 16, 16, 30, 1, 1, 30],
            '6' => [14, 16, 16, 30, 17, 17, 14],
            '7' => [31, 1, 2, 4, 8, 8, 8],
            '8' => [14, 17, 17, 14, 17, 17, 14],
            '9' => [14, 17, 17, 15, 1, 1, 14],
            '-' => [0, 0, 0, 31, 0, 0, 0],
            _ => [0; 7],
        };
        for (j, row) in bits.iter().enumerate() {
            for k in 0..5 {
                if row & (16 >> k) != 0 {
                    box_at(
                        w,
                        m,
                        v(
                            (i as f64 - label.len() as f64 / 2.) * 6. + 1. + k as f64,
                            3. - j as f64,
                            0.,
                        ) * pitch,
                        V::splat(pitch * 0.47),
                        mat,
                    )
                }
            }
        }
    }
}

/// Exhibition order, stable rendering keys and human-readable titles.
pub const TITLES: [(&str, &str); 10] = [
    ("last-exit", "Last Exit"),
    ("ghost-frequency", "Ghost Frequency"),
    ("floodline", "Floodline"),
    ("seed-vault", "Seed Vault"),
    ("aphelion", "Aphelion"),
    ("spin-cycle", "Spin Cycle"),
    ("night-shift", "Night Shift"),
    ("iris-assembly", "Iris Assembly"),
    ("mirage-club", "Mirage Club"),
    ("polar-relay", "Polar Relay"),
];

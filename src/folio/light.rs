use super::*;
use std::f64::consts::TAU;

fn disk(u: f64, vv: f64) -> V {
    let (s, c) = (TAU * vv).sin_cos();
    v(c, s, 0.) * u.sqrt()
}
fn hemisphere(n: V, u: f64, a: f64) -> V {
    let (t, b) = n.any_orthonormal_pair();
    let d = disk(u, a);
    t * d.x + b * d.y + n * (1. - u).sqrt()
}
pub(super) fn lens(cam: &Camera, r: Ray, u: f64, a: f64, radius: f64) -> Ray {
    let axis = (cam.target - cam.eye).normalize();
    let right = axis.cross(V::Y).normalize();
    let q = disk(u, a) * radius;
    let o = r.o + right * q.x + right.cross(axis) * q.y;
    let focus = r.at((cam.target - cam.eye).length() / axis.dot(r.d));
    Ray {
        o,
        d: (focus - o).normalize(),
    }
}
#[derive(Clone, Copy, Default)]
struct Probe {
    n: V,
    t: f64,
    light: V,
}
pub(super) struct Cache {
    stride: usize,
    probes: Vec<Probe>,
    step: usize,
}
impl Cache {
    pub(super) fn build(set: &Set, w: usize, h: usize) -> Self {
        let step = if w < 1000 { 2 } else { 4 };
        let stride = w.div_ceil(step);
        let rows = h.div_ceil(step);
        let probes: Vec<_> = (0..stride * rows)
            .into_par_iter()
            .map(|i| {
                let r = set.cam.ray(
                    w,
                    h,
                    ((i % stride) as f64 + 0.5) * step as f64,
                    ((i / stride) as f64 + 0.5) * step as f64,
                );
                let Some(hit) = set.closest(r) else {
                    return Probe::default();
                };
                let (n, b) = hit.facing(r);
                let o = r.at(hit.t) + b;
                let mut light = V::ZERO;
                let count = if set.id == 1 { 128 } else { 16 };
                for j in 0..count {
                    let d = hemisphere(
                        n,
                        (j as f64 + 0.5) / count as f64,
                        hash(i as u32) + j as f64 * 0.61803398875,
                    );
                    let ray = Ray { o, d };
                    light += match set.closest(ray) {
                        None => set.sky(d).min(V::splat(1.5)),
                        Some(h) => {
                            let (normal, offset) = h.facing(ray);
                            let cosine = normal.dot(set.sun);
                            if cosine > 0.
                                && !set.w.shadow(
                                    Ray {
                                        o: ray.at(h.t) + offset,
                                        d: set.sun,
                                    },
                                    1000.,
                                )
                            {
                                set.w.objects[h.id].material.color
                                    * set.power()
                                    * (cosine * 0.96 / std::f64::consts::PI)
                            } else {
                                V::ZERO
                            }
                        }
                    };
                }
                Probe {
                    n,
                    t: hit.t,
                    light: light / count as f64,
                }
            })
            .collect();
        let filtered = (0..probes.len())
            .into_par_iter()
            .map(|i| {
                let mut p = probes[i];
                if p.t == 0. {
                    return p;
                }
                let x = i % stride;
                let y = i / stride;
                let mut sum = V::ZERO;
                let mut total = 0.;
                for yy in y.saturating_sub(2)..=(y + 2).min(rows - 1) {
                    for xx in x.saturating_sub(2)..=(x + 2).min(stride - 1) {
                        let q = probes[yy * stride + xx];
                        let weight = p.n.dot(q.n).max(0.).powi(8)
                            / (1.
                                + ((p.t - q.t) / (0.025 * p.t)).powi(2)
                                + 0.4 * (x.abs_diff(xx).pow(2) + y.abs_diff(yy).pow(2)) as f64);
                        sum += weight * q.light;
                        total += weight;
                    }
                }
                p.light = sum / total;
                p
            })
            .collect();
        Self {
            stride,
            probes: filtered,
            step,
        }
    }
    pub(super) fn sample(&self, x: usize, y: usize, n: V, t: f64) -> V {
        let x = (x as f64 + 0.5) / self.step as f64 - 0.5;
        let y = (y as f64 + 0.5) / self.step as f64 - 0.5;
        let mut sum = V::ZERO;
        let mut total = 0.;
        for j in [y.floor(), y.floor() + 1.] {
            for i in [x.floor(), x.floor() + 1.] {
                if i < 0. || j < 0. || i as usize >= self.stride {
                    continue;
                }
                if let Some(q) = self.probes.get(j as usize * self.stride + i as usize) {
                    let w =
                        (1. - (x - i).abs()) * (1. - (y - j).abs()) * n.dot(q.n).max(0.).powi(4)
                            / (1. + ((t - q.t) / (0.02 * t)).powi(2));
                    sum += q.light * w;
                    total += w;
                }
            }
        }
        sum / total.max(0.001)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cosine_distribution() {
        let mut mean = V::ZERO;
        for i in 0..4096 {
            let d = hemisphere(V::Y, (i as f64 + 0.5) / 4096., i as f64 * 0.61803399);
            assert!(d.is_normalized() && d.y >= 0.);
            mean += d;
        }
        assert!((mean / 4096. - V::Y * 2. / 3.).length() < 0.001);
    }
    #[test]
    fn focal_plane() {
        let c = scene(7).cam;
        let r = c.ray(400, 225, 120., 90.);
        let axis = (c.target - c.eye).normalize();
        let point = |r: Ray| r.at((c.target - r.o).dot(axis) / r.d.dot(axis));
        assert!((point(r) - point(lens(&c, r, 0.7, 0.2, 0.01))).length() < 1e-10);
    }
}
#[cfg(test)]
mod regressions {
    use super::*;
    #[test]
    fn colored_bounce_reaches_floor() {
        let mut set = scene(7);
        set.w = World::default();
        set.cam = Camera {
            eye: v(0., 0.6, 1.),
            target: V::ZERO,
            fov: 0.6,
        };
        set.sun = V::X;
        set.w.add(Shape::Plane, M::IDENTITY, Material::default());
        set.w.add(
            Shape::Plane,
            M::from_rotation_z(std::f64::consts::FRAC_PI_2) * M::from_translation(V::Y),
            Material {
                color: V::X,
                ..Default::default()
            },
        );
        let lit = Cache::build(&set, 32, 18);
        set.w.objects[1].material.color = V::ZERO;
        let dark = Cache::build(&set, 32, 18);
        let gain = lit
            .probes
            .iter()
            .zip(&dark.probes)
            .map(|(a, b)| a.light - b.light)
            .sum::<V>();
        assert!(gain.x > 1. && gain.y.abs() < 1e-8 && gain.z.abs() < 1e-8);
    }
    #[test]
    fn grazing_response_is_finite() {
        for i in 0..=100 {
            let y = i as f64 / 100.;
            let eye = v((1. - y * y).sqrt(), y, 0.);
            let c = brdf(V::ZERO, 0.23, V::Y, V::Y, eye, v(0.95, 0.66, 0.23));
            assert!(c.is_finite() && c.x >= c.y && c.y >= c.z);
        }
    }
}

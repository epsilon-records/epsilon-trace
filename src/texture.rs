//! Surface projections and linear RGB texture sampling.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Projection {
    Sphere,
    Plane,
    Cylinder,
}
impl Projection {
    pub fn uv(self, p: V) -> [f64; 2] {
        let u = 0.5 - p.x.atan2(p.z) / std::f64::consts::TAU;
        match self {
            Self::Sphere => [
                u,
                1. - p.normalize_or_zero().y.clamp(-1., 1.).acos() / std::f64::consts::PI,
            ],
            Self::Plane => [p.x.rem_euclid(1.), p.z.rem_euclid(1.)],
            Self::Cylinder => [u, p.y.rem_euclid(1.)],
        }
    }
}
/// Face order: left, front, right, back, up, down. Accept non-unit directions.
pub fn cube(p: V) -> (usize, [f64; 2]) {
    let p = p / p.abs().max_element().max(f64::MIN_POSITIVE);
    let (face, u, v) = if p.x == 1. {
        (2, -p.z, p.y)
    } else if p.x == -1. {
        (0, p.z, p.y)
    } else if p.y == 1. {
        (4, p.x, -p.z)
    } else if p.y == -1. {
        (5, p.x, p.z)
    } else if p.z > 0. {
        (1, p.x, p.y)
    } else {
        (3, -p.x, p.y)
    };
    (face, [(u + 1.) / 2., (v + 1.) / 2.])
}
#[derive(Clone)]
pub struct Image {
    width: usize,
    height: usize,
    pixels: std::sync::Arc<[V]>,
}
impl Image {
    pub fn ppm(text: &str) -> Result<Self, &'static str> {
        let mut words = text
            .lines()
            .flat_map(|l| l.split('#').next().unwrap().split_whitespace());
        if words.next() != Some("P3") {
            return Err("expected P3");
        }
        let mut num = || {
            words
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or("invalid PPM number")
        };
        let (width, height, max) = (num()?, num()?, num()?);
        let count = width.checked_mul(height).ok_or("overflow")?;
        if count == 0 || !(1..=65535).contains(&max) {
            return Err("invalid PPM header");
        }
        let mut channel = || {
            let x = num()?;
            if x > max {
                Err("channel exceeds scale")
            } else {
                Ok(x as f64 / max as f64)
            }
        };
        let mut pixels = vec![];
        for _ in 0..count {
            pixels.push(v(channel()?, channel()?, channel()?))
        }
        if words.next().is_some() {
            return Err("extra data");
        }
        Ok(Self {
            width,
            height,
            pixels: pixels.into(),
        })
    }
    pub fn size(&self) -> [usize; 2] {
        [self.width, self.height]
    }
    pub fn sample(&self, [u, v]: [f64; 2], linear: bool) -> V {
        let x = u.clamp(0., 1.) * (self.width - 1) as f64;
        let y = (1. - v.clamp(0., 1.)) * (self.height - 1) as f64;
        let get = |i: usize, j: usize| {
            self.pixels[j.min(self.height - 1) * self.width + i.min(self.width - 1)]
        };
        if !linear {
            return get(x.round() as usize, y.round() as usize);
        }
        let i = x as usize;
        let row = |j| get(i, j).lerp(get(i + 1, j), x.fract());
        row(y as usize).lerp(row(y as usize + 1), y.fract())
    }
}
#[derive(Clone)]
pub enum Uv {
    Check([usize; 2], V, V),
    /// Main, upper left, upper right, lower left, lower right.
    Align([V; 5]),
    Image(Image, bool),
}
impl Uv {
    pub fn at(&self, uv: [f64; 2]) -> V {
        let [u, v] = uv;
        match self {
            Self::Check([w, h], a, b) => {
                if ((u * *w as f64).floor() + (v * *h as f64).floor()).rem_euclid(2.) == 0. {
                    *a
                } else {
                    *b
                }
            }
            Self::Align(c) => {
                c[match (u, v) {
                    (x, y) if x < 0.2 && y > 0.8 => 1,
                    (x, y) if x > 0.8 && y > 0.8 => 2,
                    (x, y) if x < 0.2 && y < 0.2 => 3,
                    (x, y) if x > 0.8 && y < 0.2 => 4,
                    _ => 0,
                }]
            }
            Self::Image(im, linear) => im.sample(uv, *linear),
        }
    }
}
#[derive(Clone)]
pub enum Texture {
    Map(Projection, Uv),
    Cube(Box<[Uv; 6]>),
    Triangle(Box<TriangleMap>),
}
impl Texture {
    pub fn at(&self, p: V) -> V {
        match self {
            Self::Map(map, pat) => pat.at(map.uv(p)),
            Self::Triangle(map) => map.at(p),
            Self::Cube(faces) => {
                let (face, uv) = cube(p);
                faces[face].at(uv)
            }
        }
    }
}

/// Transform a point into the face basis, then interpolate OBJ texture coordinates.
#[derive(Clone)]
pub struct TriangleMap {
    pub inverse: M,
    pub uv: [V; 3],
    pub tint: V,
    pub image: Image,
}
impl TriangleMap {
    fn at(&self, p: V) -> V {
        let b = self.inverse.transform_point3(p);
        let [a, u, v] = self.uv;
        let t = a * (1. - b.x - b.y) + u * b.x + v * b.y;
        self.tint * self.image.sample([t.x, t.y], true)
    }
}
impl Camera {
    /// Spend extra samples only on primary hits with an attached texture.
    pub fn textured_pixel(
        &self,
        w: &World,
        size: [usize; 2],
        pixel: [usize; 2],
        side: usize,
        depth: u32,
    ) -> V {
        assert!(side > 0);
        let ray = |x, y| self.ray(size[0], size[1], pixel[0] as f64 + x, pixel[1] as f64 + y);
        let center = ray(0.5, 0.5);
        if !w
            .hits(center)
            .iter()
            .find(|h| h.t >= 0.)
            .is_some_and(|h| w.objects[h.id].texture.is_some())
        {
            return w.trace(center, depth);
        }
        let mut sum = V::ZERO;
        for i in 0..side {
            for j in 0..side {
                sum += w.trace(
                    ray(
                        (i as f64 + 0.5) / side as f64,
                        (j as f64 + 0.5) / side as f64,
                    ),
                    depth,
                )
            }
        }
        sum / (side as f64).powi(2)
    }
}

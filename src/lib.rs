//! Double precision recursive ray tracer. World transforms compose parent first.
pub use glam::{DMat4 as M, DVec3 as V, dvec3 as v};
use rayon::prelude::*;
pub mod area;
pub mod bounds;
mod bvh;
pub mod gallery;
pub mod noir;
pub mod obj;
pub mod texture;
const EPS: f64 = 0.0001;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pattern {
    Solid,
    Wet,
    Planet,
    Coordinates,
    Stripe,
    Ring,
    Gradient,
    Checker,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material {
    pub color: V,
    pub second: V,
    pub pattern: Pattern,
    pub pattern_inverse: M,
    pub ambient: f64,
    pub diffuse: f64,
    pub specular: f64,
    pub shine: f64,
    pub mirror: f64,
    pub transparency: f64,
    pub index: f64,
}
impl Default for Material {
    fn default() -> Self {
        Self {
            color: V::ONE,
            second: V::ZERO,
            pattern: Pattern::Solid,
            pattern_inverse: M::IDENTITY,
            ambient: 0.1,
            diffuse: 0.9,
            specular: 0.9,
            shine: 200.,
            mirror: 0.,
            transparency: 0.,
            index: 1.,
        }
    }
}
impl Material {
    pub fn at(self, p: V) -> V {
        let p = self.pattern_inverse.transform_point3(p);
        let t = match self.pattern {
            Pattern::Planet => {
                let bands = 0.93 + 0.07 * (p.y * 47. + 1.2 * (p.y * 13.).sin()).sin();
                let light = p.dot(v(-0.88, -0.36, 0.32)).max(0.);
                return v(0.008, 0.005, 0.022) + v(2.4, 0.75, 0.18) * light * bands;
            }
            Pattern::Coordinates => return p,
            Pattern::Solid | Pattern::Wet => 0.,
            Pattern::Stripe => p.x.floor(),
            Pattern::Checker => p.floor().element_sum(),
            Pattern::Ring => p.x.hypot(p.z).floor(),
            Pattern::Gradient => p.x - p.x.floor(),
        };
        self.color.lerp(self.second, t.rem_euclid(2.))
    }
}
#[derive(Clone, Copy)]
pub struct Triangle {
    pub a: V,
    pub e: V,
    pub f: V,
    pub normal: V,
    pub normals: Option<[V; 3]>,
}
impl Triangle {
    pub fn new([a, b, c]: [V; 3], normals: Option<[V; 3]>) -> Self {
        let (e, f) = (b - a, c - a);
        Self {
            a,
            e,
            f,
            normal: f.cross(e).normalize_or_zero(),
            normals,
        }
    }
}
#[derive(Clone, Copy)]
pub enum Shape {
    Sphere,
    Plane,
    Cube,
    Axial {
        cone: bool,
        min: f64,
        max: f64,
        closed: bool,
    },
    Face(Triangle),
}
pub struct Object {
    managed: bool,
    pub casts_shadow: bool,
    pub texture: Option<texture::Texture>,
    pub shape: Shape,
    pub material: Material,
    inv: M,
    normal: M,
}
#[derive(Clone, Copy)]
pub struct Ray {
    pub o: V,
    pub d: V,
}
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub t: f64,
    pub id: usize,
    pub n: V,
    pub geo: V,
    pub barycentric: Option<[f64; 2]>,
}
fn slab(o: V, d: V, lo: V, hi: V) -> Option<(f64, f64)> {
    let (mut a, mut b) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..3 {
        if d[i] == 0. {
            if o[i] < lo[i] || o[i] > hi[i] {
                return None;
            }
        } else {
            let x = (lo[i] - o[i]) / d[i];
            let y = (hi[i] - o[i]) / d[i];
            a = a.max(x.min(y));
            b = b.min(x.max(y));
            if a > b {
                return None;
            }
        }
    }
    Some((a, b))
}
impl Ray {
    pub fn at(self, t: f64) -> V {
        self.o + self.d * t
    }
    pub fn transformed(self, m: M) -> Self {
        Self {
            o: m.transform_point3(self.o),
            d: m.transform_vector3(self.d),
        }
    }
}
impl Hit {
    fn consider(self, best: &mut Option<Self>) {
        if self.t >= 0. && best.is_none_or(|b| (self.t, self.id) < (b.t, b.id)) {
            *best = Some(self)
        }
    }
    fn facing(self, r: Ray) -> (V, V) {
        let orient = |n: V| if n.dot(r.d) > 0. { -n } else { n };
        (orient(self.n), orient(self.geo) * EPS)
    }
}
impl Shape {
    /// Infinite, open unit cylinder.
    pub fn cylinder() -> Self {
        Self::Axial {
            cone: false,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            closed: false,
        }
    }
    /// Unnormalized object-space normal. Supply barycentric coordinates on smooth faces.
    pub fn local_normal(self, p: V, uv: Option<[f64; 2]>) -> V {
        match self {
            Self::Sphere => p,
            Self::Plane => V::Y,
            Self::Cube => {
                let mut n = V::ZERO;
                let i = p.abs().max_position();
                n[i] = p[i].signum();
                n
            }
            Self::Face(q) => {
                if let (Some([a, b, c]), Some([u, v])) = (q.normals, uv) {
                    let n = a * (1. - u - v) + b * u + c * v;
                    if n == V::ZERO { q.normal } else { n }
                } else {
                    q.normal
                }
            }
            Self::Axial {
                cone,
                min,
                max,
                closed,
            } => {
                let r = p.x.hypot(p.z);
                if closed && r < if cone { p.y.abs() } else { 1. } {
                    if (p.y - max).abs() < EPS {
                        return V::Y;
                    }
                    if (p.y - min).abs() < EPS {
                        return -V::Y;
                    }
                }
                v(
                    p.x,
                    if cone {
                        if p.y > 0. { -r } else { r }
                    } else {
                        0.
                    },
                    p.z,
                )
            }
        }
    }
}
impl Object {
    pub fn normal_at(&self, p: V, uv: Option<[f64; 2]>) -> V {
        self.normal
            .transform_vector3(self.shape.local_normal(self.inv.transform_point3(p), uv))
            .normalize_or_zero()
    }
    pub fn color_at(&self, p: V) -> V {
        let local = self.inv.transform_point3(p);
        if let Some(tex) = &self.texture {
            return tex.at(self.material.pattern_inverse.transform_point3(local));
        }
        self.material.at(local)
    }

    pub fn new(shape: Shape, m: M, material: Material) -> Self {
        let inv = m.inverse();
        Self {
            managed: false,
            casts_shadow: true,
            texture: None,
            shape,
            material,
            inv,
            normal: inv.transpose(),
        }
    }
    fn hits(&self, id: usize, r: Ray, out: &mut Vec<Hit>) {
        let Ray { o, d } = r.transformed(self.inv);
        let normal = |n| self.normal.transform_vector3(n).normalize_or_zero();
        let mut emit = |t, n, g| {
            out.push(Hit {
                t,
                id,
                n: normal(n),
                geo: normal(g),
                barycentric: None,
            })
        };
        match self.shape {
            Shape::Plane => {
                if d.y.abs() >= EPS {
                    emit(-o.y / d.y, V::Y, V::Y)
                }
            }
            Shape::Cube => {
                if let Some((a, b)) = slab(o, d, -V::ONE, V::ONE) {
                    for t in [a, b] {
                        let p = o + d * t;
                        let n = self.shape.local_normal(p, None);
                        emit(t, n, n)
                    }
                }
            }
            Shape::Face(q) => {
                let h = d.cross(q.f);
                let det = q.e.dot(h);
                if det.abs() < EPS {
                    return;
                }
                let s = o - q.a;
                let u = s.dot(h) / det;
                let k = s.cross(q.e);
                let w = d.dot(k) / det;
                if u >= 0. && w >= 0. && u + w <= 1. {
                    let n = self.shape.local_normal(V::ZERO, Some([u, w]));
                    emit(q.f.dot(k) / det, n, q.normal);
                    out.last_mut().unwrap().barycentric = Some([u, w]);
                }
            }
            shape => {
                let (factor, radius, min, max, closed) = match shape {
                    Shape::Axial {
                        cone,
                        min,
                        max,
                        closed,
                    } => (
                        if cone { -1. } else { 0. },
                        if cone { 0. } else { 1. },
                        min,
                        max,
                        closed,
                    ),
                    _ => (1., 1., f64::NEG_INFINITY, f64::INFINITY, false),
                };
                let scale = v(1., factor, 1.);
                if closed && d.y != 0. {
                    for (y, n) in [(min, -V::Y), (max, V::Y)] {
                        let t = (y - o.y) / d.y;
                        let p = o + t * d;
                        if p.x * p.x + p.z * p.z <= radius - factor * y * y {
                            emit(t, n, n)
                        }
                    }
                }
                let a = d.dot(scale * d);
                let b = o.dot(scale * d);
                let c = o.dot(scale * o) - radius;
                let disc = b * b - a * c;
                let mut root = |t: f64| {
                    let p = o + d * t;
                    if p.y > min && p.y < max {
                        let n = p * scale;
                        emit(t, n, n)
                    }
                };
                if a.abs() < 1e-14 {
                    if b != 0. {
                        root(-c / (2. * b))
                    }
                } else if disc >= 0. {
                    root((-b - disc.sqrt()) / a);
                    root((-b + disc.sqrt()) / a)
                }
            }
        }
    }
}
#[derive(Default)]
pub struct World {
    roots: Vec<bounds::Branch>,
    standalone: Vec<usize>,
    pub emitters: Vec<area::AreaLight>,
    pub skybox: Option<texture::Texture>,
    pub air: Option<noir::Air>,
    tree: Option<bvh::Node>,
    infinite: Vec<usize>,
    pub objects: Vec<Object>,
    pub lights: Vec<(V, V)>,
}
pub fn schlick(mut cos: f64, n1: f64, n2: f64) -> f64 {
    if n1 > n2 {
        let s = (n1 / n2).powi(2) * (1. - cos * cos);
        if s > 1. {
            return 1.;
        }
        cos = (1. - s).sqrt()
    }
    let r = ((n1 - n2) / (n1 + n2)).powi(2);
    r + (1. - r) * (1. - cos).powi(5)
}
impl World {
    pub fn add(&mut self, s: Shape, m: M, mat: Material) {
        self.tree = None;
        if !self.roots.is_empty() {
            self.standalone.push(self.objects.len())
        }
        self.objects.push(Object::new(s, m, mat))
    }
    pub fn hits(&self, r: Ray) -> Vec<Hit> {
        let mut xs = vec![];
        self.visit(r, f64::INFINITY, |i| {
            self.objects[i].hits(i, r, &mut xs);
            false
        });
        for root in &self.roots {
            root.hits(self, r, &mut xs)
        }
        xs.sort_unstable_by(|a, b| a.t.total_cmp(&b.t).then(a.id.cmp(&b.id)));
        xs
    }
    fn indices(&self, xs: &[Hit], i: usize) -> (f64, f64) {
        let mut stack: Vec<usize> = vec![];
        let index = |stack: &[usize]| stack.last().map_or(1., |&j| self.objects[j].material.index);
        let mut before = 1.;
        for x in &xs[..=i] {
            before = index(&stack);
            if let Some(k) = stack.iter().position(|&id| id == x.id) {
                stack.remove(k);
            } else {
                stack.push(x.id)
            }
        }
        (before, index(&stack))
    }
    pub fn trace(&self, r: Ray, depth: u32) -> V {
        let mut scratch = Vec::new();
        let mut best: Option<Hit> = None;
        self.visit(r, f64::MAX, |id| {
            scratch.clear();
            self.objects[id].hits(id, r, &mut scratch);
            for &h in &scratch {
                h.consider(&mut best);
            }
            false
        });
        for root in &self.roots {
            scratch.clear();
            root.hits(self, r, &mut scratch);
            for &h in &scratch {
                h.consider(&mut best)
            }
        }
        let Some(h) = best else {
            if let Some(tex) = &self.skybox {
                return tex.at(r.d);
            }
            return self.air.map_or(V::ZERO, |air| air.sky(r.d));
        };
        let o = &self.objects[h.id];
        let m = o.material;
        let (n, delta) = h.facing(r);
        let p = r.at(h.t);
        let above = p + delta;
        let base = o.color_at(above);
        let n = if matches!(m.pattern, Pattern::Wet) {
            noir::ripple(p, n)
        } else {
            n
        };
        let finish = |color| self.air.map_or(color, |air| air.haze(color, h.t));
        let mut color = if self.air.is_some() {
            base * m.ambient
        } else {
            V::ZERO
        };
        if self.air.is_some()
            && m.diffuse == 0.
            && m.specular == 0.
            && m.mirror == 0.
            && m.transparency == 0.
        {
            return finish(color);
        }
        for &(pos, intensity) in &self.lights {
            let l = pos - above;
            let d = l.normalize();
            if self.air.is_none() {
                color += base * intensity * m.ambient;
            }
            if n.dot(d) < 0. || self.shadow(Ray { o: above, d }, l.length()) {
                continue;
            }
            color += intensity
                * (base * m.diffuse * n.dot(d)
                    + V::splat(m.specular * d.reflect(n).dot(r.d).max(0.).powf(m.shine)))
        }
        for light in &self.emitters {
            if self.air.is_none() {
                color += base * m.ambient * light.intensity
            }
            let visibility = light.intensity_at(self, above);
            if visibility == 0. {
                continue;
            }
            let mut sum = V::ZERO;
            for q in light.points(above) {
                let d = (q - above).normalize_or_zero();
                if n.dot(d) >= 0. {
                    sum += base * m.diffuse * n.dot(d)
                        + V::splat(m.specular * d.reflect(n).dot(r.d).max(0.).powf(m.shine))
                }
            }
            color += light.intensity * sum * (visibility / light.samples() as f64)
        }
        if depth == 0 {
            return finish(color);
        }
        let mut weight = 1.;
        if m.transparency > 0. {
            let xs = self.hits(r);
            let i = xs
                .iter()
                .position(|x| x.t >= 0.)
                .expect("transparent surface was hit");
            let (a, b) = self.indices(&xs, i);
            let cos = -n.dot(r.d);
            let ratio = a / b;
            let s = ratio * ratio * (1. - cos * cos);
            if m.mirror > 0. {
                weight = schlick(cos, a, b)
            }
            if s <= 1. {
                let d = r.d * ratio + n * (ratio * cos - (1. - s).sqrt());
                color += self.trace(Ray { o: p - delta, d }, depth - 1)
                    * m.transparency
                    * if m.mirror > 0. { 1. - weight } else { 1. }
            }
        }
        if m.mirror > 0. {
            color += self.trace(
                Ray {
                    o: above,
                    d: r.d.reflect(n),
                },
                depth - 1,
            ) * m.mirror
                * weight
        }
        finish(color)
    }
}
/// Hierarchy compiled into world-space instances before BVH construction.
#[derive(Default)]
pub struct Group {
    pub transform: M,
    pub children: Vec<Group>,
    pub shapes: Vec<(Shape, M, Material)>,
}
impl Group {
    pub fn insert(&self, world: &mut World, parent: M) {
        let transform = parent * self.transform;
        for &(shape, local, material) in &self.shapes {
            world.add(shape, transform * local, material)
        }
        for child in &self.children {
            child.insert(world, transform)
        }
    }
}
/// Perspective camera with a Y-up view.
pub struct Camera {
    pub eye: V,
    pub target: V,
    pub fov: f64,
}
/// Book convention, retaining the scale of the cross product.
pub fn view_transform(eye: V, target: V, up: V) -> M {
    let f = (target - eye).normalize();
    let l = f.cross(up.normalize());
    let u = l.cross(f);
    M::from_cols(
        l.extend(0.),
        u.extend(0.),
        (-f).extend(0.),
        V::ZERO.extend(1.),
    )
    .transpose()
        * M::from_translation(-eye)
}
impl Camera {
    pub fn pixel_size(&self, width: usize, height: usize) -> f64 {
        2. * (self.fov / 2.).tan() / width.max(height) as f64
    }
    fn axes(&self) -> (V, V, V) {
        let forward = (self.target - self.eye).normalize();
        let axis = forward.cross(V::Y);
        let left = axis / axis.length_squared();
        (forward, left, left.cross(forward))
    }
    /// Perspective ray through a continuous pixel position, measured from the top left.
    pub fn ray(&self, width: usize, height: usize, x: f64, y: f64) -> Ray {
        let (f, l, u) = self.axes();
        Ray {
            o: self.eye,
            d: (f
                + (l * (width as f64 / 2. - x) + u * (height as f64 / 2. - y))
                    * self.pixel_size(width, height))
            .normalize(),
        }
    }

    pub fn render(
        &self,
        w: &World,
        width: usize,
        height: usize,
        samples: usize,
        depth: u32,
    ) -> Vec<V> {
        self.render_progress(w, width, height, samples, depth, |_| {})
    }
    /// Invoke a thread-safe callback with each completed scanline index.
    pub fn render_progress(
        &self,
        w: &World,
        width: usize,
        height: usize,
        samples: usize,
        depth: u32,
        progress: impl Fn(usize) + Sync,
    ) -> Vec<V> {
        let (forward, left, up) = self.axes();
        let step = self.pixel_size(width, height);
        let mut frame = vec![V::ZERO; width * height];
        frame
            .par_chunks_mut(width)
            .enumerate()
            .for_each(|(row, pixels)| {
                for (column, pixel) in pixels.iter_mut().enumerate() {
                    let i = row * width + column;
                    let mut c = V::ZERO;
                    for j in 0..samples {
                        let side = (samples as f64).sqrt().ceil() as usize;
                        let (sx, sy) = if side * side == samples {
                            ((j % side) as f64, (j / side) as f64)
                        } else {
                            let offset = (j as f64 + 0.5) / samples as f64;
                            (
                                offset * side as f64 - 0.5,
                                ((offset + 0.5).fract()) * side as f64 - 0.5,
                            )
                        };
                        let x = width as f64 / 2. - (i % width) as f64 - (sx + 0.5) / side as f64;
                        let y = height as f64 / 2. - (i / width) as f64 - (sy + 0.5) / side as f64;
                        let d = (forward + (left * x + up * y) * step).normalize();
                        c += w.trace(Ray { o: self.eye, d }, depth)
                    }
                    *pixel = c / samples as f64;
                }
                progress(row);
            });
        frame
    }
}
/// Encode a linear framebuffer with 4:4:4 sampling.
pub fn jpeg(
    frame: &[V],
    w: u16,
    h: u16,
    quality: u8,
    gamma: bool,
    tone: bool,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    if frame.len() != w as usize * h as usize || !(1..=100).contains(&quality) {
        return Err("invalid framebuffer or quality".into());
    }
    let rgb: Vec<_> = frame
        .iter()
        .flat_map(|p| {
            p.to_array().map(|x| {
                let x = x.max(0.);
                let x = if tone { x / (1. + x) } else { x };
                let x = if gamma { x.powf(1. / 2.2) } else { x };
                (255. * x).round() as u8
            })
        })
        .collect();
    let mut bytes = vec![];
    let mut encoder = jpeg_encoder::Encoder::new(&mut bytes, quality);
    encoder.set_sampling_factor(jpeg_encoder::SamplingFactor::F_1_1);
    encoder.encode(&rgb, w, h, jpeg_encoder::ColorType::Rgb)?;
    Ok(bytes)
}
pub fn validate_jpeg(bytes: &[u8], w: u16, h: u16) -> Result<(), Box<dyn std::error::Error>> {
    let mut decoder = jpeg_decoder::Decoder::new(bytes);
    if decoder.decode()?.len() != w as usize * h as usize * 3
        || decoder.info().map(|i| (i.width, i.height)) != Some((w, h))
    {
        return Err("JPEG validation failed".into());
    }
    Ok(())
}
pub fn teapot(input: &str) -> Result<(World, Camera), String> {
    let mut w = World::default();
    w.lights.push((v(-4., 7., -5.), V::ONE));
    w.add(
        Shape::Plane,
        M::IDENTITY,
        Material {
            color: v(0.78, 0.69, 0.56),
            specular: 0.,
            mirror: 0.18,
            ..Default::default()
        },
    );
    let mat = Material {
        color: v(0.08, 0.58, 0.62),
        diffuse: 0.7,
        specular: 0.85,
        shine: 100.,
        ..Default::default()
    };
    for f in obj::parse(input, true)? {
        w.add(
            Shape::Face(Triangle::new(f.points, f.normals)),
            M::from_rotation_x(-std::f64::consts::FRAC_PI_2) * M::from_scale(V::splat(0.1)),
            mat,
        )
    }
    Ok((
        w,
        Camera {
            eye: v(0., 2.4, -4.4),
            target: v(0., 0.8, 0.),
            fov: std::f64::consts::FRAC_PI_3,
        },
    ))
}

#[path = "../render/render_epsilon.rs"]
pub mod epsilon;

pub mod folio;
pub mod preview;
#[cfg(test)]
mod spec;

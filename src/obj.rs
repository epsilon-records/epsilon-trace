//! Indexed OBJ polygons with per-corner attributes.
use super::*;
use std::collections::HashMap;
#[derive(Clone, Debug)]
pub struct Face {
    pub points: [V; 3],
    pub normals: Option<[V; 3]>,
    pub uv: [Option<V>; 3],
    pub groups: Vec<String>,
    pub object: String,
    pub smoothing: u32,
    pub material: Option<String>,
}
fn ears(p: &[V], warped: bool) -> Result<Vec<[usize; 3]>, String> {
    let size = p.iter().map(|x| x.distance(p[0])).fold(0., f64::max);
    let q: Vec<_> = p.iter().map(|x| (*x - p[0]) / size).collect();
    let mut ids: Vec<_> = (0..q.len()).collect();
    let area: V = ids.iter().map(|&i| q[i].cross(q[(i + 1) % q.len()])).sum();
    if !area.is_finite() || area.length() < 1e-12 {
        return Err("degenerate polygon".into());
    }
    let n = area.normalize();
    if q.iter().any(|x| x.dot(n).abs() > 1e-7) {
        return if warped && q.len() == 4 {
            Ok(vec![[0, 1, 2], [0, 2, 3]])
        } else {
            Err("nonplanar".into())
        };
    }
    let turn = |a: usize, b: usize, c: usize| (q[b] - q[a]).cross(q[c] - q[a]).dot(n);
    for &a in &ids {
        let b = (a + 1) % q.len();
        for &c in &ids {
            let d = (c + 1) % q.len();
            if (c != a
                && c != b
                && turn(a, b, c).abs() <= 1e-12
                && (q[c] - q[a]).dot(q[c] - q[b]) <= 1e-12)
                || (turn(a, b, c) * turn(a, b, d) < 0. && turn(c, d, a) * turn(c, d, b) < 0.)
            {
                return Err("intersecting polygon".into());
            }
        }
    }
    let mut out = vec![];
    while ids.len() > 3 {
        let len = ids.len();
        let mut found = false;
        for i in 0..len {
            let [a, b, c] = [i, i + 1, i + 2].map(|j| ids[j % len]);
            if turn(a, b, c) > 1e-12
                && !ids.iter().any(|&k| {
                    ![a, b, c].contains(&k)
                        && turn(a, b, k).min(turn(b, c, k)).min(turn(c, a, k)) >= -1e-12
                })
            {
                out.push([a, b, c]);
                ids.remove((i + 1) % len);
                found = true;
                break;
            }
        }
        if !found {
            return Err("invalid ear".into());
        }
    }
    out.push([ids[0], ids[1], ids[2]]);
    Ok(out)
}
fn index(s: &str, len: usize) -> Result<usize, String> {
    let i = s.parse::<isize>().map_err(|_| "invalid index")?;
    let j = if i < 0 { len as isize + i } else { i - 1 };
    if j < 0 || j as usize >= len {
        return Err("index out of range".into());
    }
    Ok(j as usize)
}
/// Parsed source attributes, including values not referenced by any face.
pub struct Model {
    pub positions: Vec<V>,
    pub normals: Vec<V>,
    pub textures: Vec<V>,
    pub faces: Vec<Face>,
    pub ignored: usize,
}
impl Model {
    /// Attach each triangle once regardless of named group membership.
    pub fn group(&self, material: Material) -> Group {
        Group {
            shapes: self
                .faces
                .iter()
                .map(|f| {
                    (
                        Shape::Face(Triangle::new(f.points, f.normals)),
                        M::IDENTITY,
                        material,
                    )
                })
                .collect(),
            ..Group::default()
        }
    }
}
pub fn parse(input: &str, warped: bool) -> Result<Vec<Face>, String> {
    Ok(load(input, warped)?.faces)
}
/// Set warped only for models requiring fixed-diagonal quad subdivision.
pub fn load(input: &str, warped: bool) -> Result<Model, String> {
    let mut ignored = 0;
    let (mut points, mut normals, mut uv) = (vec![], vec![], vec![]);
    let mut groups = Vec::new();
    let mut object = String::new();
    let mut smoothing = 0;
    let mut material = None;
    let mut faces = vec![];
    let mut sums = HashMap::new();
    let mut pending = String::new();
    for (line, raw) in input.lines().enumerate() {
        let raw = raw.split('#').next().unwrap_or("").trim_end();
        if let Some(part) = raw.strip_suffix('\\') {
            pending.push_str(part);
            pending.push(' ');
            continue;
        }
        pending.push_str(raw);
        let fields: Vec<_> = pending.split_whitespace().collect();
        if let Some((&key, args)) = fields.split_first() {
            (|| -> Result<(), String> {
                match key {
                    "v" | "vn" | "vt" => {
                        if args.is_empty() || args.len() > 3 || (key != "vt" && args.len() != 3) {
                            return Err("coordinate count".into());
                        }
                        let mut p = V::ZERO;
                        for (i, x) in args.iter().enumerate() {
                            p[i] = x.parse().map_err(|_| "invalid number")?
                        }
                        if !p.is_finite() || key == "vn" && p == V::ZERO {
                            return Err("invalid vector".into());
                        }
                        match key {
                            "v" => points.push(p),
                            "vn" => normals.push(p),
                            _ => uv.push(p),
                        }
                    }
                    "o" => {
                        if args.is_empty() {
                            return Err("object name".into());
                        }
                        object = args.join(" ")
                    }
                    "g" => groups = args.iter().map(|s| s.to_string()).collect(),
                    "s" => {
                        smoothing = match args {
                            ["on"] => 1,
                            ["off"] => 0,
                            [n] => n.parse().map_err(|_| "invalid smoothing")?,
                            _ => return Err("smoothing".into()),
                        }
                    }
                    "usemtl" => material = Some(args.join(" ")),
                    "f" => {
                        if args.len() < 3 {
                            return Err("short face".into());
                        }
                        let mut refs = vec![];
                        for t in args {
                            let f: Vec<_> = t.split('/').collect();
                            if f.len() > 3 || t.ends_with('/') {
                                return Err("face syntax".into());
                            }
                            let i = index(f[0], points.len())?;
                            let u = f
                                .get(1)
                                .filter(|x| !x.is_empty())
                                .map(|x| index(x, uv.len()).map(|j| uv[j]))
                                .transpose()?;
                            let n = f
                                .get(2)
                                .map(|x| index(x, normals.len()).map(|j| normals[j]))
                                .transpose()?;
                            refs.push((i, u, n))
                        }
                        let p: Vec<_> = refs.iter().map(|r| points[r.0]).collect();
                        for tri in ears(&p, warped)? {
                            let ids = tri.map(|j| refs[j].0);
                            let pts = ids.map(|j| points[j]);
                            let [a, b, c] = pts;
                            let cross = (b - a).cross(c - a);
                            if cross == V::ZERO {
                                return Err("degenerate triangle".into());
                            }
                            if smoothing > 0 {
                                for i in ids {
                                    *sums
                                        .entry((object.clone(), smoothing, i))
                                        .or_insert(V::ZERO) += cross
                                }
                            }
                            let ns = tri.map(|j| refs[j].2.unwrap_or(V::ZERO));
                            faces.push((
                                Face {
                                    points: pts,
                                    normals: (smoothing > 0 || ns != [V::ZERO; 3]).then_some(ns),
                                    uv: tri.map(|j| refs[j].1),
                                    groups: groups.clone(),
                                    object: object.clone(),
                                    smoothing,
                                    material: material.clone(),
                                },
                                ids,
                            ))
                        }
                    }
                    _ => ignored += 1,
                };
                Ok(())
            })()
            .map_err(|e| format!("line {}: {e}", line + 1))?
        }
        pending.clear()
    }
    if !pending.is_empty() {
        return Err("unfinished continuation".into());
    }
    let faces = faces
        .into_iter()
        .map(|(mut f, ids)| {
            if let Some(ns) = &mut f.normals {
                for (i, n) in ns.iter_mut().enumerate() {
                    if *n == V::ZERO {
                        let [a, b, c] = f.points;
                        *n = sums
                            .get(&(f.object.clone(), f.smoothing, ids[i]))
                            .and_then(|v| v.try_normalize())
                            .unwrap_or_else(|| (b - a).cross(c - a).normalize())
                    }
                }
            }
            f
        })
        .collect();
    Ok(Model {
        positions: points,
        normals,
        textures: uv,
        faces,
        ignored,
    })
}

/// Diffuse Wavefront subset. The caller supplies image data, never implicit file access.
pub fn textured(
    input: &str,
    mtl: &str,
    images: &HashMap<String, texture::Image>,
) -> Result<bounds::Node, String> {
    let mut library = HashMap::new();
    let mut current = None;
    for line in mtl.lines() {
        let fields: Vec<_> = line.split('#').next().unwrap().split_whitespace().collect();
        match fields.as_slice() {
            ["newmtl", name] => current = Some(library.entry(*name).or_insert((V::ONE, None))),
            ["Kd", r, g, b] => {
                let number = |x: &str| {
                    x.parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .ok_or("bad Kd")
                };
                current.as_mut().ok_or("missing newmtl")?.0 = v(number(r)?, number(g)?, number(b)?)
            }
            ["map_Kd", path] => {
                current.as_mut().ok_or("missing newmtl")?.1 =
                    Some(images.get(*path).ok_or("missing diffuse map")?)
            }
            ["map_Kd" | "Kd" | "newmtl", ..] => {
                return Err("unsupported diffuse material syntax".into());
            }
            _ => (),
        }
    }
    let mut nodes = vec![];
    for f in parse(input, true)? {
        let &(color, map) = library
            .get(f.material.as_deref().ok_or("missing usemtl")?)
            .ok_or("unknown material")?;
        let t = Triangle::new(f.points, f.normals);
        let mut object = Object::new(
            Shape::Face(t),
            M::IDENTITY,
            Material {
                color,
                ..Default::default()
            },
        );
        if let Some(im) = map {
            let [Some(a), Some(b), Some(c)] = f.uv else {
                return Err("missing vt".into());
            };
            let inverse = M::from_cols(
                t.e.extend(0.),
                t.f.extend(0.),
                t.normal.extend(0.),
                t.a.extend(1.),
            )
            .inverse();
            object.texture = Some(texture::Texture::Triangle(Box::new(texture::TriangleMap {
                inverse,
                uv: [a, b, c],
                tint: color,
                image: im.clone(),
            })))
        }
        nodes.push(bounds::Node::Leaf(Box::new(object)))
    }
    Ok(bounds::Node::Group(nodes))
}

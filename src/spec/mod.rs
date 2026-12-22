//! One independently executable check per expanded non-PPM Behave case.
use super::*;
use std::f64::consts::{FRAC_1_SQRT_2 as K, PI};
const I: M = M::IDENTITY;
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < EPS, "{a} != {b}")
}
fn vec_near(a: V, b: V) {
    assert!(a.abs_diff_eq(b, EPS), "{a:?} != {b:?}")
}
fn xyz() -> V {
    v(1., 2., 3.)
}
fn s(x: f64, y: f64, z: f64) -> M {
    M::from_scale(v(x, y, z))
}
fn splat(x: f64) -> M {
    M::from_scale(V::splat(x))
}
fn t(x: f64, y: f64, z: f64) -> M {
    M::from_translation(v(x, y, z))
}
fn ray(o: V, d: V) -> Ray {
    Ray { o, d }
}
fn mat() -> Material {
    Material::default()
}
fn default_world() -> World {
    let mut w = World::default();
    w.lights.push((v(-10., 10., -10.), V::ONE));
    w.add(
        Shape::Sphere,
        I,
        Material {
            color: v(0.8, 1., 0.6),
            diffuse: 0.7,
            specular: 0.2,
            ..mat()
        },
    );
    w.add(Shape::Sphere, splat(0.5), mat());
    w
}
fn from_eye() -> Ray {
    ray(-5. * V::Z, V::Z)
}
fn hits(shape: Shape, r: Ray) -> Vec<Hit> {
    let mut w = World::default();
    w.add(shape, I, mat());
    w.hits(r)
}
const TRI: [V; 3] = [V::Y, V::NEG_X, V::X];
fn compile(g: Group) -> World {
    let mut w = World::default();
    g.insert(&mut w, I);
    w
}
fn sphere(m: M) -> Object {
    Object::new(Shape::Sphere, m, mat())
}
fn glass() -> Material {
    Material {
        transparency: 1.,
        index: 1.5,
        ..mat()
    }
}
mod camera;
mod canvas;
mod cones;
mod cubes;
mod cylinders;
mod groups;
mod intersections;
mod lights;
mod materials;
mod matrices;
mod obj_file;
mod patterns;
mod planes;
mod rays;
mod shapes;
mod smooth_triangles;
mod spheres;
mod transformations;
mod triangles;
mod tuples;
mod world;

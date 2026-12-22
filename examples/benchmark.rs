use ray_tracer::{Camera, M, Material, Shape, V, World, v};
use std::{env, fs, time::Instant};
fn main() {
    let args: Vec<_> = env::args().collect();
    let n: usize = args[2].parse().unwrap();
    let mut w = World::default();
    w.lights.push((v(3., 5., 0.), V::ONE));
    for row in fs::read_to_string(&args[1]).unwrap().lines() {
        let p: Vec<f64> = row.split_whitespace().map(|x| x.parse().unwrap()).collect();
        let (shape, transform) = if p.len() == 12 {
            (
                Shape::Face(ray_tracer::Triangle::new(
                    [
                        V::from_slice(&p),
                        V::from_slice(&p[6..]),
                        V::from_slice(&p[9..]),
                    ],
                    None,
                )),
                M::IDENTITY,
            )
        } else {
            (Shape::Sphere, M::from_translation(V::from_slice(&p)))
        };
        w.add(
            shape,
            transform,
            Material {
                color: V::from_slice(&p[3..]),
                specular: 0.,
                mirror: if p.len() == 9 { p[6] } else { 0. },
                transparency: if p.len() == 9 { p[7] } else { 0. },
                index: if p.len() == 9 { p[8] } else { 1. },
                ..Default::default()
            },
        );
    }
    if args.get(3).is_some_and(|x| x == "tree") {
        w.accelerate();
    }
    let cam = Camera {
        eye: V::ZERO,
        target: -V::Z,
        fov: std::f64::consts::FRAC_PI_3,
    };
    let start = Instant::now();
    let frame = cam.render(&w, n, n, 1, 4);
    let trace = start.elapsed();
    let encode = Instant::now();
    let mut bytes = format!("P6\n{n} {n}\n255\n").into_bytes();
    for c in frame {
        bytes.extend(c.to_array().map(|x| (255. * x).round() as u8));
    }
    fs::write("out.ppm", bytes).unwrap();
    eprintln!("{} {}", trace.as_secs_f64(), encode.elapsed().as_secs_f64());
}

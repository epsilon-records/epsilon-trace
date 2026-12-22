use criterion::{Criterion, criterion_group, criterion_main};
use ray_tracer::*;
fn bench(c: &mut Criterion) {
    let input = include_str!("../files/teapot-low.obj");
    c.bench_function("parse", |b| b.iter(|| obj::parse(input, true).unwrap()));
    let (mut w, camera) = teapot(input).unwrap();
    let r = Ray {
        o: camera.eye,
        d: (camera.target - camera.eye).normalize(),
    };
    c.bench_function("linear", |b| b.iter(|| w.hits(r)));
    c.bench_function("build", |b| b.iter(|| w.accelerate()));
    c.bench_function("bvh", |b| b.iter(|| w.hits(r)));
}
criterion_group!(benches, bench);
criterion_main!(benches);

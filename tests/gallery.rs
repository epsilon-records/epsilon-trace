use ray_tracer::gallery::gallery;
#[test]
fn python_scenes() {
    let mut failures = Vec::new();
    for name in [
        "planes",
        "patterns",
        "reflections",
        "refractions",
        "groups",
        "cubes",
        "cones",
        "scene",
    ] {
        let (mut w, c) = gallery(name).unwrap();
        w.accelerate();
        let expected = std::fs::read_to_string(format!("tests/{name}.rgb")).unwrap();
        let expected: Vec<f64> = expected
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        assert_eq!(expected.len(), 384);
        let raw = c.render(&w, 16, 8, 1, 4);
        let errors: Vec<_> = raw
            .iter()
            .flat_map(|x| x.to_array())
            .zip(expected)
            .enumerate()
            .filter(|(_, (a, b))| (a - b).abs() > 1e-8)
            .collect();
        if !errors.is_empty() {
            failures.push((name, errors.len(), errors[0]));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
#[test]
fn cathedral_inventory() {
    use ray_tracer::{Shape, epsilon};
    let (mut w, c) = epsilon::epsilon().unwrap();
    let mut counts = [0usize; 7];
    for obj in &w.objects {
        counts[match obj.shape {
            Shape::Sphere => 0,
            Shape::Plane => 1,
            Shape::Cube => 2,
            Shape::Axial { cone: false, .. } => 3,
            Shape::Axial { cone: true, .. } => 4,
            Shape::Face(tri) => {
                if tri.normals.is_some() {
                    5
                } else {
                    6
                }
            }
        }] += 1;
    }
    assert_eq!(counts, [22, 1, 1519, 385, 4, 8856, 24]);
    w.accelerate();
    let frame = c.render(&w, 16, 9, 1, 3);
    assert!(frame.iter().all(|p| p.is_finite()));
    assert!(frame.iter().any(|p| p.max_element() > 0.5));
}

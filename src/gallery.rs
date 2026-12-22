use super::*;
pub fn gallery(name: &str) -> Result<(World, Camera), String> {
    let mut w = World::default();
    w.lights.push((v(-10., 10., -10.), V::ONE));
    let mut c = Camera {
        eye: v(0., 1.5, -5.),
        target: V::Y,
        fov: std::f64::consts::FRAC_PI_3,
    };
    match name {
        "stripes" => {
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    10.0, 0.0, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Stripe,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.0,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.5, 1.0, 0.5, 1.0,
                ]),
                Material {
                    color: v(0.1, 1.0, 0.5),
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 1.5, 0.5, -0.5, 1.0,
                ]),
                Material {
                    color: v(0.5, 1.0, 0.1),
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, -1.5, 0.33,
                    -0.75, 1.0,
                ]),
                Material {
                    color: v(1.0, 1.0, 1.0),
                    second: v(0.0, 0.0, 0.0),
                    pattern: Pattern::Stripe,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
        }
        "cones" => {
            c.fov = std::f64::consts::FRAC_PI_2;
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    0.75, 0.0, 0.0, 0.0, 0.0, 0.75, 0.0, 0.0, 0.0, 0.0, 0.75, 0.0, 0.0, 0.0, 0.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 0.8, 0.1),
                    second: v(0.1, 0.1, 0.85),
                    pattern: Pattern::Checker,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.1,
                    mirror: 0.1,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    0.1767766952966369,
                    0.0,
                    0.17677669529663687,
                    0.0,
                    -0.17677669529663687,
                    1.5308084989341915e-17,
                    0.1767766952966369,
                    0.0,
                    -1.0824450702943665e-17,
                    -0.25,
                    1.0824450702943668e-17,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Stripe,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.1,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    0.1767766952966369,
                    0.0,
                    -0.17677669529663687,
                    0.0,
                    0.17677669529663687,
                    1.5308084989341915e-17,
                    0.1767766952966369,
                    0.0,
                    1.0824450702943665e-17,
                    -0.25,
                    1.0824450702943668e-17,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Stripe,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.1,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.5, 1.0, 0.5, 1.0,
                ]),
                Material {
                    color: v(0.1, 0.1, 0.85),
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.8,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Axial {
                    cone: true,
                    min: -f64::INFINITY,
                    max: f64::INFINITY,
                    closed: false,
                },
                M::from_cols_array(&[
                    0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 1.5, 0.5, -0.5, 1.0,
                ]),
                Material {
                    color: v(0.2, 0.5, 0.7),
                    second: v(0.8, 0.8, 0.2),
                    pattern: Pattern::Ring,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.7,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Cube,
                M::from_cols_array(&[
                    0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, -1.5, 0.33,
                    -0.75, 1.0,
                ]),
                Material {
                    color: v(0.7, 0.5, 0.7),
                    second: v(0.0, 0.8, 0.2),
                    pattern: Pattern::Gradient,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.6,
                    ..Default::default()
                },
            );
        }
        "cubes" => {
            c.fov = std::f64::consts::FRAC_PI_2;
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Checker,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.3,
                    mirror: 0.6,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    7.0710678118654755,
                    0.0,
                    7.071067811865475,
                    0.0,
                    -0.0070710678118654745,
                    6.123233995736766e-19,
                    0.007071067811865476,
                    0.0,
                    -4.3297802811774657e-16,
                    -10.0,
                    4.329780281177467e-16,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Stripe,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.7,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    7.0710678118654755,
                    0.0,
                    -7.071067811865475,
                    0.0,
                    0.0070710678118654745,
                    6.123233995736766e-19,
                    0.007071067811865476,
                    0.0,
                    4.3297802811774657e-16,
                    -10.0,
                    4.329780281177467e-16,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Stripe,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.7,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.5, 1.0, 0.5, 1.0,
                ]),
                Material {
                    color: v(0.2, 0.5, 0.7),
                    second: v(0.8, 0.8, 0.2),
                    pattern: Pattern::Checker,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.1,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Cube,
                M::from_cols_array(&[
                    0.5, 0.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 1.5, 0.5, -0.5, 1.0,
                ]),
                Material {
                    color: v(0.2, 0.5, 0.7),
                    second: v(0.8, 0.8, 0.2),
                    pattern: Pattern::Ring,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.15,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Cube,
                M::from_cols_array(&[
                    0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, -1.5, 0.33,
                    -0.75, 1.0,
                ]),
                Material {
                    color: v(0.7, 0.5, 0.7),
                    second: v(0.0, 0.8, 0.2),
                    pattern: Pattern::Gradient,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.1,
                    ..Default::default()
                },
            );
        }
        "groups" => {
            c.fov = std::f64::consts::FRAC_PI_2;
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.25, 0.0, 0.0, 0.0, 0.0, 0.25, 0.0, 0.0, 0.0, 0.0, 0.25, 0.0, 0.0, 0.0, -1.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 1.0, 1.0),
                    ..Default::default()
                },
            );
            w.add(
                Shape::Axial {
                    cone: false,
                    min: 0.0,
                    max: 1.0,
                    closed: false,
                },
                M::from_cols_array(&[
                    1.3257190484061336e-17,
                    -0.25,
                    7.654042494670956e-18,
                    0.0,
                    0.8660254037844387,
                    6.123233995736766e-17,
                    0.49999999999999994,
                    0.0,
                    -0.12499999999999999,
                    0.0,
                    0.21650635094610968,
                    0.0,
                    0.0,
                    0.0,
                    -1.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 1.0, 1.0),
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.12500000000000003,
                    0.0,
                    -0.21650635094610965,
                    0.0,
                    0.0,
                    0.25,
                    0.0,
                    0.0,
                    0.21650635094610965,
                    0.0,
                    0.12500000000000003,
                    0.0,
                    -0.8660254037844386,
                    0.0,
                    -0.5000000000000001,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 1.0, 1.0),
                    ..Default::default()
                },
            );
            w.add(
                Shape::Axial {
                    cone: false,
                    min: 0.0,
                    max: 1.0,
                    closed: false,
                },
                M::from_cols_array(&[
                    1.3257190484061336e-17,
                    -0.25,
                    -7.654042494670956e-18,
                    0.0,
                    0.8660254037844387,
                    6.123233995736766e-17,
                    -0.5,
                    0.0,
                    0.125,
                    0.0,
                    0.21650635094610968,
                    0.0,
                    -0.8660254037844386,
                    0.0,
                    -0.5000000000000001,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 1.0, 1.0),
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    -0.12499999999999994,
                    0.0,
                    -0.21650635094610968,
                    0.0,
                    0.0,
                    0.25,
                    0.0,
                    0.0,
                    0.21650635094610968,
                    0.0,
                    -0.12499999999999994,
                    0.0,
                    -0.8660254037844387,
                    0.0,
                    0.4999999999999998,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 1.0, 1.0),
                    ..Default::default()
                },
            );
            w.add(
                Shape::Axial {
                    cone: false,
                    min: 0.0,
                    max: 1.0,
                    closed: false,
                },
                M::from_cols_array(&[
                    2.311115933264683e-33,
                    -0.25,
                    -1.5308084989341912e-17,
                    0.0,
                    1.1102230246251565e-16,
                    6.123233995736766e-17,
                    -1.0,
                    0.0,
                    0.25,
                    0.0,
                    2.7755575615628914e-17,
                    0.0,
                    -0.8660254037844387,
                    0.0,
                    0.4999999999999998,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 1.0, 1.0),
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    -0.25,
                    0.0,
                    -3.061616997868383e-17,
                    0.0,
                    0.0,
                    0.25,
                    0.0,
                    0.0,
                    3.061616997868383e-17,
                    0.0,
                    -0.25,
                    0.0,
                    -1.2246467991473532e-16,
                    0.0,
                    1.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 1.0, 1.0),
                    ..Default::default()
                },
            );
            w.add(
                Shape::Axial {
                    cone: false,
                    min: 0.0,
                    max: 1.0,
                    closed: false,
                },
                M::from_cols_array(&[
                    -1.3257190484061335e-17,
                    -0.25,
                    -7.654042494670958e-18,
                    0.0,
                    -0.8660254037844386,
                    6.123233995736766e-17,
                    -0.5,
                    0.0,
                    0.125,
                    0.0,
                    -0.21650635094610965,
                    0.0,
                    -1.2246467991473532e-16,
                    0.0,
                    1.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 1.0, 1.0),
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    -0.1250000000000001,
                    0.0,
                    0.2165063509461096,
                    0.0,
                    0.0,
                    0.25,
                    0.0,
                    0.0,
                    -0.2165063509461096,
                    0.0,
                    -0.1250000000000001,
                    0.0,
                    0.8660254037844384,
                    0.0,
                    0.5000000000000004,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 1.0, 1.0),
                    ..Default::default()
                },
            );
            w.add(
                Shape::Axial {
                    cone: false,
                    min: 0.0,
                    max: 1.0,
                    closed: false,
                },
                M::from_cols_array(&[
                    -1.325719048406134e-17,
                    -0.25,
                    7.654042494670951e-18,
                    0.0,
                    -0.8660254037844388,
                    6.123233995736766e-17,
                    0.4999999999999996,
                    0.0,
                    -0.1249999999999999,
                    0.0,
                    -0.2165063509461097,
                    0.0,
                    0.8660254037844384,
                    0.0,
                    0.5000000000000004,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 1.0, 1.0),
                    ..Default::default()
                },
            );
        }
        "patterns" => {
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    10.0, 0.0, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Checker,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.1,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    std::f64::consts::FRAC_1_SQRT_2,
                    0.0,
                    0.7071067811865475,
                    0.0,
                    -0.7071067811865475,
                    6.123233995736766e-17,
                    std::f64::consts::FRAC_1_SQRT_2,
                    0.0,
                    -4.329780281177466e-17,
                    -1.0,
                    4.329780281177467e-17,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Checker,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.1,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    std::f64::consts::FRAC_1_SQRT_2,
                    0.0,
                    -0.7071067811865475,
                    0.0,
                    0.7071067811865475,
                    6.123233995736766e-17,
                    std::f64::consts::FRAC_1_SQRT_2,
                    0.0,
                    4.329780281177466e-17,
                    -1.0,
                    4.329780281177467e-17,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Checker,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.1,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.5, 1.0, 0.5, 1.0,
                ]),
                Material {
                    color: v(0.2, 0.5, 0.7),
                    second: v(0.8, 0.8, 0.2),
                    pattern: Pattern::Checker,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 1.5, 0.5, -0.5, 1.0,
                ]),
                Material {
                    color: v(0.2, 0.5, 0.7),
                    second: v(0.8, 0.8, 0.2),
                    pattern: Pattern::Ring,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, -1.5, 0.33,
                    -0.75, 1.0,
                ]),
                Material {
                    color: v(0.7, 0.5, 0.7),
                    second: v(0.0, 0.8, 0.2),
                    pattern: Pattern::Gradient,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
        }
        "planes" => {
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    10.0, 0.0, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 0.9, 0.9),
                    specular: 0.0,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.5, 1.0, 0.5, 1.0,
                ]),
                Material {
                    color: v(0.1, 1.0, 0.5),
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 1.5, 0.5, -0.5, 1.0,
                ]),
                Material {
                    color: v(0.5, 1.0, 0.1),
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, -1.5, 0.33,
                    -0.75, 1.0,
                ]),
                Material {
                    color: v(1.0, 0.8, 0.1),
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
        }
        "reflections" => {
            c.fov = std::f64::consts::FRAC_PI_2;
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Checker,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.3,
                    mirror: 0.6,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    7.0710678118654755,
                    0.0,
                    7.071067811865475,
                    0.0,
                    -0.0070710678118654745,
                    6.123233995736766e-19,
                    0.007071067811865476,
                    0.0,
                    -4.3297802811774657e-16,
                    -10.0,
                    4.329780281177467e-16,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Stripe,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.7,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    7.0710678118654755,
                    0.0,
                    -7.071067811865475,
                    0.0,
                    0.0070710678118654745,
                    6.123233995736766e-19,
                    0.007071067811865476,
                    0.0,
                    4.3297802811774657e-16,
                    -10.0,
                    4.329780281177467e-16,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Stripe,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.7,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.5, 1.0, 0.5, 1.0,
                ]),
                Material {
                    color: v(0.2, 0.5, 0.7),
                    second: v(0.8, 0.8, 0.2),
                    pattern: Pattern::Checker,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.1,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.5, 0.0, 0.0, 0.0, 0.0, 1.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 1.5, 0.5, -0.5, 1.0,
                ]),
                Material {
                    color: v(0.2, 0.5, 0.7),
                    second: v(0.8, 0.8, 0.2),
                    pattern: Pattern::Ring,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.15,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, -1.5, 0.33,
                    -0.75, 1.0,
                ]),
                Material {
                    color: v(0.7, 0.5, 0.7),
                    second: v(0.0, 0.8, 0.2),
                    pattern: Pattern::Gradient,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.1,
                    ..Default::default()
                },
            );
        }
        "refractions" => {
            c.fov = std::f64::consts::FRAC_PI_2;
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    0.75, 0.0, 0.0, 0.0, 0.0, 0.75, 0.0, 0.0, 0.0, 0.0, 0.75, 0.0, 0.0, 0.0, 0.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 0.8, 0.1),
                    second: v(0.1, 0.1, 0.85),
                    pattern: Pattern::Checker,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.1,
                    mirror: 0.1,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    0.1767766952966369,
                    0.0,
                    0.17677669529663687,
                    0.0,
                    -0.17677669529663687,
                    1.5308084989341915e-17,
                    0.1767766952966369,
                    0.0,
                    -1.0824450702943665e-17,
                    -0.25,
                    1.0824450702943668e-17,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Stripe,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.1,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Plane,
                M::from_cols_array(&[
                    0.1767766952966369,
                    0.0,
                    -0.17677669529663687,
                    0.0,
                    0.17677669529663687,
                    1.5308084989341915e-17,
                    0.1767766952966369,
                    0.0,
                    1.0824450702943665e-17,
                    -0.25,
                    1.0824450702943668e-17,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(0.0, 0.0, 0.0),
                    second: v(1.0, 1.0, 1.0),
                    pattern: Pattern::Stripe,
                    pattern_inverse: M::IDENTITY,
                    specular: 0.1,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.5, 1.0, 0.5, 1.0,
                ]),
                Material {
                    color: v(0.1, 0.1, 0.85),
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.9,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 1.5, 0.5, -0.5, 1.0,
                ]),
                Material {
                    color: v(0.2, 0.5, 0.7),
                    second: v(0.8, 0.8, 0.2),
                    pattern: Pattern::Ring,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.4,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, -1.5, 0.33,
                    -0.75, 1.0,
                ]),
                Material {
                    color: v(0.7, 0.5, 0.7),
                    second: v(0.0, 0.8, 0.2),
                    pattern: Pattern::Gradient,
                    pattern_inverse: M::IDENTITY,
                    diffuse: 0.7,
                    specular: 0.3,
                    mirror: 0.4,
                    transparency: 0.1,
                    ..Default::default()
                },
            );
        }
        "scene" => {
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    10.0, 0.0, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 0.9, 0.9),
                    specular: 0.0,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    7.0710678118654755,
                    0.0,
                    7.071067811865475,
                    0.0,
                    -0.0070710678118654745,
                    6.123233995736766e-19,
                    0.007071067811865476,
                    0.0,
                    -4.3297802811774657e-16,
                    -10.0,
                    4.329780281177467e-16,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 0.9, 0.9),
                    specular: 0.0,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    7.0710678118654755,
                    0.0,
                    -7.071067811865475,
                    0.0,
                    0.0070710678118654745,
                    6.123233995736766e-19,
                    0.007071067811865476,
                    0.0,
                    4.3297802811774657e-16,
                    -10.0,
                    4.329780281177467e-16,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 0.9, 0.9),
                    specular: 0.0,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.5, 1.0, 0.5, 1.0,
                ]),
                Material {
                    color: v(0.1, 1.0, 0.5),
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 1.5, 0.5, -0.5, 1.0,
                ]),
                Material {
                    color: v(0.5, 1.0, 0.1),
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, -1.5, 0.33,
                    -0.75, 1.0,
                ]),
                Material {
                    color: v(1.0, 0.8, 0.1),
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
        }
        "shawdows" => {
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    10.0, 0.0, 0.0, 0.0, 0.0, 0.01, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 0.9, 0.9),
                    specular: 0.0,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    7.0710678118654755,
                    0.0,
                    7.071067811865475,
                    0.0,
                    -0.0070710678118654745,
                    6.123233995736766e-19,
                    0.007071067811865476,
                    0.0,
                    -4.3297802811774657e-16,
                    -10.0,
                    4.329780281177467e-16,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 0.9, 0.9),
                    specular: 0.0,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    7.0710678118654755,
                    0.0,
                    -7.071067811865475,
                    0.0,
                    0.0070710678118654745,
                    6.123233995736766e-19,
                    0.007071067811865476,
                    0.0,
                    4.3297802811774657e-16,
                    -10.0,
                    4.329780281177467e-16,
                    0.0,
                    0.0,
                    0.0,
                    5.0,
                    1.0,
                ]),
                Material {
                    color: v(1.0, 0.9, 0.9),
                    specular: 0.0,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.5, 1.0, 0.5, 1.0,
                ]),
                Material {
                    color: v(0.1, 1.0, 0.5),
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 1.5, 0.5, -0.5, 1.0,
                ]),
                Material {
                    color: v(0.5, 1.0, 0.1),
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
            w.add(
                Shape::Sphere,
                M::from_cols_array(&[
                    0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, 0.0, 0.0, 0.0, 0.33, 0.0, -1.5, 0.33,
                    -0.75, 1.0,
                ]),
                Material {
                    color: v(1.0, 0.8, 0.1),
                    diffuse: 0.7,
                    specular: 0.3,
                    ..Default::default()
                },
            );
        }
        "sphere" | "circle" => {
            c.eye = -5. * V::Z;
            c.target = V::ZERO;
            c.fov = 2. * (3.5f64 / 15.).atan();
            let mat = if name == "circle" {
                Material {
                    ambient: 1.,
                    diffuse: 0.,
                    specular: 0.,
                    color: V::X,
                    ..Default::default()
                }
            } else {
                Material {
                    color: v(0.2, 1., 1.),
                    ..Default::default()
                }
            };
            w.add(Shape::Sphere, M::IDENTITY, mat);
        }
        "clock" | "projectile" => (),
        _ => return Err("unknown scene".into()),
    }
    Ok((w, c))
}
pub fn plot(name: &str, width: usize, height: usize) -> Vec<V> {
    let mut pixels = vec![V::ZERO; width * height];
    let mut put = |x: f64, y: f64| {
        if (0.0..1.).contains(&x) && (0.0..1.).contains(&y) {
            pixels[(y * height as f64) as usize * width + (x * width as f64) as usize] = V::X
        }
    };
    if name == "clock" {
        for i in 0..12 {
            let (s, c) = (i as f64 * std::f64::consts::FRAC_PI_6).sin_cos();
            put(0.5 + 0.375 * s, 0.5 - 0.375 * c)
        }
    } else {
        let mut p = V::Y;
        let mut velocity = v(1., 1.8, 0.).normalize() * 11.25;
        for _ in 0..300 {
            put(p.x / 900., 1. - p.y / 550.);
            p += velocity;
            velocity += v(-0.01, -0.1, 0.)
        }
    }
    pixels
}

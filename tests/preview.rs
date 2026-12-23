use ray_tracer::preview::{render, scenes};

#[test]
fn catalog_and_limits() {
    let names: std::collections::HashSet<_> = scenes().collect();
    assert_eq!(names.len(), scenes().count());
    assert!(names.contains("epsilon"));
    for scene in scenes() {
        assert!(ray_tracer::preview::build(scene, None).is_ok(), "{scene}");
    }
    for (scene, w, h) in [("../files", 1, 1), ("sphere", 0, 1), ("sphere", 1, 513)] {
        assert!(render(scene, w, h).is_err());
    }
    let bytes = render("sphere", 24, 12).unwrap();
    ray_tracer::validate_jpeg(&bytes, 24, 12).unwrap();
}

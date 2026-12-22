use ray_tracer::validate_jpeg;

#[test]
fn gallery_pairs() {
    let readme = include_str!("../README.md");
    for name in "circle clock cones cubes groups patterns planes projectile reflections refractions scene shawdows sphere stripes teapot epsilon".split_whitespace(){
let path=format!("images/{name}.jpg");
let prod=std::fs::read(&path).unwrap();
assert_eq!(prod,std::fs::read(format!("docs/{path}")).unwrap(),"{name}");
assert!(readme.contains(&format!("docs/{path}")));
let (width,height)=match name{
"circle"|"sphere"=>(400,400),"clock"=>(600,600),"projectile"=>(900,550),
"teapot"=>(1600,800),"epsilon"=>(3840,2160),_=>(800,400)};
validate_jpeg(&prod,width,height).unwrap();
}
}

#[test]
fn offline_gallery_links() {
    let html = include_str!("../index.html");
    let readme = include_str!("../README.md");
    for (name, title) in ray_tracer::noir::TITLES {
        let path = format!("images/noir/{name}.jpg");
        assert!(html.contains(&format!("href=\"{path}\" data-title=\"{title}\"")));
        assert!(html.contains(&format!("src=\"docs/{path}\"")));
        assert!(readme.contains(&format!("](docs/{path})]({path})")));
        for (suffix, width) in [("", 960), ("-hd", 1920)] {
            let bytes = std::fs::read(format!("docs/images/noir/{name}{suffix}.jpg")).unwrap();
            validate_jpeg(&bytes, width, width / 16 * 9).unwrap();
        }
    }
}

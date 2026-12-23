fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ray_tracer::preview::{render, scenes};
    for id in scenes() {
        println!("{id}");
    }
    std::fs::write("sphere.jpg", render("sphere", 160, 90)?)?;
    Ok(())
}

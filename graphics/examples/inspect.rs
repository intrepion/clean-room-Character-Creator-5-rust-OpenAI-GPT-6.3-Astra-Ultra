//! Render the real studio pipeline on a device into an evidence file.
use graphics::{View, snapshot};
fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("output .png or .glb");
    let mut rigged = false;
    let mut c = engine::Character::default();
    let mut view = View::default();
    for arg in args {
        let (k, v) = arg.split_once('=').unwrap();
        match k {
            "arms" => view.preview = graphics::Preview::OpenArms,
            "greet" => view.preview = graphics::Preview::Greeting,
            "rigged" => rigged = true,
            "blink" => view.preview = graphics::Preview::Blink,
            "smile" => view.preview = graphics::Preview::Smile,
            "body" => view = View::body(),
            "yaw" => view.yaw = v.parse().unwrap(),
            "pitch" => view.pitch = v.parse().unwrap(),
            "zoom" => view.zoom = v.parse().unwrap(),
            "center" => view.center = v.parse().unwrap(),
            "clay" => view.clay = true,
            "light" => view.light = v.parse().unwrap(),
            _ => c.set(k, v.parse().unwrap()).unwrap(),
        }
    }
    if path.ends_with(".glb") {
        std::fs::write(
            &path,
            if rigged {
                graphics::rigged_glb(&c)
            } else {
                graphics::glb(&c)
            },
        )
        .unwrap();
        return;
    }
    let pixels = pollster::block_on(snapshot(&c, &view, 768, 960)).unwrap();
    let mut encoder = png::Encoder::new(std::fs::File::create(path).unwrap(), 768, 960);
    encoder.set_color(png::ColorType::Rgba);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&pixels)
        .unwrap();
}

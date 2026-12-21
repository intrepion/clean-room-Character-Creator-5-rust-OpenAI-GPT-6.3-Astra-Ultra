//! CPU preview only for iOS Simulator when strict Metal has no usable adapter.
//! Reuse the posed mesh, normals, vertex colors and lens from the graphics crate.
use engine::Character;
use graphics::View;

/// wgpu 31's RequestAdapterError::NotFound prefix. All other failures propagate.
pub fn resolve(
    snapshot: impl FnOnce() -> Result<Vec<u8>, String>,
    model: &Character,
    view: &View,
    width: u32,
    height: u32,
    probe_home: Option<&std::path::Path>,
) -> Result<Vec<u8>, String> {
    let start = std::time::Instant::now();
    let (backend, pixels) = match snapshot() {
        Err(error) if error.starts_with("No suitable graphics adapter found") => {
            ("CPU", raster(model, view, width, height))
        }
        Ok(pixels) => ("Metal", pixels),
        Err(error) => return Err(error),
    };
    if let Some(home) = probe_home {
        let report = format!(
            "{backend} preview, {} RGBA bytes in {:?} including adapter check\n",
            pixels.len(),
            start.elapsed()
        );
        std::fs::write(home.join("Documents/preview-path.txt"), report)
            .map_err(|error| error.to_string())?;
    }
    Ok(pixels)
}

type Triple = [f32; 3];
fn dot(a: Triple, b: Triple) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(v: Triple) -> Triple {
    let length = dot(v, v).sqrt().max(1e-7);
    v.map(|x| x / length)
}

fn srgb(value: f32) -> f32 {
    value.max(0.).powf(1. / 2.2) * 255.
}

#[derive(Clone, Copy)]
struct Point {
    x: f32,
    y: f32,
    z: f32,
    color: Triple,
}

fn raster(model: &Character, view: &View, width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as f32, height as f32);
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let dx = (x as f32 - 0.47 * w) / h;
            let dy = y as f32 / h - 0.40;
            let glow = (-2.7 * (dx * dx + dy * dy)).exp();
            pixels.extend_from_slice(&[
                srgb(0.082 + 0.263 * glow) as u8,
                srgb(0.090 + 0.236 * glow) as u8,
                srgb(0.098 + 0.202 * glow) as u8,
                255,
            ]);
        }
    }
    let (camera, eye) = view.camera(model.get("height") as f32 / 100., w / h);
    let eye = eye.to_array();
    let (key, ambient) = match view.light {
        1 => ([0.92, 0.28, 0.23], [0.15, 0.15, 0.18]),
        2 => ([-0.25, 0.45, 1.], [0.38, 0.41, 0.46]),
        _ => ([-0.70, 0.82, 0.86], [0.24, 0.26, 0.30]),
    };
    let key = unit(key);
    let mesh = graphics::posed(model, view.preview);
    let roughness = model.get("roughness") as f32 / 100.;
    let points: Vec<_> = mesh
        .vertices
        .iter()
        .map(|vertex| {
            let p = vertex.position;
            let clip = camera.project_point3(p.into());
            let normal = vertex.normal;
            let direction = unit(std::array::from_fn(|i| eye[i] - p[i]));
            let half = unit(std::array::from_fn(|i| direction[i] + key[i]));
            let material = if view.clay { 1. } else { vertex.material };
            let (wrap, shine, power) = if material == 0. {
                (0.30, 0.053 - roughness * 0.037, 52. - roughness * 34.)
            } else if material == 3. {
                (0.12, 0.75, 380.)
            } else {
                (0.12, 0.018, 52.)
            };
            let light = ((dot(normal, key) + wrap) / (1. + wrap)).max(0.);
            let bounce = dot(normal, [0.85, 0.10, 0.51]).max(0.);
            let rim = dot(normal, [0.64, 0.48, -0.60]).max(0.).powi(2);
            let edge = (1. - dot(normal, direction).max(0.)).powi(3);
            let glint = dot(normal, half).max(0.).powf(power) * shine;
            let base = if view.clay {
                [0.77, 0.73, 0.68]
            } else {
                vertex.color
            };
            let color = std::array::from_fn(|i| {
                let diffuse = ambient[i] * (1. + 0.23 * normal[1])
                    + [1.04, 0.985, 0.926][i] * light
                    + [0.14, 0.17, 0.21][i] * bounce
                    + 0.70 * rim;
                srgb(base[i].powf(2.2) * diffuse + glint + [0.11, 0.12, 0.15][i] * edge * rim)
            });
            Point {
                x: (clip.x + 1.) * w * 0.5,
                y: (1. - clip.y) * h * 0.5,
                z: clip.z,
                color,
            }
        })
        .collect();
    let mut depth = vec![1.; (width * height) as usize];
    for face in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = face.map(|index| points[index as usize]);
        if a.z.min(b.z).min(c.z) < 0. || a.z.max(b.z).max(c.z) > 1. {
            continue;
        }
        let area = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
        if area.abs() < 1e-7 {
            continue;
        }
        let left = a.x.min(b.x).min(c.x).max(0.) as usize;
        let right = a.x.max(b.x).max(c.x).ceil().min(w) as usize;
        let top = a.y.min(b.y).min(c.y).max(0.) as usize;
        let bottom = a.y.max(b.y).max(c.y).ceil().min(h) as usize;
        for y in top..bottom {
            let dy = y as f32 + 0.5 - c.y;
            for x in left..right {
                let dx = x as f32 + 0.5 - c.x;
                let u = ((b.y - c.y) * dx + (c.x - b.x) * dy) / area;
                let v = ((c.y - a.y) * dx + (a.x - c.x) * dy) / area;
                let t = 1. - u - v;
                if u.min(v).min(t) < -1e-5 {
                    continue;
                }
                let index = y * width as usize + x;
                let z = dot([u, v, t], [a.z, b.z, c.z]);
                if z >= depth[index] {
                    continue;
                }
                depth[index] = z;
                for i in 0..3 {
                    pixels[4 * index + i] =
                        (a.color[i] * u + b.color[i] * v + c.color[i] * t).round() as u8;
                }
            }
        }
    }
    pixels
}

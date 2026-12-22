//! Original Sitterlight geometry, interchange and GPU presentation.
use engine::Character;
use glam::{Vec3, vec3};
mod body;
mod head;
mod rig;
pub use body::{MeshCache, model, posed};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Preview {
    #[default]
    Rest,
    Blink,
    Smile,
    OpenArms,
    Greeting,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
    pub material: f32,
    // Snorm16x4. A swept surface carries the fibre direction and
    // an interpolated coordinate across the lock. Cloth carries the
    // original cutting pattern in sixteenths of a millimetre.
    detail: [i16; 4],
}

impl Vertex {
    fn pattern_at(material: f32, p: Vec3) -> [i16; 4] {
        if material == FABRIC {
            (p * 16.).extend(0.).to_array().map(|v| v.round() as i16)
        } else {
            [0; 4]
        }
    }

    /// Undeformed cloth sample in authored millimetres, for tracking a
    /// material point while inspecting a pose.
    pub fn fabric_coordinate(&self) -> Option<[f32; 3]> {
        (self.material == FABRIC).then(|| {
            let [x, y, z, _] = self.detail;
            [x, y, z].map(|n| n as f32 / 16.)
        })
    }
}

#[derive(Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    arms: std::ops::Range<usize>,
    legs: std::ops::Range<usize>,
    head: usize,
}

const SKIN: f32 = 0.;
const FABRIC: f32 = 1.;
const HAIR: f32 = 2.;
const EYE: f32 = 3.;
const LIP: f32 = 4.;

pub fn swatch(id: &str, index: i16) -> [u8; 3] {
    let palette = match id {
        "iris" => [0x827244, 0x527e98, 0x578673, 0x51302a, 0x758389, 0xb27431],
        "hair_color" => [0x36241e, 0x713d2c, 0xc79b62, 0x9a4426, 0x776357, 0xc3c1bc],
        _ => [0x27535a, 0xba6549, 0x242a38, 0xd6c6ae, 0x772e41, 0x63735a],
    };
    let n = palette[index.clamp(0, 5) as usize];
    [(n >> 16) as u8, (n >> 8) as u8, n as u8]
}

fn rgb(r: f32, g: f32, b: f32) -> Vec3 {
    vec3(r, g, b) / 255.
}
fn palette(c: &Character, key: &str) -> Vec3 {
    Vec3::from_array(swatch(key, c.get(key)).map(|v| v as f32 / 255.))
}
fn value(c: &Character, id: &str) -> f32 {
    c.get(id) as f32 / 100.
}

impl Mesh {
    // Parametric surfaces use millimetres. Wind u × v outwards, in a +Y up, +Z forward frame.
    fn patch(
        &mut self,
        n: usize,
        m: usize,
        wrap: bool,
        material: f32,
        mut sample: impl FnMut(f32, f32) -> (Vec3, Vec3),
    ) {
        self.patch_indexed(n, m, wrap, material, |i, j| {
            sample(i as f32 / n as f32, j as f32 / m as f32)
        });
    }

    // Allow a patch to evaluate expensive row or column data just once.
    fn patch_indexed(
        &mut self,
        n: usize,
        m: usize,
        wrap: bool,
        material: f32,
        mut sample: impl FnMut(usize, usize) -> (Vec3, Vec3),
    ) {
        let start = self.vertices.len() as u32;
        let stride = (n + usize::from(!wrap)) as u32;
        self.vertices.reserve((m + 1) * stride as usize);
        self.indices.reserve(n * m * 6);
        for j in 0..=m {
            for i in 0..stride {
                let (p, color) = sample(i as usize, j);
                self.vertices.push(Vertex {
                    position: p.to_array(),
                    normal: [0.; 3],
                    color: color.clamp(Vec3::ZERO, Vec3::ONE).to_array(),
                    material,
                    detail: Vertex::pattern_at(material, p),
                });
            }
        }
        self.grid(start, stride, m as u32, wrap);
    }

    fn strand(&mut self, n: usize, m: usize, mut sample: impl FnMut(f32, f32) -> (Vec3, Vec3)) {
        self.strand_indexed(n, m, |i, j| {
            sample(i as f32 / n as f32, j as f32 / m as f32)
        });
    }

    // Each ribbon has an axis independent of its normal. Use the
    // centreline tangent at a row, shared by both sides, to keep
    // reflected light continuous across the diagonal of every quad.
    fn strand_indexed(
        &mut self,
        n: usize,
        m: usize,
        sample: impl FnMut(usize, usize) -> (Vec3, Vec3),
    ) {
        let start = self.vertices.len();
        self.patch_indexed(n, m, false, HAIR, sample);
        let strip = &mut self.vertices[start..];
        let width = n + 1;
        let seed = (start as u32).wrapping_mul(0x9e3779b9) as i32 as f32 / i32::MAX as f32;
        // Use one reference width so a tapered tip never cuts across
        // the same fibres it carried from the roots.
        let middle = width * (m / 2);
        let spread = Vec3::from(strip[middle].position)
            .distance(strip[middle + n].position.into())
            .min(9.);
        let step = spread * (3000. / n as f32);
        let origin = 14700. * seed - 1500. * spread;
        let center = |strip: &[Vertex], j: usize| {
            let a = width * j;
            Vec3::from(strip[a].position) + Vec3::from(strip[a + n].position)
        };
        for j in 0..=m {
            let axis = (center(strip, (j + 1).min(m)) - center(strip, j.saturating_sub(1)))
                .normalize_or_zero()
                * 32767.;
            let [x, y, z] = axis.to_array().map(|v| v as i16);
            for (i, v) in strip[width * j..width * (j + 1)].iter_mut().enumerate() {
                v.detail = [x, y, z, (origin + i as f32 * step) as i16];
            }
        }
    }

    fn grid(&mut self, start: u32, stride: u32, rows: u32, wrap: bool) {
        for j in 0..rows {
            let row = start + j * stride;
            for a in row..row + stride - 1 {
                let b = a + 1;
                self.indices
                    .extend([a, b, a + stride, b, b + stride, a + stride]);
            }
            if wrap {
                let a = row + stride - 1;
                self.indices
                    .extend([a, row, a + stride, row, row + stride, a + stride]);
            }
        }
    }

    fn finish(&mut self, height: f32) {
        for v in &mut self.vertices {
            v.position = (Vec3::from(v.position) * (height / 1740.)).to_array();
        }
        self.accumulate_normals();
    }

    fn recalculate_normals(&mut self) {
        for v in &mut self.vertices {
            v.normal = [0.; 3];
        }
        self.accumulate_normals();
    }

    fn accumulate_normals(&mut self) {
        for face in self.indices.as_chunks::<3>().0 {
            let [a, b, c] =
                [face[0], face[1], face[2]].map(|i| Vec3::from(self.vertices[i as usize].position));
            let direction = (b - a).cross(c - a);
            for &i in face {
                let v = &mut self.vertices[i as usize];
                v.normal = (Vec3::from(v.normal) + direction).to_array();
            }
        }
        for v in &mut self.vertices {
            v.normal = Vec3::from(v.normal)
                .try_normalize()
                .unwrap_or(Vec3::Y)
                .to_array();
        }
    }
}
mod export;
mod renderer;
mod view;
pub use export::{glb, rigged_glb};
pub use renderer::Studio;
#[cfg(not(target_arch = "wasm32"))]
pub use renderer::{Offscreen, snapshot};
pub use view::{View, pick};

impl Preview {
    pub const ALL: [Self; 5] = [
        Self::Rest,
        Self::Blink,
        Self::Smile,
        Self::OpenArms,
        Self::Greeting,
    ];
    pub const fn name(self) -> &'static str {
        match self {
            Self::Rest => "Rest",
            Self::Blink => "Blink",
            Self::Smile => "Smile",
            Self::OpenArms => "Open arms",
            Self::Greeting => "Reach",
        }
    }
    pub const fn full_length(self) -> bool {
        matches!(self, Self::OpenArms | Self::Greeting)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_cross_sections_match_their_original_uv_samples_and_winding() {
        for wrap in [false, true] {
            let mut direct = Mesh::default();
            let mut cached = Mesh::default();
            direct.patch(56, 10, wrap, SKIN, |u, v| (vec3(u, v, u * v), Vec3::ONE));
            let xs: [f32; 57] = std::array::from_fn(|i| i as f32 / 56.);
            cached.patch_indexed(56, 10, wrap, SKIN, |i, j| {
                let (u, v) = (xs[i], j as f32 / 10.);
                (vec3(u, v, u * v), Vec3::ONE)
            });
            assert_eq!(direct.indices, cached.indices);
            assert_eq!(
                bytemuck::cast_slice::<_, u8>(&direct.vertices),
                bytemuck::cast_slice::<_, u8>(&cached.vertices)
            );
        }
    }
}

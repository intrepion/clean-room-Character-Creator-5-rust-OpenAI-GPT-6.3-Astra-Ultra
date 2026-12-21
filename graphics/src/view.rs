use super::*;
use glam::{Mat4, Vec4, vec4};

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub preview: Preview,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub center: f32,
    pub pan: f32,
    pub clay: bool,
    pub light: u32,
    pub ortho: bool,
}
impl Default for View {
    fn default() -> Self {
        Self {
            preview: Preview::Rest,
            yaw: 0.,
            pitch: 0.,
            zoom: 1.,
            center: 0.91,
            pan: 0.,
            clay: false,
            light: 0,
            ortho: false,
        }
    }
}
impl View {
    pub fn body() -> Self {
        Self {
            center: 0.5,
            zoom: 0.24,
            ..Self::default()
        }
    }
    /// World-to-clip projection and eye position in metres for the current view.
    pub fn camera(&self, height: f32, aspect: f32) -> (Mat4, Vec3) {
        let half = height * 0.137 / self.zoom.clamp(0.05, 8.);
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.clamp(-1.5, 1.5).sin_cos();
        let focus = vec3(cy * self.pan, height * self.center, -sy * self.pan);
        let d = if self.ortho {
            3.
        } else {
            (half * 4.65).max(0.36)
        };
        let eye = focus + vec3(sy * cp, sp, cy * cp) * d;
        let near = 0.01;
        let far = 50.;
        let (factor, z, w, t) = if self.ortho {
            (1., 1. / (near - far), 0., 1.)
        } else {
            (d, far / (near - far), -1., 0.)
        };
        let lens = Mat4::from_rows(
            Vec4::X * (factor / (half * aspect)),
            Vec4::Y * (factor / half),
            vec4(0., 0., z, z * near),
            vec4(0., 0., w, t),
        );
        let back = (eye - focus).normalize();
        let right = Vec3::Y.cross(back).normalize();
        let row = |a: Vec3| a.extend(-a.dot(eye));
        let view = Mat4::from_rows(row(right), row(back.cross(right)), row(back), Vec4::W);
        (lens * view, eye)
    }
}
/// Nearest visible triangle, then choose the most useful handle at that anatomical landmark.
pub fn pick(c: &Character, view: &View, x: f32, y: f32, aspect: f32) -> Option<&'static str> {
    let scale = value(c, "height") / 1740.;
    let inverse = view.camera(scale * 1740., aspect).0.inverse();
    let ray = |depth| inverse.project_point3(vec3(x * 2. - 1., 1. - y * 2., depth)) / scale;
    let origin = ray(0.);
    let dir = (ray(1.) - origin).normalize();
    let mesh = posed(c, view.preview);
    let mut near = f32::INFINITY;
    let mut material = SKIN;
    for face in mesh.indices.as_chunks::<3>().0 {
        let [a, b, d] = [face[0], face[1], face[2]]
            .map(|i| Vec3::from(mesh.vertices[i as usize].position) / scale);
        let e = b - a;
        let f = d - a;
        let cross = dir.cross(f);
        let det = e.dot(cross);
        if det.abs() < 1e-6 {
            continue;
        }
        let delta = origin - a;
        let u = delta.dot(cross) / det;
        if !(0.0..=1.).contains(&u) {
            continue;
        }
        let q = delta.cross(e);
        let v = dir.dot(q) / det;
        let t = f.dot(q) / det;
        if v >= 0. && u + v <= 1. && t > 0. && t < near {
            near = t;
            material = mesh.vertices[face[0] as usize].material;
        }
    }
    if !near.is_finite() {
        return None;
    }
    let p = origin + dir * near;
    let x = p.x.abs();
    Some(match p.y as i32 {
        ..=800 => "legs",
        801..=991 => "hips",
        992..=1150 => "waist",
        1151..=1350 => "chest",
        1351..=1450 => "shoulders",
        1451..=1509 => "neck",
        _ if material == HAIR && p.y > 1655. => "hair",
        _ if p.z < 28. => "head",
        1510..=1540 if x < 26. => "chin",
        1510..=1540 => "jaw",
        1541..=1574 if x < 30. => "mouth",
        1541..=1574 => "jaw",
        1575..=1629 if x < 16. => "nose",
        1575..=1603 => "cheeks",
        1604..=1631 => "eyes",
        1632..=1655 => "brow",
        _ => "head",
    })
}

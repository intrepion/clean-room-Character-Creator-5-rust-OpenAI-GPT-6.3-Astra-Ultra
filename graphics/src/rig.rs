//! Joints are located in the same rest space as the authored mesh.
//! The parent always precedes its children. The positive X side is the
//! character's left when viewed from in front.
use super::*;
use glam::Mat4;

pub(crate) struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    pub origin: Vec3,
}
pub(crate) struct Armature {
    pub joints: Vec<Joint>,
}
pub(crate) struct Weight {
    pub bones: [u8; 2],
    pub second: f32,
}
impl Weight {
    fn single(bone: u8) -> Self {
        Self {
            bones: [bone, 0],
            second: 0.,
        }
    }
    fn pair(a: u8, b: u8, distance: f32, radius: f32) -> Self {
        let x = (distance / (radius * 2.) + 0.5).clamp(0., 1.);
        // Smoothing can round to exactly one before x reaches the end
        // of the transition. Only keep joints with nonzero final weight.
        let second = x * x * (3. - 2. * x);
        if second <= 0. {
            Self::single(a)
        } else if second >= 1. {
            Self::single(b)
        } else {
            Self {
                bones: [a, b],
                second,
            }
        }
    }
}

impl Armature {
    pub fn new(c: &Character) -> Self {
        let s = value(c, "height") / 1740.;
        let shoulder = value(c, "shoulders") * 30.;
        let leg = value(c, "legs") * 58.;
        let hip = value(c, "hips") * 11.5;
        let mut joints = Vec::new();
        let mut add = |name: &str, parent, x, y, z| {
            joints.push(Joint {
                name: name.to_owned(),
                parent,
                origin: vec3(x, y, z) * s,
            })
        };
        add("Hips", None, 0., 946. + leg, 0.);
        add("Spine", Some(0), 0., 1070. + leg, 0.);
        add("Chest", Some(1), 0., 1265., -8.);
        add("Neck", Some(2), 0., 1450., -12.);
        add("Head", Some(3), 0., 1550., -12.);
        for (id, suffix, side) in [(5, "L", 1.), (11, "R", -1.)] {
            let arm = 186. + shoulder;
            add(
                &format!("UpperArm.{suffix}"),
                Some(2),
                side * arm,
                1360.,
                -7.,
            );
            add(
                &format!("Forearm.{suffix}"),
                Some(id),
                side * (arm + 61.),
                1070.,
                -14.,
            );
            add(
                &format!("Hand.{suffix}"),
                Some(id + 1),
                side * (arm + 119.),
                813.,
                52.,
            );
            add(
                &format!("Thigh.{suffix}"),
                Some(0),
                side * (76. + hip),
                895. + leg,
                0.,
            );
            add(
                &format!("Shin.{suffix}"),
                Some(id + 3),
                side * 82.,
                493. + 0.46 * leg,
                14.,
            );
            add(
                &format!("Foot.{suffix}"),
                Some(id + 4),
                side * 94.,
                90.,
                -8.,
            );
        }
        Self { joints }
    }

    pub fn weight(&self, mesh: &Mesh, index: usize) -> Weight {
        let [x, y, _] = mesh.vertices[index].position;
        let arm = if x >= 0. { 5 } else { 11 };
        let scale = self.joints[4].origin.y / 1550.;
        let y = y / scale;
        let elevation = |i: u8| self.joints[i as usize].origin.y / scale;
        if mesh.arms.contains(&index) {
            if y < 917. {
                return Weight::pair(arm + 1, arm + 2, elevation(arm + 2) - y, 24.);
            }
            // Spread the bend over the full elbow so the inner sleeve
            // compresses without reversing rows at a right angle.
            if y < 1180. {
                return Weight::pair(arm, arm + 1, elevation(arm + 1) - y, 109.);
            }
            let influence = body::sleeve_influence(mesh, index);
            return Weight::pair(2, arm, influence - 0.465, 0.465);
        }
        if mesh.legs.contains(&index) {
            if y < 260. {
                return Weight::pair(arm + 4, arm + 5, elevation(arm + 5) - y, 35.);
            }
            if y < 650. {
                return Weight::pair(arm + 3, arm + 4, elevation(arm + 4) - y, 70.);
            }
            // Both sides of the fly are sewn to the stationary pelvis.
            let seam = (1. - x.abs() / (scale * 60.)).max(0.);
            return Weight::pair(0, arm + 3, elevation(arm + 3) - y + 27. - 208. * seam, 70.);
        }
        if index >= mesh.head {
            return Weight::single(4);
        }
        if y >= 1480. {
            return Weight::pair(3, 4, y - 1522., 41.);
        }
        // Keep the entire armhole attached to the chest on both panels.
        if y >= 1275. {
            return Weight::pair(2, 3, y - 1456., 22.);
        }
        if y >= elevation(1) + 80. {
            return Weight::pair(1, 2, y - 1210., 65.);
        }
        Weight::pair(0, 1, y - elevation(1), 80.)
    }

    pub fn transforms(&self, pose: Preview) -> Vec<Mat4> {
        let mut matrices = Vec::new();
        for (i, joint) in self.joints.iter().enumerate() {
            let side = if i >= 11 { -1. } else { 1. };
            let rotation = match (pose, i) {
                (Preview::OpenArms, 5 | 11) => Mat4::from_rotation_z(1.263 * side),
                (Preview::Greeting, 11) => Mat4::from_rotation_z(-0.93),
                (Preview::Greeting, 12) => Mat4::from_rotation_x(-1.65),
                _ => Mat4::IDENTITY,
            };
            let parent = joint.parent.map_or(Mat4::IDENTITY, |index| matrices[index]);
            matrices.push(
                parent
                    * Mat4::from_translation(joint.origin)
                    * rotation
                    * Mat4::from_translation(-joint.origin),
            );
        }
        matrices
    }

    pub fn deform(&self, mesh: &mut Mesh, matrices: &[Mat4]) {
        for i in mesh.arms.clone() {
            // The cap was lofted directly between its posed attachments.
            if body::on_cap(mesh, i) {
                continue;
            }
            let Weight {
                bones: [a, b],
                second,
            } = self.weight(mesh, i);
            let v = &mut mesh.vertices[i];
            let transform =
                |index: u8| matrices[index as usize].transform_point3(Vec3::from(v.position));
            let mut position = transform(a).lerp(transform(b), second);
            if matches!(a, 5 | 11) && second > 0. {
                // Across the sleeve the blended depth axis shortens in a
                // bend. Restore most of the lost cross section at the
                // projecting ulna and let the inside crease compress.
                let from = matrices[a as usize].z_axis.truncate();
                let to = matrices[b as usize].z_axis.truncate();
                let radial = from.lerp(to, second);
                let depth = v.position[2] - self.joints[b as usize].origin.z;
                let lost = radial.normalize_or_zero() - radial;
                position += lost * depth.min(0.);
            }
            v.position = position.to_array();
        }
    }
}

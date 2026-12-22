use super::*;
use std::f32::consts::TAU;

// Cubic interpolation through a vertical sequence of cross sections.
// Records are elevation, half breadth, front and back depth, all in mm.
pub(super) fn section(rows: &[[f32; 4]], y: f32) -> [f32; 3] {
    let i = rows
        .partition_point(|r| r[0] < y)
        .saturating_sub(1)
        .min(rows.len() - 2);
    let a = rows[i.saturating_sub(1)];
    let b = rows[i];
    let c = rows[i + 1];
    let d = rows[(i + 2).min(rows.len() - 1)];
    let h = c[0] - b[0];
    let t = ((y - b[0]) / h).clamp(0., 1.);
    [1, 2, 3].map(|k| {
        let l = (c[k] - a[k]) / (c[0] - a[0]) * h;
        let r = (d[k] - b[k]) / (d[0] - b[0]) * h;
        b[k] + t * (l + t * (3. * (c[k] - b[k]) - 2. * l - r + t * (2. * (b[k] - c[k]) + l + r)))
    })
}

fn loft(mesh: &mut Mesh, rows: &[[f32; 4]], x: impl Fn(f32) -> f32, material: f32, color: Vec3) {
    let lo = rows[0][0];
    let hi = rows.last().unwrap()[0];
    mesh.patch(48, rows.len() * 4, true, material, |u, v| {
        let y = lo + v * (hi - lo);
        let [w, f, b] = section(rows, y);
        let (s, c) = (TAU * u).sin_cos();
        (vec3(x(y) + s * w, y, 0.5 * (f + b + (f - b) * c)), color)
    });
}

pub fn model(c: &Character) -> Mesh {
    posed(c, Preview::Rest)
}
pub fn posed(c: &Character, preview: Preview) -> Mesh {
    let rest = tailor(c, Preview::Rest, None);
    fit(c, preview, rest)
}

#[derive(Clone)]
struct Pattern {
    mesh: Mesh,
    neckline: Neckline,
}

#[derive(Clone)]
struct Neckline {
    shape: [[f32; 4]; 6],
    opening: [f32; 96],
    rise: f32,
}

// Only these inputs affect the unscaled clothing and hand geometry.
// The neck itself is rebuilt because its upper edge depends on the jaw.
const PATTERN_CONTROLS: [&str; 11] = [
    "waist",
    "shoulders",
    "hips",
    "chest",
    "legs",
    "neck",
    "muscle",
    "garment",
    "outfit",
    "skin",
    "warmth",
];

/// Reuse the most recent clothing pattern across a sequence of edits.
/// Holds no GPU state and never changes the resulting character.
#[derive(Default)]
pub struct MeshCache {
    last: Option<([i16; PATTERN_CONTROLS.len()], Pattern)>,
}

impl MeshCache {
    pub fn posed(&mut self, c: &Character, preview: Preview) -> Mesh {
        let key = PATTERN_CONTROLS.map(|id| c.get(id));
        if self.last.as_ref().is_none_or(|(old, _)| *old != key) {
            self.last = Some((key, tailor(c, Preview::Rest, None)));
        }
        fit(c, preview, self.last.as_ref().unwrap().1.clone())
    }
}

fn fit(c: &Character, preview: Preview, rest: Pattern) -> Mesh {
    let motion = preview.full_length().then(|| {
        let rig = rig::Armature::new(c);
        let transforms = rig.transforms(preview);
        (rig, transforms)
    });
    let Pattern { mut mesh, neckline } = if let Some((_, transforms)) = &motion {
        let mut posed = tailor(c, preview, Some(transforms));
        for (v, pattern) in posed.mesh.vertices.iter_mut().zip(&rest.mesh.vertices) {
            v.detail = pattern.detail;
        }
        posed
    } else {
        rest
    };
    join_neck(&mut mesh, c, neckline);
    mesh.head = mesh.vertices.len();
    head::build(&mut mesh, c, preview);
    mesh.finish(value(c, "height"));
    if let Some((rig, transforms)) = motion {
        rig.deform(&mut mesh, &transforms);
        mesh.recalculate_normals();
    }
    mesh
}

// Build the visible drape from the same pattern for every pose.
fn tailor(c: &Character, preview: Preview, motion: Option<&[glam::Mat4]>) -> Pattern {
    let mut mesh = Mesh::default();
    let shirt = palette(c, "outfit");
    let waist = value(c, "waist") * 34.;
    let shoulders = value(c, "shoulders") * 30.;
    let hips = value(c, "hips") * 23.;
    let chest = value(c, "chest") * 25.;
    let leg = value(c, "legs") * 58.;

    let neck = value(c, "neck") * 8.;
    let band = 155. + hips * 0.68 + waist * 0.32;
    let torso = &[
        [983. + leg, band, 113. + waist * 0.45, -121.],
        [1009. + leg, band - 3., 110. + waist * 0.46, -115.],
        [1023. + leg, band - 1., 113. + waist * 0.48, -114.],
        [
            1057. + leg,
            144. + hips * 0.29 + waist * 0.52,
            111. + waist * 0.73,
            -100.,
        ],
        [1108. + leg, 134. + waist * 0.82, 105. + waist * 0.85, -91.],
        [
            1160. + leg * 0.65,
            141. + waist * 0.54 + chest * 0.31,
            107. + waist * 0.4 + chest * 0.34,
            -98.,
        ],
        [1250., 153. + chest * 0.85, 118. + chest * 0.85, -108.],
        [1300., 164. + chest * 0.78, 122. + chest * 0.86, -112.],
        [1370., 177. + shoulders * 0.67 + 0.25 * chest, 105., -102.],
        [1410., 163. + shoulders * 0.78, 88., -95.],
        [1436., 127. + shoulders * 0.6, 73., -92.],
        [1470., 84. + neck, 64. + neck * 0.5, -87. - neck * 0.4],
        [1482., 72. + neck, 58. + neck * 0.6, -82. - neck * 0.6],
    ];
    let style = c.get("garment");
    let jacket = style == 2;
    let crew = style == 1;
    let hem = 983. + leg;
    let (drop, scoop) = match style {
        1 => (39., 28.),
        2 => (12., 7.),
        _ => (31., 25.),
    };
    // The arms lift the body of the garment through the side seams.
    // Keep the centre of the placket grounded as each side rises.
    let pull = |s: f32| match preview {
        Preview::OpenArms => 1.,
        Preview::Greeting if s < 0. => 0.74,
        _ => 0.,
    };
    let hem_travel = if jacket { 16. } else { 22. };
    let cloth = |y: f32, a: f32, [w, f, b]: [f32; 3]| {
        let (s, z) = a.sin_cos();
        // Cloth pulls diagonally between the underarm and waist,
        // gathers above the ribbed hem, and follows the clavicles.
        let x = (s * w).abs();
        let belt = y - hem;
        // Fold ridges and their sharper valleys fan out from the two
        // underarms. A small offset in the gather point on either side
        // avoids repeating the same crease in mirror image.
        let tip = x - 82.;
        let sweep = y - 1200. - 0.38 * tip - 0.004 * tip * tip + 21. * s + 15. * z;
        let draw =
            (5.1 - 1.2 * s) * crease(sweep / (15. + 4. * s)) * pulse((tip - 17. + 26. * s) / 52.)
                + 3.6
                    * crease((sweep - 48. + 0.29 * tip + 13. * z + 6. * s) / 13.)
                    * pulse((tip - 31. - 10. * s) / 36.)
                + 4.1
                    * crease((sweep + 58. - 0.25 * tip + 21. * s) / 17.)
                    * pulse((tip - 17. - 15. * s) / 50.);
        let gather = waist_folds(belt, tip, a, s, z);
        let shoulder = shoulder_folds(x, y, s, z);
        let tension = pull(s);
        let mut relief = draw + gather + shoulder;
        if tension > 0. {
            relief += tension * (tension_folds(x, y, s, z) - 0.87 * draw - 0.57 * gather * s * s);
        }
        if jacket && z > 0. {
            relief = jacket_folds(relief, belt, x, s, z);
        }
        let ease = relief + if jacket { 8. } else { 0. };
        let slope = ((y - 1322.) / 160.).max(0.).powi(2);
        let lift = 7. * pulse((y - 1435.) / 28.) * s.powi(4);
        // Load the two panels and the attached sleeve through the same
        // seam. The greatest travel is below the armpit. Let the effect
        // taper towards the collar and spread into the back and ribs.
        let stretch = tension * s * s;
        let draw_up = stretch * pulse((y - 1260.) / 177.);
        let rise = stretch * hem_travel * pulse(belt / 290.) + 31. * draw_up;
        let height = y - (drop + scoop * z) * slope + lift + rise;
        let chest_relief = pulse((x - 74.) / 56.) * pulse((height - 1291.) / 62.);
        let clavicle = pulse((height - 1401. - 0.16 * x) / 14.) * pulse((x - 82.) / 58.);
        let back_relief = pulse((x - 85.) / 51.) * pulse((height - 1330.) / 73.);
        let tailoring = z.max(0.) * ((11. + chest * 0.23) * chest_relief + 3.4 * clavicle)
            + z.min(0.) * 8. * back_relief;
        let p = vec3(
            s * (w + ease + 15. * draw_up),
            height,
            0.5 * (f + b + (f - b) * z) + z * ease + tailoring,
        );
        (p, 1. + 0.015 * relief)
    };
    let shell = |y, a| cloth(y, a, section(torso, y)).0;
    // Open the side of each panel at the armhole. Angle and elevation
    // are sampled in the same circular order as the sleeve boundary.
    let below = SEAM_CENTER - SEAM_HEIGHT;
    let above = SEAM_CENTER + SEAM_HEIGHT;
    const ROWS: usize = 64;
    const OPENING_ROWS: usize = CIRCUMFERENCE / 2;
    // Both panels share the same cross sections.
    let rows: [_; ROWS + OPENING_ROWS + 13] = std::array::from_fn(|j| {
        let t = j.saturating_sub(ROWS).min(OPENING_ROWS) as f32 / OPENING_ROWS as f32;
        let (altitude, breadth) = ((t - 0.5) * TAU * 0.5).sin_cos();
        let y = SEAM_CENTER + SEAM_HEIGHT * altitude
            - (below - hem) * ROWS.saturating_sub(j) as f32 / ROWS as f32
            + (1482. - above) * j.saturating_sub(ROWS + OPENING_ROWS) as f32 / 12.;
        (y, (OPENING * breadth).acos(), section(torso, y))
    });
    for panel in [0., TAU * 0.5] {
        mesh.patch_indexed(52, rows.len() - 1, false, FABRIC, |i, j| {
            let (y, half_angle, profile) = rows[j];
            let a = panel + (i as f32 / 26. - 1.) * half_angle;
            let (p, drape) = cloth(y, a, profile);
            let mut dye = shirt;
            if crew && y > 1333. {
                dye = shirt.lerp(rgb(212., 208., 195.), 0.67);
            }
            if jacket && a.cos() > 0. {
                // Keep the zipper seam smooth as the width of the torso changes.
                dye *= 1. - 0.39 * (-(p.x / 13.).powi(2)).exp();
            }
            let band = y - hem;
            let edge = band.min(1482. - p.y);
            let ribbing = pulse(((band - 14.) / 14.).powi(4));
            let shade = 1.
                - 0.21 * (-edge / 25.).exp()
                - 0.10 * a.sin().powi(8)
                - 0.21 * pulse((band - 29.) / 3.)
                - ribbing * (0.044 + 0.036 * (48. * a).cos());
            (p, dye * shade * drape)
        });
    }
    for side in [-1., 1.] {
        let thread = if crew {
            shirt.lerp(rgb(212., 208., 195.), 0.67)
        } else {
            shirt
        };
        topstitch(&mut mesh, &shell, side, thread);
    }
    if jacket {
        for side in [-1., 1.] {
            welt(&mut mesh, &shell, hem, side, shirt);
        }
        zipper(&mut mesh, &shell, hem, shirt);
    }
    mesh.legs.start = mesh.vertices.len();
    for side in [-1., 1.] {
        trousers(&mut mesh, side, hips, waist, leg);
        shoe(&mut mesh, side);
    }
    mesh.legs.end = mesh.vertices.len();
    mesh.arms.start = mesh.vertices.len();
    for (side, joint) in [(1., 5), (-1., 11)] {
        // Sleeve curves use anatomical millimetres. The joint transforms
        // use the character's scaled world coordinates.
        let mut rotation = motion.map_or(glam::Mat4::IDENTITY, |transforms| transforms[joint]);
        rotation.w_axis = (rotation.w_axis.truncate() * (1740. / value(c, "height"))).extend(1.);
        arms(&mut mesh, c, shirt, side, &shell, rotation);
    }
    mesh.arms.end = mesh.vertices.len();
    let neckline = collar(&mut mesh, c, shirt, &shell);
    Pattern { mesh, neckline }
}

fn waist_folds(belt: f32, tip: f32, a: f32, s: f32, z: f32) -> f32 {
    let belt_pull = belt + 14. * s - 19. * s * s + 12. * z;
    // The ribbed band takes up more cloth than the torso needs.
    // Vary spacing with the local bias, so neighbouring tucks open
    // and lean by different amounts as they leave the stitching.
    let tuck = if belt < 184. {
        let bias = (7. * a + 2. * z).sin();
        let seam = 18. * a + 0.71 * bias + 0.034 * (s + 0.61 * bias) * (belt - 43.);
        let fullness = 1.65 + 0.54 * (5. * a + 0.43).cos() + 0.44 * s;
        let fade = pulse((belt - 67. + 17. * bias) / 45.);
        fullness * (seam.cos() + 0.46 * (11. * a - 0.027 * belt).sin()) * fade
    } else {
        0.
    };
    (tuck
        + 2.6 * pulse((belt - 85.) / 65.)
        + (5.9 + 1.7 * s) * crease((belt_pull - 69. + 11. * s * z) / 15.)
        + (5.2 - 2.9 * s) * crease((belt_pull - 113. - 13. * s * z) / 24.)
        + 3.6 * crease((belt_pull - 135. - 0.21 * tip) / 14.) * pulse((tip - 20.) / 39.))
        * (1. - pulse(belt / 35.))
}

fn shoulder_folds(x: f32, y: f32, s: f32, z: f32) -> f32 {
    let tip = x - 82.;
    // The seam takes up cloth on a bias. The centre panel hangs from
    // the neckline, while the shorter tucks at each shoulder turn
    // towards the sleeve and relax on the lower chest.
    if y > 1220. {
        let angle = x - 61. + 0.54 * (y - 1374.) + 14. * s - 10. * z;
        let pinch = y - 1331. - 0.5 * tip - 0.006 * tip * tip + 33. * s;
        let yoke = (4.1 * crease(angle / 13.)
            + 2.8 * crease((angle - 45. - 0.21 * (y - 1370.) + 16. * s) / 17.))
            * pulse((y - 1388.) / 54.);
        let gather = (4.2 * crease(pinch / 17.)
            + 2.9 * crease((pinch + 38. + 0.48 * tip - 16. * s) / 21.))
            * pulse((tip - 9. + 11. * s) / 47.);
        (yoke + gather) * (1. - pulse(x / 31.))
    } else {
        0.
    }
}

fn tension_folds(x: f32, y: f32, s: f32, z: f32) -> f32 {
    // Replace slack underarm folds by a fan of stress lines that
    // converge at the loaded armhole and die out at the placket.
    let d = x - 121.;
    let fan = y - 1270. - 0.78 * d - 0.0038 * d * d + 18. * z + 0.29 * d * s;
    let tail = pulse((d + 55.) / 45.);
    let taut = (6.9 - 1.4 * s) * crease((fan - 12. * s * tail) / (17. - 3. * s))
        + (5.4 + 2.4 * s) * crease((fan + 43. - 0.35 * d + 11. * s * tail) / 16.)
        + 4.8 * crease((fan - 45. + 0.20 * d + 22. * s) / 19.)
        + 3.9 * crease((fan + 94. - 0.13 * d + 16. * z) / 22.) * tail;
    let spread = pulse((d + 40.) / 59.) * (1. - pulse(x / 19.));
    taut * spread
}

fn jacket_folds(relief: f32, belt: f32, x: f32, s: f32, z: f32) -> f32 {
    let tip = x - 82.;
    // The relatively stiff zip tape pins the front. Excess fabric
    // collects beside it and changes direction at the pockets.
    let seam = x - 43. + 0.13 * (belt - 127.) - 12. * s;
    let fold = belt - 126. + 0.62 * (x - 39.) + 38. * s;
    let ridge = 4.1 * crease(fold / 14.)
        + 3.5 * crease((fold - 38. - 0.87 * seam) / 17.)
        + 2.7 * crease((fold + 48. - 0.25 * seam) / 13.);
    let pocket = belt - 174. - 0.43 * tip - 13. * s;
    let pinch = 3.8 * crease(pocket / 14.) - 3.2 * crease((pocket - 33. + 0.6 * tip) / 10.);
    let rumple = ridge * pulse(seam / 39.)
        + pinch * pulse((tip - 7.) / 31.)
        + 2.4 * crease((seam + 6.) / 17.) * pulse((belt - 201.) / 134.);
    (relief + z * rumple) * (1. - 0.73 * z * pulse(x / 24.))
}

// Run a bound seam from the sleeve head to the rolled collar. Its
// centre follows the shirt even when the chest or neck width changes.
fn topstitch(mesh: &mut Mesh, shell: &impl Fn(f32, f32) -> Vec3, side: f32, thread: Vec3) {
    let binding: [(f32, f32, f32); 11] = [
        (-4., -0.4, 0.75),
        (-3.6, 0.55, 0.77),
        (-2.85, 1.1, 1.04),
        (-2.1, 0.86, 0.91),
        (-0.8, 0.91, 0.95),
        (0., 0.62, 0.71),
        (0.8, 0.91, 0.97),
        (2.1, 0.86, 0.9),
        (2.85, 1.1, 1.04),
        (3.6, 0.55, 0.77),
        (4., -0.4, 0.75),
    ];
    let path: [_; 69] = std::array::from_fn(|j| {
        let y = 1287. + 195. * j as f32 / 68.;
        let t = (y - 1336.) / 146.;
        // Follow the cut edge down the armhole. Roll the thread
        // into the seam at the armpit.
        let curve = if t < 0. {
            let height = (y - SEAM_CENTER) / SEAM_HEIGHT;
            (OPENING * (1. - height * height).sqrt()).acos()
        } else {
            0.846 - 0.64 * t + 0.425 * t * t
        };
        let a = side * (curve - 0.037);
        let (s, c) = a.sin_cos();
        (shell(y, a), vec3(s, t.max(0.) * 0.51, c))
    });
    let frames: [_; 69] = std::array::from_fn(|j| {
        let along = path[(j + 1).min(path.len() - 1)].0 - path[j.saturating_sub(1)].0;
        let (p, out) = path[j];
        let cross = along.cross(out).normalize();
        (p, cross, cross.cross(along).normalize())
    });
    mesh.patch_indexed(binding.len() - 1, path.len() - 1, false, FABRIC, |i, j| {
        let (p, tangent, out) = frames[j];
        let (offset, lift, dye) = binding[i];
        let edge = (j.min(path.len() - 1 - j) as f32 * 0.4).min(1.);
        let stitch = if j % 2 == 0 && offset.abs() > 2. {
            0.14
        } else {
            0.
        };
        (
            p + tangent * offset + out * (lift + stitch - 1.35 * (1. - edge)),
            thread * (dye + stitch),
        )
    });
}

fn zipper(mesh: &mut Mesh, shell: &impl Fn(f32, f32) -> Vec3, hem: f32, shirt: Vec3) {
    let metal = rgb(188., 169., 142.);
    // A recessed tape with a raised stitched edge borders each half of
    // the chain. Stagger the teeth on alternating sides of the centre.
    let path: [Vec3; 209] =
        std::array::from_fn(|j| shell(hem + (1482. - hem) * j as f32 / 208., 0.));
    let tape = [
        (0., 1.7, metal * 0.37),
        (1., 2.8, metal * 0.62),
        (2.9, 2.6, metal * 0.64),
        (3.3, 1.1, shirt * 0.21),
        (5., 1.9, shirt * 0.33),
        (6., 2.8, shirt * 0.87),
        (10., 2.4, shirt * 0.92),
        (10.8, 2.3, shirt * 1.16),
        (11.6, 1.9, shirt * 0.65),
        (13., 1.2, shirt),
    ];
    mesh.patch_indexed(18, 208, false, FABRIC, |i, j| {
        let (x, z, base) = tape[i.abs_diff(9)];
        let step = if i < 9 { -1. } else { 1. };
        let tooth = if (1.0..3.0).contains(&x) {
            step * if j % 2 == 0 { 0.41 } else { -0.41 }
        } else {
            0.
        };
        (
            path[j] + vec3(x * step, 0., z + tooth),
            base * (1. + tooth * 0.51),
        )
    });

    // Pin the ring to the slider. Let the lower end hang away from
    // the placket so it still casts a silhouette when viewed in profile.
    mesh.patch(14, 10, true, FABRIC, |u, v| {
        let (s, z) = (TAU * u).sin_cos();
        let p = shell(1462. + 17. * v, 0.);
        let bevel = (1. - (2. * v - 1.).powi(6)).max(0.).sqrt();
        (
            p + vec3(5.8 * s * bevel, 0., 4.3 + 5.6 * z * bevel),
            metal * (0.71 + 0.21 * z + 0.19 * v),
        )
    });
    mesh.patch(10, 36, true, FABRIC, |u, v| {
        let (r, z) = (TAU * u).sin_cos();
        let (s, c) = (TAU * v).sin_cos();
        let p = shell(1447. + 19. * c, 0.);
        let width = 5.5 - 1.17 * c + 1.65 * r;
        let lift = 9.1 - 1.6 * c + 1.32 * z;
        let glint = (5.6 * z + 6. * s - 12. * c).cos();
        (
            p + vec3(-s * width, c * r * 2.5, lift),
            metal * (0.79 + 0.32 * z + 0.19 * glint),
        )
    });
}

// Each pocket runs diagonally across the cloth. Return the rolled lip
// into the front panel, with a shadow line at the opening.
fn welt(mesh: &mut Mesh, shell: &impl Fn(f32, f32) -> Vec3, hem: f32, side: f32, shirt: Vec3) {
    // Angular offset, projection in mm, dye factor.
    let strip = [
        [-0.088, -2., 0.68],
        [-0.084, 0.9, 0.67],
        [-0.078, 1.4, 1.13],
        [-0.063, 1.9, 0.74],
        [-0.012, 3.3, 0.95],
        [0.009, 3.8, 0.97],
        [0.019, 3.1, 0.86],
        [0.014, 1.2, 0.45],
        [0.028, 1.2, 0.33],
        [0.041, 2.1, 0.73],
        [0.053, 2.0, 1.09],
        [0.059, 0.7, 0.72],
        [0.066, -1.8, 0.84],
    ];
    mesh.patch_indexed(strip.len(), 44, true, FABRIC, |i, j| {
        let t = j as f32 / 44.;
        let [offset, lift, dye] = strip[if side > 0. { i } else { strip.len() - 1 - i }];
        let edge = ((t.min(1. - t)) * 19.).min(1.);
        let a = side * (0.49 + 0.45 * t + offset);
        let y = hem + 58. + 132. * t;
        let p = shell(y, a);
        let (x, z) = a.sin_cos();
        (
            p + vec3(x, 0., z) * (lift * edge - 1.4 * (1. - edge)),
            shirt * dye,
        )
    });
}

// The sleeve starts at the cuff and follows a ring of cubic arcs up to
// the exact armhole samples of the front and back panels.
const CIRCUMFERENCE: usize = 48;
const UNDERARM_ROWS: usize = 64;
const CAP_ROWS: usize = 24;
const SEAM_CENTER: f32 = 1356.;
const SEAM_HEIGHT: f32 = 77.;
const OPENING: f32 = 0.686;

fn sleeve_row(mesh: &Mesh, index: usize) -> usize {
    ((index - mesh.arms.start) % (mesh.arms.len() / 2)) / CIRCUMFERENCE
}

pub(super) fn on_cap(mesh: &Mesh, index: usize) -> bool {
    let row = sleeve_row(mesh, index);
    (UNDERARM_ROWS + 1..=UNDERARM_ROWS + CAP_ROWS).contains(&row)
}

pub(super) fn sleeve_influence(mesh: &Mesh, index: usize) -> f32 {
    // Each arm begins with the sleeve. Attach the cap edge entirely to
    // the chest, ramping up arm motion toward the biceps.
    let row = sleeve_row(mesh, index);
    ((UNDERARM_ROWS + CAP_ROWS) as f32 - row as f32) / CAP_ROWS as f32
}

fn arms(
    mesh: &mut Mesh,
    c: &Character,
    shirt: Vec3,
    side: f32,
    shell: &impl Fn(f32, f32) -> Vec3,
    rotation: glam::Mat4,
) {
    let shirt = if c.get("garment") == 1 {
        shirt.lerp(rgb(212., 208., 195.), 0.67)
    } else {
        shirt
    };
    let tone = head::skin_tone(c);
    let muscle = value(c, "muscle") * 11.;
    let shoulder = value(c, "shoulders") * 30.;
    let axis =
        |y: f32| side * (186. + shoulder + 0.22 * (1350. - y) - 9. * pulse((y - 1180.) / 158.));
    // Turn the opening back under the wrist, then knit the cuff
    // directly into the first fold of the sleeve. Each section gives
    // elevation, radius, front, back and shade.
    let cuff = [
        [807., 12., 67., 36., 0.41],
        [803., 21., 80., 24., 0.49],
        [802., 30., 85., 20., 0.62],
        [802.5, 32., 86., 19., 0.91],
        [805., 33., 87., 18., 0.82],
        [807., 33., 87., 18., 0.67],
        [809., 33.5, 87., 18., 0.89],
        [824., 33., 86., 16., 0.84],
        [842., 34., 83., 10., 0.87],
        [844., 34., 83., 10., 0.59],
        [846., 34., 83., 10., 0.98],
        [848., 33., 82., 11., 0.65],
    ];
    let profile = [
        [848., 33., 82., 11.],
        [862., 37., 84., 2.],
        [975., 45. + muscle * 0.4, 56., -39.],
        [1025., 44., 42., -55.],
        [1080., 42., 32., -69.],
        [1180., 50. + muscle, 51. + muscle, -74. - muscle],
    ];
    let lower = |y: f32, s: f32, z: f32| {
        let [width, front, back] = section(&profile, y);
        let center_x = axis(y);
        let outward = s * side;
        let wrist = y - 888. + 12. * z - 9. * outward + 4. * side;
        let flex = y - 1078. + 16. * outward - 11. * z + 6. * side;
        // Slack spirals back from the wrist as a pair of short diagonal
        // folds on opposite faces of the forearm.
        let turn = y - 954. - 28. * outward + 11. * s * z + 9. * side;
        let twist = (1.65 + 1.45 * z) * crease(turn / 16.)
            + (1.85 - 1.30 * z) * crease((turn - 17. + 56. * outward + 14. * z) / 20.);
        let fold = twist
            + (4.4 * crease((wrist + 15.) / 12.) + 2.8 * crease((wrist - 22. + 8. * s) / 17.))
                * (1. - pulse((y - 848.) / 12.))
            + (3.5 + 2.7 * z) * crease(flex / 14.)
            + (4.4 - 2.2 * outward) * crease((flex + 46. - 17. * z) / 17.)
            + (4.7 + z) * crease((flex - 33. - 9. * outward) / 13.);
        let p = vec3(
            center_x + s * (width + fold),
            y,
            0.5 * (front + back + (front - back) * z) + fold * z,
        );
        (p, 0.97 + fold * 0.023 - 0.21 * pulse((y - 844.) / 10.))
    };
    // Each vertical sleeve curve shares the same elbow and armhole
    // samples. Evaluate the controls once per curve.
    let guides: [_; CIRCUMFERENCE] = std::array::from_fn(|i| {
        let (s, z) = (i as f32 / CIRCUMFERENCE as f32 * TAU).sin_cos();
        let outward = s * side;
        let (elbow, _) = lower(1180., s, z);
        let attach = shell(
            SEAM_CENTER + outward * SEAM_HEIGHT,
            side * (OPENING * z).acos(),
        );
        let length = attach.y - elbow.y;
        let upper = elbow + vec3(-side * 0.10 * length, 0.55 * length, 3. * z);
        let slope = 0.5 + 0.5 * outward;
        let crown = attach
            + vec3(
                side * (14. + (91. + shoulder * 1.15) * slope + muscle),
                -13. + 7. * slope,
                -12. * z,
            );
        // Transport the lower two Bézier handles with the upper arm.
        // The top two belong to the moving armhole. Blending completed
        // curves with skin weights alone pinches the outer deltoid.
        let elbow = rotation.transform_point3(elbow);
        let upper = rotation.transform_point3(upper);
        (s, z, slope, elbow, upper, crown, attach)
    });
    // During abduction, compression moves from the armpit to the
    // outside of the sleeve. Orient each fold in the raised arm frame.
    let across = rotation.x_axis.truncate();
    let compression = across.y.powi(2);
    mesh.patch_indexed(
        CIRCUMFERENCE,
        UNDERARM_ROWS + CAP_ROWS,
        true,
        FABRIC,
        |i, j| {
            let (s, z, slope, elbow, upper, crown, attach) = guides[i];
            if let Some(&[y, w, front, back, shade]) = cuff.get(j) {
                let rib = (i as f32 * std::f32::consts::PI).cos();
                let p = vec3(
                    axis(y) + s * (w + 0.28 * rib),
                    y,
                    0.5 * (front + back + (front - back) * z) + 0.28 * rib * z,
                );
                return (p, shirt * (shade + 0.055 * rib));
            }
            if j <= UNDERARM_ROWS {
                let t = (j - cuff.len() + 1) as f32 / (UNDERARM_ROWS - cuff.len() + 1) as f32;
                let (p, dye) = lower(848. + 332. * t, s, z);
                return (p, shirt * dye);
            }
            let cap = (j - UNDERARM_ROWS) as f32 / CAP_ROWS as f32;
            let t = 1. - cap;
            let mut p = elbow * t.powi(3)
                + 3. * t * t * cap * upper
                + 3. * t * cap * cap * crown
                + attach * cap.powi(3);
            let press = cap - 0.535 + 0.088 * z + 0.057 * side;
            let loose = (1. - slope)
                * (6.6 * crease(press / 0.091) + 4.2 * crease((press - 0.19 + 0.09 * s) / 0.078));
            let pinch = cap - 0.61 + 0.11 * side * s + 0.12 * z + 0.04 * side;
            let buckle = slope
                * (2.55 - 2.18 * slope)
                * (7.2 * crease(pinch / 0.089)
                    + 4.9 * crease((pinch + 0.24 - 0.12 * s * z) / 0.090));
            let ripple = 4. * t * cap * (loose + compression * (buckle - loose));
            p += (across * s + Vec3::Z * z) * ripple;
            let dye = 0.97 - 0.135 * pulse((cap - 1.) / 0.038) - 0.25 * (1. - slope).powi(5) * cap
                + 0.027 * ripple;
            (p, shirt * dye)
        },
    );
    let palm = axis(811.);
    let palm_profile = [
        [713., 7., 84., 39.],
        [722., 14., 96., 28.],
        [735., 18., 102., 21.],
        [757., 20., 104., 21.],
        [784., 21., 97., 23.],
        [805., 20., 86., 26.],
        [825., 20., 81., 20.],
    ];
    mesh.patch(40, 30, true, SKIN, |u, v| {
        let (s, z) = (TAU * u).sin_cos();
        let y = 713. + 112. * v;
        let [w, front, back] = section(&palm_profile, y);
        let depth = 0.5 * (front + back + (front - back) * z);
        let tendons = (0.335 * depth + (y - 729.) * z * 0.045 + 2.).cos() * pulse((y - 749.) / 38.);
        let knuckles = pulse((y - 731.) / 10.) * s.powi(2);
        let bulge = (side * s).max(0.) * (tendons + 1.5 * knuckles);
        let breadth = w * (1. + 0.28 * z * z) + bulge;
        let shade = 0.97 - 0.21 * pulse((y - 803.) / 11.) - 0.14 * pulse((y - 715.) / 9.);
        let tint = vec3(1., 1. - 0.09 * knuckles, 1. - 0.05 * knuckles);
        (
            vec3(palm + side * (800. - y) * 0.04 + s * breadth, y, depth),
            tone * tint * shade,
        )
    });

    // The outer fingers curl progressively into the palm. Broader proximal
    // joints and smaller nail beds follow each individual arc.
    for (i, (length, curl, radius)) in [
        (52., 34., 7.9),
        (70., 32., 8.7),
        (79., 26., 9.4),
        (73., 17., 9.2),
    ]
    .into_iter()
    .enumerate()
    {
        let end = 728. - length;
        let z = 33. + 19. * i as f32;
        mesh.patch(24, 32, true, SKIN, |u, v| {
            let (s, c) = (TAU * u).sin_cos();
            let y = end + v * (750. - end);
            let t = ((728. - y) / length).clamp(0., 1.);
            let joint = pulse((t - 0.41) / 0.09) + 0.75 * pulse((t - 0.75) / 0.07);
            let shaft = radius * (1.02 - 0.16 * t + 0.084 * joint);
            let tip = ((y - end) / 7.).min(1.);
            let rounding = (tip * (2. - tip)).sqrt();
            let nail = pulse(((y - end - 8.8) / 6.2).powi(4)) * (s * side).max(0.).powi(4);
            let r = shaft * rounding - 0.65 * nail;
            let x = palm + side * (6. - curl * t * t - 0.04 * (y - 729.).max(0.));
            let p = vec3(x + s * r, y, z + c * r + (1.5 - i as f32) * t * 2.);
            let warm = vec3(1., 0.93, 0.92);
            let shade = 0.98 - 0.08 * joint - 0.15 * c * c - 0.14 * pulse((y - 725.) / 10.);
            let color = tone * warm * shade;
            (p, color.lerp(color + rgb(32., 29., 26.), nail))
        });
    }
    loft(
        mesh,
        &[
            [710., 1., 118., 116.],
            [716., 8., 125., 108.],
            [728., 9., 126., 106.],
            [741., 10., 124., 101.],
            [752., 11., 117., 95.],
            [771., 14., 109., 79.],
            [790., 7., 89., 69.],
        ],
        |y| palm + side * ((y - 797.) * 0.23 - 6. * pulse((y - 704.) / 20.)),
        SKIN,
        tone * vec3(0.98, 0.93, 0.91),
    );
}

fn collar(
    mesh: &mut Mesh,
    c: &Character,
    shirt: Vec3,
    shell: &impl Fn(f32, f32) -> Vec3,
) -> Neckline {
    let neck = value(c, "neck") * 8.;
    let (rise, clearance, shirt) = match c.get("garment") {
        1 => (13., 6., shirt.lerp(rgb(212., 208., 195.), 0.54)),
        2 => (25., 12., shirt * 0.84),
        _ => (17., 6., shirt),
    };
    let shape = [
        [1400., 77. + neck, 62. + neck * 0.6, -85.],
        [1435., 66. + neck, 51. + neck * 0.5, -79.],
        [1475., 53. + neck, 38. + neck * 0.5, -69.],
        [1510., 46. + neck, 32. + neck * 0.5, -62.],
        [1535., 47. + neck, 40. + neck * 0.6, -60.],
        [1596., 43., 48., -44.],
    ];
    // From the joining seam, over the ribbed edge and back under the
    // neck. The inside of the binding follows the throat at its actual
    // height even when the opening falls several centimetres lower in front.
    let section_band = [
        [0., 0., 0.85],
        [0.025, -0.35, 0.55],
        [0.09, 0.3, 0.97],
        [0.17, 0.64, 1.09],
        [0.21, 0.33, 0.82],
        [0.26, 0.63, 1.01],
        [0.36, 0.82, 0.96],
        [0.60, 0.76, 0.91],
        [0.78, 0.72, 0.92],
        [0.87, 0.41, 0.88],
        [0.95, 0.15, 0.90],
        [1., 0., 0.85],
        [0.96, -0.87, 0.79],
        [0.86, -1.58, 0.63],
        [0.66, -2.2, 0.43],
        [0.38, -2.6, 0.34],
    ];
    let rim: [Vec3; 104] = std::array::from_fn(|i| shell(1482., TAU * i as f32 / 104.));
    let ribs: [_; 312] = std::array::from_fn(|i| {
        let a = TAU * i as f32 / 312.;
        let (s, z) = a.sin_cos();
        let start = rim[i / 3].lerp(rim[((i / 3) + 1) % 104], (i % 3) as f32 / 3.);
        let top = start.y + rise + 0.95 * (s * 4. - z * 3.).sin();
        let [w, f, b] = section(&shape, top);
        let end = vec3(w * s, top, 0.5 * (f + b + (f - b) * z));
        (start, end, vec3(s, 0., z))
    });
    mesh.patch_indexed(312, section_band.len() - 1, true, FABRIC, |i, j| {
        let [height, crest, value] = section_band[j];
        let (start, end, out) = ribs[i];
        let v = (j as f32 / 11.).min(1.);
        let fold = (i as f32 * TAU / 3. + v * 0.78).cos();
        let wrap = ((j as f32 - 11.) / 4.).max(0.);
        let mut p = start.lerp(end, (height + wrap).min(1.));
        p.y = start.y + (end.y - start.y) * height;
        p += out * (crest + clearance * height - 10. * wrap + fold * height * 0.24);
        let dye = value * (1. + fold * 0.067);
        (p, shirt * dye)
    });
    let opening: [f32; 96] = std::array::from_fn(|i| shell(1482., TAU * i as f32 / 96.).y);
    Neckline {
        shape,
        opening,
        rise,
    }
}

fn join_neck(mesh: &mut Mesh, c: &Character, neckline: Neckline) {
    let Neckline {
        shape,
        opening,
        rise,
    } = neckline;
    let tone = head::skin_tone(c);
    let nape = head::nape(c);
    mesh.patch_indexed(96, 54, true, SKIN, |i, j| {
        let y = 1400. + j as f32 * (196. / 54.);
        let u = i as f32 / 96.;
        let [w, f, b] = section(&shape, y);
        let (s, z) = (TAU * u).sin_cos();
        let front = z.max(0.);
        let base = opening[i];
        let hollow = pulse((y - 1446.) / 18.) * pulse(s / 0.26) * front;
        let ridge = pulse((s.abs() - 0.20 - 0.0069 * (y - 1435.)) / 0.165)
            * pulse((y - 1490.) / 56.)
            * front.sqrt();
        let throat = pulse((y - 1489.) / 15.) * pulse(s / 0.23) * front;
        let roll = pulse((y - 1517.) / 22.) * front;
        let extension = 3.5 * ridge + 2.9 * throat - 4.7 * hollow;
        let shade = 0.94 - 0.33 * roll - 0.23 * pulse((y - base - 0.7 * rise) / 9.) - 0.12 * hollow
            + 0.05 * ridge;
        let (p, blend) = nape(vec3(
            (w + extension) * s,
            y,
            0.5 * (f + b + (f - b) * z) + extension * z,
        ));
        (p, tone * (shade + blend * (1. - shade)))
    });
}
// Offset the ridge from the sharper trough so grazing light catches
// one side of a compression fold and casts a line of shade beneath it.
fn crease(t: f32) -> f32 {
    pulse(t) - 0.82 * pulse((t + 1.02) * 1.5)
}
fn pulse(x: f32) -> f32 {
    (-x * x).exp()
}

// A continuous panel per side. The circular knee section opens at the
// inseam, turning into half the waistband without a second pelvic shell.
fn trousers(mesh: &mut Mesh, side: f32, hips: f32, waist: f32, leg: f32) {
    let fabric = rgb(55., 61., 73.);
    let knee = 493. + 0.46 * leg;
    let rise = 796. + leg;
    let rows = [
        [78., 50., 72., -73.],
        [87., 51., 63., -72.],
        [108., 47., 45., -64.],
        [155., 44., 37., -60.],
        [knee * 0.62, 55., 49., -80.],
        [knee - 93., 54., 58., -68.],
        [knee - 23., 52., 71., -52.],
        [knee + 21., 55., 76., -51.],
        [knee + 93., 60., 76., -60.],
        [rise - 67., 76. + hips * 0.34, 97., -83.],
        [rise, 81. + hips * 0.44, 104., -100.],
        [rise + 75., 86. + hips * 0.5, 111., -137.],
        [rise + 126., 84. + hips * 0.5, 114., -138.],
        [
            rise + 166.,
            78. + hips * 0.40 + waist * 0.1,
            106. + waist * 0.23,
            -116.,
        ],
        [
            rise + 221.,
            69. + hips * 0.27 + waist * 0.22,
            94. + waist * 0.52,
            -106.,
        ],
    ];
    // Allocate extra samples along the angled pocket and the fly.
    // Keep both sides in the same row positions at the centre seam.
    let slices: [_; 105] = std::array::from_fn(|j| {
        let y = 78. + j as f32 / 104. * (rise + 143.);
        let elevation = y - rise;
        let pocket = (0.342 - 0.00104 * (elevation - 90.)).clamp(0.224, 0.373);
        let welt = pulse(((elevation - 136.) / 61.).powi(4));
        let focus = ((elevation + 60.) / 130.).clamp(0., 1.);
        let angles: [f32; 53] = std::array::from_fn(|i| {
            let a = match i {
                0..=6 => [0., 0.004, 0.013, 0.029, 0.037, 0.042, 0.048][i],
                7..=15 => 0.048 + (pocket - 0.072) * (i - 6) as f32 / 9.,
                16..=22 => pocket + [-0.014, -0.009, -0.005, 0., 0.004, 0.01, 0.018][i - 16],
                23..=28 => pocket + 0.018 + (0.46 - pocket) * (i - 22) as f32 / 6.,
                29..=33 => [0.488, 0.494, 0.5, 0.506, 0.513][i - 29],
                _ => 0.513 + 0.487 * (i - 33) as f32 / 19.,
            };
            let uniform = i as f32 / 52.;
            uniform + (a - uniform) * focus
        });
        (y, section(&rows, y), pocket, welt, angles)
    });
    mesh.patch_indexed(52, 104, false, FABRIC, |i, j| {
        let (y, [width, front, back], pocket, welt, ref angles) = slices[j];
        let a = angles[if side > 0. { i } else { 52 - i }];
        let (s, c) = (a * TAU).sin_cos();
        let (outer, bridge) = (a * std::f32::consts::PI).sin_cos();
        // Keep folds continuous across the fly but stagger the cloth
        // compression along each knee and over the instep.
        let bias = side * outer;
        let cuff = y - 128. + 13. * c + 8. * bias;
        let bent = y - knee + 19. * c - 13. * bias;
        let tug = y - rise + 34. * c + 11. * bias + 18. * s;
        let fold = 4.9 * crease(cuff / 15.)
            + 3.3 * crease((cuff - 45. - 29. * c) / 21.)
            + (4.5 - 2.1 * s) * crease((bent - 17. + 11. * s) / 15.)
            + (4.6 - 1.1 * s) * crease((bent + 34. - 25. * c) / 21.)
            + (2.3 + 1.2 * s * s) * crease((tug - 65.) / 15.)
            + 1.4 * crease((tug - 119. - 28. * c) / 18.)
            + 2.5 * crease((tug - 14. + 9. * c) / 22.);
        let radius = width + fold * (1. - 0.64 * pulse((y - rise - 47.) / 101.));
        let ankle = (1. - y / knee).max(0.);
        let thigh = ((y - knee) / (rise - knee)).clamp(0., 1.);
        let gap =
            ((82. + 12. * ankle + hips * 0.35 * thigh - radius).max(0.)) * (1. - thigh.powi(5));
        let split = ((y - rise) / 122.).clamp(0., 1.);
        let join = (split * (2. - split)).sqrt();
        let lateral = (1. - c) * (1. - join) + 2. * outer.max(0.) * join;
        let depth = s * (1. - join) + bridge * join;
        let opening = pulse((a - pocket) / 0.006) * welt;
        let lip = pulse((a - pocket - 0.01) / 0.004) * welt;
        let fly =
            pulse((a - 0.037) / 0.004) * pulse(((y - rise - 123.) / 69.).powi(4)) * side.max(0.);
        let seam = 1.7 * lip - 1.8 * opening - 1.1 * fly;
        let dye = 1. - 0.44 * opening - 0.28 * fly
            + 0.10 * s.max(0.) * pulse((y - knee - 78.) / 259.)
            - 0.21 * pulse((y - 85.) / 3.)
            - 0.11 * pulse((a - 0.5) / 0.025)
            - 0.18 * pulse(lateral * 9.)
            - 0.12 * pulse((y - rise - 183.) / 26.)
            + 0.021 * fold;
        let p = vec3(
            side * (gap + radius * lateral + seam * outer),
            y,
            0.5 * (front + back) + depth * (0.5 * (front - back) + fold + seam),
        );
        let stitch = lip * (0.49 + 0.085 * (j as f32 * std::f32::consts::PI).cos());
        (p, (fabric * dye).lerp(rgb(123., 101., 74.), stitch))
    });
}

fn shoe(mesh: &mut Mesh, side: f32) {
    // A raised welt and round forefoot on a flatter, narrower heel.
    let rows = [
        [0., 46., 178., -73.],
        [4., 49., 184., -76.],
        [16., 49., 185., -76.],
        [19., 47., 183., -74.],
        [24., 46., 180., -73.],
        [42., 46., 174., -71.],
        [53., 44., 153., -69.],
        [72., 42., 78., -65.],
        [99., 38., 33., -57.],
        [111., 31., 25., -48.],
    ];
    mesh.patch(48, 42, true, FABRIC, |u, v| {
        let y = 111. * v;
        let [w, f, b] = section(&rows, y);
        let (s, c) = (u * TAU).sin_cos();
        let z = 0.5 * (f + b + (f - b) * c);
        let x = s * w * (1. + 0.19 * c + 0.40 * c * c - 0.19 * pulse((z - 32.) / 43.));
        let toe = (z.max(0.) / 185.).powi(6);
        let p = vec3(
            x + side * (94. + 0.132 * z),
            y + 8. * toe,
            z - 0.132 * side * x,
        );
        let upper = rgb(66., 56., 50.)
            * (1. - 0.31 * pulse((z - 133.) / 5.) - 0.38 * pulse((y - 88.) / 16.));
        let sole = rgb(36., 33., 34.) + rgb(73., 61., 45.) * pulse((y - 16.) / 1.8);
        (p, sole.lerp(upper, ((y - 18.) * 0.32).clamp(0., 1.)))
    });
}

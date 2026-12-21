//! Facial landmarks are measured up from the underside of the chin.
//! +Z looks out of the face, the coronal origin passes through the ears.
use super::*;
use body::section;
use std::f32::consts::TAU;

const SKULL: &[[f32; 4]] = &[
    [0., 4., 66., 56.],
    [3., 19., 79., 28.],
    [9., 32., 87., 5.],
    [18., 43., 90., -14.],
    [27., 51., 88., -23.],
    [38., 57., 90., -31.],
    [49., 61., 91., -42.],
    [63., 64., 90., -55.],
    [80., 68., 88., -74.],
    [96., 71., 87., -90.],
    [111., 71., 85., -100.],
    [123., 70., 88., -106.],
    [134., 71., 91., -109.],
    [147., 73., 89., -110.],
    [164., 73., 85., -107.],
    [181., 71., 78., -102.],
    [196., 66., 67., -94.],
    [209., 55., 52., -80.],
    [220., 40., 34., -63.],
    [227., 24., 13., -44.],
    [230., 1., -12., -15.],
];

pub(super) fn skin_tone(c: &Character) -> Vec3 {
    let t = value(c, "skin");
    let warm = value(c, "warmth");
    let mid = rgb(199., 139., 107.);
    mid.lerp(
        if t < 0. {
            rgb(247., 206., 180.)
        } else {
            rgb(80., 43., 34.)
        },
        t.abs(),
    ) + vec3(0.032, -0.008, -0.059) * warm
}

fn fall(x: f32) -> f32 {
    (-x * x).exp()
}
fn bump(x: f32, y: f32) -> f32 {
    (-x * x - y * y).exp()
}

struct Face {
    skin: Vec3,
    width: f32,
    chin: f32,
    jaw: f32,
    cheeks: f32,
    nose: f32,
    bridge: f32,
    mouth: f32,
    lips: f32,
    spacing: f32,
    eyes: f32,
    brow: f32,
    asymmetric: f32,
    age: f32,
    rough: f32,
}
impl Face {
    fn new(c: &Character) -> Self {
        let get = |key| value(c, key);
        Self {
            skin: skin_tone(c),
            width: 1. + 0.105 * get("head"),
            chin: 10. * get("chin"),
            jaw: 11. * get("jaw"),
            cheeks: get("cheeks"),
            nose: 1. + 0.25 * get("nose"),
            bridge: get("bridge"),
            mouth: 25. + 5. * get("mouth"),
            lips: 1. + 0.38 * get("lips"),
            spacing: 30.5 + 4.5 * get("spacing"),
            eyes: 1. + 0.14 * get("eyes"),
            brow: get("brow") * 5.,
            asymmetric: get("asymmetry") * 3.5,
            age: get("age"),
            rough: get("roughness"),
        }
    }
    fn radius(&self, y: f32, w: f32) -> f32 {
        self.width
            * w
            * (1.
                + self.jaw / 57. * fall((y - 32.) / 24.)
                + self.cheeks * 0.07 * fall((y - 88.) / 19.))
    }
    fn eye_y(&self, side: f32) -> f32 {
        110. + side * self.asymmetric * 0.45
    }
    fn surface(&self, x: f32, y: f32) -> (Vec3, Vec3) {
        let [w, f, b] = section(SKULL, y);
        let q = x / self.radius(y, w);
        let cos = (1. - q * q).max(0.).sqrt();
        let z = 0.5 * (f + b + (f - b) * cos);
        let (offset, color) = self.detail(x, y, cos);
        (vec3(x, y + 1510., z + offset), color)
    }
    fn detail(&self, x: f32, y: f32, cos: f32) -> (f32, Vec3) {
        let a = x.abs() / self.width;
        let eye = (a - self.spacing) / (self.eyes * 20.);
        let lids = y - self.eye_y(x.signum());
        let orbit = bump(eye, lids / 13.);
        let brow = bump(
            eye * 0.87,
            (lids - 17. - self.brow - x.signum() * self.asymmetric) / 10.,
        );
        let cheek = bump((a - 39.) / 23., (y - 87. - self.cheeks * 5.) / 20.);
        let hollow = bump((a - 48.) / 16., (y - 53.) / 26.);
        let cheek_pad = fall((y - 76.) / 85.) * a * a * 0.005;
        let side = fall((y - 120.) / 50.) * a * a * 0.002;
        let sn = a / self.nose;
        let tip = bump(sn / 10., (y - 77.) / 8.3);
        let ridge = bump(sn / (9.0 + 0.8 * self.bridge), (y - 92.) / 23.);
        let wing = bump((sn - 11.) / 5.6, (y - 72.) / 6.3);
        let septum = bump(sn / 3.3, (y - 69.) / 5.);
        let nostril = bump((sn - 8.3) / 3.6, (y - 68.8) / 1.9);
        let smile = bump((a - 20. - (67. - y) * 0.34) / 3.2, (y - 54.) / 17.);
        let muzzle = bump(a / 33., (y - 47.) / 17.);
        let philtrum = bump((a - 3.) / 2.6, (y - 60.) / 6.);
        let under_eye = bump(eye, (lids + 9. + (a - 32.) * 0.07) / 4.);
        let chin = bump(x / 29., (y - 17.) / 13.);
        let nose = tip * (15. + self.bridge * 3.5)
            + ridge * (14. + self.bridge * 6.)
            + wing * 9.5
            + septum * 5.
            - nostril * 2.3;
        let z = cheek_pad + side + (6. + self.cheeks * 4.6) * cheek
            - (3. + self.age * 2.) * hollow
            - 9.2 * orbit
            + 4.0 * brow
            + nose
            + muzzle * 4.
            + philtrum * 1.1
            + chin * (self.chin + 1.)
            - smile * (0.65 + 0.7 * self.age)
            - under_eye * (0.6 + 0.55 * self.age);
        let shade = 1.
            - 0.16 * orbit
            - 0.075 * under_eye
            - 0.032 * smile
            - 0.06 * hollow
            - 0.59 * nostril
            - 0.16 * bump(sn / 17., (y - 67.) / 4.3)
            - 0.08 * bump(a / 17., (y - 33.) / 4.);
        let blush = vec3(0.036, -0.023, -0.013) * (cheek * 0.9 + tip + wing * 0.55 + orbit * 0.4);
        let weight = (cos * 3.).clamp(0., 1.);
        (
            z * weight,
            self.skin.lerp(self.skin * shade + blush, weight),
        )
    }
    fn eyes(&self, mesh: &mut Mesh, side: f32, c: &Character) {
        let cy = self.eye_y(side);
        let r = self.eyes;
        let cx = self.spacing * self.width;
        let eyelid = |u: f32| {
            let t = (u * 2. - 1.) * side;
            let x = side * (cx + t * 14.1 * r * self.width);
            let middle = cy + 1.15 * t;
            let arc = (1. - t * t).max(0.).powf(0.73);
            let up = middle + (4.65 - 0.85 * t - self.age * 0.48) * arc * r;
            let down = middle - (3.75 + t * 0.55) * arc * r;
            (x, down, up, arc)
        };
        let cornea = |x: f32, y: f32, arc: f32| {
            let mut p = self.surface(x, y).0;
            p.z += 0.55 + 4.25 * arc - 0.048 * (y - cy).powi(2) * arc;
            p
        };
        let iris = palette(c, "iris");
        mesh.patch(84, 32, false, EYE, |u, v| {
            let (x, down, up, arc) = eyelid(u);
            let y = down + (up - down) * v;
            let p = cornea(x, y, arc);
            let dx = (x - side * cx + side * 0.38) / r;
            let dy = (y - cy - 0.65) / r;
            let d = dx.hypot(dy);
            let mut color = rgb(213., 203., 192.) * (0.86 + arc * 0.14);
            if d < 5.98 {
                let angle = dy.atan2(dx);
                let rays = 0.07 * (angle * 47.).sin() + 0.06 * (angle * 114.).cos();
                color = iris * (0.77 + rays - 0.048 * dy + 0.16 * fall((d - 3.1) / 0.5));
                color = color.lerp(rgb(31., 25., 23.), ((d - 4.8) * 1.05).clamp(0., 1.));
                color = color.lerp(rgb(13., 10., 10.), ((2.7 - d) * 2.4).clamp(0., 1.));
            }
            color *= 0.98 - 0.5 * v.powi(3) - 0.08 * (1. - v).powi(4);
            let reflection = bump((dx + 1.8) / 0.93, (dy - 2.65) / 0.7)
                + bump((dx + 2.7) / 0.32, (dy - 1.5) / 0.32);
            (p, color.lerp(Vec3::ONE, reflection.min(1.)))
        });
        for upper in [true, false] {
            mesh.patch(56, 10, false, SKIN, |u, v| {
                let (x, down, up, arc) = eyelid(u);
                let (t, edge, dy) = if upper {
                    (v, up, 7.5)
                } else {
                    (1. - v, down, -5.7)
                };
                let y = edge + t * dy * (0.5 + 0.5 * arc);
                let (mut p, mut color) = self.surface(x, y);
                let dz = cornea(x, edge, arc).z - self.surface(x, edge).0.z;
                p.z += 0.18 + (dz + 0.18) * (1. - t).powi(2) + 1.45 * arc * fall((t - 0.29) / 0.27);
                color *= if upper {
                    1. - 0.19 * fall((t - 0.67) / 0.12) - 0.61 * fall(t / 0.12)
                } else {
                    1. - 0.17 * fall(t / 0.21)
                };
                (p, color)
            });
        }
        let hair = palette(c, "hair_color");
        mesh.patch(54, 8, false, HAIR, |u, v| {
            let t = if side > 0. { u } else { 1. - u };
            let x = side * (cx - 19. + 40. * t);
            let y = cy + 16. + self.brow + self.asymmetric * side + 3.45 * (3.7 * t - 0.25).sin()
                - 3.4 * t * t
                + (v - 0.5) * 5.1 * (1. - t.powi(2)).max(0.).sqrt() * (t * 12.).min(1.);
            let (mut p, col) = self.surface(x, y);
            p.z += 0.34 + 0.5 * (1. - (2. * v - 1.).powi(2));
            let strands = 0.07 * (u * 183. + v * 6.).sin();
            (
                p,
                col.lerp(
                    hair,
                    (0.72 + strands - 0.17 * (2. * v - 1.).abs()).clamp(0., 1.),
                ),
            )
        });
    }
    fn lips(&self, mesh: &mut Mesh) {
        let base = self.skin * vec3(0.88, 0.59, 0.64) + vec3(0.045, 0.006, 0.02);
        for upper in [true, false] {
            mesh.patch(72, 14, false, LIP, |u, v| {
                let t = u * 2. - 1.;
                let x = t * self.mouth;
                let arc = (1. - t * t).max(0.).powf(0.8);
                let seam = 46.5 - 0.48 * fall(t / 0.19)
                    + 0.42 * fall((t.abs() - 0.32) / 0.23)
                    + 1.3 * t * t
                    + t * self.asymmetric * 0.38;
                let bow = 5.0 + 2.0 * fall((t.abs() - 0.24) / 0.22);
                let (distance, dy) = if upper { (v, bow) } else { (1. - v, -7.2) };
                let y = seam + dy * distance * arc * self.lips;
                let (mut p, skin) = self.surface(x, y);
                let shape = if upper {
                    1.7 + 2.7 * fall((distance - 0.27) / 0.36)
                } else {
                    1.7 + 3.0 * fall((distance - 0.41) / 0.34)
                };
                p.z += 0.26 + shape * arc * self.lips * (1. - distance.powi(3));
                let color =
                    base * (if upper { 0.93 } else { 1.02 }) * (1. - 0.49 * fall(distance / 0.17));
                (p, color.lerp(skin, distance.powi(3)))
            })
        }
    }
}

pub(super) fn build(mesh: &mut Mesh, c: &Character) {
    let face = Face::new(c);
    mesh.patch(208, 176, true, SKIN + face.rough * 0.1, |u, v| {
        let y = v * 230.;
        let [w, f, b] = section(SKULL, y);
        let (s, z) = (TAU * u).sin_cos();
        let x = s * face.radius(y, w);
        let (offset, color) = if z > 0. {
            face.detail(x, y, z)
        } else {
            (0., face.skin)
        };
        (
            vec3(x, y + 1510., 0.5 * (f + b + (f - b) * z) + offset),
            color,
        )
    });
    for side in [-1., 1.] {
        face.eyes(mesh, side, c);
        mesh.patch(40, 32, true, SKIN, |u, v| {
            let theta = (v - 0.5) * 3.13;
            let (s, z) = (TAU * u).sin_cos();
            let a = s * theta.cos();
            let h = theta.sin();
            let shell = fall((a.hypot(h) - 0.78) / 0.19);
            let x = face.width * 69. + a * 15. * side + h * 3.;
            let p = vec3(
                x * side,
                1610. + 30. * h,
                5. + z * theta.cos() * 11. + shell * 3. - h * 6.,
            );
            (p, face.skin * (0.78 + 0.22 * shell))
        });
    }
    face.lips(mesh);
    hair(mesh, c, &face);
}

// A cap follows the cranium from nape to temples. Tapered fluted locks
// follow a changing longitude so that they part and sweep over the crown.
fn hair(mesh: &mut Mesh, c: &Character, face: &Face) {
    if c.get("hair") == 2 {
        return;
    }
    let swept = c.get("hair") == 0;
    let hair = palette(c, "hair_color");
    let lock = |t: f32, v: f32, layer: f32| {
        let sweep = if swept { 0.55 } else { 0.075 };
        let angle = t - sweep * v * v * 1.75;
        let (s, z) = angle.sin_cos();
        let front = t.cos().max(0.);
        let nape = 74. + 42. * t.cos();
        let hairline = nape + 57. * front.sqrt() + 6. * (t * 4.5).sin() * front
            - 15. * fall((t.sin().abs() - 0.976) * 32.) * front.sqrt();
        let y = hairline + (230. - hairline) * (1. - (1. - v).powi(2));
        let [w, f, b] = section(SKULL, y);
        let tuft = if swept {
            7. * front * (1. - v) * v * 4. + 2.5
        } else {
            1.6
        };
        let shell = (tuft + layer) * (0.32 + 0.68 * (v * 8.).min(1.));
        let r = face.radius(y, w) + shell * (1. - v * v);
        let mut p = vec3(
            s * r,
            1510. + y + shell * (0.35 + 0.65 * v),
            0.5 * (f + b + (f - b) * z) + shell * z * (1. - v),
        );
        p.x -= sweep * 16. * v * v;
        p.z -= v * v * 6.;
        p
    };
    mesh.patch(160, 44, true, HAIR, |u, v| {
        (
            lock(u * TAU, v, 0.),
            hair * (0.86 + 0.1 * (u * TAU * 53.).cos()),
        )
    });
    for i in 0..104 {
        let t = i as f32;
        let phase = t * TAU / 104.;
        let variation = (t * 131.1).sin();
        let tone = hair * (1.05 + variation * 0.17);
        mesh.patch(6, 24, false, HAIR, |u, v| {
            let edge = (2. * u - 1.).abs();
            let root = 0.017 * (variation + 0.4);
            let h = v * (1. - root) + root;
            let a = phase + (u - 0.5) * 0.082 + variation * 0.06 * (3.1 * v).sin();
            let tuft = (1. - edge * edge) * (1. - v.powi(2)) * (if swept { 2.1 } else { 0.86 });
            (
                lock(a, h.max(0.), tuft + 0.06),
                tone * (1. - 0.35 * edge + 0.12 * (u * 17.).sin()),
            )
        })
    }
}

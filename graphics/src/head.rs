//! Facial landmarks are measured up from the underside of the chin.
//! +Z looks out of the face, the coronal origin passes through the ears.
use super::*;
use body::section;
use std::f32::consts::TAU;

const SKULL: &[[f32; 4]] = &[
    [0., 4., 66., 56.],
    [3., 18., 77., 28.],
    [9., 30., 85., 5.],
    [18., 40., 89., -14.],
    [27., 49., 87., -23.],
    [38., 55., 90., -31.],
    [49., 59., 91., -42.],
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
    let mid = rgb(193., 132., 102.);
    mid.lerp(
        if t < 0. {
            rgb(248., 201., 178.)
        } else {
            rgb(76., 46., 38.)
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
    length: f32,
    depth: f32,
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
            jaw: 8.5 * get("jaw"),
            cheeks: get("cheeks"),
            nose: 1. + 0.25 * get("nose"),
            bridge: get("bridge"),
            length: get("nose_length") * 5.5,
            depth: get("brow_depth") * 3.8,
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
                + self.jaw / 57. * fall((y - 32.) / 35.)
                + self.cheeks * 0.05 * fall((y - 88.) / 25.))
    }
    fn eye_y(&self, side: f32) -> f32 {
        110. + side * self.asymmetric * 0.45
    }
    fn nasal_axis(&self, y: f32) -> f32 {
        self.asymmetric * 0.56 * fall((y + self.length - 76.) / 23.)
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
        let orbit = bump(eye, lids / 14.);
        let brow = bump(
            eye * 0.87,
            (lids - 17. - self.brow - x.signum() * self.asymmetric) / 10.,
        );
        let cheek = bump(
            (a - 37.) / 23.,
            (y - 85. - self.cheeks * 5. - 0.19 * (a - 32.)) / 19.,
        );
        let malar = bump((a - 24.) / 18., (y - 75. - 0.41 * (a - 24.)) / 19.);
        let masseter = bump((a - 49.) / 11., (y - 42.) / 19.);
        let hollow = bump((a - 46.) / 14., (y - 57. - 0.37 * (a - 44.)) / 23.);
        let cheek_pad = fall((y - 88.) / 63.) * a * a * 0.0046;
        let side = fall((y - 124.) / 36.) * a * a * 0.0015;
        let sn = (x - self.nasal_axis(y)).abs() / (self.nose * self.width);
        let nasal = y + self.length;
        let tip = bump(sn / 8.65, (nasal - 76.5) / 9.55);
        let ala = bump(
            (sn - 17.4 + 0.07 * (nasal - 73.).powi(2)) / 1.6,
            (nasal - 73.) / 6.7,
        );
        // The bridge flares towards the tip and blends into the glabella.
        let ridge = bump(
            sn / (8.6 + 0.8 * self.bridge + 1.5 * fall((nasal - 87.) / 14.)),
            (y - 93. + 0.55 * self.length) / (25. + 0.45 * self.length),
        );
        let wing = bump(
            (sn - 12.8 + 0.28 * (nasal - 73.)) / 4.6,
            (nasal - 72.5) / 6.1,
        );
        let septum = bump(sn / 3.8, (nasal - 68.7) / 4.95);
        let nostril = bump((sn - 9.8) / 4.4, (nasal - 68.9 - 0.32 * (sn - 9.8)) / 2.25);
        let fold = 19.5 + 0.43 * (68. - y) - 0.005 * (63. - y).powi(2) + 0.55 * (self.mouth - 25.);
        let smile = bump((a - fold) / 2.4, (y - 54.) / 16.);
        let corner = bump(
            (a - self.mouth) / 3.8,
            (y - 47. - x.signum() * self.asymmetric * 0.5) / 3.1,
        );
        let crest = bump(a / 17., (y - 52.) / 6.5);
        let roll = bump(a / 16., (y - 40.) / 5.4);
        let groove = bump(a / 16., (y - 33. + 0.006 * a * a) / 4.3);
        let muzzle = bump(a / 26., (y - 48.) / 18.);
        let philtrum = bump((a - 4. + 0.16 * (y - 58.)) / 2.5, (y - 59.) / 7.);
        let under_eye = bump(eye, (lids + 9. + (a - 32.) * 0.07) / 4.);
        let chin = bump(x / 22., (y - 17.) / 12.);
        let nose =
            tip * (14.3 + self.bridge * 2.8) + ridge * (15.3 + self.bridge * 4.95) + wing * 12.3
                - ala * 1.8
                + septum * 5.1
                - nostril * 3.05;
        // Forehead compression, orbital creases, and the smile fold deepen
        // together, with very different directions across these landmarks.
        let mature = (0.14 + self.age * 0.86).max(0.);
        let curve = y - 0.0024 * a * a + 0.75 * (0.26 * x).sin();
        let forehead = fall(a / 37.)
            * (fall((curve - 141.) / 0.93)
                + 0.81 * fall((curve - 148.) / 1.04)
                + 0.49 * fall((curve - 155.) / 1.1));
        let fan = fall((a - 51.) / 8.)
            * (fall((lids - 0.22 * (a - 47.)) / 0.94)
                + fall((lids + 1. + 0.43 * (a - 46.)) / 1.02));
        let eye_bag = fall(eye * 1.15) * fall((lids + 12. - 0.012 * (a - 32.).powi(2)) / 1.8);
        let crease = mature * (0.29 * forehead + 0.56 * fan + 0.72 * eye_bag + 0.67 * smile);
        let z = cheek_pad - crease * 0.86
            + side
            + (6.4 + self.cheeks * 4.6) * cheek
            + malar * (4.2 - 1.8 * mature + x.signum() * self.asymmetric * 0.37)
            + masseter * (2. + self.jaw * 0.32)
            - (3. + self.age * 2.) * hollow
            - 9.2 * orbit
            + (4.0 + self.depth) * brow
            + nose
            + muzzle * 5.6
            + crest * 2.65
            + roll * 2.1
            - groove * 1.45
            - corner * 1.4
            + philtrum * 1.35
            - 2.95 * bump(sn / 7.8, (nasal - 63.) / 4.15)
            + chin * (self.chin + 2.5)
            - smile * (0.57 + 0.42 * self.age)
            - under_eye * (0.6 + 0.55 * self.age);
        let pigment = (x * 12.6 + y * 37.6).sin() * (x * 0.2 - y * 0.81).cos();
        let freckles = fall((y - 91.) / 14.) * fall((a - 29.) / 23.) * pigment.max(0.).powi(6);
        // Occlusion from the hairline, nose, lower lip and orbital rim.
        let temples = fall((a - 58.) / 14.) * fall((y - 128.) / 43.);
        let shade = 1. - 0.10 * temples - 0.14 * crease - freckles * 0.13 + pigment * 0.012
            - 0.036 * mature * fall((y - 150.) / 30.)
            - 0.12 * bump((a - 13.) / 5., (nasal - 71.) / 3.)
            - 0.26 * orbit
            - 0.065 * brow
            - 0.105 * under_eye
            - 0.044 * smile
            - 0.19 * corner
            - 0.06 * hollow
            - 0.33 * nostril
            - 0.087 * ala
            - 0.16 * bump(sn / 17., (nasal - 67.) / 4.3)
            - 0.14 * groove;
        // Blood-rich regions across the midface, muted blue-grey around
        // the lower lid, and a warmer forehead above the supraorbital ridge.
        let blush = self.skin
            * (vec3(0.038, -0.044, -0.027)
                * (cheek * 0.95 + malar * 0.52 + tip + wing * 0.65 + orbit * 0.7 + corner)
                + vec3(-0.041, -0.032, 0.026) * under_eye
                + vec3(0.019, 0.024, -0.036) * fall((y - 146.) / 27.)
                + vec3(-0.032, 0.018, 0.036) * fall((y - 32.) / 25.));
        let weight = (cos * 3.).clamp(0., 1.);
        (
            z * weight,
            self.skin.lerp(self.skin * shade + blush, weight),
        )
    }
    fn eyes(&self, mesh: &mut Mesh, side: f32, c: &Character, closed: bool) {
        let cy = self.eye_y(side);
        // The aperture is widest just inside the pupil. Its upper peak is
        // medial to the lower trough, with a notch at the tear duct.
        let radius = self.eyes;
        let cx = self.spacing * self.width;
        let width = 14.12 * self.width * radius;
        let tilt = 0.78 + 2.4 * value(c, "lid_tilt");
        let axis = cy + 0.81;
        let peak = self.surface(side * cx, axis).0.z + 6.45 * radius;
        let iris = palette(c, "iris");
        let scale = 1.035 * radius.sqrt();
        let sclera_base = rgb(189., 184., 179.) * (0.916 - 0.085 * value(c, "skin"));
        let aperture = |t: f32| {
            let x = side * (cx + width * t);
            let middle = cy + tilt * t;
            let arc = (1. - t * t).max(0.).powf(0.74);
            let notch = fall((t + 0.866) / 0.102);
            let (bottom, top) = if closed {
                let seam = middle - (2.7 + 0.72 * t) * arc * radius;
                (seam, seam + 0.02 * arc)
            } else {
                (
                    middle - (3.71 + 1.28 * t - 0.52 * t * t) * arc * radius,
                    middle
                        + (4.03 - 0.81 * t - 1.28 * t * t - self.age * 0.46 - 1.32 * notch)
                            * arc
                            * radius,
                )
            };
            (x, bottom, top, arc)
        };
        // In the middle, both corneas point forward irrespective of the
        // orbital slope. The shallower sclera rolls back under the corners.
        let globe = |x: f32, y: f32, socket: f32| {
            let dx = (x - side * (cx - 0.62)) / scale;
            let dy = (y - axis) / scale;
            let d2 = dx * dx + dy * dy;
            let dome = peak - scale * (0.034 * d2 + 1.02 * (1. - (-d2 / 26.).exp()));
            let blend = (((x.abs() - cx).abs() / width - 0.47) / 0.53).clamp(0., 1.);
            let z = dome + (socket + 0.24 - dome) * blend * blend * (3. - 2. * blend);
            // Blend into the nasal side of the socket without a crease.
            let clearance = z - socket - 0.18;
            let smooth = (2.8 - clearance.abs()).max(0.).powi(2) * (1. - blend) / 11.2;
            vec3(
                x,
                y + 1510.,
                z.max(socket + 0.18) + smooth - 0.05 * blend.powi(3),
            )
        };
        const N: usize = 96;
        let columns: [_; N + 1] = std::array::from_fn(|i| {
            let t = (i as f32 * (2. / N as f32) - 1.) * side;
            let (x, bottom, top, arc) = aperture(t);
            let low = self.surface(x, bottom).0.z;
            let high = self.surface(x, top).0.z;
            (x, bottom, top, arc, low, high)
        });
        mesh.patch_indexed(N, 40, false, EYE, |i, j| {
            let (x, bottom, top, _, low, high) = columns[i];
            let v = j as f32 / 40.;
            let y = bottom + (top - bottom) * v;
            let p = globe(x, y, low + v * (high - low));
            let t = (x.abs() - cx) / width;
            let dx = (x - side * (cx - 0.62)) / scale;
            let dy = (y - axis) / scale;
            let d = dx.hypot(dy);
            let duct = ((-t - 0.71 - 0.08 * v) * 10.).clamp(0., 1.);
            let pink = rgb(197., 113., 98.) * (1. + 0.12 * fall((v - 0.32) / 0.18));
            let sclera = sclera_base.lerp(rgb(161., 109., 97.), t.powi(4));
            let mut color = sclera.lerp(pink, duct);
            // Pigment radiates through an amber collarette into a soft,
            // dark limbal ring. Feather both edges on the exported mesh.
            if d < 6.24 {
                let angle = dy.atan2(dx);
                let strand = (angle * 43. + (angle * 19. + d).cos()).sin();
                let fleck = (angle * 73. + d * 0.7).cos();
                let halo = fall((d - 3.12 - 0.19 * strand) / 0.48);
                let fibers = 0.145 * strand + 0.098 * fleck + 0.06 * (angle * 13.).sin();
                let pigment = iris.lerp(rgb(161., 106., 55.), 0.31 * halo)
                    * (0.94 + fibers + 0.13 * halo - 0.065 * dy);
                let rim = pigment.lerp(rgb(32., 29., 26.), ((d - 4.57) * 1.06).clamp(0., 1.));
                let pupil = rim.lerp(rgb(16., 12., 12.), ((2.68 - d) * 2.7).clamp(0., 1.));
                color = pupil.lerp(color, ((d - 5.53) / 0.71).clamp(0., 1.));
            }
            color *= 0.885 - 0.54 * v.powi(3) - 0.16 * (1. - v).powi(4) - 0.104 * t.powi(4);
            let reflection = bump((dx + 1.73) / 0.67, (dy - 1.39) / 0.5)
                + bump((dx + 2.72) / 0.31, (dy - 1.05) / 0.28);
            (p, color.lerp(Vec3::ONE, reflection * 0.86))
        });
        for upper in [true, false] {
            // Roll a narrow wet margin out from each globe contact, then
            // turn back into the upper fold or the pad below the eye.
            mesh.patch_indexed(N, 14, false, SKIN, |i, j| {
                let (x, bottom, top, arc, low, high) = columns[i];
                let (edge, socket, row) = if upper {
                    (top, high, j)
                } else {
                    (bottom, low, 14 - j)
                };
                let contact = globe(x, edge, socket);
                let t = (x.abs() - cx) / width;
                let u = row as f32 / 14.;
                let dy = if upper {
                    if closed { 15. } else { 9.1 - 0.52 * t }
                } else {
                    -9.4
                };
                let x = x + side * 3.12 * t.powi(3) * (1. - (1. - u).powi(2));
                let y = edge + dy * u.powf(1.29) * (0.43 + 0.57 * arc);
                let (mut p, mut color) = self.surface(x, y);
                let bulge = if upper {
                    1.62 * fall((u - 0.28) / 0.31) - 0.16 * fall((u - 0.64) / 0.11)
                } else {
                    0.82 * fall((u - 0.26) / 0.16)
                };
                let taper = (1. - t.powi(4)).max(0.);
                p.z += (contact.z - socket) * (1. - u * u).powi(4) + bulge * taper + 0.11 * taper
                    - 0.38 * u.powi(4);
                color *= if upper {
                    1. - taper * (0.39 * fall((u - 0.64) / 0.1) + 0.65 * fall(u / 0.18))
                } else {
                    1. - taper * (0.12 * fall((u - 0.45) / 0.12) + 0.17 * fall(u / 0.18))
                };
                // Reduce the cheek's high-frequency pigment across the
                // thinner, warmer skin next to the lid margin.
                color = color.lerp(self.skin * vec3(0.75, 0.68, 0.68), 0.26 * taper * (1. - u));
                if row == 0 {
                    p = contact;
                }
                let wet = self.skin * vec3(0.96, 0.79, 0.8) + vec3(0.036, 0.041, 0.04);
                (p, color.lerp(wet, taper * fall(u / 0.107)))
            });
        }
        let hair = palette(c, "hair_color");
        let lashes = hair.lerp(rgb(29., 19., 18.), 0.7);
        // Break up the fringe on each side without changing the number or
        // order of vertices between expression targets.
        let scatter = |i: usize, phase: f32| {
            let seed = (i as f32 * phase + 4.2 * side).sin() * 711.1;
            2. * seed.rem_euclid(1.) - 1.
        };
        mesh.patch_indexed(N, 3, false, HAIR, |i, j| {
            let (x, _, top, arc, _, high) = columns[i];
            let t = (x.abs() - cx) / width;
            let v = j as f32 / 3.;
            let density = ((t + 0.93) * 3.2).clamp(0., 1.) * arc.sqrt();
            let mut p = globe(x, top, high);
            p.y += (v - 0.28) * density * (1.03 + t * 0.37);
            p.z += (1.73 + 0.09 * v) * density;
            (p, lashes * (0.78 + v * 0.66))
        });
        for upper in [true, false] {
            let count = if upper { 78 } else { 38 };
            for i in 0..count {
                let u = (i as f32 + 0.5 + 0.32 * scatter(i, 3.73)) / count as f32;
                let t = 1.65 * u - 0.71;
                let (x, bottom, top, arc) = aperture(t);
                let y = if upper { top } else { bottom };
                let mut root = globe(x, y, self.surface(x, y).0.z);
                root.y += if upper { 0.19 } else { -0.45 } * arc;
                root.z += if upper { 1.36 } else { 0.26 } * arc.sqrt();
                let growth = (0.81 + 0.24 * scatter(i, 23.1)) * (0.52 + 0.48 * arc);
                let fan = 0.36 + 0.59 * t + 0.15 * scatter(i, 18.42);
                let length = growth * if upper { 5.6 } else { 3.4 };
                let curl = if upper {
                    if closed { -0.86 } else { -0.13 }
                } else {
                    -0.49
                };
                mesh.patch(1, 4, false, HAIR, |u, v| {
                    let across = (u - 0.5) * (1. - 0.8 * v) * if upper { 0.24 } else { -0.18 };
                    let rise =
                        curl + 0.115 * scatter(i, 7.34) + v * if upper { 0.64 } else { -0.21 };
                    let delta = vec3(fan * side, rise, 1. - 0.33 * v) * length * v;
                    let color = lashes * (1. + 0.24 * scatter(i, 31.23));
                    let fade = if upper { 0.56 * v * v } else { 0.21 + 0.43 * v };
                    let color = color.lerp(self.skin, fade);
                    (root + delta + Vec3::X * across, color)
                });
            }
        }
        // A soft underlayer occupies the brow ridge. Hairs stand upright
        // near the nose, then bend out and sweep down towards the temples.
        let brow = |t: f32, h: f32| {
            let x = side * (cx + self.width * (44. * t - 21.));
            let arch = 4.1 * fall((t - 0.595) / 0.38) - 3.1 * t.powi(4);
            let brow_height = (13.8 + self.brow + self.asymmetric * side).max(8.8);
            let thickness = 4.54 * (1. - 0.86 * t.powi(3)) * (1. - 0.31 * fall(t * 11.));
            let y = cy + brow_height + arch + h * thickness;
            let (mut p, col) = self.surface(x, y);
            let rate = (1. - h.powi(2)).max(0.);
            let density = rate * rate * (1. - fall(t * 9.)) * (1. - t.powi(9));
            p.z += 0.055 + 0.34 * density;
            (p, col, density)
        };
        let pigment = hair * 0.72;
        mesh.patch(66, 10, false, SKIN, |u, v| {
            let t = if side > 0. { u } else { 1. - u };
            let (p, color, density) = brow(t, 2. * v - 1.);
            let texture = (t * 212. - v * 12. + (v * 7.).sin()).sin();
            (p, color.lerp(pigment, (0.87 + 0.115 * texture) * density))
        });
        for i in 0..207 {
            let k = (i as f32 + 0.5 + 0.38 * scatter(i, 3.9)) / 207.;
            let t = 0.019 + 0.82 * k;
            let start = 0.79 * scatter(i, 19.87) - 0.24 * fall(t * 5.);
            let length = (0.124 + 0.036 * scatter(i, 41.36)) * (1. - 0.72 * fall(t * 5.));
            let end = 0.63 * fall(t * 5.) + 0.48 * start + 0.42 * scatter(i, 21.67);
            let path: [_; 4] = std::array::from_fn(|j| {
                let v = j as f32 / 3.;
                let h = start + (end - start) * v + 0.57 * v * (1. - v);
                let mut p = brow(t + length * v, h).0;
                p.z += 0.08 + 1.14 * v * (1. - v) + 0.07 * scatter(i, 43.4) * v;
                p
            });
            mesh.patch_indexed(1, 3, false, HAIR, |i_edge, j| {
                let v = j as f32 / 3.;
                let d = path[(j + 1).min(3)] - path[j.saturating_sub(1)];
                let across = vec3(d.y, -d.x, 0.).normalize();
                let width = (i_edge as f32 - 0.5) * 0.22 * (1. - 0.82 * v);
                let color = pigment * (1.13 + 0.48 * scatter(i, 6.91));
                let color = color.lerp(self.skin, 0.055 + 0.25 * v * v);
                (path[j] + across * width, color)
            });
        }
    }
    fn lips(&self, mesh: &mut Mesh) {
        let base = self.skin * vec3(0.89, 0.67, 0.76) + vec3(0.045, 0.006, 0.02);
        for upper in [true, false] {
            mesh.patch(96, 16, false, LIP, |u, v| {
                let t = u * 2. - 1.;
                let a = t.abs();
                let x = t * self.mouth;
                let arc = (1. - t * t).max(0.).powf(0.86);
                let tubercle = fall(t / 0.18);
                let peak = fall((a - 0.29) / 0.22);
                let seam = 46.7 - 0.83 * tubercle + 0.52 * peak
                    - 0.65 * fall((a - 0.73) / 0.24)
                    - 0.22 * t * t
                    + t * self.asymmetric * 0.5;
                let (d, dy) = if upper {
                    (v, 6.3 + 1.92 * peak - 0.47 * tubercle)
                } else {
                    (1. - v, -8.9 - 0.68 * peak + 1.7 * t * t)
                };
                let y = seam + dy * d * arc * self.lips;
                let (mut p, skin) = self.surface(x, y);
                // Both halves turn inward to meet at the same depth. Volume
                // comes from one central upper lobe and two lower cushions.
                let fold = if upper {
                    (3.1 + 0.94 * tubercle + 0.42 * peak) * d * (1. - d).powi(2) * 5.5
                } else {
                    (2.35 + 0.52 * peak) * d * (1. - d).powi(2) * 6.1
                };
                let striae = (t * 105. + 0.66 * (t * 39.).cos() + t * d * 2.).cos();
                let relief =
                    1.12 * (1. - d * d).powi(2) + fold * 0.79 + 0.16 * striae * d * (1. - d);
                p.z += 0.055 + relief * arc * self.lips;
                let wet = 1. - 0.52 * fall(d / 0.139) - 0.08 * a;
                let color = base * (if upper { 0.94 } else { 1.045 }) * wet;
                (p, color.lerp(skin, d.powi(2)) * (1. + 0.028 * striae))
            });
        }
    }
}

fn root_height(t: f32, swept: bool) -> f32 {
    let front = t.cos().max(0.);
    let recede = fall((t.sin().abs() - 0.976) * 32.);
    let fringe = (t * 41. + 0.6 * (t * 19.).sin()).sin() * 0.8 + (t * 83.).cos() * 0.45;
    74. + 42. * t.cos()
        + (if swept { 63. } else { 55. }) * front.sqrt()
        + 4.5 * (t * 4.).sin() * front
        - 15. * recede * front.sqrt()
        + fringe
}

pub(super) fn build(mesh: &mut Mesh, c: &Character, preview: Preview) {
    let first = mesh.vertices.len();
    let face = Face::new(c);
    let swept = c.get("hair") == 0;
    let hair_shadow = if c.get("hair") == 2 { 0. } else { 1. };
    let columns: [_; 208] = std::array::from_fn(|i| {
        // Concentrate samples around the nose and lips without increasing
        // the number of triangles on the back of the skull.
        let t = TAU * i as f32 / 208.;
        let angle = t - 0.62 * t.sin();
        (angle.sin_cos(), root_height(angle, swept))
    });
    let sections: [_; 177] = std::array::from_fn(|j| {
        let t = j as f32 / 176.;
        let y = 230. * t - 15. * ((t - 0.34) * TAU).sin() - 15. * (0.34 * TAU).sin();
        let [w, f, b] = section(SKULL, y);
        (y, face.radius(y, w), f, b)
    });
    mesh.patch_indexed(208, 176, true, SKIN + face.rough * 0.1, |i, j| {
        let (y, radius, f, b) = sections[j];
        let ((s, z), root) = columns[i];
        let hair_shadow = hair_shadow * ((y - 100.) * 0.05).clamp(0., 1.);
        let x = s * radius;
        let (offset, color) = if z > 0. {
            face.detail(x, y, z)
        } else {
            (0., face.skin)
        };
        (
            vec3(x, y + 1510., 0.5 * (f + b + (f - b) * z) + offset),
            color
                * (1.
                    - hair_shadow
                        * (0.13 * fall((y - root - 0.8) / 5.5) + 0.13 * fall((y - root) / 16.))),
        )
    });
    for side in [-1., 1.] {
        face.eyes(mesh, side, c, preview == Preview::Blink);
        // Elliptical nares on the underside of the wings. Follow both the
        // tip length and the nasal breadth, even for the most compact face.
        mesh.patch(24, 8, false, SKIN, |u, v| {
            let k = (2. * u - 1.) * side;
            let x = side * (9.55 + 4.18 * k) * face.nose * face.width;
            let y = 68.85 - face.length + k * 1.35 - k * k * 0.58
                + (2. * v - 1.) * 1.88 * (1. - k * k).sqrt();
            let (mut p, skin) = face.surface(x + face.nasal_axis(y), y);
            p.z += 0.22;
            let depth = (1. - k.powi(4)) * (1. - (2. * v - 1.).powi(4));
            (p, skin * (1. - 0.70 * depth))
        });
        // An outward-facing pinna, tilted back from the tragus and tucked
        // into the temporal region. The local horizontal axis points back.
        mesh.patch(68, 60, true, SKIN, |u, v| {
            let (h, scale) = ((v - 0.5) * 3.13).sin_cos();
            let (s, out) = (TAU * u).sin_cos();
            let t = side * s * scale;
            // The antihelix divides around the triangular fossa. A second
            // short spur enters the bowl from the temple above the tragus.
            let aperture = bump((t + 0.31) / 0.20, (h + 0.12) / 0.19);
            let helix = fall((t.hypot(h) - 0.856) / 0.105) * (1. - 0.85 * fall((h + 0.78) / 0.24));
            let concha = bump((t + 0.1) / 0.48, (h + 0.08) / 0.42);
            let antihelix = fall((t - 0.395 + 1.28 * h * h) / 0.146) * fall((h - 0.015) / 0.58);
            let fork = bump((t + 0.08) / 0.44, (h - 0.36 + 0.21 * t) / 0.094);
            let spur = bump((t + 0.44) / 0.375, (h - 0.126 + 0.14 * t) / 0.087);
            let tragus = bump((t + 0.665) / 0.18, (h + 0.117) / 0.159);
            let lobe = bump((t + 0.24) / 0.45, (h + 0.68) / 0.2);
            let relief = 6.3 * helix + 3.8 * antihelix + 3.95 * fork + 4.7 * spur + 5.2 * tragus
                - 3.15 * concha
                + 2.5 * lobe;
            let extent = out * scale * 6.65 + out.max(0.) * relief;
            let x = face.width * 69.5 + 2.65 + 5.6 * t + 3.0 * h + extent;
            let z = 3. - t * (16.7 + 3.1 * h) - 6.5 * h + 0.36 * extent;
            let light = 0.79 + 0.20 * helix + 0.12 * antihelix - 0.21 * concha - 0.43 * aperture
                + 0.1 * (lobe + fork + spur + tragus);
            (
                vec3(x * side, 1609. + 31. * h, z),
                face.skin * vec3(1.06, 0.94, 0.93) * light,
            )
        });
    }
    face.lips(mesh);
    if preview == Preview::Smile {
        // Lift and spread both oral commissures together with the surrounding
        // tissue and lift the cheek pads under the lower eyelids.
        for v in &mut mesh.vertices[first..] {
            let [x, height, z] = v.position;
            if z < 32. || height > 1622. {
                continue;
            }
            let y = height - 1510.;
            let corner = bump((x.abs() - face.mouth) / 14., (y - 47.) / 15.);
            let cheek = bump((x.abs() - 38.) / 19., (y - 81.) / 17.);
            v.position[0] += x.signum() * 3.5 * corner;
            v.position[1] += 6.6 * corner + 3.1 * cheek;
            v.position[2] += 2.6 * cheek - 2.2 * corner;
        }
    }
    hair(mesh, c, &face);
}

// A cap follows the cranium from nape to temples. Tapered fluted locks
// follow a changing longitude so that they part and sweep over the crown.
fn hair(mesh: &mut Mesh, c: &Character, face: &Face) {
    if c.get("hair") == 2 {
        return;
    }
    let style = c.get("hair");
    let swept = style == 0;
    let bob = style == 3;
    let coils = style == 4;
    let hair = palette(c, "hair_color");
    let lock = |t: f32, v: f32, layer: f32| {
        let sweep = if swept {
            0.87
        } else if bob {
            -0.23
        } else {
            0.075
        };
        let angle = t - sweep * v * (1.35 + 0.48 * v);
        let (s, z) = angle.sin_cos();
        let front = t.cos().max(0.);
        let hairline = root_height(t, swept);
        let y = hairline + (230. - hairline) * (1. - (1. - v).powi(2));
        let [w, f, b] = section(SKULL, y);
        let tuft = if swept {
            12. * front * (1. - v) * v * 4. + 5.0
        } else if coils {
            let wave = (32. * t + 2.1 * (v * 52.).cos()).sin();
            let whorl = (75. * v + 2.4 * (t * 24.).sin()).cos();
            (14. + 3.5 * wave + 3.5 * whorl) * (1. - 0.43 * v)
        } else if bob {
            9. + 4. * (v * TAU * 0.5).sin()
        } else {
            1.6
        };
        let shell = (tuft + layer) * (0.32 + 0.68 * (v * 8.).min(1.));
        let r = face.radius(y, w) + shell * (1. - v * v) + 3. * v * v;
        let mut p = vec3(
            s * r,
            1510. + y + shell * (0.35 + 0.65 * v),
            0.5 * (f + b + (f - b) * z) + shell * z * (1. - v) + v * v * z * 3.,
        );
        p.x -= sweep * 16. * v * v;
        p.z -= v * v * 6.;
        p
    };
    if coils {
        mesh.patch(320, 108, true, HAIR, |u, v| {
            let phase = u * TAU;
            let coil = (phase * 61. + 3. * (v * 82.).cos()).cos();
            let wisp = (phase * 108. + 5. * (v * 44.).sin()).sin();
            let curl = (coil + wisp) * (1. - v * v);
            let h = v + 0.017 * curl * (1. - v);
            (
                lock(phase, h.max(0.), 2. * curl),
                hair * (0.81 + 0.20 * curl),
            )
        });
        return;
    }
    if bob {
        // Lines of hair run continuously from the crown down over the ears.
        // Curve the ends towards the neck and vary their length at the part.
        for i in 0..76 {
            let t = i as f32;
            let variation = (t * 37.7 + 2. * (t * 3.44).sin()).sin();
            let wave = (t * 0.31).cos();
            mesh.patch(8, 52, false, HAIR, |u, v| {
                let angle = 0.94 + (t - 1.72 * (u - 0.5)) * (TAU - 1.88) / 75.;
                let (s, z) = angle.sin_cos();
                let edge = (u - 0.5) * 2.;
                let width = 1. - edge * edge;
                let top = lock(angle, 0.32, 1.2);
                let length = 1470. + 12. * wave + variation * 6. + edge * edge * 3.;
                let blend = (v * 3.6).min(1.);
                let bulge = ((v * 0.89 + 0.11) * TAU * 0.5).sin();
                let volume = 16. * bulge + 3. * width + variation * 2.5;
                let x = s * (face.width * 78. + volume + wave * 3. * (v * TAU).sin());
                let end = vec3(x, length, -12. + (98. + volume) * z + 9. * v * wave);
                let mut p = top.lerp(end, blend);
                p.y = top.y + (length - top.y) * v;
                let sheen = 0.82 + 0.16 * variation + 0.08 * (u * 23.).sin() + 0.15 * width;
                (p, hair * sheen * (0.9 + 0.1 * bulge))
            });
        }
    }
    mesh.patch(160, 44, true, HAIR, |u, v| {
        (
            lock(u * TAU, v, 0.),
            hair * (0.86 + 0.1 * (u * TAU * 53.).cos()),
        )
    });
    // Tapered locks crossing the forehead on the long side of the part.
    if swept {
        for i in 0..52 {
            let t = i as f32;
            let angle = 0.87 - t * 0.034;
            let split = (t * 37.9).sin();
            mesh.patch(6, 26, false, HAIR, |u, v| {
                let progress = v;
                let a = angle - 0.49 * (1. - v).powi(2)
                    + (u - 0.5) * (0.016 + 0.13 * v.sqrt())
                    + 0.06 * split * (v * 5.).sin();
                let root = (-0.14 - 0.07 * split) * fall((angle - 0.32) / 0.47);
                let h = root + (0.83 - root) * v;
                let tube = 1. - (2. * u - 1.).powi(2);
                let mut p = lock(
                    a,
                    h.max(0.),
                    (3.1 + split * 2. + tube * 2.9) * (0.5 + 0.5 * (v * 3.).sin()),
                );
                p.y += h.min(0.) * 86.;
                p.z += 5. + 6. * (1. - progress) * tube;
                (
                    p,
                    hair * (0.80 + 0.20 * tube + split * 0.21 + 0.16 * (u * 24. + v).cos()),
                )
            })
        }
    }
    for i in 0..104 {
        let t = i as f32;
        let phase = t * TAU / 104.;
        let variation = (t * 131.1).sin();
        let tone = hair * (1.05 + variation * 0.17);
        mesh.patch(6, 24, false, HAIR, |u, v| {
            let edge = (2. * u - 1.).abs();
            let root = 0.025 * (variation + 0.1);
            let h = v * (1. - root) + root;
            let a = phase + (u - 0.5) * 0.095 + variation * 0.055 * (4.1 * v).sin();
            let tuft = (1. - edge * edge) * (1. - v.powi(2)) * (if swept { 3.1 } else { 0.65 });
            (
                lock(a, h.max(0.), tuft + 0.06) + vec3(0., h.min(0.) * 80., 0.),
                tone * (1. - 0.41 * edge + 0.16 * (u * 17.).sin()),
            )
        })
    }
}

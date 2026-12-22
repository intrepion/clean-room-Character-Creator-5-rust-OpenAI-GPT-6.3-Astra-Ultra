//! Facial landmarks are measured up from the underside of the chin.
//! +Z looks out of the face, the coronal origin passes through the ears.
use super::*;
use body::section;
use std::f32::consts::TAU;

const SKULL: &[[f32; 4]] = &[
    [0., 4., 66., 56.],
    [3., 18., 77., 28.],
    [9., 29., 82.9, 5.],
    [18., 38.7, 86.6, -14.],
    [27., 46., 88.5, -23.],
    [38., 53.1, 90., -31.],
    [49., 57.8, 91., -42.],
    [63., 64.2, 90., -55.],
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

// The nearest f32 to exp(-104) is already zero. Most features are
// local, so avoid the exponential entirely for distant samples.
fn kernel(distance_squared: f32) -> f32 {
    if distance_squared >= 104. {
        0.
    } else {
        (-distance_squared).exp()
    }
}
fn fall(x: f32) -> f32 {
    kernel(x * x)
}
fn bump(x: f32, y: f32) -> f32 {
    kernel(x * x + y * y)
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
            mouth: 26.4 + 5. * get("mouth"),
            lips: (1. + 0.38 * get("lips")) * (1. - 0.165 * get("age").max(0.)),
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
                + self.jaw / 68. * fall((y - 34.) / 23.)
                + self.cheeks * 0.05 * fall((y - 88.) / 25.)
                + self.age.max(0.)
                    * (0.023 * fall((y - 34.) / 24.) - 0.025 * fall((y - 92.) / 18.)))
    }
    fn eye_y(&self, side: f32) -> f32 {
        110. + side * self.asymmetric * 0.45
    }
    fn corner_drop(&self) -> f32 {
        self.age.max(0.) * 2.45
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
        // The cheekbone rolls outwards as it rises under the temple.
        // Back the eye with a shallow hollow below the brow ridge.
        let orbit = bump(eye * 0.95, (lids - 0.82) / 13.4);
        let brow = bump(
            eye * 0.87,
            (lids - 17. - self.brow - x.signum() * self.asymmetric) / 10.,
        );
        let cheek = bump(
            (a - 41.) / 22.,
            (y - 85. + 4.5 * self.age - self.cheeks * 4. - 0.28 * (a - 35.)) / 18.,
        );
        let malar = bump((a - 24.) / 16., (y - 74. - 0.50 * (a - 24.)) / 19.);
        let masseter = bump((a - 49.) / 11., (y - 42.) / 19.);
        let hollow = bump((a - 46.) / 14., (y - 57. - 0.37 * (a - 44.)) / 23.);
        let cheek_pad = fall((y - 88.) / 67.) * a * a * 0.00455;
        // The orbital rim curves away from the inner canthus. Beneath it
        // the cheek bulges out into a shallow, oblique tear trough.
        let trough = bump((a - 22.) / 11., (lids + 11.3 + 0.48 * (a - 21.)) / 2.5);
        let fat = bump((a - 31.) / 15., (lids + 9.2 + 0.11 * (a - 30.)) / 5.6);
        let jaw_pad = bump((a - 36.) / 17., (y - 49. - 0.68 * (a - 40.)) / 19.);
        let glabella = bump(a / 11., (lids - 17.) / 12.);
        let canthus = bump((a - 14.) / 6.3, (lids + 0.31 * (a - 15.)) / 9.2);
        let side = fall((y - 124.) / 36.) * a * a * 0.0015;
        let sn = (x - self.nasal_axis(y)).abs() / (self.nose * self.width);
        let nasal = y + self.length;
        // Paired lobules of the tip flow down into a central columella.
        // Round the alar cartilage over the oblique opening on each side.
        let tip = bump(sn / 9.25, (nasal - 76.7) / 10.2);
        let dome = bump((sn * sn - 9.) / 28., (nasal - 75.35) / 5.4);
        let ala = bump(
            (sn - 17.9 + 0.052 * (nasal - 72.).powi(2)) / 1.77,
            (nasal - 73.) / 6.7,
        );
        // The bridge flares towards the tip and blends into the glabella.
        let ridge = bump(
            sn / (8.2 + 0.8 * self.bridge + 2.35 * fall((nasal - 91.) / 16.)),
            (y - 93. + 0.55 * self.length) / (25. + 0.45 * self.length),
        );
        let wing = bump(
            (sn - 13.1 + 0.17 * (nasal - 73.)) / 5.1,
            (nasal - 72.4) / 6.85,
        );
        let septum = bump(sn / 3.65, (nasal - 68.85) / 4.1);
        let lateral = (sn - 9.88) / 4.38;
        let opening = nasal - 68.35 - 1.14 * lateral + 0.72 * lateral * lateral;
        // A rounded opening drops into the nasal vestibule. Its lower
        // edge returns forward into the sill before the philtrum.
        let aperture = (lateral * 1.08).powi(2) + (opening / 1.86).powi(2);
        let nostril = kernel(aperture * (0.54 + aperture * 0.51));
        let sill = bump(lateral * 1.03, (opening + 2.34) / 1.36);
        let rim = bump(lateral * 0.85, (opening - 2.13) / 1.33);
        let fold = 19.5 + 0.43 * (68. - y) - 0.005 * (63. - y).powi(2) + 0.55 * (self.mouth - 25.);
        let smile = bump((a - fold) / 2.4, (y - 54.) / 16.);
        let corner = bump(
            (a - self.mouth + 1.3) / 4.15,
            (y - 46. + self.corner_drop() - x.signum() * self.asymmetric * 0.5) / 3.1,
        );
        let crest = bump(a / 16.5, (y - 52.) / 6.5);
        let roll = bump(a / 15., (y - 40.) / 5.8);
        // Keep the fold below the lower lip in the centre of the chin,
        // so it cannot leave a horizontal band across the whole jaw.
        let groove = bump(a / 17., (y - 31. + 0.012 * a * a) / 4.5);
        let muzzle = bump(a / 26., (y - 48.) / 18.);
        let philtrum = bump((a - 4.8 + 0.28 * (y - 58.)) / 2.22, (y - 59.) / 6.8);
        let modiolus = bump(
            (a - self.mouth + 2.) / 5.5,
            (y - 42. + (a - self.mouth) * 0.34) / 3.1,
        );
        let under_eye = bump(eye, (lids + 9. + (a - 32.) * 0.07) / 4.);
        let chin = bump(x / 20.5, (y - 17. - 0.009 * x * x) / 12.5);
        let nose = tip * (13.7 + self.bridge * 2.8)
            + dome * 1.45
            + ridge * (16. + self.bridge * 4.95)
            + wing * 11.25
            - ala * 1.15
            + septum * 6.95
            + rim * 1.24
            + sill * 0.93
            - nostril * 5.36;
        // Forehead compression, orbital creases, and the smile fold deepen
        // together, with very different directions across these landmarks.
        let mature = (0.14 + self.age * 0.86).max(0.);
        let mut crease = 0.;
        let mut settling = 0.;
        if mature > 0. {
            if y > 118. {
                let curve = y - 0.0024 * a * a + 0.62 * (0.26 * x).sin();
                let forehead = fall(a / 37.)
                    * (fall((curve - 141.) / 1.14)
                        + 0.81 * fall((curve - 148. + (x * 0.12).cos()) / 1.23)
                        + 0.49 * fall((curve - 155.) / 1.28));
                let furrow = bump((a - 3.8 - 0.13 * (y - 128.)) / 1.28, (y - 129.) / 8.);
                crease += 0.57 * forehead + 0.78 * furrow;
            }
            if (80.0..130.).contains(&y) {
                let distance = a - 45.;
                let fan = fall((a - 50.) / 9.)
                    * (fall((lids - 0.22 * distance) / 0.88)
                        + fall((lids + 1. + 0.42 * distance) / 1.02)
                        + 0.69 * fall((lids + 1.3 + 0.87 * distance) / 0.86));
                let trough = lids + 12. - 0.012 * (a - 32.).powi(2);
                let bag = fall(eye * 1.15) * fall(trough / 1.62);
                settling += 1.1 * bump(eye * 1.24, (trough - 3.5) / 3.);
                crease += 0.76 * fan + 0.99 * bag;
            }
            if y < 85. {
                let fold_x = a - self.mouth - 1.2 + (y - 47.) * 0.28;
                let laxity = bump((fold_x - 6.2) / 8., (y - 37.) / 15.);
                let fold = bump(fold_x / 2.1, (y - 40.) / 10.);
                settling += 2.7 * laxity;
                crease += 0.78 * smile + 0.92 * fold;
            }
            crease *= mature;
        }
        let z = cheek_pad - crease * 0.82
            + settling * mature
            + side
            + (4.8 + self.cheeks * 3.65) * cheek
            + malar * (3.55 - 1.22 * mature + x.signum() * self.asymmetric * 0.37)
            + masseter * (2.7 + self.jaw * 0.29)
            + jaw_pad * (1.44 + self.jaw * 0.14 - self.age)
            + fat * (1.77 + 0.6 * self.age)
            - trough * (0.86 + 0.45 * mature)
            + glabella * (2.62 + self.depth * 0.36)
            - canthus * 1.77
            - (3. + self.age * 2.) * hollow
            - 6.03 * orbit
            + (5.25 + self.depth) * brow
            + nose
            + muzzle * 5.6
            + crest * 2.65
            + roll * 2.1
            - groove * 2.4
            - corner * 1.16
            + modiolus * 1.08
            + philtrum * 1.17
            - 3.55 * bump(sn / 7.8, (nasal - 63.) / 4.15)
            + chin * (self.chin + 6.2)
            - smile * (0.57 + 0.42 * self.age)
            - under_eye * (0.6 + 0.55 * self.age);
        let pigment = (x * 12.6 + y * 37.6).sin() * (x * 0.2 - y * 0.81).cos();
        let sunspots = (fall((y - 91.) / 14.) * fall((a - 29.) / 23.)
            + 0.56 * mature * fall((a - 53.) / 14.) * fall((y - 110.) / 34.))
            * pigment.max(0.).powi(6);
        // Occlusion from the hairline, nose, lower lip and orbital rim.
        let temples = fall((a - 58.) / 14.) * fall((y - 128.) / 43.);
        let shade = 1. - 0.10 * temples - 0.19 * crease - sunspots * (0.125 + 0.16 * mature)
            + pigment * 0.012
            - 0.036 * mature * fall((y - 150.) / 30.)
            - 0.12 * bump((a - 13.) / 5., (nasal - 71.) / 3.)
            - 0.186 * orbit
            - 0.062 * canthus
            - 0.046 * trough
            - 0.065 * brow
            - 0.105 * under_eye
            - 0.044 * smile
            - 0.164 * corner
            - 0.06 * hollow
            - 0.78 * nostril
            + 0.047 * sill
            + 0.046 * rim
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
        // Ease the cheek relief to zero where the head turns towards
        // the ears. A linear clamp left a ridge on the temple.
        let slope = (cos * 1.68).clamp(0., 1.);
        let weight = slope * (2. - slope);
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
        let axis = cy + 0.63;
        let peak = self.surface(side * cx, axis).0.z + 8.63 * radius;
        let iris = palette(c, "iris");
        let scale = 1.035 * radius.sqrt();
        let sclera_base = rgb(201., 198., 192.) * (0.918 - 0.081 * value(c, "skin"));
        let aperture = |t: f32| {
            let x = side * (cx + width * t);
            let middle = cy + tilt * t - 0.32 * fall((t + 0.91) / 0.13);
            let arc = (1. - t * t).max(0.).powf(0.688);
            let notch = fall((t + 0.823) / 0.095);
            let inner = 1. + 0.24 * fall((t + 0.939) / 0.095);
            // Relax the outer lid over the exposed white of the eye
            // without moving the tear duct beside the nose.
            let outer = ((t + 0.1) / 0.9).clamp(0., 1.);
            let outer = outer * outer * (3. - 2. * outer);
            let (bottom, top) = if closed {
                let seam = middle - (2.7 + 0.72 * t) * arc * radius;
                (seam, seam + 0.02 * arc)
            } else {
                (
                    middle - (4.01 + 1.34 * t - 0.63 * t * t - 0.68 * outer) * arc * inner * radius,
                    middle
                        + (4.46
                            - 1.14 * t
                            - 1.39 * t * t
                            - self.age * 0.56
                            - 1.75 * notch
                            - 1.15 * outer)
                            * inner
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
            let mut p = globe(x, y, low + v * (high - low));
            let t = (x.abs() - cx) / width;
            let dx = (x - side * (cx - 0.62)) / scale;
            let dy = (y - axis) / scale;
            let d = dx.hypot(dy);
            // A mound and a crescent fold fill the nasal corner. Fade
            // both into the lid margin and retract them during a blink.
            let crescent = t + 0.747 + 0.28 * (v - 0.44).powi(2);
            let duct = ((0.067 - crescent) * 9.2).clamp(0., 1.);
            let lobe = bump((t + 0.875) / 0.085, (v - 0.43) / 0.26);
            let fold = fall(crescent / 0.031);
            let rise = ((top - bottom) * 0.64).min(1.) * 4. * v * (1. - v);
            p.z += rise * (0.334 * lobe + 0.15 * fold);
            let pink = rgb(198., 117., 109.) * (0.86 + 0.23 * lobe + 0.14 * fold);
            // Two small branching capillaries taper towards the limbus.
            // Keep them in eye coordinates through aperture and tilt edits.
            let temple = t.abs();
            let vessel = v - 0.46 + 0.031 * (41. * t + side).sin() + 0.079 * (11. * t).cos();
            let fork = (0.78 - temple).max(0.) * (1.04 + 0.27 * side);
            let capillaries = fall(vessel / 0.023)
                + 0.69 * fall((vessel - fork) / 0.022)
                + 0.72 * fall((v - 0.27 - 0.054 * (24. * t + side).sin()) / 0.026);
            let flush = (0.76 * temple * temple + 0.24 * t.powi(4))
                * (0.76 + 0.15 * self.age + 0.54 * capillaries);
            let sclera = sclera_base.lerp(rgb(177., 118., 118.), flush.min(1.));
            let mut color = sclera.lerp(pink, duct);
            // Pigment radiates through an amber collarette into a soft,
            // dark limbal ring. Feather both edges on the exported mesh.
            if d < 6.24 {
                // Radial fibres cross a ragged amber inner ring. Shift
                // the pattern between eyes without shifting their axes.
                let angle = dy.atan2(dx) + 0.77 * side;
                let sector = (angle * 7. - (angle * 4. + d * 0.68).sin()).cos();
                let spokes = (angle * 23. + (angle * 11. - d * 0.49).sin()).sin();
                let strand = (angle * 47. + (angle * 19. + d).cos() + sector).sin();
                let ring = d - 2.94 - 0.14 * sector - 0.15 * spokes - 0.11 * strand;
                let halo = fall(ring / 0.58);
                let crypt = fall((ring - 0.34) / 0.25) * spokes.max(0.);
                let fleck = (angle * 73. + d * 0.77).cos();
                let fibers = 0.15 * strand + 0.14 * spokes + 0.114 * fleck + 0.09 * sector;
                let warmth = 0.39 * halo + 0.048 * (sector + 1.);
                let pigment = iris.lerp(rgb(165., 115., 64.), warmth)
                    * (0.91 + fibers + 0.12 * halo - 0.29 * crypt - 0.046 * dy);
                let edge = ((d - 4.67 + 0.13 * spokes) * 1.12).clamp(0., 1.);
                let rim = pigment.lerp(iris * 0.28 + rgb(11., 10., 9.), edge);
                let pupil = rim.lerp(rgb(14., 12., 11.), ((2.32 - d) * 3.1).clamp(0., 1.));
                color = pupil.lerp(color, ((d - 5.34) / 0.90).clamp(0., 1.));
            }
            color *= 0.885 - 0.54 * v.powi(3) - 0.16 * (1. - v).powi(4) - 0.104 * t.powi(4);
            let reflection = bump((dx + 1.88) / 0.58, (dy - 1.28) / 0.43)
                + bump((dx + 2.72) / 0.29, (dy - 1.05) / 0.28);
            (p, color.lerp(Vec3::ONE, reflection * 0.54))
        });
        let mut rim = [Vec3::ZERO; N + 1];
        let mut roots = [rim; 2];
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
                    if closed { 15. } else { 10.6 + 1.26 * t }
                } else {
                    -9.4
                };
                let x = x + side * 3.12 * t.powi(3) * (1. - (1. - u).powi(2));
                let bridge = if upper && !closed {
                    1.05 * fall((t + 0.82) / 0.14) * (1. - (1. - u).powi(4))
                } else {
                    0.
                };
                let y = edge + dy * u.powf(1.29) * (0.43 + 0.57 * arc) + bridge;
                let (mut p, mut color) = self.surface(x, y);
                // The pretarsal roll tucks under a soft hood. The fold
                // narrows medially and unfolds as the upper lid descends.
                let fold = if closed { 0.673 } else { 0.49 } + 0.078 * t - 0.035 * self.age;
                let crease = fall((u - fold) / 0.09);
                let bulge = if upper {
                    let depth = if closed { 0.35 } else { 1. };
                    // The outer hood hangs over the lid rather than
                    // receding at the same pace as the exposed globe.
                    let temple = fall((t - 0.68) / 0.46);
                    let hood =
                        (0.98 + 1.55 * temple + 0.46 * self.age) * fall((u - fold - 0.153) / 0.167);
                    (1.68 + 0.82 * temple) * fall((u - 0.217) / 0.214)
                        + depth * (0.60 + 0.40 * arc) * (hood - 1.07 * crease)
                } else {
                    0.90 * fall((u - 0.23) / 0.19) + 0.37 * fall((u - 0.086) / 0.08)
                };
                let taper = (1. - t.powi(4)).max(0.);
                let roll = (contact.z - socket) * (1. - u * u).powi(4) + bulge * taper;
                p.z += roll.max(0.095 * taper) + 0.08 * taper - 0.23 * u.powi(3);
                color *= if upper {
                    1. - taper * (0.57 * (0.62 + 0.38 * arc) * crease + 0.69 * fall(u / 0.20))
                } else {
                    1. - taper * (0.12 * fall((u - 0.45) / 0.12) + 0.17 * fall(u / 0.18))
                };
                // Reduce the cheek's high-frequency pigment across the
                // thinner, warmer skin next to the lid margin.
                color = color.lerp(self.skin * vec3(0.75, 0.68, 0.68), 0.26 * taper * (1. - u));
                if row == 0 {
                    p = contact;
                } else if !upper && row == 1 {
                    rim[i] = p;
                }
                if row == if upper { 1 } else { 2 } {
                    roots[usize::from(upper)][i] = p;
                }
                let wet = self.skin * vec3(0.96, 0.79, 0.8) + vec3(0.036, 0.041, 0.04);
                let waterline = if upper { 0.054 } else { 0.116 };
                let color = color.lerp(wet, taper * fall(u / waterline));
                let fringe = if upper { 0.53 } else { 0.17 };
                (p, color * (1. - fringe * taper * fall((u - 0.055) / 0.085)))
            });
        }
        // A narrow, concave bead runs from the rounded lower lid back
        // into the globe. It flattens under the lashes during a blink.
        mesh.patch_indexed(N, 3, false, EYE, |i, j| {
            let (x, bottom, top, arc, low, high) = columns[i];
            let t = (x.abs() - cx) / width;
            let span = (0.30 * arc).min((top - bottom) * 0.24);
            let socket = low + 0.04 * (high - low);
            let end = globe(x, bottom + span, socket);
            let v = j as f32 / 3.;
            let mut p = rim[i].lerp(end, v);
            p.z -= span * v * (1. - v);
            let color = self.skin * vec3(0.93, 0.75, 0.81) + vec3(0.04, 0.035, 0.042);
            let ripple = 0.08 * (36. * t + 0.44 * side).cos() * arc;
            (p, color * (0.88 + ripple - 0.23 * v * v))
        });
        let hair = palette(c, "hair_color");
        let lashes = hair.lerp(rgb(29., 19., 18.), 0.7);
        // Break up the fringe on each side without changing the number or
        // order of vertices between expression targets.
        let scatter = |i: usize, phase: f32| {
            let seed = (i as f32 * phase + 4.2 * side).sin() * 711.1;
            2. * seed.rem_euclid(1.) - 1.
        };
        for upper in [true, false] {
            let count = if upper { 88 } else { 43 };
            let line = roots[usize::from(upper)];
            for i in 0..count {
                let u = (i as f32 + 0.5 + 0.43 * scatter(i, 3.73)) / count as f32;
                let t = 1.65 * u - 0.71;
                // Grow along the actual skin edge. A constant offset from
                // the globe lets lashes slip off the lid during a blink.
                let column = (side * t + 1.) * (N as f32 * 0.5);
                let k = column as usize;
                // Keep the base close to the nearest margin sample even
                // where the eye rolls steeply back below the outer lid.
                let blend = column.fract();
                let span = line[k].distance(line[k + 1]);
                let nearest = blend.round();
                let bias = (0.32 / span).min(1.);
                let root = line[k].lerp(line[k + 1], nearest + (blend - nearest) * bias);
                let growth =
                    (0.82 + 0.25 * scatter(i, 23.1)) * (0.32 + 0.68 * fall((t - 0.24) / 0.74));
                let fan = 0.29 + 0.66 * t + 0.21 * scatter(i, 18.42) + 0.09 * (t * 52.).sin();
                let length = growth * if upper { 6.25 } else { 3.1 + t };
                let curl = if upper {
                    if closed { -0.86 } else { -0.13 }
                } else {
                    -0.49
                };
                mesh.patch(1, 4, false, HAIR, |u, v| {
                    let across = (u - 0.5) * (1. - 0.8 * v) * if upper { 0.18 } else { -0.131 };
                    let rise =
                        curl + 0.19 * scatter(i, 7.34) + v * if upper { 0.62 } else { -0.18 };
                    let delta = vec3(fan * side, rise, 1. - 0.33 * v) * length * v;
                    let color = lashes * (1. + 0.24 * scatter(i, 31.23));
                    let fade = if upper {
                        0.48 * v * v
                    } else {
                        0.22 + 0.52 * v - 0.13 * t
                    };
                    let color = color.lerp(self.skin, fade);
                    (root + delta + Vec3::X * across, color)
                });
            }
        }
        // A soft underlayer occupies the brow ridge. Hairs stand upright
        // near the nose, then bend out and sweep down towards the temples.
        const COLUMNS: usize = 66;
        const ROWS: usize = 10;
        let first = mesh.vertices.len();
        let pigment = hair * 0.72;
        let across = |u: f32| if side > 0. { u } else { 1. - u };
        mesh.patch(COLUMNS, ROWS, false, SKIN, |u, v| {
            let t = across(u);
            let h = 2. * v - 1.;
            let x = side * (cx + self.width * (44. * t - 21.));
            let apex = 0.625 + 0.022 * side;
            let arch =
                (3.8 - 0.56 * self.age + 0.23 * side) * fall((t - apex) / 0.37) - 3.35 * t.powi(4);

            let brow_height = (13.8 + self.brow + self.asymmetric * side).max(8.8);
            let thickness = 4.67 * (1. - 0.89 * t * t) * (1. - 0.37 * fall(t * 8.));
            let y = cy + brow_height + arch + h * thickness;
            let (mut p, col) = self.surface(x, y);
            let rate = (1. - h.powi(2)).max(0.);
            let density = rate * rate * (1. - fall(t * 8.3)) * (1. - t.powi(5));
            p.z += 0.055 + 0.34 * density;
            let texture =
                (t * 141. - v * 12. + (v * 7.).sin()).sin() + 0.5 * (t * 55. + v * 4. + side).cos();
            (p, col.lerp(pigment, (0.641 + 0.13 * texture) * density))
        });
        // Locate follicles on the same triangles as the visible skin.
        // Reuse their positions for the rest of the hair path instead
        // of evaluating all facial landmarks for each strand sample.
        let brow = |mesh: &Mesh, t: f32, h: f32| {
            let u = across(t).clamp(0., 1.) * COLUMNS as f32;
            let v = 0.5 * (h + 1.).clamp(0., 2.) * ROWS as f32;
            let i = (u as usize).min(COLUMNS - 1);
            let j = (v as usize).min(ROWS - 1);
            let x = u - i as f32;
            let y = v - j as f32;
            let corner = |offset: usize| {
                Vec3::from(mesh.vertices[first + j * (COLUMNS + 1) + i + offset].position)
            };
            let a = corner(0);
            let b = corner(1);
            let c = corner(COLUMNS + 1);
            let d = corner(COLUMNS + 2);
            // Each cell splits along b–c where x + y = 1.
            if x + y <= 1. {
                a + (b - a) * x + (c - a) * y
            } else {
                d + (c - d) * (1. - x) + (b - d) * (1. - y)
            }
        };
        for i in 0..207 {
            let k = (i as f32 + 0.5 + 0.41 * scatter(i, 3.9)) / 207.;
            let t = 0.007 + 0.856 * (1.26 * k - 0.26 * k * k);
            let bridge = fall(t * 5.9);
            let start = 0.84 * scatter(i, 19.87) - 0.14 * bridge;
            let length = (0.109 + 0.046 * scatter(i, 41.36)) * (1. - 0.51 * bridge);
            let end = 0.57 * bridge + 0.38 * start + 0.46 * scatter(i, 21.67);
            let bow = 0.46 + 0.43 * scatter(i, 8.32);
            let path: [_; 4] = std::array::from_fn(|j| {
                let v = j as f32 / 3.;
                let h = start + (end - start) * v + bow * v * (1. - v);
                let mut p = brow(mesh, t + length * v, h);
                p.z += 0.98 * v * (1. - v) + (0.02 + 0.08 * scatter(i, 43.4)) * v;
                p
            });
            mesh.patch_indexed(1, 3, false, HAIR, |i_edge, j| {
                let v = j as f32 / 3.;
                let d = path[(j + 1).min(3)] - path[j.saturating_sub(1)];
                let across = vec3(d.y, -d.x, 0.).normalize();
                // The tail thins along the temple. Vary light and gauge
                // separately to avoid a solid line at the end of the arch.
                let tail = (t + length * v).powi(5);
                let gauge = (0.172 + 0.05 * scatter(i, 6.71)) * (1. - 0.39 * bridge - 0.46 * tail);
                let width = (i_edge as f32 - 0.5) * gauge * (0.77 + v * (1.17 - 1.81 * v));
                let color = pigment * (1.13 + 0.48 * scatter(i, 6.91));
                let color = color.lerp(
                    self.skin,
                    0.064 + 0.35 * bridge + 0.20 * v * v + 0.48 * tail,
                );
                (path[j] + across * width, color)
            });
        }
    }
    fn lips(&self, mesh: &mut Mesh) {
        let base = self.skin * vec3(0.936, 0.712, 0.80) + vec3(0.024, 0.003, 0.011);
        for upper in [true, false] {
            mesh.patch(116, 16, false, LIP, |u, v| {
                let t = u * 2. - 1.;
                let a = t.abs();
                let x = t * self.mouth;
                let tubercle = fall((t - 0.018) / 0.176);
                let peak = fall((a - 0.255) / 0.195);
                let purse = fall((a - 0.75) / 0.145);
                let pad = fall((a - 0.269) / 0.24);
                let seam = 46.5 - 0.81 * tubercle + 0.37 * peak - 0.52 * purse
                    + 0.095 * (t * 12.).sin()
                    - (0.82 + self.corner_drop()) * t * t
                    + 0.17 * a.powi(8)
                    + t * self.asymmetric * 0.5;
                // Commissures taper into a crease. The lower lip reaches
                // full volume farther in than the upper lip on each side.
                let (d, dy) = if upper {
                    (v, 5.88 + 1.5 * peak - 0.38 * tubercle - 0.46 * purse)
                } else {
                    (1. - v, -7.75 - 1.83 * pad + 0.95 * tubercle + 2.8 * t * t)
                };
                let arc = (1. - t * t).powf(0.83) * (1. - 0.22 * t * t);
                let y = seam + dy * d * arc * self.lips;
                let (mut p, skin) = self.surface(x, y);
                let fold = if upper {
                    (2.43 + 1.22 * tubercle + 0.52 * peak) * d * (1. - d).powi(2) * 5.55
                } else {
                    (2.37 + 1.10 * pad) * d * (1. - d) * (1. - 0.68 * d) * 5.38
                };
                let striae = (t * 96. + 2.7 * (t * 31.).cos() + t * d * 4.).cos();
                let relief =
                    0.72 * (1. - d * d).powi(2) + fold * 0.865 + 0.31 * striae * d * (1. - d);
                // Keep the contact line in front of the cheek until
                // both cushions have tapered away at the corners.
                let fade = t.powi(4);
                // Taper out the slope as well as the height of the roll.
                // A sharp tangent break catches light as a hard lip liner.
                let edge = d.powi(4);
                let cushion = 1. - edge * edge * (3. - 2. * edge);
                p.z += 0.068 + cushion * relief * arc * (1. - fade) * self.lips - 0.12 * fade;
                let wet = 1. - 0.59 * fall(d / 0.129) - 0.118 * a;
                let color = base * (if upper { 0.903 } else { 1.022 }) * wet;
                let blend = edge + (1. - edge) * fade;
                (p, (color * (1. + 0.026 * striae)).lerp(skin, blend))
            });
        }
    }
}

// Roll the back of the neck out to the same ellipse as the skull.
// The soft maximum only acts near their intersection. It falls slightly
// inside the skull at the top so coincident triangles cannot shimmer.
pub(super) fn nape(c: &Character) -> impl Fn(Vec3) -> (Vec3, f32) {
    let face = Face::new(c);
    move |p| {
        if p.y < 1520. || p.z > 26. {
            return (p, 0.);
        }
        let y = p.y - 1510.;
        let [w, f, b] = section(SKULL, y);
        let radial = vec3(p.x, 0., p.z - 0.5 * (f + b));
        let radius = (p.x / face.radius(y, w)).hypot(2. * radial.z / (f - b));
        let distance = radial.length();
        let gap = distance * (1. - 1. / radius);
        // Smooth the maximum of zero and minus the signed radial
        // gap. Outside the blend it follows either original contour.
        const BLEND: f32 = 23.;
        let overlap = (0.5 - gap / (2. * BLEND)).clamp(0., 1.);
        let weight = ((26. - p.z) / 31.).min(1.);
        // Leave room for narrowing the lower jaw independently.
        let height = ((y - 25.) / 28.).clamp(0., 1.);
        let weight = weight * weight * (3. - 2. * weight) * height * height * (3. - 2. * height);
        let lift = ((BLEND * overlap - 0.16) * overlap - (gap + BLEND).min(0.)) * weight;
        (p + radial * (lift / distance), overlap * weight)
    }
}

fn root_height(t: f32, swept: bool) -> f32 {
    // Round the frontal corners into a small widow's peak. The temple
    // dips in front of the ear, rises over its rim, then follows the nape.
    let (s, z) = t.sin_cos();
    let a = s.abs().atan2(z);
    let temple = fall((a - 1.28) / 0.155);
    let ear = fall((a - 1.66) / 0.29);
    let corners = fall((a - 0.59) / 0.31);
    let fringe = 0.9 * (t * 29. + (t * 13.).cos()).sin() + 0.6 * (t * 73.).cos();
    104. + 63. * z + (if swept { 14. } else { 10. }) * corners + 3.2 * (t * 3.).sin() - 19. * temple
        + 33. * ear
        + 21. * z.min(0.).powi(2)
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
        // An outward-facing pinna, tilted back from the tragus and tucked
        // into the temporal region. The local horizontal axis points back.
        mesh.patch(68, 60, true, SKIN, |u, v| {
            let (h, scale) = ((v - 0.5) * 3.13).sin_cos();
            let (s, out) = (TAU * u).sin_cos();
            let t = side * s * scale;
            // The antihelix divides around the triangular fossa. A second
            // short spur enters the bowl from the temple above the tragus.
            let aperture = bump((t + 0.31) / 0.20, (h + 0.12) / 0.19);
            let r = t.hypot(h);
            let helix =
                fall((r - 0.85 + 0.033 * h) / 0.117) * (1. - 0.86 * fall((h + 0.78) / 0.24));
            let scapha = fall((r - 0.645) / 0.105)
                * fall((t - 0.44) / 0.56)
                * (1. - fall((h + 0.65) / 0.20));
            let concha = bump((t + 0.1) / 0.48, (h + 0.08) / 0.42);
            let antihelix = fall((t - 0.39 + 1.16 * h * h) / 0.158) * fall((h - 0.035) / 0.63);
            let fork = bump((t + 0.08) / 0.44, (h - 0.36 + 0.21 * t) / 0.094);
            let spur = bump((t + 0.44) / 0.375, (h - 0.126 + 0.14 * t) / 0.087);
            // The intertragic notch cuts back towards the ear canal.
            // Either side of it projects from the concha above the lobe.
            let tragus = bump((t + 0.564) / 0.156, (h + 0.105) / 0.135);
            let antitragus = bump((t + 0.056) / 0.232, (h + 0.415 - 0.17 * t) / 0.119);
            let notch = bump((t + 0.34) / 0.12, (h + 0.344 - 0.25 * t) / 0.159);
            let lobe = bump((t + 0.24) / 0.45, (h + 0.68) / 0.2);
            let relief = 7.15 * helix - 2.65 * scapha
                + 4.6 * antihelix
                + 3.5 * fork
                + 4.4 * spur
                + 7.2 * tragus
                + 4.65 * antitragus
                - 2.48 * notch
                - 3.15 * concha
                + 2.5 * lobe;
            let extent = out * scale * 6.65 + out.max(0.) * relief;
            let x = face.width * 69.5 + 2.65 + 5.6 * t + 3.0 * h + extent;
            let z = 3. - t * (16.7 + 3.1 * h) - 6.5 * h + 0.36 * extent;
            let light = 0.81 + 0.20 * helix - 0.23 * scapha + 0.15 * antihelix
                - 0.21 * concha
                - 0.51 * aperture
                - 0.16 * notch
                + 0.17 * antitragus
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

// Each guide traces one lock from its part to its tip, in head-local mm.
// Interpolate twice to form a continuous surface. This allows nearby
// fibres to share the same bend without lying in parallel grooves.
type Guide = &'static [[i16; 3]];
const BOB: &[Guide] = &[
    &[
        [0, 176, 81],
        [16, 181, 94],
        [38, 165, 95],
        [55, 134, 79],
        [67, 104, 62],
        [69, 72, 49],
        [66, 36, 44],
        [58, 8, 48],
        [54, -14, 44],
    ],
    &[
        [0, 186, 77],
        [23, 196, 94],
        [52, 182, 91],
        [68, 155, 73],
        [75, 111, 55],
        [77, 68, 43],
        [74, 23, 40],
        [65, -16, 35],
        [49, -41, 29],
    ],
    &[
        [0, 200, 57],
        [33, 213, 75],
        [61, 205, 73],
        [76, 168, 60],
        [86, 121, 44],
        [87, 69, 35],
        [83, 24, 28],
        [73, -21, 25],
        [59, -53, 37],
    ],
    &[
        [0, 219, 33],
        [35, 231, 51],
        [61, 213, 52],
        [81, 181, 33],
        [91, 128, 19],
        [93, 71, 17],
        [91, 23, 20],
        [80, -18, 14],
        [62, -54, 17],
    ],
    &[
        [0, 228, 7],
        [31, 235, 23],
        [61, 217, 21],
        [83, 187, 17],
        [93, 134, 2],
        [96, 75, -4],
        [94, 20, -9],
        [82, -23, -8],
        [68, -51, 4],
    ],
    &[
        [0, 230, -21],
        [31, 235, -12],
        [60, 222, -15],
        [80, 187, -23],
        [92, 143, -33],
        [97, 87, -35],
        [92, 25, -28],
        [86, -23, -18],
        [70, -48, -21],
    ],
    &[
        [0, 226, -46],
        [30, 231, -48],
        [58, 220, -54],
        [78, 189, -58],
        [86, 144, -68],
        [87, 84, -69],
        [84, 28, -60],
        [80, -17, -52],
        [67, -45, -39],
    ],
    &[
        [0, 218, -63],
        [27, 219, -75],
        [51, 209, -87],
        [67, 181, -92],
        [69, 141, -103],
        [69, 89, -102],
        [67, 34, -93],
        [63, -9, -82],
        [50, -45, -71],
    ],
    &[
        [0, 207, -83],
        [18, 207, -99],
        [30, 195, -105],
        [40, 170, -117],
        [41, 131, -126],
        [39, 84, -126],
        [37, 34, -118],
        [37, -10, -105],
        [34, -41, -90],
    ],
    &[
        [0, 200, -90],
        [0, 200, -109],
        [0, 187, -119],
        [0, 166, -128],
        [0, 127, -133],
        [0, 81, -133],
        [0, 32, -128],
        [0, -9, -115],
        [0, -37, -97],
    ],
];

// The heavy side sweeps diagonally towards the opposite temple. Its
// shorter counterpart turns back along the side of the head.
const SWEEP: &[Guide] = &[
    &[
        [34, 175, 74],
        [21, 180, 88],
        [-2, 168, 91],
        [-28, 161, 86],
        [-49, 162, 76],
        [-65, 158, 54],
        [-72, 150, 31],
    ],
    &[
        [35, 181, 74],
        [20, 193, 94],
        [-6, 184, 100],
        [-34, 175, 94],
        [-58, 174, 78],
        [-72, 171, 55],
        [-77, 151, 27],
    ],
    &[
        [35, 194, 64],
        [14, 212, 85],
        [-16, 206, 96],
        [-46, 193, 85],
        [-65, 185, 67],
        [-77, 171, 41],
        [-79, 144, 15],
    ],
    &[
        [34, 208, 46],
        [12, 227, 66],
        [-18, 225, 78],
        [-46, 212, 73],
        [-72, 196, 58],
        [-82, 171, 31],
        [-77, 148, 0],
    ],
    &[
        [33, 217, 23],
        [10, 233, 47],
        [-24, 235, 57],
        [-55, 224, 51],
        [-77, 196, 32],
        [-84, 174, 11],
        [-78, 154, -6],
    ],
    &[
        [29, 224, -5],
        [6, 236, 19],
        [-25, 237, 27],
        [-57, 225, 17],
        [-78, 197, 3],
        [-84, 170, -12],
        [-78, 149, -27],
    ],
    &[
        [25, 224, -30],
        [3, 236, -16],
        [-27, 238, -10],
        [-56, 225, -19],
        [-77, 195, -30],
        [-81, 169, -39],
        [-75, 142, -50],
    ],
    &[
        [21, 219, -55],
        [1, 230, -51],
        [-29, 227, -51],
        [-57, 211, -59],
        [-73, 184, -68],
        [-73, 159, -76],
        [-64, 136, -79],
    ],
    &[
        [18, 207, -77],
        [0, 222, -79],
        [-23, 219, -82],
        [-46, 205, -92],
        [-56, 178, -98],
        [-58, 153, -100],
        [-50, 129, -96],
    ],
    &[
        [14, 197, -93],
        [5, 207, -100],
        [-9, 201, -109],
        [-22, 183, -116],
        [-25, 163, -118],
        [-24, 141, -116],
        [-16, 122, -110],
    ],
];
const TUCK: &[Guide] = &[
    &[
        [34, 175, 74],
        [41, 179, 77],
        [49, 172, 72],
        [60, 160, 62],
        [67, 147, 48],
        [70, 131, 37],
        [71, 112, 28],
    ],
    &[
        [35, 187, 64],
        [47, 205, 77],
        [59, 198, 76],
        [66, 167, 57],
        [74, 145, 45],
        [76, 125, 29],
        [72, 113, 21],
    ],
    &[
        [35, 204, 51],
        [47, 216, 67],
        [63, 206, 67],
        [71, 177, 46],
        [78, 157, 27],
        [78, 139, 14],
        [74, 125, 7],
    ],
    &[
        [32, 219, 21],
        [48, 222, 36],
        [63, 207, 32],
        [75, 186, 23],
        [80, 164, 8],
        [79, 143, -3],
        [75, 128, -11],
    ],
    &[
        [30, 224, -8],
        [46, 225, 5],
        [63, 212, 1],
        [74, 189, -7],
        [80, 163, -19],
        [80, 144, -29],
        [74, 127, -31],
    ],
    &[
        [25, 224, -30],
        [43, 224, -24],
        [61, 210, -30],
        [75, 189, -38],
        [80, 165, -49],
        [77, 144, -55],
        [68, 118, -60],
    ],
    &[
        [21, 219, -55],
        [40, 219, -56],
        [56, 203, -65],
        [67, 181, -78],
        [70, 159, -83],
        [67, 134, -86],
        [57, 110, -83],
    ],
    &[
        [18, 207, -77],
        [32, 209, -85],
        [43, 198, -95],
        [51, 178, -104],
        [54, 153, -106],
        [51, 130, -103],
        [39, 109, -101],
    ],
    &[
        [14, 197, -93],
        [16, 207, -103],
        [18, 198, -112],
        [17, 178, -118],
        [11, 154, -120],
        [4, 130, -117],
        [-2, 104, -107],
    ],
];

// Uniform Catmull-Rom interpolation in control-point index space.
fn spline(length: usize, t: f32, sample: impl Fn(usize) -> Vec3) -> Vec3 {
    let i = (t as usize).min(length - 2);
    let f = t - i as f32;
    let a = sample(i.saturating_sub(1));
    let b = sample(i);
    let c = sample(i + 1);
    let d = sample((i + 2).min(length - 1));
    // Continue past the end along the terminal tangent. Extrapolating
    // the cubic there would fold longer strands back on themselves.
    let h = f.clamp(0., 1.);
    b.lerp(c, 0.5 * (f + h))
        + 0.5 * h * (1. - h) * ((2. * b - a - c) * (1. - h) + (2. * c - b - d) * h)
}

// The same seed always produces the same groom, including in a pose.
// Separate channels for drift, length, width and pigmentation.
fn variation(index: u32, channel: u32) -> f32 {
    let bits = index.wrapping_mul(0x9e3779b9) ^ channel.wrapping_mul(0x27d4eb2d);
    let mixed = (bits ^ (bits >> 16)).wrapping_mul(0x85ebca6b);
    (mixed as i32) as f32 / 2147483648.
}

fn comb(mesh: &mut Mesh, face: &Face, hair: Vec3, guides: &[Guide], side: f32, bob: bool) {
    let last = (guides.len() - 1) as f32;
    let gap = |s: f32| 0.73 + 0.32 * (s * 7.).sin() + 0.26 * (s * 19.).sin();
    // s advances from the forehead to the nape. v runs along a lock.
    // Invert winding on the right so that the surface faces out.
    let path = |s: f32, v: f32| {
        let mut p = spline(guides.len(), s, |i| {
            let guide = guides[i];
            spline(guide.len(), v * (guide.len() - 1) as f32, |j| {
                let anchor = if j == 0 && !bob {
                    SWEEP[i][0]
                } else {
                    guide[j]
                };
                Vec3::from(anchor.map(f32::from))
            })
        });
        if bob {
            // Part to the right of center. Allow the heavier left side to
            // curve slightly inward under the jaw.
            p.x = side * p.x
                + 10. * (1. - v).powi(3) * (1. - s / last)
                + 6.5 * v * (s * 1.1 + v * 10.).sin();
            // The fuller side rises at the roots and sweeps back
            // over the cheek before the ends tuck under the jaw.
            let lift = 14.
                * v
                * (1. - 1.9 * v).max(0.).powi(2)
                * (0.05 + 0.95 * s.powi(2) / (1.5 + s.powi(2)));
            let sweep = 1. - (s / last).powi(2);
            p.x -= 3.8 * lift * sweep;
            p.y += 6. * (s * 1.2 + v * 3.2).sin() * v * side + (1.2 - 5.5 * side) * lift * sweep;
            p.z += 5. * (s * 1.4 + v * 7.).sin() * v * side + (3.2 - 1.9 * side) * lift * sweep;
        }
        // Expose a narrow part at the roots before the locks gain volume.
        if v < 0.2 {
            let opening = (1. - v * 5.).powi(2);
            let crown = 1.0 - fall(s * 0.5);
            p.z += (1.8 - 0.55 * s) * opening;
            p.y += (0.34 + crown * 3.9) * opening;
            if bob {
                let arc = opening * fall((s - 2.1) / 0.88);
                p.z += 5.8 * arc;
                p.y += 2.1 * arc;
            }
            let meander = 0.78 * (s * 2.6).cos() + 0.38 * (s * 8.).sin() + 0.15 * (s * 15.).cos();
            p.x += opening * (side * gap(s) + meander);
        }
        p.x *= face.width;
        p.y += 1510.;
        p
    };
    // The two sets of roots meet on a narrow strip of scalp. Match
    // its depth to the guide at the root so there is no empty wedge
    // when the part is seen from a grazing angle.
    if side > 0. {
        mesh.patch(6, 88, false, HAIR, |u, v| {
            let s = v * last * 0.76;
            let mut p = path(s, 0.);
            let x = 2. * u - 1.;
            let inset = 0.5 + 1.2 * x * x;
            p.x += face.width * (3. * x - gap(s));
            p.y -= inset;
            p.z -= inset * 0.56;
            let light = 0.56 * fall(x * 2.43) * (1. - v.powi(3));
            (p, (hair * 0.62).lerp(face.skin, light))
        });
    }
    // Short regrowth spirals away from the part. Its free ends break
    // up the otherwise continuous line of long, aligned locks.
    const FLYAWAYS: u32 = 126;
    for i in 0..FLYAWAYS {
        let r = |k| variation(i + if side > 0. { 1717 } else { 231 }, k);
        let s = (i as f32 + 0.38 * r(0)) * (0.57 * last / FLYAWAYS as f32);
        let direction = (path(s, 0.08) - path(s, 0.)).normalize_or_zero();
        let along = (path(s, 0.) - path(s + 0.03, 0.)).normalize_or_zero();
        let out = along.cross(direction).normalize_or_zero() * side;
        let origin = path(s, 0.) - out * 0.24 + Vec3::X * (1.13 * r(2));
        let tone = hair * (0.97 + 0.21 * r(3));
        let reach = 11.9 + 6.5 * r(4);
        let bend = (2.9 + 1.8 * r(5)) * (0.28 + 0.72 * (s * 0.34).clamp(0., 1.));
        mesh.strand(1, 6, |u, t| {
            let v = (2. * u - 1.) * 0.079 * (1.04 - t * t);
            let arc = t * (1. - t);
            let p = origin
                + direction * (reach * t * (t + 0.28))
                + out * (bend * (5. * arc + 1.5 * t))
                + along * (v + 5.3 * t * r(7) + 6.7 * arc * r(6));
            (p, tone * (0.91 + 0.14 * t))
        });
    }
    let locks = if bob {
        122
    } else if side < 0. {
        106
    } else {
        82
    };
    let rows = if bob { 34 } else { 24 };
    // A darker layer follows the same guides inside the groom. Leave the
    // margins and tips free so the silhouette can break into wisps.
    mesh.patch(60, rows, false, HAIR, |u, v| {
        let u = if side < 0. { u } else { 1. - u };
        let mut p = path(
            0.18 + (last - 0.14) * u,
            v * if bob {
                0.798 + 0.014 * (u * 50.).cos()
            } else {
                0.862 + 0.075 * u + 0.025 * (u * 84.).sin() + 0.021 * (u * 43.).cos()
            },
        );
        p.x *= 0.974;
        if bob {
            // Roll under at the nape. Broad foundation panels end
            // inside the groom, leaving only tapered ends below the chin.
            p.x *= 1. - 0.20 * v * v * v;
            let tuck = ((1564. - p.y) / 65.).clamp(0., 1.);
            p.z *= 1. - 0.33 * tuck;
        }
        p.y -= 1.8;
        p.z *= 0.971;
        (p, hair * (0.74 + 0.14 * (123. * u).sin()))
    });
    if bob {
        // The dense, short undercoat starts just below the ears. Its
        // independent tips fill in behind the separated outer locks.
        const COUNT: u32 = 235;
        for i in 0..COUNT {
            let r = |k| variation(i + if side > 0. { 431 } else { 157 }, k);
            let fraction = (i as f32 + 0.08 * r(0)) / COUNT as f32;
            // The same guide spacing spans twice the distance over
            // the back as at the cheek. Distribute roots accordingly.
            let s = 0.14 + fraction * (last + 2.8 - 2.75 * fraction);
            let shade = hair * (0.79 + 0.16 * r(2) + 0.05 * (s * 4.).cos());
            let reach = 0.998 + 0.019 * r(1) + 0.014 * (s * 7. + side).cos();
            let mut center = Vec3::ZERO;
            let mut across = Vec3::ZERO;
            mesh.strand_indexed(2, 7, |i, j| {
                let t = j as f32 / 7.;
                if i == 0 {
                    let u = s + t * (0.007 * r(3) + 0.032 * (t * 8. + s * 2.).cos());
                    let v = 0.59 + t * (reach - 0.59);
                    center = path(u, v);
                    across = (path(u + 0.01, v) - center).normalize_or_zero() * -side;
                    let gather = 0.932 + 0.045 * t + 0.004 * r(4);
                    center.x *= gather;
                    center.z *= gather;
                }
                let x = i as f32 - 1.;
                let spread = 0.96 * (1. - 0.966 * t.powi(7));
                (center + across * (x * spread), shade * (1. - 0.16 * x))
            });
        }
    }
    let loose_end = locks * 8 / 3;
    for i in 0..loose_end + 84 {
        let fine = i >= locks;
        let fringe = i >= loose_end;
        let r = |k| variation(i + if side < 0. { 911 } else { 173 }, k);
        let center = if fringe {
            (i - loose_end) as f32 * 0.17 - 1.83
        } else if fine {
            (i - locks) as f32 * 0.6
        } else {
            i as f32
        };
        let s = (center + 0.28 * r(0)) * last / locks as f32;
        let tone = hair * (1. + 0.17 * r(1) + 0.06 * (s * 14.).sin());
        let reach = if bob {
            // Following the uneven cut, slender fibres extend below the
            // heavier locks. Distribute the tips around a gently waved line.
            0.955 + 0.034 * (s * 3.7 + side).sin() + 0.060 * r(2) + if fine { 0.054 } else { 0. }
        } else {
            0.999 + r(2) * 0.12
        };
        // Only a few fine fibres lift far from their parent locks.
        // Narrowing them as they leave stops the outline reading as wire.
        let lift_free = if fine { r(8).max(0.).powi(3) } else { 0. };
        let spread = if fringe {
            0.105 + 0.055 * r(4)
        } else if fine {
            (0.137 + 0.060 * r(4)) * (1. - 0.63 * lift_free)
        } else {
            (248. + 55. * r(4)) / locks as f32
        };
        let segments = if fine { 1 } else { 3 };
        // Adjacent vertices share a tangent frame along each row.
        let mut point = Vec3::ZERO;
        let mut across = Vec3::ZERO;
        let mut normal = Vec3::ZERO;
        let mut width = 0.;
        let mut color = Vec3::ZERO;
        mesh.strand_indexed(segments, rows, |a, b| {
            if a == 0 {
                let t = b as f32 / rows as f32;
                let v = t * reach;
                let wave = (t * 9. + s * 3. + 1.5 * r(5)).sin();
                let lift = (t * TAU * 0.5).sin().max(0.).sqrt();
                let turn = (s * 4.7 + t * 4.5 - 0.6 * wave).sin();
                let u = s + (0.105 * wave + 0.043 * turn) * lift + r(6) * t * 0.17;
                let p = path(u, v);
                // Use the centre as the first sample of each derivative.
                let tangent = path(u, v + 0.003) - p;
                let lateral = (path(u + 0.01, v) - p) * -side;
                normal = lateral.cross(tangent).normalize_or_zero();
                across = tangent.cross(normal).normalize_or_zero();
                let loose = if fine {
                    1.20 + 2.30 * r(8) + lift_free * (4.46 + 2.25 * (t * 11. + s * 3.2).sin())
                } else {
                    0.
                };
                let ripple = 1.55 * (1.5 * s + wave + t * 5.).cos()
                    + 1.06 * r(7)
                    + 0.87 * turn
                    + 0.58 * (17. * s + t * 9.1).cos();
                point = p
                    + normal * (ripple + loose) * lift
                    + across * ((r(9) * t + wave * lift) * (2.17 + loose * 0.64));
                // Loose face-framing fibres bow away from the main lock.
                if fringe {
                    let bend = lift * (4.74 + 4.59 * r(15) + 3.27 * wave);
                    point.z += 2.6 * lift;
                    if bob {
                        point.x -= side * bend * (0.68 + 0.40 * (t * 7. + r(16)).cos());
                        point.y -= 1.22 * bend;
                    } else {
                        point.y -= bend * (0.80 - 0.19 * side);
                    }
                }
                if !bob {
                    point.x *= 1. - 0.038 * t.powi(4);
                    point.z += t * t * (3.8 * r(17) + 2.4 * wave);
                    point.y -= t.powi(3) * (2.5 + 3.7 * r(16));
                }
                point.x += (r(18) * 0.70 - 0.16 * side) * (1. - t * 7.).max(0.);
                let taper = if bob { t.powi(3) } else { t.powi(5) };
                width = spread * (1. - 0.988 * taper) * (0.61 + 0.58 * lift);
                color = tone * (0.66 + 0.38 * (t * 6.).min(1.) + 0.07 * wave);
                let root = (1. - t * 26.).max(0.) * (1. - (s / last).powi(2)).max(0.);
                color = color.lerp(face.skin, root * (0.33 + r(19) * 0.24));
            }
            let x = a as f32 * 2. / segments as f32 - 1.;
            let ridge = 1. - x * x;
            let tint = 0.9 + ridge * 0.12 + 0.23 * r(10 + a as u32);
            (
                point + across * (x * width) + normal * (0.16 * ridge * width),
                color * tint,
            )
        });
    }
}

// Interpolate the upper envelope of the actual collar and shoulders. Hair
// follows its support whether the neck is broad or narrow, clothed in
// a thick jacket or a thinner knit. Positions here are in millimetres.
fn rest_on_collar(mesh: &mut Mesh, first: usize) {
    let grid = |x: f32| (x * 0.125 + 18.).clamp(0., 35.);
    let mut envelope = [[1410_f32; 37]; 37];
    for v in &mesh.vertices[..mesh.head] {
        let [x, y, z] = v.position;
        if v.material == FABRIC && y > 1410. {
            let i = grid(x) as usize;
            let j = grid(z) as usize;
            for row in &mut envelope[j..=j + 1] {
                for high in &mut row[i..=i + 1] {
                    *high = high.max(y);
                }
            }
        }
    }
    for v in &mut mesh.vertices[first..] {
        let [x, y, z] = v.position;
        if y < 1530. {
            let (a, b) = (grid(x), grid(z));
            let (i, j) = (a as usize, b as usize);
            let at = |row: &[f32; 37]| row[i] + (row[i + 1] - row[i]) * (a - i as f32);
            let low = at(&envelope[j]);
            let top = low + (at(&envelope[j + 1]) - low) * (b - j as f32);
            let pressure = top + 2. - y;
            let rise = 0.5 * (pressure + (pressure * pressure + 9.).sqrt());
            v.position[1] += rise;
        }
    }
}

fn hair(mesh: &mut Mesh, c: &Character, face: &Face) {
    let style = c.get("hair");
    if style == 2 {
        return;
    }
    let hair = palette(c, "hair_color");
    let swept = style == 0;
    let coils = style == 4;
    // The underlying face projects beyond the plain skull near the
    // temples. Cache that smooth offset in 10 mm bands along the front
    // hemisphere and share it across neighbouring hairs and the scalp.
    let offsets: [[f32; 41]; 10] = std::array::from_fn(|j| {
        let y = 100. + j as f32 * 10.;
        let radius = face.radius(y, section(SKULL, y)[0]);
        std::array::from_fn(|i| {
            let angle = (i as f32 - 20.) * (TAU / 80.);
            let (s, z) = angle.sin_cos();
            face.detail(radius * s, y, z).0 * ((190. - y) / 20.).min(1.)
        })
    });
    let head = |a: f32, y: f32| {
        let [w, f, b] = section(SKULL, y);
        let (s, z) = a.sin_cos();
        let x = s * face.radius(y, w);
        let temple = if z > 0. && y < 190. {
            let u = ((a / TAU - (a / TAU).round()) * 80. + 20.).clamp(0., 40.);
            let h = ((y - 100.) / 10.).max(0.);
            let i = (u as usize).min(39);
            let j = (h as usize).min(8);
            let offset = |row: &[f32; 41]| row[i] + (row[i + 1] - row[i]) * (u - i as f32);
            let low = offset(&offsets[j]);
            low + (offset(&offsets[j + 1]) - low) * (h - j as f32)
        } else {
            0.
        };
        // Carry the short back hairs beyond the steep turn from skull to
        // neck. The tips sit just outside the neck at the back.
        let drape = z.min(0.).powi(2) * ((67. - y) * 0.64).clamp(0., 10.);
        vec3(x, 1510. + y, 0.5 * (f + b + (f - b) * z) + temple - drape)
    };
    // Move from the hairline to the crown. The quadratic spacing gives
    // smaller height steps as the surface becomes nearly horizontal.
    let scalp = |t: f32, v: f32| {
        let a = t + (0.043 * (4. * t).cos() + 0.18) * v;
        let (s, z) = a.sin_cos();
        let edge = root_height(t, swept) + if style == 3 { 12. * z.max(0.) } else { 0. };
        let y = edge + (230. - edge) * (1. - (1. - v).powi(2));
        let rise = ((y - 148.) / 82.).clamp(-0.45, 1.);
        let normal = vec3(s, rise * 1.7, z).lerp(Vec3::Y, v * v).normalize();
        let p = head(a, y);
        let density = (v * 7.).clamp(0., 1.);
        let wave =
            (17. * t + 1.7 * (v * 8. + 4. * t).cos()).cos() + 0.44 * (51. * t + v * 11.).sin();
        let loft = if coils {
            14. + (1. - v.powi(2)) * (wave * 1.3 + 1.6 * (51. * v + (t * 34.).sin() * 3.).sin())
        } else if style == 1 {
            4.9 + wave * 0.42
        } else {
            (3. + wave * 0.45) * (1. - v)
        };
        (p + normal * (0.7 + loft * density), normal)
    };
    // Treat the scalp as a field of roots, with irregularly increasing
    // density over the first several millimetres. Concentrate samples near
    // the edge where pigmented hairs and visible skin change most rapidly.
    let skin = face.skin * 0.78;
    mesh.patch(148, 32, true, HAIR, |u, v| {
        let a = TAU * u;
        let v = v * (0.48 + v * 0.52);
        let (p, _) = scalp(a, v);
        let tone = (if coils { 0.46 } else { 0.67 })
            + 0.08 * (a * 61. + 1.4 * (v * 11.).cos()).sin()
            + 0.06 * (a * 13. + v * 8.).cos();
        let depth = 0.061 + 0.013 * (a * 33.).sin() + 0.006 * (a * 8.).cos();
        let rim = (0.11 - v).max(0.) * 9.;
        let temporal = 1. - a.cos().max(0.).powi(2);
        (
            p,
            (hair * tone).lerp(skin * (1. + 0.31 * temporal * rim), 0.93 * fall(v / depth)),
        )
    });
    // Fine hairs in the frontal fringe and a second, denser set at the
    // temples. Sweep the wisps across the brow, down in front of the ear,
    // and towards the neck at the nape.
    const RIM: u32 = 910;
    const TEMPLE: u32 = 132;
    for i in 0..RIM + 2 * TEMPLE {
        let r = |k| variation(i, k);
        let a = if i < RIM {
            (i as f32 + 0.47 * r(1)) * TAU / RIM as f32
        } else {
            let side = if i < RIM + TEMPLE { 1. } else { -1. };
            side * (1.27 + 0.205 * r(1))
        };
        let (s, z) = a.sin_cos();
        let temple = fall((s.abs().atan2(z) - 1.29) / 0.21);
        let fringe = z.max(0.).powi(2);
        let twist = (a * 36.).cos() + r(5) * 0.67;
        let push = if swept { -0.63 } else { 0. };
        let flow = 0.128 * fringe * ((2.4 * s + push).clamp(-1., 1.) + 0.56 * twist)
            + 0.052 * (1. - fringe) * (0.49 * twist - 0.19 * s);
        let lift = 0.78 + r(8) * 0.33 + 0.64 * temple;
        let width = 0.147 + 0.061 * r(4);
        let tone = (hair * (0.93 + 0.19 * r(2))).lerp(skin, 0.22 + r(6) * 0.15);
        let length = 8.5 + 4.7 * r(7) + 7. * temple;
        let root = (0.040 + 0.026 * r(3)) * (1.1 - 0.27 * fringe);
        let (p, n) = scalp(a, root);
        let along = vec3(z, 0., -s);
        let to =
            head(a + flow, p.y - 1510. - length * (1. - 0.25 * fringe)) + n * (0.85 + 0.56 * r(10));
        let curl = (r(9) * 0.61 + s * 0.4) * 2.2;
        mesh.strand(1, 5, |u, t| {
            let x = (2. * u - 1.) * width * (1.04 - t.powi(2));
            let arc = t * (1. - t) * 4.;
            let d = -0.36 * (1. - t) + arc * lift;
            let tip = p.lerp(to, t) + along * (x + curl * arc) + n * d;
            (tip, tone.lerp(skin, (0.26 + 0.17 * r(11)) * t * t))
        });
    }
    if swept {
        let start = mesh.vertices.len();
        comb(mesh, face, hair, SWEEP, -1., false);
        comb(mesh, face, hair, TUCK, 1., false);
        // Round the cut into the occiput. The same taper applies to
        // the fine strands and their foundation at every head width.
        let section_radii: [Vec3; 41] = std::array::from_fn(|i| {
            let height = 60. + i as f32 * 4.;
            let [w, f, b] = section(SKULL, height);
            vec3(face.radius(height, w), (f - b) * 0.5, (f + b) * 0.5)
        });
        for vertex in &mut mesh.vertices[start..] {
            let [x, y, z] = vertex.position;
            if y < 1703. && z < 38. {
                let f = ((y - 1570.) * 0.25).max(0.);
                let i = f as usize;
                let [w, depth, mid] = section_radii[i]
                    .lerp(section_radii[i + 1], f - i as f32)
                    .to_array();
                let r = ((x / w).powi(2) + ((z - mid) / depth).powi(2)).sqrt();
                let excess = r - 1.036;
                let blend = ((1703. - y) / 78.).min(1.);
                let ease = blend * blend * (3. - 2. * blend) * ((38. - z) / 42.).min(1.);
                let taper = 1. - ease * 0.45 * (excess + (excess * excess + 0.001).sqrt()) / r;
                vertex.position = [x * taper, y, mid + (z - mid) * taper];
            }
        }
    }
    if style == 3 {
        let first = mesh.vertices.len();
        for side in [-1., 1.] {
            comb(mesh, face, hair, BOB, side, true);
        }
        rest_on_collar(mesh, first);
    }
    if style == 1 {
        crop(mesh, hair, scalp);
    }
    if coils {
        curls(mesh, hair, scalp);
    }
}

// A golden-angle spiral distributes roots without rings or a visible
// grid. Bias it towards the larger nape area, and reduce the density of
// roots at the pole as the scalp circumference decreases.
fn hair_root(index: u32, count: u32) -> (f32, f32) {
    let a = index as f32 * 2.399963 + 0.029 * variation(index, 0);
    let t = a + 0.25 * a.sin() + 0.048 * (2. * a).sin();
    let v = 1. - (1. - (index as f32 + 0.5) / count as f32).sqrt();
    (t, v)
}

fn crop(mesh: &mut Mesh, hair: Vec3, scalp: impl Fn(f32, f32) -> (Vec3, Vec3)) {
    const COUNT: u32 = 5700;
    for i in 0..COUNT {
        let r = |k| variation(i, k);
        let (t, v) = hair_root(i, COUNT);
        let (origin, n) = scalp(t, v);
        let lateral = vec3(t.cos(), 0., -t.sin());
        let up = n.cross(lateral).normalize();
        // A short crop follows the skull towards the ear on the sides.
        // Longer, lifted hairs comb forwards from the crown in small groups.
        let tuft = (t * 14. + (t * 5.).cos() + v * 9.).sin();
        let lift = 1. + 0.24 * tuft + 0.18 * r(7);
        let flow = vec3(-0.46, -0.68, 0.24 + 0.6 * n.y.max(0.));
        let tangent =
            (flow - n * flow.dot(n) + lateral * (0.23 * r(1) + 0.23 * tuft) + up * (0.21 * r(2)))
                .normalize();
        let across = tangent.cross(n);
        let fade = (0.19 + 0.81 * (v * 4.7).min(1.)) * (0.9 + 0.24 * n.y);
        let length = (12.8 + 4.9 * r(3) + 3. * tuft) * fade;
        // Fine shafts between the main clumps soften the silhouette.
        let width = if r(8) < -0.25 {
            0.082 + 0.031 * r(4)
        } else {
            0.38 + 0.14 * r(4)
        } * fade;
        let tone = hair * (1. + 0.19 * r(5) + 0.09 * tuft);
        mesh.strand(1, 2, |u, h| {
            let x = (2. * u - 1.) * (1.032 - h);
            let arch = h * (1.72 - 0.82 * h);
            let p = origin
                + tangent * (length * h)
                + across * (width * x + (r(6) + tuft) * h * h)
                + n * ((3.6 - r(8)) * lift * fade * arch - 0.39);
            (p, tone * (0.67 + 0.40 * h + 0.12 * x))
        });
    }
}

fn curls(mesh: &mut Mesh, hair: Vec3, scalp: impl Fn(f32, f32) -> (Vec3, Vec3)) {
    // Phase and tilt vary per curl. The helical path lifts clear of
    // the shell and then sinks back into neighbouring coils.
    const COUNT: u32 = 1040;
    for i in 0..COUNT {
        let r = |k| variation(i, k);
        let (t, v) = hair_root(i, COUNT);
        let (origin, n) = scalp(t, v);
        let lateral = vec3(t.cos(), 0., -t.sin());
        let (sin, cos) = (r(8) * 2.2).sin_cos();
        let across = lateral * cos + n.cross(lateral) * sin;
        let up = n.cross(across).normalize();
        // The lowest curls turn more tightly and have less bulk.
        // Follow the hairline rather than cropping at a world height.
        let fullness = 0.41 + 0.59 * (v * 7.3).min(1.);
        let size = (4.7 + 1.56 * r(1)) * fullness;
        let layer = (2.9 + 3.0 * r(2)) * fullness;
        let tint = hair * (0.905 + 0.19 * r(3));
        // A dense core and two thinner fibres share their initial
        // curve. Each follows a different radius and phase as it lifts
        // above the bulk of the coil. Sample one frame per row.
        let count = 11;
        for (columns, width, spread) in [
            (2, (1.56 + 0.64 * r(7)) * fullness, 0.),
            (1, 0.144 + 0.042 * r(14), 0.93),
            (1, 0.047 + 0.018 * r(15), -1.21),
        ] {
            let mut center = Vec3::ZERO;
            let mut transverse = Vec3::ZERO;
            let mut shade = 0.;
            let mut breadth = 0.;
            mesh.strand_indexed(columns, count, |i, j| {
                let edge = 2. * i as f32 / columns as f32 - 1.;
                if i == 0 {
                    let h = j as f32 / count as f32;
                    let arch = (h * TAU * 0.5).sin();
                    let phi = TAU * (r(4) + h * (1.07 + 0.30 * r(5) + spread * 0.162));
                    let (s, c) = phi.sin_cos();
                    let radial = across * c + up * (s * (0.79 + 0.2 * r(6)));
                    // Draw each coil out of a fine root under the
                    // hairline. A full-width start leaves a flat tab
                    // visible wherever the curl overlooks the forehead.
                    let rooted = (1. - h * 4.).max(0.).powi(2);
                    breadth = (1.031 - h.powi(3) - rooted * 0.986) * width;
                    let lift = arch * spread;
                    transverse = radial * breadth;
                    center = origin
                        + up * (h * 4. - 2.)
                        + radial * (size + lift * (1.1 + 0.7 * r(9)))
                        + n * ((layer + 4.1) * arch + 2.5 * c - 1.7
                            + lift.abs() * (2.45 + 1.7 * r(10) + 0.97 * r(11) * spread));
                    center = center.lerp(origin - n * 1.52, rooted);
                    shade = 0.54 + arch * 0.42 + 0.13 * c + 0.245 * spread.abs();
                }
                (
                    center + transverse * edge + n * (breadth * (1. - edge * edge) * 0.52),
                    tint * (shade - edge * edge * 0.18),
                )
            });
        }
    }
}

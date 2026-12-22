use engine::Character;
use graphics::{Preview, posed};

#[test]
fn both_corneas_face_forward_and_curve_away_at_the_limbus() {
    for size in [-100, 0, 100] {
        let mut c = Character::default();
        c.set("eyes", size).unwrap();
        c.set("lid_tilt", -size).unwrap();
        let mesh = posed(&c, Preview::Rest);
        for side in [-1., 1.] {
            let sample = |offset: f32| {
                let distance = |v: &graphics::Vertex| {
                    let [x, y, _] = v.position;
                    (x * side - 0.0305 - offset).hypot(y - 1.6205)
                };
                mesh.vertices
                    .iter()
                    .filter(|v| v.material == 3.)
                    .min_by(|a, b| distance(a).total_cmp(&distance(b)))
                    .unwrap()
            };
            let center = sample(0.);
            assert!(
                center.normal[2] > 0.99,
                "pupil points off axis {:?}",
                center.normal
            );
            for edge in [-0.005, 0.005] {
                let limb = sample(edge);
                assert!(
                    center.position[2] - limb.position[2] > 0.00075,
                    "missing corneal bulge at {edge}"
                );
            }
        }
    }
}

#[test]
fn the_tear_duct_and_the_iris_have_distinct_pigments() {
    let mut c = Character::default();
    c.set("iris", 1).unwrap();
    let blue = posed(&c, Preview::Rest);
    c.set("iris", 3).unwrap();
    let brown = posed(&c, Preview::Rest);
    for side in [-1., 1.] {
        let mut ducts = 0;
        let mut iris = 0;
        for (a, b) in blue.vertices.iter().zip(&brown.vertices) {
            let x = a.position[0] * side;
            if a.material != 3. || x < 0. {
                continue;
            }
            assert_eq!(a.position, b.position);
            let [r, g, blue] = a.color;
            if x < 0.0185 && r > 1.45 * g && r > blue {
                assert_eq!(a.color, b.color);
                ducts += 1;
            }
            if (x - 0.0305).abs() < 0.006 && blue > r * 1.2 && b.color[0] > b.color[2] {
                iris += 1;
            }
        }
        assert!(ducts > 30, "no medial tear duct");
        assert!(iris > 100, "iris does not respond to its swatch");
    }
}

#[test]
fn eyelids_meet_the_globe_during_blinks_and_after_edits() {
    for extreme in [-100, 100] {
        let mut c = Character::default();
        for key in ["head", "spacing", "lid_tilt", "brow", "eyes", "asymmetry"] {
            c.set(key, extreme).unwrap();
        }
        for pose in [Preview::Rest, Preview::Blink] {
            let mesh = posed(&c, pose);
            let skin: std::collections::HashSet<_> = mesh
                .vertices
                .iter()
                .filter(|v| v.material.abs() < 0.5 && v.position[1] > 1.59)
                .map(|v| v.position.map(f32::to_bits))
                .collect();
            for side in [-1., 1.] {
                let contacts = mesh
                    .vertices
                    .iter()
                    .filter(|v| v.material == 3. && v.position[0] * side > 0.)
                    .filter(|v| skin.contains(&v.position.map(f32::to_bits)))
                    .count();
                assert!(contacts > 100, "{contacts} lid contacts for {pose:?}");
            }
        }
    }
}

// Gather connected hair surfaces by following the visible triangle edges.
// With the scalp shaved these are the two brows and both sets of lashes.
fn hair_surfaces(mesh: &graphics::Mesh) -> Vec<Vec<usize>> {
    let mut edges = std::collections::HashMap::<usize, Vec<usize>>::new();
    for tri in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = tri.map(|i| i as usize);
        if mesh.vertices[a].material == 2. {
            for (u, v) in [(a, b), (b, c), (c, a)] {
                edges.entry(u).or_default().push(v);
                edges.entry(v).or_default().push(u);
            }
        }
    }
    let mut surfaces = Vec::new();
    while let Some(&start) = edges.keys().next() {
        let mut queue = vec![start];
        let mut surface = Vec::new();
        while let Some(index) = queue.pop() {
            if let Some(neighbors) = edges.remove(&index) {
                surface.push(index);
                queue.extend(neighbors);
            }
        }
        surfaces.push(surface);
    }
    surfaces
}

#[test]
fn individual_lashes_move_with_their_lids() {
    let mut c = Character::default();
    c.set("hair", 2).unwrap();
    let open = posed(&c, Preview::Rest);
    let shut = posed(&c, Preview::Blink);
    assert_eq!(open.indices, shut.indices);
    let hairs = hair_surfaces(&open);
    for side in [-1., 1.] {
        let mut upper = 0;
        let mut lower = 0;
        for hair in &hairs {
            let [x, y, _] = open.vertices[hair[0]].position;
            if x * side <= 0. {
                continue;
            }
            let dy = shut.vertices[hair[0]].position[1] - y;
            if y > 1.620 && dy < -0.003 {
                upper += 1;
            }
            if y < 1.620 && dy > 0.00035 {
                lower += 1;
            }
        }
        assert!(upper >= 40 && lower >= 15, "lash count {upper}/{lower}");
    }
}

#[test]
fn the_individual_brow_hairs_follow_height_and_color_edits() {
    let mut c = Character::default();
    c.set("hair", 2).unwrap();
    let base = posed(&c, Preview::Rest);
    c.set("brow", 100).unwrap();
    c.set("hair_color", 2).unwrap();
    let blonde = posed(&c, Preview::Rest);
    assert_eq!(base.indices, blonde.indices);
    let hairs = hair_surfaces(&base);
    for side in [-1., 1.] {
        let count = hairs
            .iter()
            .filter(|hair| {
                hair.iter().any(|&i| {
                    let v = base.vertices[i];
                    let dyed = blonde.vertices[i];
                    v.position[0] * side > 0.
                        && dyed.position[1] - v.position[1] > 0.004
                        && dyed.color[0] - v.color[0] > 0.1
                })
            })
            .count();
        assert!(count >= 80, "{count} separate eyebrow hairs");
    }
}

#[test]
fn orbital_shadow_tints_the_sclera_on_deep_complexions() {
    let sample = |skin| {
        let mut c = Character::default();
        c.set("skin", skin).unwrap();
        posed(&c, Preview::Rest)
            .vertices
            .into_iter()
            .filter(|v| v.material == 3. && (0.038..0.041).contains(&v.position[0]))
            .map(|v| v.color[2])
            .reduce(f32::max)
            .unwrap()
    };
    assert!(sample(95) + 0.06 < sample(-95));
}

#[test]
fn the_lower_lid_carries_a_wet_edge_that_faces_up_to_the_light() {
    let mesh = posed(&Character::default(), Preview::Rest);
    for side in [-1., 1.] {
        // The lower meniscus turns away from the globe and wraps across
        // both sides of the pupil, independent of any studio highlight.
        for x0 in [0.024, 0.030, 0.036] {
            let wet = mesh
                .vertices
                .iter()
                .filter(|v| {
                    let [x, y, _] = v.position;
                    v.material == 3.
                        && (x * side - x0).abs() < 0.002
                        && (1.614..1.618).contains(&y)
                        && v.normal[1] > 0.6
                        && v.normal[2] > 0.15
                })
                .count();
            assert!(
                wet >= 8,
                "missing tear meniscus near x={} mm",
                x0 * side * 1000.
            );
        }
    }
}

#[test]
fn inner_corners_have_a_rounded_tear_duct_between_the_lids() {
    let mesh = posed(&Character::default(), Preview::Rest);
    for side in [-1., 1.] {
        let duct = mesh.vertices.iter().filter(|v| {
            let [x, y, _] = v.position;
            v.material == 3.
                && (0.0176..0.0193).contains(&(x * side))
                && (1.6186..1.6202).contains(&y)
                && v.color[0] > v.color[1] * 1.3
        });
        let down = duct.clone().filter(|v| v.normal[1] < -0.28).count();
        let up = duct.filter(|v| v.normal[1] > 0.28).count();
        assert!(
            up >= 8 && down >= 8,
            "flat medial corner ({up} up, {down} down)"
        );
    }
}

#[test]
fn studio_pupils_leave_the_coloured_inner_iris_visible() {
    let mut c = Character::default();
    c.set("iris", 2).unwrap();
    let mesh = posed(&c, Preview::Rest);
    for side in [-1., 1.] {
        // Sample the temporal half away from the catchlights. A resting
        // eye should reveal pigment slightly beyond 2 mm from its axis.
        let pigment = mesh
            .vertices
            .iter()
            .filter(|v| {
                let [x, y, _] = v.position;
                v.material == 3.
                    && (0.0321..0.0325).contains(&(x * side))
                    && (1.6200..1.6210).contains(&y)
                    && v.color[1] > 0.20
            })
            .count();
        assert!(
            pigment >= 4,
            "pupil covers the inner iris on side {side} ({pigment} coloured samples)"
        );
    }
}

#[test]
fn lashes_are_rooted_in_the_lids_in_both_poses() {
    let mut c = Character::default();
    c.set("hair", 2).unwrap();
    for pose in [Preview::Rest, Preview::Blink] {
        let mesh = posed(&c, pose);
        let skin: Vec<_> = mesh
            .vertices
            .iter()
            .filter(|v| {
                v.material.abs() < 0.5
                    && (1.609..1.627).contains(&v.position[1])
                    && v.position[2] > 0.025
            })
            .map(|v| glam::Vec3::from(v.position))
            .collect();
        let mut count = 0;
        let mut detached = 0;
        for strand in hair_surfaces(&mesh) {
            let root = strand
                .iter()
                .map(|&i| glam::Vec3::from(mesh.vertices[i].position))
                .min_by(|a, b| a.z.total_cmp(&b.z))
                .unwrap();
            if !(1.61..1.626).contains(&root.y) {
                continue;
            }
            count += 1;
            if !skin
                .iter()
                .any(|s| s.distance_squared(root) < 0.00025_f32.powi(2))
            {
                detached += 1;
            }
        }
        assert!(count >= 200);
        assert_eq!(detached, 0, "{detached} lashes detached in {pose:?}");
    }
}

#[test]
fn brows_feather_into_the_skin_at_the_nasal_bridge() {
    let mut c = Character::default();
    c.set("hair", 2).unwrap();
    let mesh = posed(&c, Preview::Rest);
    for side in [-1., 1.] {
        let mean = |range: std::ops::Range<f32>| {
            let hairs = mesh.vertices.iter().filter(|v| {
                v.material == 2. && v.position[1] > 1.628 && range.contains(&(side * v.position[0]))
            });
            let n = hairs.clone().count();
            assert!(n > 50);
            hairs.map(|v| v.color[0]).sum::<f32>() / n as f32
        };
        let start = mean(0.009..0.014);
        let arch = mean(0.025..0.042);
        assert!(
            start > arch + 0.065,
            "hard brow edge ({start}) beside arch ({arch})"
        );
    }
}

#[test]
fn fine_warm_tints_cross_the_sclera_near_each_temple() {
    let mesh = posed(&Character::default(), Preview::Rest);
    for side in [-1., 1.] {
        let tint = mesh
            .vertices
            .iter()
            .filter(|v| {
                v.material == 3.
                    && (0.0402..0.0408).contains(&(side * v.position[0]))
                    && (1.619..1.6215).contains(&v.position[1])
            })
            .map(|v| v.color[0] / v.color[1]);
        let high = tint.clone().reduce(f32::max).unwrap();
        let low = tint.reduce(f32::min).unwrap();
        assert!(
            (0.04..0.22).contains(&(high - low)),
            "sclera tint range {low}..{high}"
        );
    }
}

#[test]
fn the_relaxed_open_lids_frame_the_pupil_and_cover_the_top_of_the_iris() {
    let mesh = posed(&Character::default(), Preview::Rest);
    let skin: std::collections::HashSet<_> = mesh
        .vertices
        .iter()
        .filter(|v| v.material.abs() < 0.5 && v.position[1] > 1.59)
        .map(|v| v.position.map(f32::to_bits))
        .collect();
    for side in [-1., 1.] {
        let seam = mesh
            .vertices
            .iter()
            .filter(|v| {
                v.material == 3.
                    && (v.position[0] * side - 0.030).abs() < 0.0006
                    && skin.contains(&v.position.map(f32::to_bits))
            })
            .map(|v| (v.position[1] - 1.620) * 1000.);
        let high = seam.clone().reduce(f32::max).unwrap();
        let low = seam.reduce(f32::min).unwrap();
        assert!(
            (4.3..5.3).contains(&high) && (-4.95..-4.0).contains(&low),
            "resting lid margins at {high} and {low} mm"
        );
    }
}

#[test]
fn upper_lid_roll_turns_under_the_skin_of_the_brow() {
    let mesh = posed(&Character::default(), Preview::Rest);
    for side in [-1., 1.] {
        let crease = mesh.vertices.iter().filter(|v| {
            v.material.abs() < 0.5
                && v.position[2] > 0.040
                && (v.position[0] * side - 0.0305).abs() < 0.002
                && (1.626..1.631).contains(&v.position[1])
        });
        let roll = crease.clone().filter(|v| v.normal[1] > 0.44).count();
        let hood = crease.filter(|v| v.normal[1] < -0.49).count();
        assert!(
            roll >= 10 && hood >= 10,
            "insufficient crease relief, roll {roll}, hood {hood}"
        );
    }
}

#[test]
fn brow_roots_touch_skin_even_along_the_arch() {
    let mut c = Character::default();
    c.set("hair", 2).unwrap();
    c.set("brow_depth", 100).unwrap();
    let mesh = posed(&c, Preview::Rest);
    let skin: Vec<_> = mesh
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter_map(|tri| {
            let a = mesh.vertices[tri[0] as usize];
            (a.material.abs() < 0.5
                && (1.627..1.645).contains(&a.position[1])
                && a.position[2] > 0.035)
                .then(|| tri.map(|i| glam::Vec3::from(mesh.vertices[i as usize].position)))
        })
        .collect();
    let mut count = 0;
    for strand in hair_surfaces(&mesh) {
        let mut points: Vec<_> = strand
            .iter()
            .map(|&i| glam::Vec3::from(mesh.vertices[i].position))
            .collect();
        if points.iter().any(|p| p.y < 1.628) {
            continue;
        }
        // Follow each hair back towards the bridge. The first edge
        // straddles the follicle and should meet a triangle of skin.
        points.sort_by(|a, b| a.x.abs().total_cmp(&b.x.abs()));
        let root = (points[0] + points[1]) * 0.5;
        let touches = skin.iter().any(|&[a, b, c]| {
            let ab = b - a;
            let ac = c - a;
            let ar = root - a;
            let area = ab.truncate().perp_dot(ac.truncate());
            let s = ar.truncate().perp_dot(ac.truncate()) / area;
            let t = ab.truncate().perp_dot(ar.truncate()) / area;
            s >= 0. && t >= 0. && s + t <= 1. && (ar.z - s * ab.z - t * ac.z).abs() < 0.000005
        });
        assert!(touches, "detached eyebrow root at {root}");
        count += 1;
    }
    assert!(count > 300);
}

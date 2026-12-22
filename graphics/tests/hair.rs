use engine::Character;
use glam::Vec3;
use graphics::{Mesh, Preview, model, posed};

// A hairline composed solely of broad ribbons reads as a hard plastic rim.
// Count the real, fine edges that can break it up in profile and in GLB.
fn fine_edges(mesh: &Mesh) -> usize {
    mesh.indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|triangle| {
            let [a, b, c] = triangle.map(|i| &mesh.vertices[i as usize]);
            let [x, y, z] = a.position;
            a.material == 2.
                && y > 1.658
                && x.abs() < 0.055
                && z > 0.065
                && [b, c].into_iter().any(|v| {
                    (0.00005..0.00055).contains(&Vec3::from(a.position).distance(v.position.into()))
                })
        })
        .count()
}

#[test]
fn fine_strands_break_up_the_front_hairline_on_every_cut() {
    let mut c = Character::default();
    for style in [0, 1, 3, 4] {
        c.set("hair", style).unwrap();
        let edges = fine_edges(&model(&c));
        assert!(edges > 120, "style {style} has only {edges} fine edges");
    }
}

#[test]
fn bob_and_swept_hair_rise_on_both_sides_of_a_part() {
    let mut c = Character::default();
    for (style, part) in [(3, 0.010), (0, 0.035)] {
        c.set("hair", style).unwrap();
        let mesh = model(&c);
        let crest = |at: f32| {
            mesh.vertices
                .iter()
                .filter_map(|v| {
                    let [x, y, z] = v.position;
                    (v.material == 2. && (x - at).abs() < 0.003 && z > 0.073).then_some(y)
                })
                .fold(0.0_f32, f32::max)
        };
        for offset in [-0.025, 0.025] {
            assert!(
                crest(part + offset) > crest(part) + 0.005,
                "style {style} at {part} {} vs {}",
                crest(part + offset),
                crest(part)
            );
        }
    }
}

#[test]
fn changing_expression_or_pigment_preserves_the_groom() {
    let mut c = Character::default();
    for style in 0..=4 {
        c.set("head", if style % 2 == 0 { 100 } else { -100 })
            .unwrap();
        c.set("hair", style).unwrap();
        c.set("hair_color", 0).unwrap();
        let original = model(&c);
        c.set("hair_color", 5).unwrap();
        let edited = posed(&c, Preview::Smile);
        assert_eq!(original.indices, edited.indices);
        for (a, b) in original.vertices.iter().zip(edited.vertices) {
            if a.material == 2. && a.position[1] > 1.66 {
                assert_eq!(a.position, b.position);
                assert_ne!(a.color, b.color);
            }
        }
    }
}

// Tapered end triangles have a submillimetre edge at the tip and
// extend a millimetre or more along the strand.
fn tip_count(mesh: &Mesh, width: f32, inside: impl Fn([f32; 3]) -> bool) -> usize {
    mesh.indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|triangle| {
            let [a, b, c] = triangle.map(|i| &mesh.vertices[i as usize]);
            a.material == 2.
                && inside(a.position)
                && Vec3::from(c.position).distance(b.position.into()) < width
                && Vec3::from(c.position).distance(a.position.into()) > 0.001
        })
        .count()
}

#[test]
fn a_crop_has_individual_short_tips_around_the_crown() {
    let mut c = Character::default();
    c.set("hair", 1).unwrap();
    let tips = tip_count(&model(&c), 0.00015, |[_, y, _]| y > 1.744);
    assert!(tips > 100, "only {tips} fine tips on top");
}

#[test]
fn coils_have_fine_ends_at_both_temples() {
    let mut c = Character::default();
    c.set("hair", 4).unwrap();
    let mesh = model(&c);
    for side in [-1., 1.] {
        let tips = tip_count(&mesh, 0.00028, |[x, _, z]| x * side > 0.08 && z > 0.);
        assert!(tips > 20, "only {tips} fine curl tips at {side}");
    }
}

#[test]
fn curls_have_individual_fibres_along_their_length_at_the_crown() {
    let mut c = Character::default();
    c.set("hair", 4).unwrap();
    // A fine strand has a narrow edge on both ends of a segment,
    // while a large lock only tapers to a point at its end.
    let m = model(&c);
    let count = m
        .indices
        .as_chunks::<6>()
        .0
        .iter()
        .filter(|q| {
            let point = |i: usize| Vec3::from(m.vertices[q[i] as usize].position);
            point(0).y > 1.747
                && point(0).distance(point(1)) < 0.00045
                && point(2).distance(point(4)) < 0.00045
                && point(0).distance(point(2)) > 0.0008
        })
        .count();
    assert!(count > 350, "{count} fine curl segments");
}

#[test]
fn sparse_roots_show_scalp_between_the_forehead_and_dense_hair() {
    // Inspect the exported palette at the transition. For the default complexion
    // and dark brown pigment the red channel is ~0.76 on skin and ~0.21 on hair.
    let mut c = Character::default();
    for style in [0, 1, 3, 4] {
        c.set("hair", style).unwrap();
        let mesh = model(&c);
        let blend = |test: fn([f32; 3]) -> bool| {
            mesh.vertices
                .iter()
                .filter(|v| {
                    v.material == 2. && test(v.position) && (0.36..0.64).contains(&v.color[0])
                })
                .count()
        };
        let front = blend(|[x, y, z]| x.abs() < 0.04 && (1.66..1.70).contains(&y) && z > 0.06);
        let left = blend(|[x, y, z]| x < -0.06 && (1.605..1.663).contains(&y) && z > 0.01);
        let right = blend(|[x, y, z]| x > 0.06 && (1.605..1.663).contains(&y) && z > 0.01);
        assert!(
            front > 24 && left > 20 && right > 20,
            "style {style} has blended roots front {front}, left {left}, right {right}"
        );
    }
}

#[test]
fn both_temple_edges_break_into_fine_sideburn_tips() {
    let mut c = Character::default();
    for style in [0, 1, 3, 4] {
        c.set("hair", style).unwrap();
        let m = model(&c);
        for side in [-1., 1.] {
            let n = tip_count(&m, 0.00008, |[x, y, z]| {
                x * side > 0.061 && (1.602..1.635).contains(&y) && (0.007..0.042).contains(&z)
            });
            assert!(n > 28, "style {style}, side {side} has {n} fine tips");
        }
    }
}

fn fine_segments(model: &Mesh, width: f32, accepts: impl Fn(Vec3) -> bool) -> [usize; 2] {
    let mut count = [0; 2];
    for q in model.indices.as_chunks::<6>().0 {
        let p = |k: usize| Vec3::from(model.vertices[q[k] as usize].position);
        let end = p(0);
        if model.vertices[q[0] as usize].material == 2.
            && accepts(end)
            && end.distance(p(1)) < width
            && p(2).distance(p(4)) < width
            && end.distance(p(2)) > 0.0025
        {
            count[usize::from(end.x > 0.)] += 1;
        }
    }
    count
}

#[test]
fn short_hair_has_fine_shafts_across_the_upper_head() {
    let mut c = Character::default();
    c.set("hair", 1).unwrap();
    let count = fine_segments(&model(&c), 0.00085, |p| p.x.abs() > 0.030 && p.y > 1.69);
    assert!(
        count.iter().all(|n| *n > 500),
        "fine crop segments {count:?}"
    );
}

#[test]
fn hairline_follows_the_skin_across_the_temples() {
    let mut c = Character::default();
    c.set("hair", 1).unwrap();
    for width in [-100, 0, 100] {
        c.set("head", width).unwrap();
        let m = model(&c);
        let skin: Vec<_> = m
            .vertices
            .iter()
            .filter(|v| {
                let [_, y, z] = v.position;
                v.material.abs() < 0.5 && y > 1.605 && z > 0.009
            })
            .collect();
        let mut buried = 0;
        let mut total = 0;
        for v in &m.vertices {
            let [x, y, z] = v.position;
            if v.material == 2.
                && v.color[0] > 0.50
                && x.abs() > 0.05
                && z > 0.02
                && (1.62..1.68).contains(&y)
            {
                let d =
                    |other: &graphics::Vertex| Vec3::from(v.position) - Vec3::from(other.position);
                let nearest = skin
                    .iter()
                    .min_by(|a, b| d(a).length_squared().total_cmp(&d(b).length_squared()))
                    .unwrap();
                total += 1;
                if d(nearest).dot(nearest.normal.into()) < -0.0005 {
                    buried += 1;
                }
            }
        }
        assert!(
            total > 8 && buried * 10 < total,
            "width {width}, buried {buried} of {total}"
        );
    }
}

#[test]
fn parted_styles_keep_a_visible_scalp_line_on_the_crown() {
    let mut c = Character::default();
    for (style, part) in [(3, 0.008), (0, 0.034)] {
        c.set("hair", style).unwrap();
        let m = model(&c);
        let roots = m
            .vertices
            .iter()
            .filter(|v| {
                let [x, y, z] = v.position;
                v.material == 2.
                    && (x - part).abs() < 0.008
                    && y > 1.715
                    && (0.01..0.05).contains(&z)
                    && v.color[0] > 0.40
            })
            .count();
        assert!(roots > 32, "style {style}, {roots} highlighted roots");
    }
}

#[test]
fn fine_flyaways_break_the_silhouette_on_both_sides_of_the_face() {
    let mut c = Character::default();
    for style in [0, 3] {
        c.set("hair", style).unwrap();
        let count = fine_segments(&model(&c), 0.00031, |p| {
            p.x.abs() > 0.045 && p.y > 1.666 && p.z > 0.046
        });
        assert!(
            count.iter().all(|n| *n > 45),
            "style {style}, thin framing fibres {count:?}"
        );
    }
}

#[test]
fn short_styles_feather_at_the_nape_above_the_neck() {
    let mut c = Character::default();
    for style in [0, 1] {
        c.set("hair", style).unwrap();
        let tips = tip_count(&model(&c), 0.00009, |[x, y, z]| {
            y < 1.59 && x.abs() < 0.026 && z < -0.059
        });
        assert!(tips > 45, "style {style}, nape tips {tips}");
    }
}

#[test]
fn overlapping_hair_mutes_the_glare_of_exposed_scalp_along_a_part() {
    let mut c = Character::default();
    for style in [0, 3] {
        c.set("hair", style).unwrap();
        let bright = model(&c)
            .vertices
            .into_iter()
            .filter(|v| v.material == 2. && v.position[1] > 1.71 && v.color[0] > 0.55)
            .count();
        assert!(bright < 10, "style {style}, {bright} unshaded root samples");
    }
}

// The transverse edge of a hair panel is visible in the silhouette as
// it narrows. Long triangular ends should split into thin locks above
// the shoulder instead of converging at the collar as broad spikes.
#[test]
fn bob_breaks_into_feathered_ends_before_reaching_the_shoulders() {
    let mut c = Character::default();
    c.set("hair", 3).unwrap();
    let m = model(&c);
    let mut fine = 0;
    let mut broad = 0;
    for quad in m.indices.as_chunks::<6>().0 {
        let a = m.vertices[quad[0] as usize];
        let b = m.vertices[quad[1] as usize];
        if a.material == 2. && a.position[1] < 1.506 {
            let width = Vec3::from(a.position).distance(b.position.into());
            fine += usize::from(width < 0.0006);
            broad += usize::from(width > 0.001);
        }
    }
    assert!(
        fine > 2000 && broad * 20 < fine,
        "{fine} fine and {broad} broad ends"
    );
}

#[test]
fn bob_ends_clear_the_neck_and_rest_outside_the_jacket() {
    let mut c = Character::default();
    c.set("hair", 3).unwrap();
    c.set("garment", 2).unwrap();
    for value in [-100, 0, 100] {
        c.set("neck", value).unwrap();
        c.set("head", -value).unwrap();
        let m = model(&c);
        // Measure penetration against the actual garment. Use the projected
        // highest triangle at each hair vertex so this includes the collar.
        let mut buried = 0;
        let mut tips = 0;
        let cloth = m
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|tri| {
                let [a, b, c] = tri.map(|i| m.vertices[i as usize]);
                (a.material == 1. && a.position[1] > 1.41)
                    .then(|| [a, b, c].map(|v| Vec3::from(v.position)))
            })
            .collect::<Vec<_>>();
        for hair in m.vertices.iter().step_by(17) {
            let p = Vec3::from(hair.position);
            if hair.material != 2. || p.y > 1.51 {
                continue;
            }
            tips += 1;
            let occluded = cloth.iter().any(|&[a, b, c]| {
                if a.y.max(b.y).max(c.y) < p.y + 0.002 {
                    return false;
                }
                let n = (b - a).cross(c - a);
                let s = (p - a).cross(c - a).y / n.y;
                let t = (b - a).cross(p - a).y / n.y;
                s >= 0. && t >= 0. && s + t <= 1. && (a + s * (b - a) + t * (c - a)).y > p.y + 0.002
            });
            buried += usize::from(occluded);
        }
        assert!(
            tips > 500 && buried * 100 < tips,
            "neck {value}, {buried} of {tips} tips buried"
        );
    }
}

#[test]
fn bob_at_the_nape_keeps_its_underlayer_behind_the_fine_ends() {
    let mut c = Character::default();
    c.set("hair", 3).unwrap();
    let m = model(&c);
    let largest = m
        .indices
        .as_chunks::<6>()
        .0
        .iter()
        .filter_map(|q| {
            let a = m.vertices[q[0] as usize];
            let b = m.vertices[q[1] as usize];
            (a.material == 2. && a.position[1] < 1.5 && a.position[2] < -0.06)
                .then(|| Vec3::from(a.position).distance(b.position.into()))
        })
        .reduce(f32::max)
        .unwrap();
    assert!(largest < 0.002, "found a panel {largest} m wide");
}

// Project the nape at the jawline onto the back view. Count coverage
// along the contour rather than vertices to detect gaps between locks.
#[test]
fn nape_keeps_a_full_silhouette_under_the_top_layer() {
    let mut c = Character::default();
    c.set("hair", 3).unwrap();
    let m = model(&c);
    for height in [1.50, 1.51, 1.52] {
        let mut cover = [false; 120];
        for q in m.indices.as_chunks::<3>().0 {
            let v = m.vertices[q[0] as usize];
            if v.material != 2. || v.position[2] > -0.054 {
                continue;
            }
            let tri = q.map(|i| Vec3::from(m.vertices[i as usize].position));
            let mut min = f32::INFINITY;
            let mut max = f32::NEG_INFINITY;
            for i in 0..3 {
                let a = tri[i];
                let b = tri[(i + 1) % 3];
                if (a.y < height) != (b.y < height) {
                    let x = a.lerp(b, (height - a.y) / (b.y - a.y)).x;
                    min = min.min(x);
                    max = max.max(x);
                }
            }
            if max > min {
                for (i, pixel) in cover.iter_mut().enumerate() {
                    let x = (i as f32 - 59.5) * 0.001;
                    *pixel |= (min..=max).contains(&x);
                }
            }
        }
        let holes = cover.iter().filter(|v| !**v).count();
        assert!(holes < 14, "{holes} mm of gaps at {height}");
    }
}

#[test]
fn swept_ends_tuck_against_the_curve_behind_the_ears() {
    let mut c = Character::default();
    for width in [-100, 0, 100] {
        c.set("head", width).unwrap();
        let m = model(&c);
        // Measure the gap to the bare head near the lower occiput
        // rather than the top of the ear or the neck.
        let back = |v: &graphics::Vertex| {
            let [_, y, z] = v.position;
            (1.58..1.63).contains(&y) && z < -0.04
        };
        let skin = m
            .vertices
            .iter()
            .filter(|v| back(v) && v.material < 0.5)
            .map(|v| Vec3::from(v.position))
            .collect::<Vec<_>>();
        let mut outside = 0;
        for v in m.vertices.iter().filter(|v| {
            back(v)
                && v.material == 2.
                && (1.59..1.62).contains(&v.position[1])
                && v.position[2] < -0.045
        }) {
            let p = Vec3::from(v.position);
            if skin
                .iter()
                .all(|q| q.distance_squared(p) > 0.013_f32.powi(2))
            {
                outside += 1
            }
        }
        assert!(
            outside < 12,
            "{outside} overhanging tips at head width {width}"
        );
    }
}

#[test]
fn short_fine_tips_lift_free_of_the_part() {
    let mut c = Character::default();
    for (style, part) in [(0, 0.034), (3, 0.008)] {
        c.set("hair", style).unwrap();
        let n = tip_count(&model(&c), 0.000038, |[x, y, z]| {
            (x - part).abs() < 0.012 && y > 1.714 && z > 0.012
        });
        assert!(
            n > 16,
            "hair {style} has only {n} short tips along the part"
        );
    }
}

#[test]
fn fine_fibres_break_up_the_smooth_skyline_over_both_temples() {
    let mut c = Character::default();
    for style in [0, 3] {
        c.set("hair", style).unwrap();
        let m = model(&c);
        // Compare free shafts against the height of the broad locks
        // immediately below them, using a 2 mm bin either side.
        let mut crest = [0_f32; 111];
        let mut wisps = [0_f32; 111];
        for q in m.indices.as_chunks::<6>().0 {
            let a = m.vertices[q[0] as usize];
            let b = m.vertices[q[1] as usize];
            let [x, y, z] = a.position;
            if a.material != 2. || y < 1.70 || z < -0.04 {
                continue;
            }
            let width = Vec3::from(a.position).distance(b.position.into());
            let i = (x * 500. + 55.) as usize;
            if width < 0.00025 {
                wisps[i] = wisps[i].max(y);
            } else if width > 0.00065 {
                crest[i] = crest[i].max(y);
            }
        }
        let mut lifted = [0; 2];
        for i in 1..110 {
            let lower = crest[i - 1].max(crest[i]).max(crest[i + 1]);
            if lower > 0. && wisps[i] > lower + 0.002 {
                lifted[usize::from(i > 55)] += 1;
            }
        }
        assert!(
            lifted.iter().all(|n| *n >= 12),
            "style {style} has {lifted:?} raised strands"
        );
    }
}

#[test]
fn bob_has_more_root_volume_on_the_heavier_side_of_the_part() {
    let mut c = Character::default();
    c.set("hair", 3).unwrap();
    let m = model(&c);
    let crest = |side: f32| {
        m.vertices
            .iter()
            .filter_map(|v| {
                let [x, y, z] = v.position;
                (v.material == 2. && (0.022..0.054).contains(&(x * side)) && z > 0.012).then_some(y)
            })
            .reduce(f32::max)
            .unwrap()
    };
    let lift = crest(-1.) - crest(1.);
    assert!(lift > 0.004 && lift < 0.017, "crest difference is {lift} m");
}

#[test]
fn coils_separate_into_fine_wisps_around_the_locks() {
    let mut c = Character::default();
    c.set("hair", 4).unwrap();
    let underside = 1.735;
    let fine = fine_segments(&model(&c), 0.00010, |p| p.y > underside);
    assert!(
        fine.iter().all(|n| *n > 250),
        "only {fine:?} fine curl segments above the temples"
    );
}

#[test]
fn curls_do_not_start_with_a_flat_cut_end_across_the_forehead() {
    let mut c = Character::default();
    c.set("hair", 4).unwrap();
    let m = model(&c);
    // Count wide, open transverse edges around the front curls.
    // Edges joined to the preceding row are inside a lock.
    let mut joined = vec![false; m.vertices.len()];
    let mut blunt = 0;
    for q in m.indices.as_chunks::<6>().0 {
        let v = m.vertices[q[0] as usize];
        let [x, y, z] = v.position;
        let width = Vec3::from(v.position).distance(m.vertices[q[1] as usize].position.into());
        if v.material == 2.
            && !joined[q[0] as usize]
            && x.abs() < 0.060
            && y > 1.67
            && z > 0.067
            && (0.0007..0.0025).contains(&width)
        {
            blunt += 1
        }
        joined[q[2] as usize] = true;
    }
    assert!(blunt < 6, "{blunt} open broad ends above the forehead");
}

#[test]
fn curls_become_finer_at_the_sideburns_and_front_hairline() {
    let mut c = Character::default();
    c.set("hair", 4).unwrap();
    let m = model(&c);
    let count = m
        .indices
        .as_chunks::<6>()
        .0
        .iter()
        .filter(|q| {
            let a = m.vertices[q[0] as usize];
            let b = m.vertices[q[1] as usize];
            let [x, y, z] = a.position;
            let width = Vec3::from(a.position).distance(b.position.into());
            let side = x.abs() > 0.078 && y < 1.637 && z > 0.;
            let front = x.abs() < 0.055 && y < 1.689 && z > 0.084;
            a.material == 2. && (side || front) && (0.0012..0.0024).contains(&width)
        })
        .count();
    assert!(
        count < 30,
        "{count} broad loops hanging over the brow or ears"
    );
}

#[test]
fn short_crop_includes_fine_shafts_near_the_crown() {
    let mut c = Character::default();
    c.set("hair", 1).unwrap();
    let count = fine_segments(&model(&c), 0.00018, |p| p.y > 1.72);
    assert!(
        count.iter().all(|n| *n > 120),
        "only {count:?} fine crop hairs above the temples"
    );
}

// Include the loft of the fine strands in the same 2 cm clearance
// used when the clothed character is opened in Blender.
#[test]
fn parted_hair_preserves_the_height_budget_on_a_tall_character() {
    let mut c = Character::default();
    c.set("height", 205).unwrap();
    for style in [3, 0] {
        c.set("hair", style).unwrap();
        let high = model(&c)
            .vertices
            .into_iter()
            .map(|v| v.position[1])
            .reduce(f32::max)
            .unwrap();
        assert!(high < 2.07, "height {high} m for style {style}");
    }
}

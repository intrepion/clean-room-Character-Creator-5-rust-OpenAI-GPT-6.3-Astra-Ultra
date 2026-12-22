use engine::Character;
use graphics::{Mesh, model};

// Probe the garment surface along a horizontal ray in the shared output.
fn crossings(mesh: &Mesh, x: f32, y: f32) -> usize {
    let mut n = 0;
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[triangle[i] as usize].position);
        let edge =
            |p: [f32; 3], q: [f32; 3]| (x - p[0]) * (q[1] - p[1]) - (y - p[1]) * (q[0] - p[0]);
        let [u, v, w] = [edge(a, b), edge(b, c), edge(c, a)];
        n += usize::from(u * v > 0. && v * w > 0.);
    }
    n
}

#[test]
fn trousers_form_a_single_layer_over_the_hips_at_different_leg_lengths() {
    for size in [-100, 0, 100] {
        let mut c = Character::default();
        c.set("legs", size).unwrap();
        c.set("hips", size).unwrap();
        let mesh = model(&c);
        for x in [-0.0871, -0.0013, 0.0292, 0.0915] {
            let y = 0.8927 + size as f32 * 0.00058;
            assert_eq!(crossings(&mesh, x, y), 2, "trouser panels at {x} {y}");
        }
    }
}

#[test]
fn the_knee_tracks_leg_length_in_the_exported_rig() {
    for length in [-100, 100] {
        let mut character = Character::default();
        character.set("legs", length).unwrap();
        let binary = graphics::rigged_glb(&character);
        let count = u32::from_le_bytes(binary[12..16].try_into().unwrap()) as usize;
        let json: serde_json::Value = serde_json::from_slice(&binary[20..20 + count]).unwrap();
        let relative_y = |name: &str| {
            json["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|n| n["name"] == name)
                .unwrap()["translation"][1]
                .as_f64()
                .unwrap()
        };
        let thigh = relative_y("Thigh.L") + relative_y("Hips");
        let shin = relative_y("Shin.L") + thigh;
        let foot = relative_y("Foot.L") + shin;
        let ratio = (thigh - shin) / (shin - foot);
        assert!(
            (0.9..1.1).contains(&ratio),
            "upper to lower leg ratio {ratio}"
        );
    }
}

#[test]
fn the_rest_stance_turns_the_toes_slightly_outward_on_both_sides() {
    let m = model(&Character::default());
    for side in [-1., 1.] {
        let center = |at: f32| {
            let points = m
                .vertices
                .iter()
                .filter(|v| {
                    let [x, y, z] = v.position;
                    side * x > 0. && y < 0.023 && (z - at).abs() < 0.013
                })
                .map(|v| side * v.position[0])
                .collect::<Vec<_>>();
            points.iter().sum::<f32>() / points.len() as f32
        };
        let offset = center(0.155) - center(-0.05);
        assert!(
            (0.015..0.045).contains(&offset),
            "heel to toe offset {offset}"
        );
    }
}

#[test]
fn sleeves_stay_joined_to_the_shoulders_without_buried_caps_when_posing() {
    for pose in [
        graphics::Preview::Rest,
        graphics::Preview::OpenArms,
        graphics::Preview::Greeting,
    ] {
        let mesh = graphics::posed(&Character::default(), pose);
        for side in [-1., 1.] {
            for x in [0.1472, 0.1607, 0.1837, 0.2084] {
                let n = crossings(&mesh, side * x, 1.3513);
                assert_eq!(n, 2, "{pose:?} shoulder at {}", side * x);
            }
        }
    }
}

#[test]
fn extended_upper_arm_keeps_a_smooth_deltoid_silhouette() {
    let mesh = graphics::posed(&Character::default(), graphics::Preview::OpenArms);
    let top = |at: f32| {
        mesh.vertices
            .iter()
            .filter(|v| (v.position[0] - at).abs() < 0.012)
            .map(|v| v.position[1])
            .reduce(f32::max)
            .unwrap()
    };
    let acromion = top(0.21);
    let biceps = top(0.31);
    assert!(
        acromion >= biceps,
        "shoulder droops below the biceps by {} mm",
        (biceps - acromion) * 1000.
    );
}

#[test]
fn the_knit_neckline_curves_below_the_throat_and_rises_at_the_nape() {
    for width in [-100, 0, 100] {
        let mut c = Character::default();
        c.set("neck", width).unwrap();
        let mesh = model(&c);
        let top = |side: f32| {
            mesh.vertices
                .iter()
                .filter(|v| {
                    let [x, _, z] = v.position;
                    v.material == 1. && x.abs() < 0.005 && z * side > 0.015
                })
                .map(|v| v.position[1])
                .reduce(f32::max)
                .unwrap()
        };
        let opening = top(-1.) - top(1.);
        assert!(
            (0.036..0.068).contains(&opening),
            "neckline depth {opening}"
        );
        assert!(top(1.) < 1.46, "knit comes too close to the chin");
    }
}

#[test]
fn a_narrow_waist_tapers_smoothly_into_wide_hips() {
    let mut c = Character::default();
    c.set("hips", 100).unwrap();
    c.set("waist", -100).unwrap();
    let mesh = model(&c);
    let width = |at: f32| {
        mesh.vertices
            .iter()
            .filter(|v| {
                let [x, y, _] = v.position;
                x < 0.195 && (y - at).abs() < 0.004
            })
            .map(|v| v.position[0])
            .reduce(f32::max)
            .unwrap()
    };
    // Avoid an abrupt ledge where the loose fabric meets the waistband.
    let taper = width(1.02) - width(1.05);
    assert!(
        (0.0..0.024).contains(&taper),
        "30 mm above the hem the shirt suddenly widens by {} mm",
        taper * 1000.
    );
}

#[test]
fn a_relaxed_hand_curls_the_shorter_fingers_further_inward() {
    let mesh = model(&Character::default());
    let tip = |z: f32| {
        mesh.vertices
            .iter()
            .filter(|v| {
                let [x, y, depth] = v.position;
                v.material == 0. && x > 0.2 && y < 0.71 && (depth - z).abs() < 0.009
            })
            .min_by(|a, b| a.position[1].total_cmp(&b.position[1]))
            .unwrap()
            .position
    };
    let small = tip(0.033);
    let index = tip(0.09);
    assert!(
        index[0] - small[0] > 0.010,
        "the fingers still hang in a flat plane"
    );
}

#[test]
fn crew_yoke_follows_an_unbroken_edge_across_the_chest() {
    let mut c = Character::default();
    c.set("garment", 1).unwrap();
    let mesh = model(&c);
    let mut lower_edge = vec![];
    for v in &mesh.vertices {
        let [x, y, z] = v.position;
        if (0.0..0.080).contains(&x) && (1.32..1.37).contains(&y) && z > 0.06 && v.color[0] > 0.37 {
            lower_edge.push((x, y));
        }
    }
    let mut seam = vec![];
    for slot in 0..8 {
        let start = slot as f32 * 0.01;
        seam.push(
            lower_edge
                .iter()
                .filter(|(x, _)| (start..start + 0.01).contains(x))
                .map(|(_, y)| *y)
                .reduce(f32::min)
                .unwrap(),
        );
    }
    for pair in seam.windows(2) {
        assert!(
            (pair[0] - pair[1]).abs() < 0.002,
            "visible steps in yoke {seam:?}"
        );
    }
}

#[test]
fn duplicate_panel_edges_share_joint_weights_in_the_export() {
    let binary = graphics::rigged_glb(&Character::default());
    let length = u32::from_le_bytes(binary[12..16].try_into().unwrap()) as usize;
    let json: serde_json::Value = serde_json::from_slice(&binary[20..20 + length]).unwrap();
    let data = &binary[28 + length..];
    let attr = &json["meshes"][0]["primitives"][0]["attributes"];
    let stream = |key: &str, size: usize| {
        let accessor = &json["accessors"][attr[key].as_u64().unwrap() as usize];
        let view = &json["bufferViews"][accessor["bufferView"].as_u64().unwrap() as usize];
        let start = (view["byteOffset"].as_u64().unwrap_or(0)
            + accessor["byteOffset"].as_u64().unwrap_or(0)) as usize;
        let stride = view["byteStride"].as_u64().map_or(size, |s| s as usize);
        let count = accessor["count"].as_u64().unwrap() as usize;
        (0..count).map(move |index| &data[start + index * stride..][..size])
    };
    let mut edges = std::collections::HashMap::new();
    let mut matched = 0;
    for ((p, bones), weights) in stream("POSITION", 12)
        .zip(stream("JOINTS_0", 4))
        .zip(stream("WEIGHTS_0", 16))
    {
        let site = [0, 4, 8].map(|offset| {
            (100000. * f32::from_le_bytes(p[offset..offset + 4].try_into().unwrap())).round() as i32
        });
        if site[0].abs() > 9000
            && (127500..143300).contains(&site[1])
            && let Some((b, w)) = edges.insert(site, (bones, weights))
        {
            assert_eq!(
                (b, w),
                (bones, weights),
                "misaligned shoulder binding at {site:?}"
            );
            matched += 1;
        }
    }
    assert!(matched > 75, "only {matched} matches");
}

#[test]
fn shoulder_width_changes_the_silhouette_relative_to_the_pelvis() {
    // Inspect the same jacket with three different shoulder builds. At
    // hip level the detached sleeves are outside the trouser panels.
    let widest = |shoulder| {
        let mut c = Character::default();
        c.set("garment", 2).unwrap();
        c.set("hips", 30).unwrap();
        c.set("shoulders", shoulder).unwrap();
        let m = model(&c);
        let width = |level: f32, limit: f32| {
            m.vertices
                .iter()
                .filter(|v| (v.position[1] - level).abs() < 0.03 && v.position[0] < limit)
                .map(|v| v.position[0])
                .reduce(f32::max)
                .unwrap()
        };
        width(1.35, 0.4) / width(0.89, 0.2)
    };
    let (narrow, medium, broad) = (widest(-46), widest(0), widest(58));
    assert!(
        narrow < 1.25 && (1.25..1.38).contains(&medium) && broad > 1.40,
        "shoulder to hip ratios {narrow}, {medium}, {broad}"
    );
}

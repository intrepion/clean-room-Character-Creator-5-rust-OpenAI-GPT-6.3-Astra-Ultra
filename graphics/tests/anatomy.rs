use engine::Character;
use graphics::{Preview, posed};

#[test]
fn upper_and_lower_lip_seal_along_a_single_contact_curve() {
    for (width, fullness, expression) in [
        (-80, -100, Preview::Rest),
        (0, 0, Preview::Rest),
        (100, 100, Preview::Smile),
    ] {
        let mut c = Character::default();
        c.set("mouth", width).unwrap();
        c.set("lips", fullness).unwrap();
        let mesh = posed(&c, expression);
        // The two halves must meet even when the corners lift. The outer
        // vermilion border and its centre are distinct except at the corners.
        let mut samples = mesh
            .vertices
            .iter()
            .filter(|v| v.material == 4. && v.position[0].abs() < 0.017)
            .map(|v| v.position.map(f32::to_bits))
            .collect::<Vec<_>>();
        samples.sort_unstable();
        let shared = samples.windows(2).filter(|p| p[0] == p[1]).count();
        assert!(shared >= 32, "{shared} joined lip samples");
    }
}

#[test]
fn nasal_wings_project_from_the_cheeks_above_each_nostril() {
    for (breadth, length) in [(0, 0), (100, 100), (-100, -100)] {
        let mut c = Character::default();
        c.set("nose", breadth).unwrap();
        c.set("nose_length", length).unwrap();
        let figure = graphics::model(&c);
        for side in [-1., 1.] {
            let width = 1. + breadth as f32 * 0.0025;
            let level = 1510. + 73. - length as f32 * 0.055;
            let forward = |at: f32| {
                figure
                    .vertices
                    .iter()
                    .filter_map(|v| {
                        let [x, y, z] = v.position.map(|x| x * 1000.);
                        (v.material.abs() < 0.5
                            && (x * side - at * width).abs() < 1.3
                            && (y - level).abs() < 1.3)
                            .then_some(z)
                    })
                    .reduce(f32::max)
                    .unwrap()
            };
            let relief = forward(14.) - forward(20.);
            assert!(
                forward(12.) > forward(9.),
                "missing groove between the nasal tip and wing"
            );
            assert!(relief > 9., "wing relief {relief} mm for breadth {breadth}");
        }
    }
}

#[test]
fn lips_roll_into_the_surrounding_tissue_before_the_chin() {
    let m = graphics::model(&Character::default());
    let at = |mm: f32| {
        m.vertices
            .iter()
            .filter(|v| {
                v.material == 0.
                    && v.position[0].abs() < 0.002
                    && (v.position[1] * 1000. - 1510. - mm).abs() < 1.
            })
            .map(|v| v.position[2] * 1000.)
            .reduce(f32::max)
            .unwrap()
    };
    assert!(
        at(40.) - at(33.) > 3.0,
        "lower lip {} mm and groove {} mm",
        at(40.),
        at(33.)
    );
    assert!(
        at(54.) - at(63.) > 1.5,
        "flat philtrum {} {}",
        at(54.),
        at(63.)
    );
}

#[test]
fn asymmetry_carries_through_the_midface_and_nasal_cartilage() {
    let tip = |balance| {
        let mut c = Character::default();
        c.set("asymmetry", balance).unwrap();
        graphics::model(&c)
            .vertices
            .into_iter()
            .filter(|v| (1.578..1.599).contains(&v.position[1]) && v.material == 0.)
            .max_by(|a, b| a.position[2].total_cmp(&b.position[2]))
            .unwrap()
            .position[0]
    };
    assert!(tip(-100) < -0.001 && tip(100) > 0.001 && tip(0).abs() < 0.0001);
}

#[test]
fn raised_inner_ear_folds_can_be_seen_above_the_canal_in_profile() {
    let mut c = Character::default();
    c.set("hair", 2).unwrap();
    for side in [-1., 1.] {
        let active = graphics::model(&c)
            .vertices
            .into_iter()
            .filter(|v| {
                let [x, y, z] = v.position.map(|v| v * 1000.);
                x * side > 75.
                    && (1611.0..1629.0).contains(&y)
                    && z.abs() < 9.
                    && v.normal[1].abs() > 0.42
            })
            .count();
        assert!(active > 12, "{active} samples defining the inner ear folds");
    }
}

#[test]
fn age_settles_the_mouth_corners_and_thins_the_lips_in_rest() {
    let lips = |age| {
        let mut c = Character::default();
        c.set("age", age).unwrap();
        let m = graphics::model(&c);
        let center = m
            .vertices
            .iter()
            .filter(|v| v.material == 4. && v.position[0].abs() < 0.001)
            .map(|v| v.position[1] * 1000.)
            .collect::<Vec<_>>();
        let thickness = center.iter().copied().reduce(f32::max).unwrap()
            - center.iter().copied().reduce(f32::min).unwrap();
        let corner = m
            .vertices
            .iter()
            .filter(|v| v.material == 4.)
            .max_by(|v, w| v.position[0].total_cmp(&w.position[0]))
            .unwrap()
            .position[1]
            * 1000.;
        (corner, thickness)
    };
    let (rest, volume) = lips(0);
    let (early, full) = lips(-100);
    assert!((early - rest).abs() < 0.01 && (full - volume).abs() < 0.01);
    let (older, thinner) = lips(100);
    assert!(older < rest - 1. && thinner < 0.9 * volume);
}

#[test]
fn nostril_shadow_belongs_to_the_continuous_nose_surface() {
    let mesh = graphics::model(&Character::default());
    for side in [-1., 1.] {
        let mut connected = vec![false; mesh.vertices.len()];
        let mut dark = Vec::new();
        for (i, v) in mesh.vertices.iter().enumerate() {
            let [x, y, z] = v.position.map(|p| p * 1000.);
            if z > 87. && (5.0..16.).contains(&(x * side)) {
                connected[i] = (1589.0..1593.).contains(&y);
                if (1576.0..1582.).contains(&y) && v.color[0] < 0.26 {
                    dark.push(i);
                }
            }
        }
        // A separate floating patch can turn into a black flake in profile.
        let mut edges = vec![Vec::<usize>::new(); connected.len()];
        for tri in mesh.indices.as_chunks::<3>().0 {
            for j in 0..3 {
                edges[tri[j] as usize].push(tri[(j + 1) % 3] as usize);
            }
        }
        let mut stack: Vec<_> = connected
            .iter()
            .enumerate()
            .filter_map(|(i, b)| b.then_some(i))
            .collect();
        while let Some(i) = stack.pop() {
            for &j in &edges[i] {
                if !connected[j] {
                    connected[j] = true;
                    stack.push(j);
                }
            }
        }
        assert!(dark.len() >= 4, "no visible recess on side {side}");
        assert!(
            dark.iter().all(|&i| connected[i]),
            "detached nostril on side {side}"
        );
    }
}

#[test]
fn lip_edges_turn_back_into_skin_before_the_corners() {
    for expression in [Preview::Rest, Preview::Smile] {
        let m = posed(&Character::default(), expression);
        let edge = m
            .vertices
            .iter()
            .filter(|v| v.material == 4.)
            .map(|v| v.position[0])
            .fold(0., f32::max);
        // At the centre the sealed line still has pigment. At the very
        // end of that line it is tucked inside the flesh of the cheek.
        let end: Vec<_> = m
            .vertices
            .iter()
            .filter(|v| v.material == 4. && v.position[0] > edge - 0.0001)
            .collect();
        let max = end.iter().map(|v| v.color[0]).fold(0., f32::max);
        let min = end.iter().map(|v| v.color[0]).fold(1., f32::min);
        assert!(
            max - min < 0.036,
            "exposed sharp corner pigment {min}..{max}"
        );
    }
}

#[test]
fn cheekbone_turns_smoothly_toward_the_ear() {
    let m = graphics::model(&Character::default());
    // Trace the transition at the outside edge of the cheek. An abrupt
    // change in the normal looks like a vertical crease across the temple.
    let mut worst = 0f32;
    for tri in m.indices.as_chunks::<3>().0 {
        for j in 0..3 {
            let v = m.vertices[tri[j] as usize];
            let w = m.vertices[tri[(j + 1) % 3] as usize];
            let [x, y, z] = v.position;
            if x.abs() > 0.059
                && y > 1.578
                && y < 1.605
                && (0.030..0.054).contains(&z)
                && v.material == 0.
            {
                let a = glam::Vec3::from(v.normal);
                let b = glam::Vec3::from(w.normal);
                worst = worst.max(a.angle_between(b).to_degrees());
            }
        }
    }
    assert!(worst > 0. && worst < 6., "sharpest turn {worst} degrees");
}

#[test]
fn cheek_does_not_show_through_the_closed_mouth() {
    let m = graphics::model(&Character::default());
    let mut crease = std::collections::HashSet::new();
    let mut tested = 0;
    for v in &m.vertices {
        if v.material != 4.
            || v.position[0].abs() > 0.0235
            || crease.insert(v.position.map(f32::to_bits))
        {
            continue;
        }
        let [x, y, z] = v.position;
        for tri in m.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| m.vertices[i as usize]);
            if a.material != 0. || a.position[2] < 0.05 {
                continue;
            }
            let weight =
                |[u, v, _]: [f32; 3], [r, s, _]: [f32; 3]| (u - x) * (s - y) - (r - x) * (v - y);
            let [u, v, w] = [
                weight(b.position, c.position),
                weight(c.position, a.position),
                weight(a.position, b.position),
            ];
            if u * v > 0. && u * w > 0. {
                let skin =
                    (a.position[2] * u + b.position[2] * v + c.position[2] * w) / (u + v + w);
                assert!(
                    z > skin,
                    "skin covers mouth at {x}, overlap {} mm",
                    (skin - z) * 1000.
                );
                tested += 1;
                break;
            }
        }
    }
    assert!(tested > 60);
}

#[test]
fn the_widest_aging_jaw_still_tapers_below_the_cheek() {
    let mut c = Character::default();
    c.set("age", 100).unwrap();
    c.set("cheeks", -100).unwrap();
    c.set("hair", 2).unwrap();
    let widths = |jaw| {
        let mut edit = c.clone();
        edit.set("jaw", jaw).unwrap();
        let mesh = graphics::model(&edit);
        [27., 38., 49., 58., 66.].map(|level| {
            mesh.vertices
                .iter()
                .filter(|v| v.material == 0. && (v.position[1] * 1000. - 1510. - level).abs() < 1.)
                .map(|v| 1000. * v.position[0])
                .reduce(f32::max)
                .unwrap()
        })
    };
    let narrow = widths(-100);
    let wide = widths(100);
    // A broad jaw with an aged jowl should still turn in smoothly as
    // it approaches the chin, instead of jutting out below the ear.
    assert!(wide.windows(2).all(|p| p[1] > p[0]), "{wide:?}");
    assert!(wide[0] < 0.83 * wide[4], "{wide:?}");
    assert!(wide[1] - narrow[1] > 12., "jaw range {narrow:?} {wide:?}");
}

#[test]
fn cheek_pad_does_not_hide_the_cornea_in_profile() {
    for definition in [-100, 0, 100] {
        let mut c = Character::default();
        c.set("cheeks", definition).unwrap();
        let mesh = graphics::model(&c);
        let forward = |material: f32, height: f32, radius: f32| {
            mesh.vertices
                .iter()
                .filter(|v| {
                    v.material == material
                        && (v.position[0].abs() - 0.030).abs() < 0.002
                        && (v.position[1] - height).abs() < radius
                })
                .map(|v| 1000. * v.position[2])
                .reduce(f32::max)
                .unwrap()
        };
        let cornea = forward(3., 1.620, 0.001);
        let cheek = forward(0., 1.595, 0.01);
        assert!(
            cheek - cornea < 8. && cheek > cornea,
            "cornea {cornea} mm, cheek {cheek} mm for definition {definition}"
        );
    }
}

#[test]
fn the_chin_groove_fades_before_reaching_the_side_of_the_jaw() {
    let mesh = graphics::model(&Character::default());
    // Across the cheek the surface should turn gradually into the jaw.
    // A horizontal crease there looks like a second line below the mouth.
    let slope = |level: f32| {
        mesh.vertices
            .iter()
            .filter(|v| {
                v.material == 0.
                    && (v.position[0] - 0.030).abs() < 0.001
                    && (v.position[1] - level).abs() < 0.001
                    && v.position[2] > 0.058
            })
            .map(|v| v.normal[1])
            .reduce(f32::max)
            .unwrap()
    };
    let lower = slope(1.533);
    let higher = slope(1.542);
    assert!(
        lower - higher < 0.10,
        "abrupt jaw slope {lower} to {higher}"
    );
}

#[test]
fn the_resting_mouth_turns_up_gently_after_the_central_tubercle() {
    // Check the lip contact line alone, sliding from the central lobe
    // to either corner. A constant downward tilt reads as a frown.
    for width in [-100, 0, 100] {
        let mut c = Character::default();
        c.set("mouth", width).unwrap();
        let mesh = graphics::model(&c);
        let mut seen = std::collections::HashSet::new();
        let seam = mesh
            .vertices
            .iter()
            .filter(|v| v.material == 4. && !seen.insert(v.position.map(f32::to_bits)))
            .map(|v| v.position)
            .collect::<Vec<_>>();
        let half_span = seam.iter().map(|p| p[0]).reduce(f32::max).unwrap();
        for side in [-1., 1.] {
            let h = |amount: f32| {
                let x = side * amount * half_span;
                let d = |p: &&[f32; 3]| (p[0] - x).abs();
                seam.iter().min_by(|l, r| d(l).total_cmp(&d(r))).unwrap()[1] * 1000.
            };
            let centre = h(0.);
            let corner = h(1.);
            assert!(
                (centre - corner).abs() < 0.6,
                "centre {centre} and corner {corner}"
            );
            assert!(h(0.26) > centre + 0.6);
        }
    }
}

#[test]
fn two_lobes_fill_out_the_lower_lip_on_either_side_of_the_midline() {
    let mesh = graphics::model(&Character::default());
    // The centre of the lip follows the upper lobe. A pair of broader
    // pads roll around it, giving the lower border a flatter underside.
    let edge = |x: f32| {
        mesh.vertices
            .iter()
            .filter(|v| v.material == 4. && (v.position[0] - x).abs() < 0.0005)
            .map(|v| 1000. * v.position[1])
            .reduce(f32::min)
            .unwrap()
    };
    let centre = edge(0.);
    for x in [-0.006, 0.006] {
        let pad = edge(x);
        assert!(
            pad < centre - 0.15,
            "lower border at centre {centre}, pad {pad}"
        );
        assert!(edge(x * 2.5) > pad + 1.);
    }
}

#[test]
fn nape_flows_into_the_back_of_the_skull_without_a_horizontal_ridge() {
    for size in [-100, 0, 100] {
        let mut c = Character::default();
        c.set("hair", 2).unwrap();
        c.set("neck", size).unwrap();
        c.set("head", -size).unwrap();
        let mesh = graphics::model(&c);
        // Trace the rear silhouette in the central plane through both
        // surfaces. A hard seam reverses the slope in just one step.
        let mut depths = [0f32; 17];
        for tri in mesh.indices.as_chunks::<3>().0 {
            for j in 0..3 {
                let v = mesh.vertices[tri[j] as usize];
                let w = mesh.vertices[tri[(j + 1) % 3] as usize];
                let [x, y, z] = v.position;
                let [x1, y1, z1] = w.position;
                if v.material != 0. || x.abs() > 0.0001 || x1.abs() > 0.0001 || y1 <= y {
                    continue;
                }
                for (i, depth) in depths.iter_mut().enumerate() {
                    let t = (1.530 + 0.004 * i as f32 - y) / (y1 - y);
                    if (0.0..=1.).contains(&t) {
                        *depth = depth.min(1000. * (z + (z1 - z) * t));
                    }
                }
            }
        }
        let kink = depths
            .windows(3)
            .map(|v| (v[2] - 2. * v[1] + v[0]).abs() / 4.)
            .fold(0., f32::max);
        assert!(depths[0] < -55. && depths[16] < -75.);
        assert!(
            kink < 0.46,
            "abrupt change {kink} at neck size {size}, {depths:?}"
        );
    }
}

#[test]
fn ear_rim_rolls_over_a_recess_before_the_inner_fold() {
    let mut c = Character::default();
    c.set("hair", 2).unwrap();
    let mesh = graphics::model(&c);
    for side in [-1., 1.] {
        // In profile the narrow scapha runs between two cartilaginous
        // folds. The outer rim should cast a shadow into that channel.
        let outward = |depth: f32| {
            mesh.vertices
                .iter()
                .filter(|v| {
                    (v.position[1] - 1.609).abs() < 0.001
                        && (1000. * v.position[2] - depth).abs() < 1.1
                })
                .map(|v| v.position[0] * side * 1000.)
                .reduce(f32::max)
                .unwrap()
        };
        let rim = outward(-9.);
        let groove = outward(-5.6);
        let fold = outward(0.);
        assert!(
            rim > groove + 3.4 && fold > groove + 3.4,
            "ear profile {rim}, {groove}, {fold}"
        );
    }
}

#[test]
fn the_ear_canal_sits_between_two_projecting_cartilage_pads() {
    let mesh = graphics::model(&Character::default());
    let surface = |y: f32, z: f32| {
        mesh.vertices
            .iter()
            .filter(|v| {
                v.material == 0.
                    && (1000. * v.position[1] - y).abs() < 1.4
                    && (1000. * v.position[2] - z).abs() < 1.4
            })
            .map(|v| v.position[0] * 1000.)
            .reduce(f32::max)
            .unwrap()
    };
    let tragus = surface(1606., 17.);
    let notch = surface(1599., 13.);
    let antitragus = surface(1596., 9.);
    assert!(
        tragus > notch + 4. && antitragus > notch + 4.,
        "tragus {tragus}, notch {notch}, antitragus {antitragus}"
    );
}

#[test]
fn nostril_sill_projects_in_front_of_the_recess_from_below() {
    for width in [-80, 0, 80] {
        let mut c = Character::default();
        c.set("nose", width).unwrap();
        let mesh = graphics::model(&c);
        // The ridge over an opening and the smaller sill underneath
        // should both be in front of the dark part of the recess.
        for side in [-1., 1.] {
            let depth = |level: f32| {
                let x = side * (9.9 + 0.02475 * f32::from(width));
                mesh.vertices
                    .iter()
                    .filter(|v| {
                        v.material == 0.
                            && v.position[2] > 0.08
                            && (1000. * v.position[0] - x).abs() < 0.8
                            && (1000. * v.position[1] - level).abs() < 0.6
                    })
                    .map(|v| v.position[2] * 1000.)
                    .reduce(f32::min)
                    .unwrap()
            };
            let sill = depth(1576.);
            let recess = depth(1578.4);
            let ridge = depth(1581.);
            assert!(
                sill - recess > 1. && ridge - recess > 5.,
                "sill {sill}, recess {recess}, ridge {ridge} at width {width}"
            );
        }
    }
}

#[test]
fn lower_lip_turns_back_to_the_same_slope_as_the_skin_it_joins() {
    let mesh = graphics::model(&Character::default());
    for centre in [0.0, 0.006, 0.012] {
        let lip = mesh
            .vertices
            .iter()
            .filter(|v| v.material == 4. && (v.position[0] - centre).abs() < 0.00026)
            .min_by(|a, b| a.position[1].total_cmp(&b.position[1]))
            .unwrap();
        let d = |v: &graphics::Vertex| {
            glam::Vec3::from(v.position).distance_squared(lip.position.into())
        };
        let skin = mesh
            .vertices
            .iter()
            .filter(|v| v.material == 0.)
            .min_by(|a, b| d(a).total_cmp(&d(b)))
            .unwrap();
        let angle = glam::Vec3::from(skin.normal)
            .angle_between(lip.normal.into())
            .to_degrees();
        assert!(
            angle < 10.,
            "lower lip ends at {angle} degrees to the skin near x={centre}"
        );
    }
}

#[test]
fn a_hooded_fold_turns_back_above_the_outer_eye_corner() {
    for age in [0, 85] {
        let mut c = Character::default();
        c.set("age", age).unwrap();
        let mesh = graphics::model(&c);
        for side in [-1., 1.] {
            let fold = mesh.vertices.iter().filter(|v| {
                let [x, y, z] = v.position;
                v.material == 0.
                    && (0.042..0.046).contains(&(x * side))
                    && (1.623..1.628).contains(&y)
                    && z > 0.058
            });
            let turned = fold.clone().filter(|v| v.normal[1] > 0.25).count();
            let overhang = fold.filter(|v| v.normal[1] < -0.55).count();
            assert!(
                turned > 4 && overhang > 4,
                "outer fold {turned} up, {overhang} down at age {age}"
            );
        }
    }
}

#[test]
fn the_resting_lids_narrow_beyond_the_temporal_edge_of_the_iris() {
    let mesh = graphics::model(&Character::default());
    for side in [-1., 1.] {
        let gap = |x: f32| {
            let ys = mesh
                .vertices
                .iter()
                .filter(|v| v.material == 3. && (v.position[0] * side - x).abs() < 0.0003)
                .map(|v| v.position[1] * 1000.);
            ys.clone().reduce(f32::max).unwrap() - ys.reduce(f32::min).unwrap()
        };
        let centre = gap(0.030);
        let outer = gap(0.039);
        assert!(
            outer > 4. && outer < centre * 0.61,
            "centre {centre} mm, outer {outer} mm"
        );
    }
}

#[test]
fn the_temple_end_of_each_brow_feathers_into_the_skin() {
    let mut c = Character::default();
    c.set("hair", 2).unwrap();
    let mesh = graphics::model(&c);
    for side in [-1., 1.] {
        let pigment = |range: std::ops::Range<f32>| {
            let hairs = mesh.vertices.iter().filter(|v| {
                v.material == 2. && v.position[1] > 1.629 && range.contains(&(v.position[0] * side))
            });
            let count = hairs.clone().count();
            assert!(count > 40);
            hairs.map(|v| v.color[0]).sum::<f32>() / count as f32
        };
        let mid = pigment(0.020..0.035);
        let end = pigment(0.046..0.054);
        assert!(end > mid + 0.10, "arch {mid}, temple end {end}");
    }
}

use engine::Character;
use graphics::View;

#[test]
#[ignore = "requires an available hardware or software device"]
fn studio_has_a_visible_foreground() {
    let pixels = pollster::block_on(graphics::snapshot(
        &engine::Character::default(),
        &graphics::View::default(),
        256,
        256,
    ))
    .unwrap();
    let px = |x: usize, y: usize| &pixels[(y * 256 + x) * 4..][..3];
    let contrast: u16 = px(0, 128)
        .iter()
        .zip(px(128, 128))
        .map(|(&a, &b)| a.abs_diff(b) as u16)
        .sum();
    assert!(contrast > 45);
}

#[ignore = "requires a hardware or software graphics adapter"]
#[test]
fn repeated_offscreen_draws_validate_viewports_and_complete_after_a_resize() {
    let mut renderer = pollster::block_on(graphics::Offscreen::new([320, 240])).unwrap();
    let c = engine::Character::default();
    let view = graphics::View::default();
    renderer
        .draw(&c, &view, [0, 0, 320, 240], |_, _| {})
        .unwrap();
    assert!(
        renderer
            .draw(&c, &view, [100, 0, 320, 240], |_, _| {})
            .is_err()
    );
    assert!(renderer.resize([0, 100]).is_err());
    renderer.resize([640, 480]).unwrap();
    renderer
        .draw(&c, &view, [100, 0, 540, 480], |_, _| {})
        .unwrap();
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn the_bob_casts_light_dependent_shadows_on_the_neck() {
    let view = View {
        light: 1,
        ..View::default()
    };
    let sample = |hair| {
        let mut c = Character::default();
        c.set("hair", hair).unwrap();
        pollster::block_on(graphics::snapshot(&c, &view, 512, 512)).unwrap()
    };
    let bare = sample(2);
    let bob = sample(3);
    // The centre of the neck remains in view for both cuts.
    let shaded = (335..364)
        .flat_map(|y| (266..289).map(move |x| (y * 512 + x) * 4))
        .filter(|&i| bare[i].saturating_sub(bob[i]) > 12)
        .count();
    assert!(shaded > 80, "only {shaded} shaded pixels");
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn close_skin_has_local_pigment_variation_without_screen_noise_in_clay() {
    let c = Character::default();
    let spread = |clay| {
        let view = View {
            zoom: 2.6,
            center: 0.95,
            clay,
            ..View::default()
        };
        let frame = pollster::block_on(graphics::snapshot(&c, &view, 512, 512)).unwrap();
        // Green-red differences in neighbouring samples detect changes in
        // pigmentation independently of brightness across the forehead.
        let chroma = |i: usize| frame[i] as i32 - frame[i + 1] as i32;
        (218..264)
            .flat_map(|y| (188..320).map(move |x| (y * 512 + x) * 4))
            .map(|i| (chroma(i) - chroma(i + 20)).abs())
            .sum::<i32>() as f32
            / (46. * 132.)
    };
    let skin = spread(false);
    let clay = spread(true);
    assert!(skin > 1.55 && clay < 0.85, "skin {skin}, clay {clay}");
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn hair_silhouette_preserves_partial_pixel_coverage() {
    let image = pollster::block_on(graphics::snapshot(
        &Character::default(),
        &View::default(),
        384,
        384,
    ))
    .unwrap();
    let red = |x: usize, y: usize| image[(y * 384 + x) * 4];
    // At this scale the crown crosses the studio backdrop. Count columns
    // with a partly covered sample between backdrop and the dark groom.
    let soft = (152..232)
        .filter(|&x| {
            (32..88).any(|y| {
                let (a, b, c) = (red(x, y - 1), red(x, y), red(x, y + 1));
                a > 122 && c < 78 && b > c + 13 && b.saturating_add(11) < a
            })
        })
        .count();
    assert!(
        soft > 20,
        "{soft}/80 crown edge pixels have partial coverage"
    );
}

#[ignore = "requires a hardware or software graphics adapter"]
#[test]
fn portrait_shows_scattered_pigment_on_the_cheek_in_color_only() {
    // Catch distinct local flecks surrounded by lighter tissue. Diffuse
    // shading and edges cannot satisfy the condition along all four axes.
    let count = |clay| {
        let view = View {
            clay,
            zoom: 3.,
            center: 0.923,
            ..View::default()
        };
        let frame =
            pollster::block_on(graphics::snapshot(&Character::default(), &view, 512, 512)).unwrap();
        let r = |x: usize, y: usize| frame[(y * 512 + x) * 4];
        (291..351)
            .flat_map(|y| (86..180).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let center = r(x, y).saturating_add(13);
                [r(x - 4, y), r(x + 4, y), r(x, y - 4), r(x, y + 4)]
                    .into_iter()
                    .all(|val| val > center)
            })
            .count()
    };
    let (skin, clay) = (count(false), count(true));
    println!("pigmented {skin}, clay {clay}");
    assert!(
        (22..350).contains(&skin) && clay < 4,
        "pigmented samples {skin}, clay {clay}"
    );
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn pale_skin_retains_highlight_detail_in_studio_light() {
    let mut c = Character::default();
    c.set("skin", -100).unwrap();
    c.set("roughness", -70).unwrap();
    let view = View {
        zoom: 2.8,
        center: 0.922,
        ..View::default()
    };
    let frame = pollster::block_on(graphics::snapshot(&c, &view, 512, 512)).unwrap();
    let mut white = 0;
    let mut light = 0;
    for y in 284..344 {
        for x in 104..185 {
            let red = frame[(y * 512 + x) * 4];
            white += usize::from(red == 255);
            light += usize::from(red > 200);
        }
    }
    println!("clipped {white}, illuminated {light}");
    assert!(
        white < 24 && light > 1700,
        "clipped {white}, illuminated {light}"
    );
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn side_lit_eyes_keep_a_softbox_reflection_on_each_cornea() {
    let v = View {
        light: 1,
        zoom: 3.65,
        center: 0.931,
        ..View::default()
    };
    let frame =
        pollster::block_on(graphics::snapshot(&Character::default(), &v, 512, 512)).unwrap();
    for center in [104, 408] {
        let reflection = (232..264)
            .flat_map(|y| (center - 24..center + 24).map(move |x| (y * 512 + x) * 4))
            .filter(|&i: &usize| frame[i + 2] > 152 && frame[i] > 150)
            .count();
        assert!(
            (14..110).contains(&reflection),
            "{reflection} bright samples near {center}"
        );
    }
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn corneal_highlight_stays_off_inner_eye_corners() {
    let mut c = Character::default();
    c.set("eyes", 24).unwrap();
    c.set("lid_tilt", 43).unwrap();
    for (key, value) in [
        ("head", -14),
        ("spacing", 6),
        ("asymmetry", 20),
        ("age", -28),
        ("brow_depth", -20),
        ("cheeks", 36),
        ("bridge", 19),
        ("nose", -23),
    ] {
        c.set(key, value).unwrap();
    }
    let v = View {
        zoom: 3.25,
        yaw: 0.013,
        center: 0.932,
        ..View::default()
    };
    let frame = pollster::block_on(graphics::snapshot(&c, &v, 512, 512)).unwrap();
    let inner = (237..277)
        .flat_map(|y| (148..364).map(move |x| (y * 512 + x) * 4))
        .filter(|&i: &usize| frame[i + 2] > 181)
        .count();
    assert!(inner < 3, "{inner} mirrored sky pixels on tear ducts");
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn fabric_resolves_into_yarn_at_inspection_distance() {
    let mut c = Character::default();
    c.set("garment", 1).unwrap();
    c.set("outfit", 3).unwrap();
    let view = View {
        zoom: 2.21,
        center: 0.734,
        ..View::default()
    };
    let frame = pollster::block_on(graphics::snapshot(&c, &view, 512, 512)).unwrap();
    // Short-range variation on a clean patch of the chest, measured
    // separately from broad shadows or the collar and sleeve seams.
    let green = |x: usize, y: usize| frame[(y * 512 + x) * 4 + 1] as i32;
    let texture = (200..310)
        .flat_map(|y| (144..368).map(move |x| (x, y)))
        .map(|(x, y)| (green(x - 1, y) + green(x + 1, y) - 2 * green(x, y)).unsigned_abs())
        .sum::<u32>() as f32
        / (224. * 110.);
    assert!((5.0..35.0).contains(&texture), "weave contrast {texture}");
}

#[ignore = "requires a hardware or software graphics adapter"]
#[test]
fn lower_lip_has_vertical_furrows_in_closeup() {
    let v = View {
        zoom: 5.0,
        center: 0.8912,
        ..View::default()
    };
    let frame =
        pollster::block_on(graphics::snapshot(&Character::default(), &v, 512, 512)).unwrap();
    let red = |x: usize, y: usize| frame[(y * 512 + x) * 4] as i32;
    // A lip furrow crosses several rows. Compare six-pixel runs so
    // isolated pore highlights cannot pass for a furrow.
    let run = |x: usize, y: usize| -> i32 { (y..y + 6).map(|j| red(x, j)).sum::<i32>() / 6 };
    let cuts = (242..264)
        .flat_map(|y| (190..322).map(move |x| (x, y)))
        .filter(|&(x, y)| run(x, y) + 7 < run(x - 3, y).min(run(x + 3, y)))
        .count();
    println!("troughs {cuts}");
    assert!(cuts > 40, "{cuts} fluted samples");
}

#[ignore = "requires a hardware or software graphics adapter"]
#[test]
fn brown_locks_reflect_neutral_light_along_the_crown() {
    // A soft reflection above a warm pigment lifts blue on the
    // lit side of the crown. Measure the interior, excluding flyaways.
    let mut c = Character::default();
    c.set("hair", 3).unwrap();
    let view = View {
        zoom: 2.4,
        center: 0.962,
        ..View::default()
    };
    let frame = pollster::block_on(graphics::snapshot(&c, &view, 512, 512)).unwrap();
    let sheen = (89..185)
        .flat_map(|y| (93..189).map(move |x| (y * 512 + x) * 4))
        .filter(|&i: &usize| frame[i + 2] > 63 && frame[i + 2] < 112)
        .count();
    println!("Reflected samples {sheen}");
    assert!((350..7100).contains(&sheen));
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn close_straight_locks_resolve_into_individual_fibres() {
    let mut c = Character::default();
    c.set("hair", 3).unwrap();
    c.set("hair_color", 1).unwrap();
    let view = View {
        zoom: 7.8,
        center: 0.980,
        ..View::default()
    };
    let frame = pollster::block_on(graphics::snapshot(&c, &view, 512, 512)).unwrap();
    let red = |x: usize, y: usize| frame[(y * 512 + x) * 4] as i32;
    // The locks either side of the part run across the frame.
    // Count small, locally distinct filaments inside the larger locks.
    for start in [48, 390] {
        let filaments = (36..148)
            .flat_map(|y| (start..start + 94).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let a = red(x, y - 2);
                let b = red(x, y);
                let c = red(x, y + 2);
                b > a.max(c) + 10 || b + 10 < a.min(c)
            })
            .count();
        println!("resolved fibres {filaments}");
        assert!(
            filaments > 1050 && filaments < 6100,
            "{filaments} local extrema at {start}"
        );
    }
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn a_dark_bob_has_a_second_band_of_reflection_from_the_fill_light() {
    let mut c = Character::default();
    c.set("hair", 3).unwrap();
    let view = View {
        zoom: 2.4,
        center: 0.962,
        ..View::default()
    };
    let frame = pollster::block_on(graphics::snapshot(&c, &view, 512, 512)).unwrap();
    // Sample the shadowed temple. A continuous, neutral glint should
    // break up into darker strands along the same lock.
    let light = |x: usize, y: usize| frame[(y * 512 + x) * 4 + 2];
    let count = (98..198)
        .flat_map(|y| (356..452).map(move |x| (x, y)))
        .filter(|&(x, y)| light(x, y) > 62 && (1..=6).any(|dy| light(x, y + dy) < 52))
        .count();
    println!("opposing sheen {count}");
    assert!((480..3600).contains(&count));
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn age_adds_narrow_lines_among_the_broader_forehead_folds() {
    let mut c = Character::default();
    c.set("hair", 2).unwrap();
    let mut scores = vec![];
    for age in [-60, 95] {
        c.set("age", age).unwrap();
        let view = View {
            zoom: 3.6,
            center: 0.953,
            ..View::default()
        };
        let frame = pollster::block_on(graphics::snapshot(&c, &view, 512, 512)).unwrap();
        let green = |x: usize, y: usize| frame[(y * 512 + x) * 4 + 1] as i32;
        // Average along a short run to exclude individual freckles and pores.
        let run = |x: usize, y: usize| (x..x + 6).map(|i| green(i, y)).sum::<i32>() / 6;
        let depth = (168..289)
            .flat_map(|y| (112..400).map(move |x| (x, y)))
            .filter(|&(x, y)| run(x, y) + 7 < run(x, y - 3).min(run(x, y + 3)))
            .count();
        scores.push(depth);
    }
    println!("Forehead creases {scores:?}");
    assert!(scores[1] > scores[0] + 200 && scores[1] < 2500);
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn the_nose_has_small_recessed_pores_in_grazing_light() {
    let view = View {
        zoom: 7.7,
        center: 0.915,
        light: 1,
        ..View::default()
    };
    let frame =
        pollster::block_on(graphics::snapshot(&Character::default(), &view, 512, 512)).unwrap();
    // Isolated dimples on the illuminated nasal wall, about a quarter
    // millimetre across. Ignore broad transitions at the alar rim.
    let sample = |x: usize, y: usize| frame[(y * 512 + x) * 4 + 1] as i32;
    let pits = (144..302)
        .flat_map(|y| (313..390).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let c = sample(x, y);
            let around = [
                sample(x - 2, y),
                sample(x + 2, y),
                sample(x, y - 2),
                sample(x, y + 2),
            ];
            around.into_iter().all(|v| v > c + 7) && around.iter().sum::<i32>() > 4 * (c + 13)
        })
        .count();
    println!("Nasal dimples {pits}");
    assert!((95..1400).contains(&pits));
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn yarn_rotates_with_the_forearm_in_open_arms() {
    use glam::{Vec2, Vec3};
    use graphics::{Preview, posed};
    let mut c = Character::default();
    c.set("garment", 1).unwrap();
    c.set("outfit", 3).unwrap();
    let rest = posed(&c, Preview::Rest);
    let raised = posed(&c, Preview::OpenArms);
    // Track two knots on the visible forearm to recover its translation
    // and rotation, without assuming particular joint coordinates.
    let knot = |y| {
        let target = Vec3::new(0.274, y, 0.075);
        let i = rest
            .vertices
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let dist = |v: &graphics::Vertex| Vec3::from(v.position).distance_squared(target);
                dist(a).total_cmp(&dist(b))
            })
            .unwrap()
            .0;
        [&rest, &raised].map(|m| Vec3::from(m.vertices[i].position).truncate())
    };
    let centers = knot(0.952);
    let guides = knot(0.888);
    assert!(centers[0].distance(centers[1]) > 0.25);
    let mut samples = vec![];
    for (i, preview) in [Preview::Rest, Preview::OpenArms].into_iter().enumerate() {
        let view = View {
            ortho: true,
            zoom: 4.8,
            pan: centers[i].x,
            center: centers[i].y / 1.74,
            preview,
            light: 2,
            ..View::default()
        };
        let pixels = pollster::block_on(graphics::snapshot(&c, &view, 512, 512)).unwrap();
        let axis = (centers[i] - guides[i]).normalize();
        let sample = |x: f32, y: f32| {
            let p = Vec2::splat(255.5) + (axis * y + axis.perp() * x) * Vec2::new(1., -1.);
            let pixel = |x: usize, y: usize| pixels[(512 * y + x) * 4 + 1] as f32;
            let [x, y] = p.to_array().map(|n| n as usize);
            let row = |y| pixel(x, y) + (pixel(x + 1, y) - pixel(x, y)) * p.x.fract();
            row(y) + (row(y + 1) - row(y)) * p.y.fract()
        };
        // Local contrast isolates the knit from the change in exposure.
        let mut signal = Vec::new();
        for x in -54..54 {
            for y in -62..62 {
                let (x, y) = (x as f32, y as f32);
                signal.push(2. * sample(x, y) - sample(x - 3., y) - sample(x + 3., y));
            }
        }
        samples.push(signal);
    }
    let dot = |i: usize, j: usize| {
        samples[i]
            .iter()
            .zip(&samples[j])
            .map(|(a, b)| a * b)
            .sum::<f32>()
    };
    let similarity = dot(0, 1) / (dot(0, 0) * dot(1, 1)).sqrt();
    println!("Knitted sleeve correlation {similarity}");
    assert!(similarity > 0.57);
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn studio_light_casts_a_soft_chin_shadow_over_the_neck() {
    let view = View {
        zoom: 1.2,
        center: 0.864,
        ..View::default()
    };
    let frame =
        pollster::block_on(graphics::snapshot(&Character::default(), &view, 512, 512)).unwrap();
    // A hard edge changes most of the exposure over three pixels.
    // Check the transition along the neck, below the jaw and above the collar.
    let sample = |x: usize, y: usize| frame[(y * 512 + x) * 4 + 1] as f32;
    let mean = |x: usize, y: usize| (x..x + 4).map(|i| sample(i, y)).sum::<f32>() * 0.25;
    let mut short = 0.;
    let mut change = 0.;
    for x in 248..276 {
        let jump = |step| {
            (260..303)
                .map(|y| mean(x, y + step) - mean(x, y))
                .fold(0., f32::max)
        };
        short += jump(3);
        change += jump(16);
    }
    println!("neck light over 3px {}, 16px {}", short / 28., change / 28.);
    assert!(change > 28. * 22. && short / change < 0.33);
}

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn portrait_fill_preserves_the_form_of_the_cheeks() {
    let view = View {
        zoom: 2.,
        center: 0.918,
        ..View::default()
    };
    for skin in [-40, 45] {
        let mut c = Character::default();
        c.set("skin", skin).unwrap();
        let pixels = pollster::block_on(graphics::snapshot(&c, &view, 512, 512)).unwrap();
        let cheek = |start: usize| {
            (254..281)
                .flat_map(|y| (start..start + 35).map(move |x| (y * 512 + x) * 4 + 1))
                .map(|i| pixels[i] as f32)
                .sum::<f32>()
                / (27. * 35.)
        };
        let key = cheek(122);
        let fill = cheek(355);
        println!("{skin}: key {key}, fill {fill}");
        assert!(key > fill * 1.45 && fill > key * 0.51);
    }
}

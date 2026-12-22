#[test]
fn portable_file_includes_its_own_maps_and_geometry() {
    let file = graphics::glb(&engine::Character::default());
    assert_eq!(&file[..4], b"glTF");
    let u32_at = |i| u32::from_le_bytes(file[i..i + 4].try_into().unwrap()) as usize;
    assert_eq!(u32_at(4), 2);
    assert_eq!(u32_at(8), file.len());
    let doc: serde_json::Value = serde_json::from_slice(&file[20..20 + u32_at(12)]).unwrap();
    assert!(doc["buffers"][0]["uri"].is_null());
    assert_eq!(doc["images"][0]["mimeType"], "image/png");
    assert!(doc["images"][0]["bufferView"].is_number());
    assert!(doc["meshes"][0]["primitives"][0]["attributes"]["COLOR_0"].is_number());
}

#[test]
fn rigged_delivery_keeps_a_skin_and_expression_shapes() {
    let bytes = graphics::rigged_glb(&engine::Character::default());
    let length = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let scene: serde_json::Value = serde_json::from_slice(&bytes[20..20 + length]).unwrap();
    assert_eq!(scene["nodes"][0]["skin"], 0);
    assert_eq!(scene["skins"][0]["joints"].as_array().unwrap().len(), 17);
    assert_eq!(
        scene["meshes"][0]["extras"]["targetNames"],
        serde_json::json!(["Blink", "Smile"])
    );
    for part in scene["meshes"][0]["primitives"].as_array().unwrap() {
        assert!(part["attributes"]["JOINTS_0"].is_number());
        assert!(part["attributes"]["WEIGHTS_0"].is_number());
        assert_eq!(part["targets"].as_array().unwrap().len(), 2);
    }
}

#[test]
fn unused_joint_slots_are_cleared_even_at_the_edge_of_the_neck_blend() {
    let bytes = graphics::rigged_glb(&engine::Character::default());
    let size = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let scene: serde_json::Value = serde_json::from_slice(&bytes[20..20 + size]).unwrap();
    let stream = |key: &str| {
        let id = scene["meshes"][0]["primitives"][0]["attributes"][key]
            .as_u64()
            .unwrap() as usize;
        let view = scene["accessors"][id]["bufferView"].as_u64().unwrap() as usize;
        let slice = &scene["bufferViews"][view];
        let start = size + 28 + slice["byteOffset"].as_u64().unwrap() as usize;
        &bytes[start..start + slice["byteLength"].as_u64().unwrap() as usize]
    };
    let joints = stream("JOINTS_0");
    let (weights, tail) = stream("WEIGHTS_0").as_chunks::<4>();
    assert!(tail.is_empty());
    assert_eq!(weights.len(), joints.len());
    for (i, (&joint, &bytes)) in joints.iter().zip(weights).enumerate() {
        let weight = f32::from_le_bytes(bytes);
        if weight == 0. {
            assert_eq!(joint, 0, "unused joint slot {i}");
        }
    }
}

fn material_map(bytes: &[u8], name: &str) -> Vec<u8> {
    let header = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let doc: serde_json::Value = serde_json::from_slice(&bytes[20..20 + header]).unwrap();
    let material = doc["materials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["name"] == name)
        .unwrap();
    let index = material["pbrMetallicRoughness"]["baseColorTexture"]["index"]
        .as_u64()
        .unwrap() as usize;
    let image = doc["textures"][index]["source"].as_u64().unwrap() as usize;
    let id = doc["images"][image]["bufferView"].as_u64().unwrap() as usize;
    let view = &doc["bufferViews"][id];
    let start = 28 + header + view["byteOffset"].as_u64().unwrap() as usize;
    let end = start + view["byteLength"].as_u64().unwrap() as usize;
    let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes[start..end]))
        .read_info()
        .unwrap();
    let mut map = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut map).unwrap();
    assert_eq!(
        (info.width, info.height, info.color_type),
        (128, 128, png::ColorType::Grayscale)
    );
    map
}

#[test]
fn the_exported_hair_map_follows_long_fibres() {
    let bytes = graphics::rigged_glb(&engine::Character::default());
    let hair = material_map(&bytes, "Hair");
    let delta = |d: usize| {
        (0..hair.len() - 128)
            .map(|i| hair[i].abs_diff(hair[i + d]) as u64)
            .sum::<u64>()
    };
    assert!(
        delta(1) > delta(128) * 3 && delta(1) > hair.len() as u64 * 6,
        "contrast across and along strands {} / {}",
        delta(1),
        delta(128)
    );
}

#[test]
fn a_knit_and_a_zipped_jacket_export_different_yarn_patterns() {
    let mut c = engine::Character::default();
    let knit = material_map(&graphics::glb(&c), "Wardrobe");
    c.set("garment", 2).unwrap();
    let jacket = material_map(&graphics::glb(&c), "Wardrobe");
    let differences = knit
        .iter()
        .zip(&jacket)
        .filter(|(a, b)| a.abs_diff(**b) > 10)
        .count();
    assert!(
        differences > 3100,
        "{differences} texels distinguish knit from twill"
    );
}

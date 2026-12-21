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

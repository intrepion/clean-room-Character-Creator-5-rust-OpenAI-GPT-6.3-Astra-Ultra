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

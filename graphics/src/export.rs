//! A portable delivery copy, distinct from the editable command log.
use super::*;
use serde_json::{Value, json};

fn align(data: &mut Vec<u8>, padding: u8) {
    data.resize(data.len().next_multiple_of(4), padding);
}

// Repeating fine-scale variation. Broad pigment, anatomical shading and
// iris patterns live in the vertex attribute, independent of this detail.
fn grain() -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut state = 1763u32;
    let pixels: Vec<_> = (0..128 * 128)
        .map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            246 + (state >> 29) as u8
        })
        .collect();
    let mut encoder = png::Encoder::new(&mut bytes, 128, 128);
    encoder.set_color(png::ColorType::Grayscale);
    let mut image = encoder.write_header().expect("memory writer");
    image.write_image_data(&pixels).expect("fixed image");
    image.finish().expect("memory writer");
    bytes
}

fn floats(buffer: &mut Vec<u8>, values: impl IntoIterator<Item = f32>) {
    buffer.extend(values.into_iter().flat_map(f32::to_le_bytes));
}
fn chunk(file: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    file.extend((data.len() as u32).to_le_bytes());
    file.extend(tag);
    file.extend(data);
}
pub fn glb(c: &Character) -> Vec<u8> {
    let mesh = model(c);
    let count = mesh.vertices.len();
    let mut bin = Vec::with_capacity(44 * count + mesh.indices.len() * 4);
    let mut min = Vec3::splat(f32::MAX);
    let mut max = Vec3::splat(f32::MIN);
    for v in &mesh.vertices {
        let p = Vec3::from(v.position);
        min = min.min(p);
        max = max.max(p);
        floats(&mut bin, v.position);
        floats(&mut bin, v.normal);
        floats(&mut bin, v.color.map(|channel| channel.powf(2.2)));
        floats(
            &mut bin,
            [(p.x + 0.41 * p.z) * 16., (p.y + 0.23 * p.z) * 16.],
        );
    }
    let mut views = vec![
        json!({"buffer":0,"byteOffset":0,"byteLength":bin.len(),"byteStride":44,"target":34962}),
    ];
    let mut accessors = vec![
        json!({"bufferView":0,"componentType":5126,"count":count,"type":"VEC3","min":min.to_array(),"max":max.to_array()}),
        json!({"bufferView":0,"byteOffset":12,"componentType":5126,"count":count,"type":"VEC3"}),
        json!({"bufferView":0,"byteOffset":24,"componentType":5126,"count":count,"type":"VEC3"}),
        json!({"bufferView":0,"byteOffset":36,"componentType":5126,"count":count,"type":"VEC2"}),
    ];
    let mut primitives = Vec::<Value>::new();
    let mut materials = Vec::<Value>::new();
    let rough = 0.56 + 0.28 * value(c, "roughness");
    for (id, (name, roughness)) in [
        ("Skin", rough),
        ("Wardrobe", 0.83),
        ("Hair", 0.5),
        ("Eyes", 0.18),
        ("Lips", 0.39),
    ]
    .into_iter()
    .enumerate()
    {
        let start = bin.len();
        for tri in mesh.indices.as_chunks::<3>().0 {
            if mesh.vertices[tri[0] as usize].material.round() as usize == id {
                for i in tri {
                    bin.extend(i.to_le_bytes())
                }
            }
        }
        let len = bin.len() - start;
        if len == 0 {
            continue;
        }
        primitives.push(
            json!({"attributes":{"POSITION":0,"NORMAL":1,"COLOR_0":2,"TEXCOORD_0":3},
            "indices":accessors.len(),"material":materials.len()}),
        );
        materials.push(json!({"name":name,"doubleSided":true,
            "pbrMetallicRoughness":{"baseColorTexture":{"index":0},"metallicFactor":0,"roughnessFactor":roughness}}));
        accessors.push(
            json!({"bufferView":views.len(),"componentType":5125,"count":len/4,"type":"SCALAR"}),
        );
        views.push(json!({"buffer":0,"byteOffset":start,"byteLength":len,"target":34963}));
    }
    let image = grain();
    let image_view = views.len();
    views.push(json!({"buffer":0,"byteOffset":bin.len(),"byteLength":image.len()}));
    bin.extend(image);
    let manifest = json!({
        "asset":{"version":"2.0","generator":"Sitterlight"},
        "scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"name":"Character","mesh":0}],
        "meshes":[{"primitives":primitives}],"materials":materials,
        "buffers":[{"byteLength":bin.len()}],"bufferViews":views,"accessors":accessors,
        "images":[{"name":"Surface grain","bufferView":image_view,"mimeType":"image/png"}],
        "textures":[{"source":0}]
    });
    let mut header = manifest.to_string().into_bytes();
    align(&mut header, b' ');
    align(&mut bin, 0);
    let len = 28 + header.len() + bin.len();
    let mut file = Vec::with_capacity(len);
    file.extend(b"glTF");
    file.extend(2u32.to_le_bytes());
    file.extend((len as u32).to_le_bytes());
    chunk(&mut file, b"JSON", &header);
    chunk(&mut file, b"BIN\0", &bin);
    file
}

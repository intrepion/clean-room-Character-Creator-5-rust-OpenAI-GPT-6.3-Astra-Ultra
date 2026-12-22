//! A portable delivery copy, distinct from the editable command log.
use super::*;
use serde_json::{Value, json};

fn align(data: &mut Vec<u8>, padding: u8) {
    data.resize(data.len().next_multiple_of(4), padding);
}

// Repeating fine-scale variation. Broad pigment, anatomical shading and
// iris patterns live in the vertex attribute, independent of this detail.
#[derive(Clone, Copy)]
enum Detail {
    Grain,
    Strands,
    Twill,
    Knit,
}
fn grain(map: Detail) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut state = 1763u32;
    // One repeat is about eleven millimetres on a ribbon. Keep
    // longitudinal variation low and carry the pattern along the UVs.
    let shafts: [u8; 128] = std::array::from_fn(|x| {
        let seed = (x as u32).wrapping_mul(0x9e37_79b9);
        let mixed = (seed ^ (seed >> 16)).wrapping_mul(0x85eb_ca6b);
        248 - (mixed >> 26) as u8
    });
    let pixels: Vec<_> = (0..128 * 128)
        .map(|i| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let tone = match map {
                Detail::Grain => 246,
                Detail::Strands => shafts[i % 128],
                Detail::Knit | Detail::Twill => {
                    // Integer repeats at the tile seams, with a ridged
                    // diagonal bias for twill or curved loops for knit.
                    let u = std::f32::consts::TAU * (i % 128) as f32 / 128.;
                    let v = std::f32::consts::TAU * (i / 128) as f32 / 128.;
                    let thread = if matches!(map, Detail::Knit) {
                        (12. * u).cos() + (16. * v + 1.81 * (6. * u).sin().abs()).sin()
                    } else {
                        (16. * u + 11. * v).sin() + 0.6 * (19. * v - 12. * u).sin()
                    };
                    (229. + 9.5 * thread) as u8
                }
            };
            tone + (state >> 29) as u8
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
    build(c, false)
}
pub fn rigged_glb(c: &Character) -> Vec<u8> {
    build(c, true)
}

fn build(c: &Character, rigged: bool) -> Vec<u8> {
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
        let uv = if v.material == HAIR {
            // Hairline and eyebrow patches without a guide sample the
            // pale centre of the first column, preserving their color.
            [v.detail[3] as f32 / 32767. + 0.5 / 128., p.y * 12.]
        } else if let Some([x, y, z]) = v.fabric_coordinate() {
            [(x + 0.41 * z) / 18., (y + 0.23 * z) / 18.]
        } else {
            [(p.x + 0.41 * p.z) * 16., (p.y + 0.23 * p.z) * 16.]
        };
        floats(&mut bin, uv);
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
        let texture = match id {
            1 => 2, // Wardrobe
            2 => 1, // Hair
            _ => 0,
        };
        materials.push(json!({"name":name,"doubleSided":true,
            "pbrMetallicRoughness":{"baseColorTexture":{"index":texture},"metallicFactor":0,"roughnessFactor":roughness}}));
        accessors.push(
            json!({"bufferView":views.len(),"componentType":5125,"count":len/4,"type":"SCALAR"}),
        );
        views.push(json!({"buffer":0,"byteOffset":start,"byteLength":len,"target":34963}));
    }
    let mut images = Vec::new();
    let cloth = if c.get("garment") == 2 {
        ("Twill", Detail::Twill)
    } else {
        ("Knit", Detail::Knit)
    };
    for (name, map) in [
        ("Surface grain", Detail::Grain),
        ("Hair fibres", Detail::Strands),
        cloth,
    ] {
        let image = grain(map);
        images.push(json!({"name":name,"bufferView":views.len(),"mimeType":"image/png"}));
        views.push(json!({"buffer":0,"byteOffset":bin.len(),"byteLength":image.len()}));
        bin.extend(image);
        align(&mut bin, 0);
    }
    let mut manifest = json!({
        "asset":{"version":"2.0","generator":"Sitterlight"},
        "scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"name":"Character","mesh":0}],
        "meshes":[{"primitives":primitives}],"materials":materials,
        "buffers":[{"byteLength":bin.len()}],"bufferViews":views,"accessors":accessors,
        "images":images,"textures":[{"source":0},{"source":1},{"source":2}]
    });
    if rigged {
        add_rig(c, &mesh, &mut manifest, &mut bin);
    }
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

// Append a tightly packed attribute and return its accessor. The six floats
// in each expression delta use separate streams for position and normal.
fn attribute(
    doc: &mut Value,
    bin: &mut Vec<u8>,
    kind: &str,
    component: u32,
    count: usize,
    write: impl FnOnce(&mut Vec<u8>),
) -> usize {
    let offset = bin.len();
    write(bin);
    let views = doc["bufferViews"].as_array_mut().unwrap();
    let id = views.len();
    let mut view = json!({"buffer":0,"byteOffset":offset,"byteLength":bin.len()-offset});
    if kind != "MAT4" {
        view["target"] = json!(34962)
    }
    views.push(view);
    let accessors = doc["accessors"].as_array_mut().unwrap();
    accessors.push(json!({"bufferView":id,"componentType":component,"count":count,"type":kind}));
    accessors.len() - 1
}

fn add_rig(c: &Character, mesh: &Mesh, doc: &mut Value, bin: &mut Vec<u8>) {
    let rig = rig::Armature::new(c);
    let count = mesh.vertices.len();
    let weights: Vec<_> = (0..count).map(|i| rig.weight(mesh, i)).collect();
    let bones = attribute(doc, bin, "VEC4", 5121, count, |bytes| {
        for weight in &weights {
            bytes.extend([weight.bones[0], weight.bones[1], 0, 0]);
        }
    });
    let values = attribute(doc, bin, "VEC4", 5126, count, |bytes| {
        for weight in &weights {
            floats(bytes, [1. - weight.second, weight.second, 0., 0.]);
        }
    });
    let inverse = attribute(doc, bin, "MAT4", 5126, rig.joints.len(), |bytes| {
        for joint in &rig.joints {
            floats(
                bytes,
                glam::Mat4::from_translation(-joint.origin).to_cols_array(),
            );
        }
    });
    let mut targets = Vec::new();
    for pose in [Preview::Blink, Preview::Smile] {
        let expression = posed(c, pose);
        let mut low = Vec3::ZERO;
        let mut high = Vec3::ZERO;
        let position = attribute(doc, bin, "VEC3", 5126, count, |bytes| {
            for (a, b) in mesh.vertices.iter().zip(&expression.vertices) {
                let delta = Vec3::from(b.position) - Vec3::from(a.position);
                low = low.min(delta);
                high = high.max(delta);
                floats(bytes, delta.to_array());
            }
        });
        doc["accessors"][position]["min"] = json!(low.to_array());
        doc["accessors"][position]["max"] = json!(high.to_array());
        let normal = attribute(doc, bin, "VEC3", 5126, count, |bytes| {
            for (a, b) in mesh.vertices.iter().zip(&expression.vertices) {
                floats(
                    bytes,
                    (Vec3::from(b.normal) - Vec3::from(a.normal)).to_array(),
                );
            }
        });
        targets.push(json!({"POSITION":position,"NORMAL":normal}));
    }
    for part in doc["meshes"][0]["primitives"].as_array_mut().unwrap() {
        part["attributes"]["JOINTS_0"] = json!(bones);
        part["attributes"]["WEIGHTS_0"] = json!(values);
        part["targets"] = json!(targets);
    }
    doc["meshes"][0]["weights"] = json!([0.0, 0.0]);
    doc["meshes"][0]["extras"] = json!({"targetNames":["Blink","Smile"]});
    doc["nodes"][0]["skin"] = json!(0);
    let nodes = doc["nodes"].as_array_mut().unwrap();
    for (i, joint) in rig.joints.iter().enumerate() {
        let parent = joint.parent.map_or(Vec3::ZERO, |p| rig.joints[p].origin);
        let mut node = json!({"name":joint.name,"translation":(joint.origin-parent).to_array()});
        let children: Vec<_> = rig
            .joints
            .iter()
            .enumerate()
            .filter(|(_, j)| j.parent == Some(i))
            .map(|(id, _)| id + 1)
            .collect();
        if !children.is_empty() {
            node["children"] = json!(children)
        }
        nodes.push(node);
    }
    doc["skins"] = json!([{"skeleton":1,"inverseBindMatrices":inverse,"joints":(1..=rig.joints.len()).collect::<Vec<_>>()}]);
    doc["scenes"][0]["nodes"] = json!([0, 1]);
    doc["buffers"][0]["byteLength"] = json!(bin.len());
}

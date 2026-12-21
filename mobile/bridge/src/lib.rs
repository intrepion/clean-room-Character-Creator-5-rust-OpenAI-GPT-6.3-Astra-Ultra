//! Cross-language Sitterlight project transactions.
use engine::{CONTROLS, Command, Project};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Drag {
    id: String,
    value: i16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, tag = "op", rename_all = "snake_case")]
enum Operation {
    New {},
    View {},
    Export {
        #[serde(default)]
        rigged: bool,
    },
    Normalize {},
    Store {
        path: String,
        expected: Option<String>,
    },
    Render {
        width: u32,
        height: u32,
        #[serde(default)]
        body: bool,
        #[serde(default)]
        yaw: f32,
        #[serde(default)]
        pitch: f32,
        #[serde(default)]
        light: u32,
        #[serde(default)]
        clay: bool,
        zoom: Option<f32>,
        #[serde(default)]
        preview: usize,
        drag: Option<Drag>,
    },
    Apply {
        command: Command,
    },
}

pub fn request(input: &[u8], message: &[u8]) -> Result<Vec<u8>, String> {
    if message.len() > 4096 || input.len() > storage::MAX_BYTES {
        return Err("Input too large".into());
    }
    // Hosts can invoke us from a task with a small native stack. Keep the
    // complete operation, including document decoding, on a bounded Rust stack.
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("sitterlight-bridge".into())
            .stack_size(8 * 1024 * 1024)
            .spawn_scoped(scope, || execute(input, message))
            .map_err(|error| error.to_string())?
            .join()
            .map_err(|_| "Native operation failed".to_string())?
    })
}

fn execute(input: &[u8], message: &[u8]) -> Result<Vec<u8>, String> {
    let op: Operation = serde_json::from_slice(message).map_err(|e| e.to_string())?;
    if matches!(op, Operation::New {}) && input.is_empty() {
        return storage::encode(&Project::default());
    }
    let mut project = storage::decode(input)?;
    match op {
        Operation::New {} => Err("New requires an empty input".into()),
        Operation::Export { rigged } => Ok(if rigged {
            graphics::rigged_glb(project.character())
        } else {
            graphics::glb(project.character())
        }),
        Operation::Normalize {} => storage::encode(&project),
        Operation::Store { path, expected } => {
            // The application chooses this private path, never the imported file.
            storage::save(std::path::Path::new(&path), &project, expected.as_deref())?;
            Ok(project.fingerprint().into_bytes())
        }
        Operation::Render {
            width,
            height,
            body,
            yaw,
            pitch,
            light,
            clay,
            zoom,
            preview,
            drag,
        } => {
            if !(1..=1024).contains(&width)
                || !(1..=1024).contains(&height)
                || light > 2
                || !yaw.is_finite()
                || !pitch.is_finite()
            {
                return Err("Invalid camera or image size".into());
            }
            let mut view = if body {
                graphics::View::body()
            } else {
                graphics::View::default()
            };
            view.preview = *graphics::Preview::ALL
                .get(preview)
                .ok_or("Unknown preview")?;
            view.yaw = yaw;
            view.pitch = pitch;
            view.clay = clay;
            view.light = light;
            let zoom = zoom.unwrap_or(1.);
            if !(0.4..=3.).contains(&zoom) {
                return Err("Invalid zoom".into());
            }
            view.zoom *= zoom;
            let mut model = project.character().clone();
            if let Some(drag) = drag {
                model.set(&drag.id, drag.value)?;
            }
            let snapshot = || pollster::block_on(graphics::snapshot(&model, &view, width, height));
            #[cfg(all(target_os = "ios", target_env = "sim"))]
            {
                let probe = std::env::var_os("SITTERLIGHT_PROBE")
                    .and_then(|_| std::env::var_os("HOME"))
                    .map(std::path::PathBuf::from);
                simulator::resolve(snapshot, &model, &view, width, height, probe.as_deref())
            }
            #[cfg(not(all(target_os = "ios", target_env = "sim")))]
            snapshot()
        }
        Operation::Apply { command } => {
            project.apply(&command)?;
            storage::encode(&project)
        }
        Operation::View {} => {
            let values = CONTROLS
                .iter()
                .map(|c| (c.id, project.character().get(c.id)))
                .collect::<std::collections::BTreeMap<_, _>>();
            let options = CONTROLS
                .iter()
                .filter_map(|control| {
                    let labels: &[&str] = match control.id {
                        "hair" => &["Swept", "Crop", "Shaved", "Bob", "Coils"],
                        "iris" => &["Hazel", "Ocean", "Jade", "Umber", "Slate", "Amber"],
                        "hair_color" => {
                            &["Espresso", "Chestnut", "Honey", "Copper", "Ash", "Silver"]
                        }
                        "outfit" => &["Teal", "Clay", "Midnight", "Linen", "Wine", "Moss"],
                        "garment" => &["Rib", "Crew", "Jacket"],
                        _ => return None,
                    };
                    let count = control.max as usize + 1;
                    Some((control.id, labels.get(..count)?))
                })
                .collect::<std::collections::BTreeMap<_, _>>();
            Ok(json!({
                "previews":graphics::Preview::ALL.map(|p|json!({"label":p.name(),"body":p.full_length()})),
                "options": options,
                "controls":CONTROLS,"values":values,
                "fingerprint":project.fingerprint(),"name":project.name(),
                "canUndo":project.can_undo(),"canRedo":project.can_redo(),
                "variations":project.variations(),"active":project.active(),
            })
            .to_string()
            .into_bytes())
        }
    }
}
mod ffi;
#[cfg(all(target_os = "ios", target_env = "sim"))]
mod simulator;

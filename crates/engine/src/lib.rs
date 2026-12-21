//! Ordered, event-driven character editing. Hosts own navigation and time.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Control {
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub min: i16,
    pub max: i16,
    pub default: i16,
}

const fn control(id: &'static str, label: &'static str, group: &'static str) -> Control {
    Control {
        id,
        label,
        group,
        min: -100,
        max: 100,
        default: 0,
    }
}

/// Order is part of the rules and canonical fingerprint encoding.
pub const CONTROLS: &[Control] = &[
    Control {
        min: 150,
        max: 205,
        default: 174,
        ..control("height", "Height (cm)", "Body")
    },
    control("shoulders", "Shoulder width", "Body"),
    control("chest", "Chest", "Body"),
    control("waist", "Waist", "Body"),
    control("hips", "Hips", "Body"),
    control("muscle", "Muscle", "Body"),
    control("legs", "Leg length", "Body"),
    control("neck", "Neck", "Body"),
    control("head", "Head width", "Face"),
    control("jaw", "Jaw width", "Face"),
    control("chin", "Chin depth", "Face"),
    control("cheeks", "Cheekbones", "Face"),
    control("nose", "Nose width", "Face"),
    control("bridge", "Nose bridge", "Face"),
    control("mouth", "Mouth width", "Face"),
    control("lips", "Lip fullness", "Face"),
    control("spacing", "Eye spacing", "Eyes"),
    control("eyes", "Eye size", "Eyes"),
    control("brow", "Brow height", "Eyes"),
    control("asymmetry", "Asymmetry", "Face"),
    control("age", "Age", "Skin"),
    control("skin", "Pigmentation", "Skin"),
    control("warmth", "Warmth", "Skin"),
    control("roughness", "Roughness", "Skin"),
    Control {
        min: 0,
        max: 5,
        ..control("iris", "Iris color", "Eyes")
    },
    Control {
        min: 0,
        max: 5,
        ..control("hair_color", "Hair color", "Hair")
    },
    Control {
        min: 0,
        max: 5,
        ..control("outfit", "Outfit", "Clothing")
    },
    Control {
        min: 0,
        max: 4,
        ..control("hair", "Hairstyle", "Hair")
    },
    control("lid_tilt", "Eye tilt", "Eyes"),
    control("nose_length", "Nose length", "Face"),
    control("brow_depth", "Brow depth", "Face"),
    Control {
        min: 0,
        max: 2,
        ..control("garment", "Garment", "Clothing")
    },
];
const ORIGINAL_FIELDS: usize = 28;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<i16>")]
pub struct Character([i16; CONTROLS.len()]);

impl Default for Character {
    fn default() -> Self {
        Self(std::array::from_fn(|i| CONTROLS[i].default))
    }
}

fn index(id: &str) -> Option<usize> {
    CONTROLS.iter().position(|control| control.id == id)
}

impl Character {
    pub fn get(&self, id: &str) -> i16 {
        index(id).map_or(0, |i| self.0[i])
    }

    pub fn set(&mut self, id: &str, value: i16) -> Result<(), String> {
        let i = index(id).ok_or("Unknown control")?;
        let control = CONTROLS[i];
        if !(control.min..=control.max).contains(&value) {
            return Err(format!("{} outside {}..={}", id, control.min, control.max));
        }
        self.0[i] = value;
        Ok(())
    }
}

mod project;
pub use project::{Command, Project, Recording};

impl TryFrom<Vec<i16>> for Character {
    type Error = String;
    fn try_from(values: Vec<i16>) -> Result<Self, Self::Error> {
        if values.len() != ORIGINAL_FIELDS && values.len() != CONTROLS.len() {
            return Err("Invalid character field count".into());
        }
        let mut human = Self::default();
        for (control, value) in CONTROLS.iter().zip(values) {
            human.set(control.id, value)?;
        }
        Ok(human)
    }
}

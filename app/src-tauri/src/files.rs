//! Opening and saving `.wyc` files.

use std::fs;
use std::path::Path;

use wireyard_core::CircuitFile;
use wireyard_editor::Document;

pub fn open(path: &Path) -> Result<Document, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let file = CircuitFile::from_toml(&text).map_err(|e| e.to_string())?;
    Ok(Document::from(file))
}

/// Writes to a temporary file first so a failed save never leaves half a circuit.
pub fn save(path: &Path, document: Document) -> Result<(), String> {
    if path.extension().is_none_or(|ext| ext != "wyc") {
        return Err("circuits are saved as .wyc files".to_owned());
    }
    let file = document.into_file()?;
    let temp = path.with_extension("wyc.tmp");
    fs::write(&temp, file.to_toml()).map_err(|e| e.to_string())?;
    fs::rename(&temp, path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document() -> Document {
        serde_json::from_value(serde_json::json!({
            "name": "Lights",
            "circuit": {
                "parts": [
                    { "id": "gen", "kind": "test_generator" },
                    { "id": "lamp", "kind": "ceiling_light" }
                ],
                "wires": [{ "from": "gen.out1", "to": "lamp.in" }],
                "checks": ["lamp on"]
            },
            "layout": { "gen": [0, 0], "lamp": [220, 0] }
        }))
        .unwrap()
    }

    #[test]
    fn saves_and_opens_a_circuit() {
        let dir = std::env::temp_dir().join(format!("wireyard-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("lights.wyc");

        save(&path, document()).unwrap();
        let opened = open(&path).unwrap();
        fs::remove_dir_all(&dir).unwrap();

        assert_eq!(
            serde_json::to_value(opened).unwrap(),
            serde_json::to_value(document()).unwrap()
        );
    }

    #[test]
    fn only_saves_wyc_files() {
        let path = std::env::temp_dir().join("wireyard-notes.txt");
        assert!(save(&path, document()).is_err());
        assert!(!path.exists());
    }
}

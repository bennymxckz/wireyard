//! The editor's backend for a web page, in place of the desktop app's commands.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_wasm_bindgen::Serializer;
use wasm_bindgen::prelude::*;
use wireyard_core::{Circuit, share};
use wireyard_editor::{Document, Open};

type Result<T = JsValue> = std::result::Result<T, JsValue>;

/// The circuit open in the page and its running simulation.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Engine(Open);

#[wasm_bindgen]
impl Engine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<Engine> {
        Open::new(Circuit::new(), Vec::new())
            .map(Engine)
            .map_err(|_| JsValue::from("an empty circuit is valid"))
    }

    pub fn load(&mut self, circuit: JsValue, revision: u32, fresh: bool) -> Result {
        match wireyard_editor::load(&mut self.0, read(circuit)?, revision.into(), fresh) {
            Ok(snapshot) => write(&snapshot),
            Err(errors) => Err(write(&errors)?),
        }
    }

    pub fn step(&mut self, ticks: u32) -> Result {
        write(&wireyard_editor::step(&mut self.0, ticks))
    }

    pub fn settle(&mut self) -> Result {
        write(&wireyard_editor::settle(&mut self.0))
    }

    pub fn press(&mut self, part: &str) -> Result {
        write(&wireyard_editor::press(&mut self.0, part))
    }

    pub fn flip(&mut self, part: &str) -> Result {
        write(&wireyard_editor::flip(&mut self.0, part))
    }
}

#[wasm_bindgen]
pub fn catalog() -> Result {
    write(&wireyard_editor::catalog())
}

#[wasm_bindgen]
pub fn arrange(circuit: JsValue, positions: JsValue, sizes: JsValue, all: bool) -> Result {
    let sizes = read(sizes)?;
    write(&wireyard_editor::arrange(
        read(circuit)?,
        read(positions)?,
        &sizes,
        all,
    )?)
}

#[wasm_bindgen]
pub fn make_room(circuit: JsValue, positions: JsValue, before: JsValue, after: JsValue) -> Result {
    write(&wireyard_editor::make_room(
        read(circuit)?,
        read(positions)?,
        &read(before)?,
        &read(after)?,
    )?)
}

#[wasm_bindgen]
pub fn guide(circuit: JsValue, size: i32) -> Result {
    write(&wireyard_editor::guide(read(circuit)?, size)?)
}

#[wasm_bindgen]
pub fn examples(size: i32) -> Result {
    write(&wireyard_editor::examples(size)?)
}

/// Reads the text of a `.wyc` file.
#[wasm_bindgen(js_name = readFile)]
pub fn read_file(text: &str) -> Result {
    write(&wireyard_editor::open_file(text)?)
}

/// Writes the text of a `.wyc` file.
#[wasm_bindgen(js_name = writeFile)]
pub fn write_file(document: JsValue) -> Result<String> {
    Ok(read::<Document>(document)?.into_file()?.to_toml())
}

#[wasm_bindgen(js_name = writeCode)]
pub fn write_code(document: JsValue) -> Result<String> {
    Ok(share::encode(&read::<Document>(document)?.into_file()?))
}

#[wasm_bindgen(js_name = readCode)]
pub fn read_code(code: &str) -> Result {
    write(&wireyard_editor::open_code(code)?)
}

fn read<T: DeserializeOwned>(value: JsValue) -> Result<T> {
    Ok(serde_wasm_bindgen::from_value(value)?)
}

/// Gives the page the same objects it would get as JSON from the desktop app.
fn write<T: Serialize>(value: &T) -> Result {
    Ok(value.serialize(&Serializer::json_compatible())?)
}

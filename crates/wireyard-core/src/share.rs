//! Share codes: a whole circuit as one line of text, to paste in a chat or put
//! in a link.
//!
//! Codes are kept short by writing the circuit as numbers. Part types, ports and
//! params become their place in a fixed list of [words](WORDS), wires refer to
//! parts by position, and the result is compressed and written in the letters
//! that are safe in a URL. A checksum catches codes that were cut off or mistyped.

mod words;

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use miniz_oxide::deflate::compress_to_vec_zlib;
use miniz_oxide::inflate::decompress_to_vec_zlib_with_limit;

use crate::check::Check;
use crate::circuit::{Circuit, Port, Wire};
use crate::file::CircuitFile;
use words::WORDS;

/// What every code starts with. The number goes up if the packing changes.
const PREFIX: &str = "wy1.";
const COMPRESSION: u8 = 9;
/// The most a code can unpack to, in bytes. A short code can unpack to something
/// far bigger, so decoding stops here.
const MAX_UNPACKED: usize = 1024 * 1024;

pub fn encode(file: &CircuitFile) -> String {
    let packed = compress_to_vec_zlib(&pack(file), COMPRESSION);
    format!("{PREFIX}{}", BASE64_URL_SAFE_NO_PAD.encode(packed))
}

pub fn decode(code: &str) -> Result<CircuitFile, ShareError> {
    let code = code.trim();
    let Some(packed) = code.strip_prefix(PREFIX) else {
        let version = code.strip_prefix("wy").and_then(|rest| rest.chars().next());
        return Err(match version {
            Some('0'..='9') => ShareError::Newer,
            _ => ShareError::NotACode,
        });
    };
    let packed = BASE64_URL_SAFE_NO_PAD
        .decode(packed)
        .map_err(|_| ShareError::Damaged)?;
    let bytes = decompress_to_vec_zlib_with_limit(&packed, MAX_UNPACKED)
        .map_err(|_| ShareError::Damaged)?;
    unpack(&bytes)
}

/// Values of the same sort are kept together, which compresses better than
/// writing one part or wire after another.
fn pack(file: &CircuitFile) -> Vec<u8> {
    let mut out = Writer(Vec::new());
    out.word(&file.rules);
    out.number(file.name.is_some().into());
    if let Some(name) = &file.name {
        out.text(name);
    }

    let (ids, parts): (Vec<_>, Vec<_>) = file.circuit.parts().unzip();
    let positions: Vec<_> = ids.iter().map(|id| file.layout.get(*id)).collect();
    out.number(ids.len() as u64);
    for id in &ids {
        out.text(id);
    }
    for part in &parts {
        out.word(&part.kind);
    }
    for (part, position) in parts.iter().zip(&positions) {
        out.number(part.params.len() as u64 * 2 + u64::from(position.is_some()));
    }
    for (name, value) in parts.iter().flat_map(|part| &part.params) {
        out.word(name);
        out.signed(*value);
    }
    for axis in 0..2 {
        for position in positions.iter().flatten() {
            out.signed(position[axis].into());
        }
    }

    let wires = file.circuit.wires();
    out.number(wires.len() as u64);
    let ends: [fn(&Wire) -> &Port; 2] = [|wire| &wire.from, |wire| &wire.to];
    for end in ends {
        for wire in wires {
            let part = ids
                .binary_search(&end(wire).part.as_str())
                .expect("wires join parts of the circuit");
            out.number(part as u64);
        }
        for wire in wires {
            out.word(&end(wire).port);
        }
    }

    out.number(file.checks.len() as u64);
    for check in &file.checks {
        out.text(&check.to_string());
    }
    out.0
}

fn unpack(bytes: &[u8]) -> Result<CircuitFile, ShareError> {
    let mut bytes = Reader(bytes);
    let rules = bytes.word()?;
    let name = match bytes.number()? {
        0 => None,
        _ => Some(bytes.text()?),
    };

    let mut circuit = Circuit::new();
    let count = bytes.number()?;
    let ids = bytes.many(count, Reader::text)?;
    let kinds = bytes.many(count, Reader::word)?;
    let contents = bytes.many(count, Reader::number)?;
    for ((id, kind), contents) in ids.iter().zip(kinds).zip(&contents) {
        let part = circuit
            .add_part(id, kind)
            .map_err(|_| ShareError::Damaged)?;
        for _ in 0..contents / 2 {
            let name = bytes.word()?;
            part.set_param(name, bytes.signed()?);
        }
    }
    let placed = ids.iter().zip(&contents).filter(|(_, c)| *c % 2 == 1);
    let placed: Vec<_> = placed.map(|(id, _)| id.clone()).collect();
    let xs = bytes.many(placed.len() as u64, Reader::coordinate)?;
    let ys = bytes.many(placed.len() as u64, Reader::coordinate)?;
    let positions = xs.into_iter().zip(ys).map(|(x, y)| [x, y]);
    let layout = placed.into_iter().zip(positions).collect();

    let count = bytes.number()?;
    let from = bytes.ports(count, &ids)?;
    let to = bytes.ports(count, &ids)?;
    for (from, to) in from.into_iter().zip(to) {
        circuit.connect(from, to).map_err(|_| ShareError::Damaged)?;
    }

    let count = bytes.number()?;
    let checks = bytes.many(count, |bytes| {
        let check: Check = bytes.text()?.parse().map_err(|_| ShareError::Damaged)?;
        match circuit.part(check.part()) {
            Some(_) => Ok(check),
            None => Err(ShareError::Damaged),
        }
    })?;

    // Whatever a newer version adds comes after the checks.
    if !bytes.0.is_empty() {
        return Err(ShareError::Newer);
    }
    Ok(CircuitFile {
        name,
        rules,
        circuit,
        checks,
        layout,
    })
}

struct Writer(Vec<u8>);

impl Writer {
    /// Seven bits to a byte, lowest first. The top bit says that more follow.
    fn number(&mut self, mut value: u64) {
        while value >= 0x80 {
            self.0.push(value as u8 | 0x80);
            value >>= 7;
        }
        self.0.push(value as u8);
    }

    /// Puts the sign in the lowest bit, so that small negative numbers stay short.
    fn signed(&mut self, value: i64) {
        self.number((value << 1 ^ value >> 63) as u64);
    }

    fn text(&mut self, text: &str) {
        self.number(text.len() as u64);
        self.0.extend_from_slice(text.as_bytes());
    }

    /// The word's place in the list, counted from 1, or 0 and the word itself.
    fn word(&mut self, word: &str) {
        match WORDS.iter().position(|w| *w == word) {
            Some(index) => self.number(index as u64 + 1),
            None => {
                self.number(0);
                self.text(word);
            }
        }
    }
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn number(&mut self) -> Result<u64, ShareError> {
        let mut value = 0;
        for shift in (0..u64::BITS).step_by(7) {
            let (&byte, rest) = self.0.split_first().ok_or(ShareError::Damaged)?;
            self.0 = rest;
            value |= u64::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return Ok(value);
            }
        }
        Err(ShareError::Damaged)
    }

    fn signed(&mut self) -> Result<i64, ShareError> {
        let value = self.number()?;
        Ok((value >> 1) as i64 ^ -((value & 1) as i64))
    }

    fn coordinate(&mut self) -> Result<i32, ShareError> {
        self.signed()?.try_into().map_err(|_| ShareError::Damaged)
    }

    fn index(&mut self) -> Result<usize, ShareError> {
        self.number()?.try_into().map_err(|_| ShareError::Damaged)
    }

    fn text(&mut self) -> Result<String, ShareError> {
        let len = self.index()?;
        let (text, rest) = self.0.split_at_checked(len).ok_or(ShareError::Damaged)?;
        self.0 = rest;
        String::from_utf8(text.to_vec()).map_err(|_| ShareError::Damaged)
    }

    fn word(&mut self) -> Result<String, ShareError> {
        match self.index()? {
            0 => self.text(),
            place => WORDS
                .get(place - 1)
                .map(|word| word.to_string())
                .ok_or(ShareError::Newer),
        }
    }

    fn many<T>(
        &mut self,
        count: u64,
        mut read: impl FnMut(&mut Self) -> Result<T, ShareError>,
    ) -> Result<Vec<T>, ShareError> {
        (0..count).map(|_| read(self)).collect()
    }

    fn ports(&mut self, count: u64, ids: &[String]) -> Result<Vec<Port>, ShareError> {
        let parts = self.many(count, |bytes| {
            ids.get(bytes.index()?).ok_or(ShareError::Damaged)
        })?;
        let names = self.many(count, Self::word)?;
        let ends = parts.into_iter().zip(names);
        Ok(ends.map(|(part, name)| Port::new(part, name)).collect())
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ShareError {
    #[error("this is not a share code; they start with `{PREFIX}`")]
    NotACode,
    #[error("it was shared from a newer version of Wireyard")]
    Newer,
    #[error("the share code is damaged or incomplete")]
    Damaged,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Catalog;

    const FURNACE: &str = r#"format = 1
rules = "vanilla-2026-12"
name = "Auto furnace"
wires = [
    "sun.out -> br.in",
    "br.branch -> furnace.in",
]
checks = [
    "furnace on",
]

[parts]
br = { type = "branch", amount = 3 }
furnace = { type = "electric_furnace" }
sun = { type = "solar_panel" }

[layout]
sun = [40, -40]
"#;

    const CODE: &str = "wy1.eNoBPgDB_y4BDEF1dG8gZnVybmFjZQMCYnIHZnVybmFjZQNzdW4TWDICAAEpBlBPAgIAAhMAAQEBAQpmdXJuYWNlIG9uBqsPbA";

    fn furnace() -> CircuitFile {
        CircuitFile::from_toml(FURNACE).unwrap()
    }

    fn code(bytes: &[u8]) -> String {
        let packed = compress_to_vec_zlib(bytes, COMPRESSION);
        format!("{PREFIX}{}", BASE64_URL_SAFE_NO_PAD.encode(packed))
    }

    #[test]
    fn a_code_holds_the_whole_file() {
        assert_eq!(decode(&encode(&furnace())), Ok(furnace()));
    }

    /// Codes that people have already shared have to keep working, so this one
    /// never changes.
    #[test]
    fn reads_codes_from_older_versions() {
        assert_eq!(decode(CODE), Ok(furnace()));
    }

    /// Holds a part for each word of the first list, with the word as both its id, which is written
    /// out, and its type, which isn't.
    #[test]
    fn words_keep_their_places() {
        let file = decode(include_str!("share/words.txt")).unwrap();
        assert_eq!(file.circuit.parts().count(), 133);
        for (id, part) in file.circuit.parts() {
            assert_eq!(part.kind, id);
        }
    }

    #[test]
    fn every_word_in_the_rules_is_listed() {
        let rules = Catalog::vanilla();
        let words = rules.iter().flat_map(|(kind, spec)| {
            let ports = spec.inputs.iter().chain(&spec.outputs);
            let names = ports.chain(spec.params.keys()).map(String::as_str);
            names.chain([kind])
        });
        for word in words.chain([rules.ruleset()]) {
            assert!(
                WORDS.contains(&word),
                "add {word:?} to the end of share/words.rs, so that codes with it stay short"
            );
        }
    }

    #[test]
    fn every_part_survives_with_its_params_and_wires() {
        for (kind, spec) in Catalog::vanilla().iter() {
            let mut circuit = Circuit::new();
            let part = circuit.add_part("part", kind).unwrap();
            for (i, name) in spec.params.keys().enumerate() {
                part.set_param(name, [0, 1, -1, i64::MAX, i64::MIN][i % 5]);
            }
            for (i, port) in spec.inputs.iter().enumerate() {
                circuit.add_part(format!("in{i}"), "splitter").unwrap();
                let from = Port::new(format!("in{i}"), "out1");
                circuit.connect(from, Port::new("part", port)).unwrap();
            }
            for (i, port) in spec.outputs.iter().enumerate() {
                circuit.add_part(format!("out{i}"), "splitter").unwrap();
                let to = Port::new(format!("out{i}"), "in");
                circuit.connect(Port::new("part", port), to).unwrap();
            }
            let file = CircuitFile {
                name: None,
                rules: Catalog::vanilla().ruleset().into(),
                layout: [("part".into(), [i32::MIN, i32::MAX])].into(),
                circuit,
                checks: Vec::new(),
            };
            assert_eq!(decode(&encode(&file)), Ok(file), "{kind}");
        }
    }

    #[test]
    fn words_that_are_not_listed_are_written_out() {
        let mut file = furnace();
        file.rules = "modded".into();
        let part = file.circuit.add_part("lamp#1", "röd_lampa").unwrap();
        part.set_param("glow", 7);
        assert_eq!(decode(&encode(&file)), Ok(file));
    }

    #[test]
    fn ignores_space_around_a_code() {
        assert!(decode(&format!(" {CODE}\n")).is_ok());
    }

    #[test]
    fn refuses_other_text() {
        assert_eq!(decode("hello"), Err(ShareError::NotACode));
        assert_eq!(decode("wyvern"), Err(ShareError::NotACode));
        assert_eq!(decode("wy1.?"), Err(ShareError::Damaged));
    }

    #[test]
    fn refuses_a_code_with_any_letter_missing_or_changed() {
        for i in PREFIX.len()..CODE.len() {
            assert_eq!(decode(&CODE[..i]), Err(ShareError::Damaged));

            let mut changed = CODE.to_owned();
            let letter = if CODE[i..].starts_with('A') { "B" } else { "A" };
            changed.replace_range(i..=i, letter);
            assert_eq!(decode(&changed), Err(ShareError::Damaged));
        }
    }

    #[test]
    fn says_when_a_code_needs_a_newer_version() {
        assert_eq!(decode("wy2.abc"), Err(ShareError::Newer));

        let mut longer = pack(&furnace());
        longer.push(1);
        assert_eq!(decode(&code(&longer)), Err(ShareError::Newer));

        let mut unknown = Writer(Vec::new());
        unknown.number(WORDS.len() as u64 + 1);
        assert_eq!(decode(&code(&unknown.0)), Err(ShareError::Newer));
    }

    #[test]
    fn refuses_a_code_that_unpacks_to_too_much() {
        assert_eq!(
            decode(&code(&vec![0; MAX_UNPACKED + 1])),
            Err(ShareError::Damaged)
        );
    }
}

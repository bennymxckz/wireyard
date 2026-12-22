//! Share codes: a whole circuit as one line of text, to paste in a chat or put
//! in a link.
//!
//! A code is the text of the `.wyc` file, compressed and written in the letters
//! that are safe in a URL. The file inside has its own format number, so codes
//! stay readable for as long as files of that format do.

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use miniz_oxide::deflate::compress_to_vec;
use miniz_oxide::inflate::decompress_to_vec_with_limit;

use crate::file::{CircuitFile, FileError};

/// What every code starts with. The number goes up if the packing changes.
const PREFIX: &str = "wy1.";
const COMPRESSION: u8 = 9;
/// The largest file a code can hold, in bytes. A short code can unpack to
/// something far bigger, so decoding stops here.
const MAX_FILE: usize = 4 * 1024 * 1024;

pub fn encode(file: &CircuitFile) -> String {
    let packed = compress_to_vec(file.to_toml().as_bytes(), COMPRESSION);
    format!("{PREFIX}{}", BASE64_URL_SAFE_NO_PAD.encode(packed))
}

pub fn decode(code: &str) -> Result<CircuitFile, ShareError> {
    let packed = code
        .trim()
        .strip_prefix(PREFIX)
        .ok_or(ShareError::NotACode)?;
    let packed = BASE64_URL_SAFE_NO_PAD
        .decode(packed)
        .map_err(|_| ShareError::Damaged)?;
    let text = decompress_to_vec_with_limit(&packed, MAX_FILE).map_err(|_| ShareError::Damaged)?;
    let text = String::from_utf8(text).map_err(|_| ShareError::Damaged)?;
    Ok(CircuitFile::from_toml(&text)?)
}

#[derive(Debug, thiserror::Error)]
pub enum ShareError {
    #[error("this is not a share code; they start with `{PREFIX}`")]
    NotACode,
    #[error("the share code is damaged or incomplete")]
    Damaged,
    #[error(transparent)]
    File(#[from] FileError),
}

#[cfg(test)]
mod tests {
    use super::*;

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
sun = [40, 40]
"#;

    const CODE: &str = "wy1.VY_dCoMwDEbv8xSh1yrqZHcb7DlEJJaKstpKbDdk7N1X_8D1Ks05CV9aywM5vGEG7LWaQiVeZHqtKc7T_BpnuQBDg1rAwzuLrWdDUgl497z6JWB4YvImsd5hfMeGk96IaOuHT8NkZLeQfXjDFchOyedpx47RbhjKkdhNFTQcnA-6eVxzbPtEhDRYb5b0F_zCMXw2lVbScS_rI3XwQtA_Z7KauB7JKL1gKDXN4ZBqF8sijbBIK_gB";

    #[test]
    fn a_code_holds_the_whole_file() {
        let file = CircuitFile::from_toml(FURNACE).unwrap();
        assert_eq!(decode(&encode(&file)).unwrap(), file);
    }

    /// Codes that people have already shared have to keep working, so this one
    /// never changes.
    #[test]
    fn reads_codes_from_older_versions() {
        let file = CircuitFile::from_toml(FURNACE).unwrap();
        assert_eq!(decode(CODE).unwrap(), file);
    }

    #[test]
    fn ignores_space_around_a_code() {
        assert!(decode(&format!(" {CODE}\n")).is_ok());
    }

    #[test]
    fn refuses_other_text_and_damaged_codes() {
        assert!(matches!(decode("hello"), Err(ShareError::NotACode)));
        assert!(matches!(decode("wy1.?"), Err(ShareError::Damaged)));
        assert!(matches!(
            decode(&CODE[..CODE.len() / 2]),
            Err(ShareError::Damaged)
        ));
    }

    #[test]
    fn refuses_a_code_that_unpacks_to_too_much() {
        let packed = compress_to_vec(&vec![b'#'; MAX_FILE + 1], COMPRESSION);
        let code = format!("{PREFIX}{}", BASE64_URL_SAFE_NO_PAD.encode(packed));
        assert!(matches!(decode(&code), Err(ShareError::Damaged)));
    }
}

#![no_main]

use libfuzzer_sys::fuzz_target;
use wireyard_core::CircuitFile;

fuzz_target!(|source: &str| {
    if let Ok(file) = CircuitFile::from_toml(source) {
        let written = file.to_toml();
        let reread = CircuitFile::from_toml(&written).expect("a written file reads back");
        assert_eq!(reread, file);
    }
});

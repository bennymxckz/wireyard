#![no_main]

use libfuzzer_sys::fuzz_target;
use wireyard_core::Catalog;

fuzz_target!(|source: &str| {
    let _ = Catalog::from_toml(source);
});

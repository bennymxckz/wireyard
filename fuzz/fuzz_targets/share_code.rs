#![no_main]

use libfuzzer_sys::fuzz_target;
use wireyard_core::share;

fuzz_target!(|code: &str| {
    if let Ok(file) = share::decode(code) {
        let shared = share::encode(&file);
        let reread = share::decode(&shared).expect("a written code reads back");
        assert_eq!(reread, file);
    }
});

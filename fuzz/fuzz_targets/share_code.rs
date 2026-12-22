#![no_main]

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use libfuzzer_sys::fuzz_target;
use miniz_oxide::deflate::compress_to_vec_zlib;
use wireyard_core::share;

// Starts from what's inside a code, since random text never gets past the checksum.
fuzz_target!(|unpacked: &[u8]| {
    let packed = compress_to_vec_zlib(unpacked, 1);
    let code = format!("wy1.{}", BASE64_URL_SAFE_NO_PAD.encode(packed));
    if let Ok(file) = share::decode(&code) {
        let shared = share::encode(&file);
        let reread = share::decode(&shared).expect("a written code reads back");
        assert_eq!(reread, file);
    }
});

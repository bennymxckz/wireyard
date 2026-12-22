#![no_main]

use std::sync::{Arc, LazyLock};

use bytes::Bytes;
use http::Request;
use http_body_util::{BodyExt, Full};
use libfuzzer_sys::fuzz_target;
use tokio::runtime::{Builder, Runtime};
use wireyard_core::CircuitFile;
use wireyard_mcp::live::{Gate, Open, Session};

static RUNTIME: LazyLock<Runtime> =
    LazyLock::new(|| Builder::new_current_thread().enable_all().build().unwrap());

const CIRCUIT: &str = include_str!("../seeds/circuit/battery.wyc");

// The body of a request that has the token, sent to a small open circuit.
fuzz_target!(|body: &[u8]| {
    let file = CircuitFile::from_toml(CIRCUIT).unwrap();
    let session = Session::new(Open::new(file.circuit, file.checks).unwrap());
    let gate = Gate::new(session.clone(), Arc::new(|_| {}), 80, "token");
    let request = Request::post("/mcp")
        .header("host", "127.0.0.1:80")
        .header("authorization", "Bearer token")
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .body(Full::new(Bytes::copy_from_slice(body)))
        .unwrap();
    RUNTIME.block_on(async {
        let response = gate.handle(request).await;
        let _ = response.into_body().collect().await;
    });

    // Whatever was asked for, the open circuit still saves and loads.
    let file = session.lock().file();
    assert_eq!(CircuitFile::from_toml(&file.to_toml()).unwrap(), file);
});

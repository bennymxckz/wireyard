//! Talks to a running live server over HTTP, the way an AI tool does.
#![cfg(feature = "live")]
#![allow(clippy::unwrap_used)]

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

use rmcp::model::{CallToolRequestParams, CallToolResult};
use serde_json::{Value, json};
use wireyard_core::Circuit;
use wireyard_mcp::live::{Bridge, Event, Open, Published, Server, Session};

struct Live {
    server: Server,
    session: Session,
    events: Arc<Mutex<Vec<Event>>>,
}

impl Live {
    fn start() -> Live {
        let session = Session::new(Open::new(Circuit::new(), Vec::new()).unwrap());
        let events = Arc::new(Mutex::new(Vec::new()));
        let sent = events.clone();
        let notify = Arc::new(move |event| sent.lock().unwrap().push(event));
        let server = Server::start(session.clone(), notify).unwrap();
        Live {
            server,
            session,
            events,
        }
    }

    /// Posts `body` and returns the status and the response body.
    fn post(&self, headers: &[(&str, &str)], body: &str) -> (u16, String) {
        let mut stream = TcpStream::connect(("127.0.0.1", self.server.port())).unwrap();
        let mut request = format!(
            "POST /mcp HTTP/1.1\r\nconnection: close\r\ncontent-type: application/json\r\n\
             accept: application/json, text/event-stream\r\ncontent-length: {}\r\n",
            body.len()
        );
        for (name, value) in headers {
            request += &format!("{name}: {value}\r\n");
        }
        stream
            .write_all(format!("{request}\r\n{body}").as_bytes())
            .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        let (head, body) = response.split_once("\r\n\r\n").unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        (status, body.to_owned())
    }

    fn status(&self, headers: &[(&str, &str)]) -> u16 {
        let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
        self.post(headers, &list.to_string()).0
    }

    fn host(&self) -> String {
        format!("127.0.0.1:{}", self.server.port())
    }

    fn bearer(&self) -> String {
        format!("Bearer {}", self.server.token())
    }

    /// Calls a tool and returns its result, or the error it gave.
    fn call(&self, tool: &str, arguments: Value) -> Result<Value, String> {
        let request = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": tool, "arguments": arguments },
        });
        let (status, body) = self.post(
            &[("host", &self.host()), ("authorization", &self.bearer())],
            &request.to_string(),
        );
        assert_eq!(status, 200, "{body}");
        let result = serde_json::from_str::<Value>(&body).unwrap()["result"].take();
        if result["isError"] == true {
            return Err(result["content"][0]["text"].as_str().unwrap().to_owned());
        }
        match result.get("structuredContent") {
            Some(content) => Ok(content.clone()),
            None => Ok(result["content"][0]["text"].clone()),
        }
    }

    fn build_lamp(&self) {
        let edits = json!([
            { "do": "add", "id": "sun", "type": "solar_panel", "params": { "output": 10 } },
            { "do": "add", "id": "sw", "type": "switch" },
            { "do": "add", "id": "lamp", "type": "ceiling_light" },
            { "do": "connect", "from": "sun.out", "to": "sw.in" },
            { "do": "connect", "from": "sw.out", "to": "lamp.in" },
            { "do": "add_check", "check": "lamp on" },
        ]);
        let edited = self
            .call("edit_circuit", json!({ "edits": edits }))
            .unwrap();
        assert_eq!(
            edited["summary"],
            "added 3 parts, connected 2 wires, added 1 check"
        );
    }
}

#[test]
fn only_answers_requests_with_the_token() {
    let live = Live::start();
    let (host, bearer) = (live.host(), live.bearer());
    assert_eq!(live.status(&[("host", &host)]), 401);
    let guess = format!("Bearer {}", "0".repeat(64));
    let headers = [("host", host.as_str()), ("authorization", &guess)];
    assert_eq!(live.status(&headers), 401);
    assert!(live.events.lock().unwrap().is_empty());

    let headers = [("host", host.as_str()), ("authorization", &bearer)];
    assert_eq!(live.status(&headers), 200);
    assert_eq!(*live.events.lock().unwrap(), [Event::Connected]);
}

#[test]
fn refuses_web_pages_even_with_the_token() {
    let live = Live::start();
    let (host, bearer) = (live.host(), live.bearer());
    for origin in ["https://example.com", "http://localhost:3000", "null"] {
        let headers = [
            ("host", host.as_str()),
            ("authorization", &bearer),
            ("origin", origin),
        ];
        assert_eq!(live.status(&headers), 403, "{origin}");
    }
    let headers = [("host", "example.com"), ("authorization", &bearer)];
    assert_eq!(live.status(&headers), 403);
}

#[test]
fn each_server_has_its_own_token() {
    assert_ne!(Live::start().server.token(), Live::start().server.token());
}

#[test]
fn debug_output_leaves_out_the_token() {
    let live = Live::start();
    assert!(!format!("{:?}", live.server).contains(live.server.token()));
}

#[test]
fn stops_listening_when_dropped() {
    let live = Live::start();
    let address = live.host();
    drop(live);
    let closed = (0..50).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        TcpStream::connect(&address).is_err()
    });
    assert!(closed);
}

#[test]
fn builds_and_tests_the_open_circuit() {
    let live = Live::start();
    live.build_lamp();
    let circuit = live.call("get_circuit", json!({})).unwrap();
    assert!(
        circuit["circuit"]
            .as_str()
            .unwrap()
            .contains("sw.out -> lamp.in")
    );

    live.call("flip", json!({ "part": "sw" })).unwrap();
    let run = live
        .call("run", json!({ "seconds": 2, "watch": ["lamp"] }))
        .unwrap();
    assert_eq!(
        run["checks"],
        json!([{ "check": "lamp on", "passes": true }])
    );
    let state = live
        .call("get_state", json!({ "parts": ["lamp"] }))
        .unwrap();
    assert_eq!(state["parts"]["lamp"]["on"], true);
    assert_eq!(state["warnings"], json!([]));
    assert_eq!(live.session.lock().circuit.parts().count(), 3);

    let events = live.events.lock().unwrap();
    assert!(matches!(&events[0], Event::Edited { edits, .. } if edits.len() == 6));
    assert!(events.contains(&Event::Stepped));
}

#[test]
fn a_failed_edit_changes_nothing() {
    let live = Live::start();
    live.build_lamp();
    let edits = json!([
        { "do": "remove", "part": "lamp" },
        { "do": "connect", "from": "sw.out", "to": "bat.in" },
    ]);
    let error = live
        .call("edit_circuit", json!({ "edits": edits }))
        .unwrap_err();
    assert_eq!(error, "step 2: there is no part called `bat`");
    assert_eq!(live.session.lock().circuit.parts().count(), 3);
    let edited = |e: &&Event| matches!(e, Event::Edited { .. });
    assert_eq!(live.events.lock().unwrap().iter().filter(edited).count(), 1);
}

#[test]
fn says_why_a_part_cant_be_used() {
    let live = Live::start();
    live.build_lamp();
    let error = |tool, part| live.call(tool, json!({ "part": part })).unwrap_err();
    assert_eq!(error("flip", "lamp"), "`lamp` has nothing to flip");
    assert_eq!(error("flip", "door"), "there is no part called `door`");
    assert!(error("press", "sw").starts_with("`sw` can't be pressed"));
    assert!(live.call("run", json!({ "seconds": 601 })).is_err());
}

#[test]
fn refuses_oversized_requests() {
    let live = Live::start();
    let (host, bearer) = (live.host(), live.bearer());
    let body = format!("{{\"x\":\"{}\"}}", "a".repeat(600 * 1024));
    let mut stream = TcpStream::connect(&host).unwrap();
    let head = format!(
        "POST /mcp HTTP/1.1\r\nhost: {host}\r\nauthorization: {bearer}\r\nconnection: close\r\n\
         content-type: application/json\r\naccept: application/json, text/event-stream\r\n\
         content-length: {}\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).unwrap();
    // The server may answer and hang up before reading the whole body.
    let _ = stream.write_all(body.as_bytes());
    let mut response = [0; 12];
    stream.read_exact(&mut response).unwrap();
    assert_eq!(&response, b"HTTP/1.1 413");
}

fn through_bridge(bridge: &Bridge, tool: &'static str, arguments: Value) -> CallToolResult {
    let arguments = arguments.as_object().unwrap().clone();
    let params = CallToolRequestParams::new(tool).with_arguments(arguments);
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(bridge.call(params))
        .unwrap()
}

#[test]
fn the_bridge_finds_the_running_app() {
    let folder = std::env::temp_dir().join(format!("wireyard-bridge-{}", std::process::id()));
    let path = folder.join("live.json");
    let bridge = Bridge::new(path.clone());
    let off = through_bridge(&bridge, "get_circuit", json!({}));
    assert_eq!(off.is_error, Some(true));

    let live = Live::start();
    live.build_lamp();
    let published = Published::new(live.server, path.clone()).unwrap();
    let state = through_bridge(&bridge, "get_state", json!({ "parts": ["lamp"] }));
    let state = state.structured_content.unwrap();
    assert_eq!(state["parts"]["lamp"]["type"], "ceiling_light");
    let failed = through_bridge(&bridge, "flip", json!({ "part": "door" }));
    assert_eq!(failed.is_error, Some(true));

    drop(published);
    assert!(!path.exists());
    std::fs::remove_dir(folder).unwrap();
}

//! A client for the Rust server's WebRCON: JSON messages over a WebSocket at
//! `ws://host:port/password`.

use std::net::TcpStream;

use serde::{Deserialize, Serialize};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

use crate::Result;

#[derive(Debug)]
pub struct Rcon {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    next: i32,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct Request<'a> {
    identifier: i32,
    message: &'a str,
    name: &'a str,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Response {
    identifier: i32,
    message: String,
}

impl Rcon {
    pub fn connect(address: &str, password: &str) -> Result<Rcon> {
        let (socket, _) = tungstenite::connect(format!("ws://{address}/{password}"))?;
        Ok(Rcon { socket, next: 1 })
    }

    /// Runs a console command and returns its reply. Server log lines that
    /// arrive in the meantime are skipped.
    pub fn command(&mut self, command: &str) -> Result<String> {
        let identifier = self.next;
        self.next += 1;
        let request = Request {
            identifier,
            message: command,
            name: "WebRcon",
        };
        self.socket
            .send(Message::text(serde_json::to_string(&request)?))?;
        loop {
            if let Message::Text(text) = self.socket.read()? {
                let response: Response = serde_json::from_str(&text)?;
                if response.identifier == identifier {
                    return Ok(response.message);
                }
            }
        }
    }
}

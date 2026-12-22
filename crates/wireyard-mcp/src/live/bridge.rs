//! Connects an AI tool to the desktop app over stdio.
//!
//! The app's port and token change every time live mode is turned on, but an AI
//! tool is set up once. It starts this bridge, which looks up the current ones
//! and passes tool calls on.

use std::fs;
use std::io;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};

use bytes::Bytes;
use http::Request;
use http::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, HOST};
use http_body_util::{BodyExt, Full};
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorData,
    ListToolsResult, PaginatedRequestParams, ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::{RoleServer, ServerHandler, ServiceExt};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::net::TcpStream;

use super::http::PATH;
use super::{Server, tools};

const OFF: &str =
    "Live mode is off. Ask the user to open Wireyard and turn on Live AI in the toolbar.";

#[derive(Serialize, Deserialize)]
struct Endpoint {
    port: u16,
    token: String,
}

/// A running server that bridges can find through a file. Dropping it stops
/// the server and removes the file.
#[derive(Debug)]
pub struct Published {
    server: Server,
    path: PathBuf,
}

impl Published {
    pub fn new(server: Server, path: PathBuf) -> io::Result<Published> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let endpoint = serde_json::to_vec(&Endpoint {
            port: server.port(),
            token: server.token().to_owned(),
        })?;
        write_private(&path, &endpoint)?;
        Ok(Published { server, path })
    }
}

impl Drop for Published {
    fn drop(&mut self) {
        // A second copy of the app may have replaced the file with its own.
        if read(&self.path).is_some_and(|e| e.token == self.server.token()) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

/// Writes a file that only this user can read. On Windows it gets that from
/// the app's data folder.
fn write_private(path: &Path, contents: &[u8]) -> io::Result<()> {
    let _ = fs::remove_file(path);
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    io::Write::write_all(&mut options.open(path)?, contents)
}

fn read(path: &Path) -> Option<Endpoint> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

#[derive(Debug, Clone)]
pub struct Bridge {
    path: PathBuf,
}

impl Bridge {
    /// `path` is the file the app writes when live mode is turned on.
    pub fn new(path: PathBuf) -> Bridge {
        Bridge { path }
    }

    /// Serves one AI tool over stdio until it hangs up.
    pub fn run(self) -> Result<(), String> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        runtime.block_on(async {
            let service = self
                .serve(rmcp::transport::stdio())
                .await
                .map_err(|e| e.to_string())?;
            service.waiting().await.map(drop).map_err(|e| e.to_string())
        })
    }

    /// Passes a tool call on to the app.
    pub async fn call(&self, params: CallToolRequestParams) -> Result<CallToolResult, ErrorData> {
        let off = || Ok(CallToolResult::error(vec![ContentBlock::text(OFF)]));
        let Some(endpoint) = read(&self.path) else {
            return off();
        };
        // Left behind if the app crashed.
        let Ok(stream) = TcpStream::connect((Ipv4Addr::LOCALHOST, endpoint.port)).await else {
            return off();
        };
        let mut reply = send(stream, &endpoint, &params)
            .await
            .map_err(|e| ErrorData::internal_error(format!("Wireyard didn't answer: {e}"), None))?;
        let broken = |e: serde_json::Error| ErrorData::internal_error(e.to_string(), None);
        match reply.get_mut("error") {
            Some(error) => Err(serde_json::from_value(error.take()).map_err(broken)?),
            None => serde_json::from_value(reply["result"].take()).map_err(broken),
        }
    }
}

async fn send(
    stream: TcpStream,
    endpoint: &Endpoint,
    params: &CallToolRequestParams,
) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": params });
    let request = Request::post(PATH)
        .header(HOST, format!("{}:{}", Ipv4Addr::LOCALHOST, endpoint.port))
        .header(AUTHORIZATION, format!("Bearer {}", endpoint.token))
        .header(CONTENT_TYPE, "application/json")
        .header(ACCEPT, "application/json, text/event-stream")
        .body(Full::<Bytes>::from(body.to_string()))?;
    let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await?;
    tokio::spawn(connection);
    let response = sender.send_request(request).await?;
    let status = response.status();
    let body = response.into_body().collect().await?.to_bytes();
    if !status.is_success() {
        return Err(status.to_string().into());
    }
    Ok(serde_json::from_slice(&body)?)
}

impl ServerHandler for Bridge {
    fn get_info(&self) -> ServerConfig {
        tools::info()
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(tools::definitions()))
    }

    async fn call_tool(
        &self,
        params: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        self.call(params).await.map(Into::into)
    }
}

//! Serves the live tools on this computer only, to requests with the token.

use std::convert::Infallible;
use std::fmt;
use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use bytes::Bytes;
use http::header::AUTHORIZATION;
use http::{HeaderMap, Request, Response, StatusCode};
use http_body::Body;
use http_body_util::{BodyExt, Empty, combinators::BoxBody};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use tokio::sync::oneshot;

use super::{Event, Notify, Session, Tools};

pub const PATH: &str = "/mcp";
const MAX_REQUEST_BYTES: usize = 512 * 1024;
const HEADER_TIMEOUT: Duration = Duration::from_secs(10);

/// A running server. Dropping it closes the port and every connection.
pub struct Server {
    port: u16,
    token: String,
    _stop: oneshot::Sender<()>,
}

/// Leaves out the token, so it can't end up in a log.
impl fmt::Debug for Server {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Server")
            .field("port", &self.port)
            .finish_non_exhaustive()
    }
}

impl Server {
    /// Listens on a free port, with a token that lasts as long as the server.
    pub fn start(session: Session, notify: Notify) -> io::Result<Server> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let token = token()?;
        let gate = Gate::new(session, notify, port, &token);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let (stop, stopped) = oneshot::channel();
        thread::Builder::new()
            .name("live-mcp".to_owned())
            .spawn(move || {
                runtime.block_on(async {
                    tokio::select! {
                        _ = accept(listener, gate) => {}
                        _ = stopped => {}
                    }
                });
            })?;
        Ok(Server {
            port,
            token,
            _stop: stop,
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn token(&self) -> &str {
        &self.token
    }
}

async fn accept(listener: TcpListener, gate: Gate) -> io::Result<()> {
    let listener = tokio::net::TcpListener::from_std(listener)?;
    loop {
        let Ok((stream, _)) = listener.accept().await else {
            continue;
        };
        let gate = gate.clone();
        tokio::spawn(async move {
            let service =
                service_fn(|request| async { Ok::<_, Infallible>(gate.handle(request).await) });
            // An error here only means that the client went away.
            let _ = http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(HEADER_TIMEOUT)
                .serve_connection(TokioIo::new(stream), service)
                .await;
        });
    }
}

/// 256 random bits, in hex.
fn token() -> io::Result<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Turns away requests that don't come from a program the user gave the token to.
#[derive(Clone)]
pub struct Gate {
    service: StreamableHttpService<Tools, NeverSessionManager>,
    notify: Notify,
    authorization: Arc<str>,
    connected: Arc<AtomicBool>,
}

impl fmt::Debug for Gate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gate").finish_non_exhaustive()
    }
}

impl Gate {
    pub fn new(session: Session, notify: Notify, port: u16, token: &str) -> Gate {
        let tools = Tools::new(session, notify.clone());
        // Refusing other hosts and every browser origin keeps web pages out,
        // including through DNS rebinding.
        let config = StreamableHttpServerConfig::default()
            .with_allowed_hosts([format!("127.0.0.1:{port}")])
            .enforce_origin_validation()
            .with_legacy_session_mode(false)
            .with_json_response(true)
            .with_max_request_body_bytes(MAX_REQUEST_BYTES);
        Gate {
            service: StreamableHttpService::new(move || Ok(tools.clone()), Arc::default(), config),
            notify,
            authorization: format!("Bearer {token}").into(),
            connected: Arc::default(),
        }
    }

    pub async fn handle<B>(&self, request: Request<B>) -> Response<BoxBody<Bytes, Infallible>>
    where
        B: Body + Send + 'static,
        B::Error: fmt::Display,
    {
        if !self.authorised(request.headers()) {
            return refuse(StatusCode::UNAUTHORIZED);
        }
        if request.uri().path() != PATH {
            return refuse(StatusCode::NOT_FOUND);
        }
        let response = self.service.handle(request).await;
        if response.status().is_success() && !self.connected.swap(true, Ordering::Relaxed) {
            (self.notify)(Event::Connected);
        }
        response
    }

    fn authorised(&self, headers: &HeaderMap) -> bool {
        headers
            .get(AUTHORIZATION)
            .is_some_and(|given| same(given.as_bytes(), self.authorization.as_bytes()))
    }
}

/// Compares every byte, so the time taken doesn't show how much of a guess was right.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |diff, (a, b)| diff | (a ^ b)) == 0
}

fn refuse(status: StatusCode) -> Response<BoxBody<Bytes, Infallible>> {
    let mut response = Response::new(Empty::new().boxed());
    *response.status_mut() = status;
    response
}

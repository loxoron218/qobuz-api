//! Shared test infrastructure: mock HTTP server and service helpers.

use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    thread::{sleep, spawn},
    time::Duration,
};

use crate::{
    api::{http_client::ReqwestClient, service_state::QobuzApiService},
    errors::QobuzApiError::{self, InitializationError},
};

/// Asserts that a search result block contains an empty item list.
///
/// Asserts items are present and empty; returns from the calling test on failure.
#[macro_export]
macro_rules! assert_empty_search {
    ($block:expr) => {{
        let result = match $block {
            Ok(value) => value,
            Err(error) => {
                assert!(false, "expected ok search result, got error: {error}");
                return;
            }
        };
        let items = match result.items {
            Some(items) => items,
            None => {
                assert!(false, "expected items in search result");
                return;
            }
        };
        assert!(items.is_empty(), "expected empty items");
    }};
}

/// Runs a search function against a mock server and asserts empty results.
///
/// Spins up a mock server with the given body and checks the search output.
/// Asserts on failure and returns from the calling test.
#[macro_export]
macro_rules! assert_empty_search_test {
    ($search_fn:path, $query:expr, $body:expr) => {{
        let server = match $crate::api::dev_server::MockServer::start(200, $body) {
            Ok(server) => server,
            Err(error) => {
                assert!(false, "mock server should start: {error}");
                return;
            }
        };
        let service = match $crate::api::dev_server::make_service(&server.base_url()) {
            Ok(service) => service,
            Err(error) => {
                assert!(false, "service should build: {error}");
                return;
            }
        };
        let rt = match Runtime::new() {
            Ok(rt) => rt,
            Err(error) => {
                assert!(false, "runtime should build: {error}");
                return;
            }
        };
        $crate::assert_empty_search!(rt.block_on($search_fn(&service, $query, None, None)));
    }};
}

/// Sets up a mock server, service, and Tokio runtime for tests.
///
/// Binds the identifiers to a mock server, authenticated service, and runtime.
/// Asserts on failure and returns from the calling test.
#[macro_export]
macro_rules! setup_test {
    ($status:expr, $body:expr, $server:ident, $service:ident, $rt:ident) => {
        let $server = match $crate::api::dev_server::MockServer::start($status, $body) {
            Ok(server) => server,
            Err(error) => {
                assert!(false, "mock server should start: {error}");
                return;
            }
        };
        let $service = match $crate::api::dev_server::make_service(&$server.base_url()) {
            Ok(service) => service,
            Err(error) => {
                assert!(false, "service should build: {error}");
                return;
            }
        };
        let $rt = match Runtime::new() {
            Ok(rt) => rt,
            Err(error) => {
                assert!(false, "runtime should build: {error}");
                return;
            }
        };
    };
}

/// Mock HTTP server for tests.
#[derive(Clone, Copy, Debug)]
pub struct MockServer {
    addr: SocketAddr,
}

impl MockServer {
    /// Starts a mock server returning the given status and body.
    ///
    /// # Arguments
    ///
    /// * `status` - HTTP status code to return.
    /// * `body` - Response body to return.
    ///
    /// # Returns
    ///
    /// A running mock server.
    ///
    /// # Errors
    ///
    /// Returns an error if the listener cannot bind or the thread fails to start.
    pub fn start(status: u16, body: &str) -> Result<Self, QobuzApiError> {
        Self::start_with_max_requests(status, body, 4)
    }

    /// Starts a mock server handling up to `max_requests` requests.
    ///
    /// # Arguments
    ///
    /// * `status` - HTTP status code to return.
    /// * `body` - Response body to return.
    /// * `max_requests` - Maximum requests to serve.
    ///
    /// # Returns
    ///
    /// A running mock server.
    ///
    /// # Errors
    ///
    /// Returns an error if the listener cannot bind or the thread fails to start.
    pub fn start_with_max_requests(
        status: u16,
        body: &str,
        max_requests: usize,
    ) -> Result<Self, QobuzApiError> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let response = format_json_response(status, body);
        spawn_server(listener, response, max_requests);
        sleep(Duration::from_millis(50));
        Ok(Self { addr })
    }

    /// Returns the base URL of the mock server.
    ///
    /// # Returns
    ///
    /// Base URL string pointing at the mock server.
    #[must_use]
    pub fn base_url(&self) -> String {
        socket_base_url(&self.addr)
    }
}

/// Sequential mock HTTP server for tests.
#[derive(Clone, Copy, Debug)]
pub struct SequentialMockServer {
    addr: SocketAddr,
}

impl SequentialMockServer {
    /// Starts a sequential mock server returning the given responses in order.
    ///
    /// # Arguments
    ///
    /// * `responses` - Status and body pairs to return in order.
    ///
    /// # Returns
    ///
    /// A running mock server.
    ///
    /// # Errors
    ///
    /// Returns an error if the listener cannot bind or the thread fails to start.
    pub fn start(responses: Vec<(u16, String)>) -> Result<Self, QobuzApiError> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let addr = listener.local_addr()?;
        let encoded: Vec<Vec<u8>> = responses
            .into_iter()
            .map(|(status, body)| format_json_response(status, &body))
            .collect();
        let handle = spawn(move || serve_sequential(&listener, &encoded));
        if handle.is_finished() {
            return Err(InitializationError {
                message: "sequential mock server thread should be running".into(),
                empty_app_id: false,
                empty_app_secret: false,
            });
        }
        sleep(Duration::from_millis(50));
        Ok(Self { addr })
    }

    /// Returns the base URL of the sequential mock server.
    ///
    /// # Returns
    ///
    /// Base URL string pointing at the mock server.
    #[must_use]
    pub fn base_url(&self) -> String {
        socket_base_url(&self.addr)
    }
}

/// Formats a minimal HTTP JSON response for mock servers.
///
/// # Arguments
///
/// * `status` - HTTP status code to return.
/// * `body` - Response body to return.
///
/// # Returns
///
/// Raw HTTP response bytes.
fn format_json_response(status: u16, body: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: \
         close\r\n\r\n{body}",
        body.len()
    )
    .into_bytes()
}

/// Builds a base URL for a bound mock server address.
///
/// # Arguments
///
/// * `addr` - Socket address of the mock server.
///
/// # Returns
///
/// Base URL string pointing at the mock server.
fn socket_base_url(addr: &SocketAddr) -> String {
    format!("http://127.0.0.1:{}", addr.port())
}

/// Creates an authenticated test service pointing at the mock server.
///
/// # Arguments
///
/// * `base_url` - Base URL of the mock server.
///
/// # Returns
///
/// An authenticated test service.
///
/// # Errors
///
/// Returns an error if the HTTP client cannot be created.
pub fn make_service(base_url: &str) -> Result<QobuzApiService, QobuzApiError> {
    let client = ReqwestClient::new("test-app-id")?;
    let mut svc = QobuzApiService::new_test(client.into_boxed(), base_url);
    svc.set_auth_token("test-token".to_string());
    Ok(svc)
}

/// Creates an unauthenticated test service pointing at the mock server.
///
/// # Arguments
///
/// * `base_url` - Base URL of the mock server.
///
/// # Returns
///
/// A test service without an auth token.
///
/// # Errors
///
/// Returns an error if the HTTP client cannot be created.
pub fn make_service_without_auth(base_url: &str) -> Result<QobuzApiService, QobuzApiError> {
    let client = ReqwestClient::new("test-app-id")?;
    Ok(QobuzApiService::new_test(client.into_boxed(), base_url))
}

/// Serves a single mock HTTP response on a stream.
///
/// # Arguments
///
/// * `stream` - TCP stream to serve the response on.
/// * `response` - Raw HTTP response bytes to write.
fn serve_response(mut stream: TcpStream, response: &[u8]) {
    let mut buf = [0u8; 8192];
    drop(stream.read(&mut buf));
    drop(stream.write_all(response));
    drop(stream.flush());
}

/// Serves a mock response for up to `max_requests` connections.
///
/// # Arguments
///
/// * `listener` - TCP listener to accept connections on.
/// * `bytes` - Raw HTTP response bytes to serve.
/// * `max_requests` - Maximum requests to serve.
fn serve_loop(listener: &TcpListener, bytes: &[u8], max_requests: usize) {
    for _ in 0..max_requests {
        if let Ok(s) = listener.accept().map(|(s, _)| s) {
            serve_response(s, bytes);
        }
    }
}

/// Spawns a background thread serving the mock response.
///
/// # Arguments
///
/// * `listener` - TCP listener to accept connections on.
/// * `bytes` - Raw HTTP response bytes to serve.
/// * `max_requests` - Maximum requests to serve.
fn spawn_server(listener: TcpListener, bytes: Vec<u8>, max_requests: usize) {
    let handle = spawn(move || serve_loop(&listener, &bytes, max_requests));
    assert!(
        !handle.is_finished(),
        "mock server thread should be running"
    );
}

/// Serves queued mock responses in order, one per connection.
///
/// # Arguments
///
/// * `listener` - TCP listener to accept connections on.
/// * `responses` - Raw HTTP response bytes to serve in order.
fn serve_sequential(listener: &TcpListener, responses: &[Vec<u8>]) {
    for response in responses {
        if let Ok(s) = listener.accept().map(|(s, _)| s) {
            serve_response(s, response);
        }
    }
}

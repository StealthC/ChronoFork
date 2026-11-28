#![allow(clippy::expect_used)]

//! Single ChronoFork wire contract: one request/response/error shape, no version selector.
//!
//! These tests drive the real HTTP surface and prove that the previous v1/v2 negotiation is
//! gone: an absent selector is the only case, a stray `X-ChronoFork-API` header is ordinary
//! ignored metadata, the current run shape is served, and an invalid request never mutates.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use chronofork_service::json::{JsonValue, parse, to_canonical_bytes};
use chronofork_service::{AppService, ServiceConfig, ServiceLimits, TokenTable, parse_token_file};
use chronofork_test_backend::SyntheticBackendFactory;
use chronofork_transport::{ServerConfig, serve};

const OPERATOR_TOKEN: &str = "operator-token-0001";

const TOKENS: &str = r#"{"schema":"chronofork.tokens.v1","principals":[
 {"name":"operator","token":"operator-token-0001","scopes":["read","write"]}]}"#;

fn tokens() -> TokenTable {
    parse_token_file(TOKENS.as_bytes()).expect("token table")
}

fn limits() -> ServiceLimits {
    ServiceLimits::default()
}

fn empty() -> JsonValue {
    JsonValue::Object(Default::default())
}

fn start() -> chronofork_transport::ServerHandle {
    let service = AppService::new(ServiceConfig {
        factory: Arc::new(SyntheticBackendFactory::default()),
        storage_root: None,
        artifacts_root: None,
        limits: limits(),
    })
    .expect("service");
    serve(
        ServerConfig {
            tokens: tokens(),
            ..ServerConfig::default()
        },
        Arc::new(service),
    )
    .expect("server")
}

/// Sends one canonical request with optional extra headers.
fn post(addr: SocketAddr, op: &str, input: &JsonValue, extra_headers: &str) -> (u32, Vec<u8>) {
    let document = JsonValue::object([("op", JsonValue::string(op)), ("input", input.clone())]);
    let body = to_canonical_bytes(&document, &limits()).expect("request bytes");
    let mut request = format!(
        "POST /v1/ops HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {OPERATOR_TOKEN}\r\n\
         Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    request.push_str(extra_headers);
    request.push_str("\r\n");
    let mut stream = TcpStream::connect(addr).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .expect("timeout");
    stream.write_all(request.as_bytes()).expect("write head");
    stream.write_all(&body).expect("write body");
    let mut response = Vec::new();
    stream.read_to_end(&mut response).expect("read response");
    let split = response
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("header terminator");
    let head = String::from_utf8_lossy(&response[..split]).into_owned();
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse::<u32>().ok())
        .expect("status");
    (status, response[split + 4..].to_vec())
}

fn envelope(bytes: &[u8]) -> JsonValue {
    parse(bytes, &limits()).expect("canonical envelope")
}

fn result_field<'a>(value: &'a JsonValue, name: &str) -> Option<&'a JsonValue> {
    value.get("result").and_then(|result| result.get(name))
}

#[test]
fn the_single_contract_serves_the_current_run_and_capabilities_shape() {
    let server = start();
    let addr = server.local_addr();

    let (status, created) = post(
        addr,
        "session.create",
        &JsonValue::object([("operation_id", JsonValue::int(9))]),
        "",
    );
    assert_eq!(status, 200);
    assert!(result_field(&envelope(&created), "process_epoch").is_some());

    let input = JsonValue::object([("session", JsonValue::int(1)), ("steps", JsonValue::int(2))]);
    let (status, run) = post(addr, "session.run", &input, "");
    assert_eq!(status, 200);
    let run = envelope(&run);
    assert_eq!(
        result_field(&run, "steps").and_then(JsonValue::as_u64),
        Some(2)
    );
    assert_eq!(
        result_field(&run, "performed").and_then(JsonValue::as_u64),
        Some(2)
    );
    assert!(
        result_field(&run, "cycles")
            .and_then(JsonValue::as_u64)
            .is_some_and(|cycles| cycles > 0)
    );
    assert_eq!(
        result_field(&run, "stop_reason").and_then(JsonValue::as_str),
        Some("completed")
    );
    assert!(result_field(&run, "revision").is_some());
    assert!(result_field(&run, "max_wall_ms").is_some());

    let (status, capabilities) = post(addr, "capabilities", &empty(), "");
    assert_eq!(status, 200);
    let capabilities = envelope(&capabilities);
    assert!(
        result_field(&capabilities, "api_version").is_none(),
        "capabilities no longer advertise an internal wire version"
    );
    let names: Vec<&str> = result_field(&capabilities, "ops")
        .and_then(JsonValue::as_array)
        .expect("ops")
        .iter()
        .filter_map(|entry| entry.get("name").and_then(JsonValue::as_str))
        .collect();
    for expected in ["session.cancel", "session.progress", "session.operation"] {
        assert!(
            names.contains(&expected),
            "{expected} is part of the contract"
        );
    }
    server.shutdown().expect("shutdown");
}

#[test]
fn a_stray_api_version_header_is_ignored() {
    let server = start();
    let addr = server.local_addr();
    // The selector no longer exists: an unknown value is ordinary ignored metadata, not a
    // pre-dispatch refusal, and the request is served with the single current shape.
    let (status, created) = post(
        addr,
        "session.create",
        &JsonValue::object([("operation_id", JsonValue::int(3))]),
        "X-ChronoFork-API: 99\r\n",
    );
    assert_eq!(status, 200);
    let created = envelope(&created);
    assert_eq!(
        result_field(&created, "session").and_then(JsonValue::as_u64),
        Some(1),
        "the request was dispatched normally"
    );
    let (status, listing) = post(addr, "session.list", &empty(), "");
    assert_eq!(status, 200);
    assert_eq!(
        result_field(&envelope(&listing), "sessions")
            .and_then(JsonValue::as_array)
            .map(<[JsonValue]>::len),
        Some(1)
    );
    server.shutdown().expect("shutdown");
}

#[test]
fn an_unknown_operation_is_refused_before_any_mutation() {
    let server = start();
    let addr = server.local_addr();
    let (status, body) = post(addr, "session.reap_everything", &empty(), "");
    assert_eq!(status, 400);
    let document = envelope(&body);
    assert_eq!(
        document
            .get("error")
            .and_then(|error| error.get("code"))
            .and_then(JsonValue::as_str),
        Some("unknown_op")
    );
    assert!(
        document.get("wire_version").is_none(),
        "the error envelope carries no version selector"
    );
    assert_eq!(
        document.get("schema").and_then(JsonValue::as_str),
        Some("chronofork.error.v1")
    );
    let (_, listing) = post(addr, "session.list", &empty(), "");
    assert_eq!(
        result_field(&envelope(&listing), "sessions")
            .and_then(JsonValue::as_array)
            .map(<[JsonValue]>::len),
        Some(0),
        "the refused request created nothing"
    );
    server.shutdown().expect("shutdown");
}

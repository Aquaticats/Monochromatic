//! Unit tests for the tungstenite-backed AT Driver connection.

use std::io::Read;
use std::io::Write;
use std::net::TcpListener;
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::TryRecvError;
use std::thread::JoinHandle;
use std::time::Duration;
use std::time::Instant;

use smithay::reexports::calloop::channel::Channel;
use smithay::reexports::calloop::channel::channel;
use tungstenite::protocol::frame::coding::CloseCode;

use super::*;
use crate::at_driver::loopback_listener_and_connections::AtDriverEvent;
use crate::at_driver::loopback_listener_and_connections::Outbound;
use crate::at_driver::websocket_close::MAXIMUM_CLOSE_REASON_BYTES;
use crate::at_driver::websocket_close::close_frame;
use crate::at_driver::websocket_handshake::MAXIMUM_MESSAGE_BYTES;
use crate::at_driver::websocket_handshake::websocket_config;
use crate::control::EVENT_LOOP_WAIT_BOUND;

const TEST_SECRET: &str = "secret";

struct TestConnection {
    stream: TcpStream,
    channel: Channel<AtDriverEvent>,
    join: JoinHandle<()>,
}

fn spawn_connection(secret: &str) -> (u16, Channel<AtDriverEvent>, JoinHandle<()>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind test listener");
    let port = listener.local_addr().expect("read listener address").port();
    let (sender, channel) = channel::<AtDriverEvent>();
    let secret_text = secret.to_string();
    let join = std::thread::spawn(move || {
        let (stream, _address) = listener.accept().expect("accept test connection");
        serve_connection(
            Arc::new(stream),
            secret_text,
            7,
            sender,
            Arc::new(AtomicBool::new(false)),
        );
    });
    return (port, channel, join);
}

fn build_upgrade_request(
    port: u16,
    request_target: &str,
    origin: Option<&str>,
) -> String {
    let mut request = format!(
        "GET {request_target} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n"
    );
    if let Some(origin_value) = origin {
        request.push_str(&format!("Origin: {origin_value}\r\n"));
    }
    request.push_str("\r\n");
    return request;
}

fn send_request_and_read_head(
    port: u16,
    request: &str,
) -> (TcpStream, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect test client");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("set test read timeout");
    stream
        .write_all(request.as_bytes())
        .expect("write handshake request");
    stream.flush().expect("flush handshake request");
    let mut response = Vec::new();
    let mut byte = [0_u8; 1];
    loop {
        match stream.read(&mut byte) {
            Ok(0) => break,
            Ok(_count) => {
                response.push(byte[0]);
                if response
                    .windows(4)
                    .any(|window| return window == b"\r\n\r\n")
                {
                    break;
                }
                if response.len() > 16_384 {
                    break;
                }
            }
            Err(_error) => break,
        }
    }
    return (stream, String::from_utf8_lossy(&response).into_owned());
}

fn probe_handshake(
    secret: &str,
    request_target: &str,
    origin: Option<&str>,
) -> (String, JoinHandle<()>) {
    let (port, _channel, join) = spawn_connection(secret);
    let request = build_upgrade_request(port, request_target, origin);
    let (_stream, head) = send_request_and_read_head(port, &request);
    return (head, join);
}

fn open_connection() -> TestConnection {
    let (port, channel, join) = spawn_connection(TEST_SECRET);
    let request = build_upgrade_request(port, "/secret/session", None);
    let (stream, head) = send_request_and_read_head(port, &request);
    assert!(
        head.starts_with("HTTP/1.1 101 "),
        "the accepted handshake must upgrade: {head}"
    );
    assert!(
        head.to_ascii_lowercase()
            .contains("sec-websocket-accept: s3pplmbitxaq9kygzzhzrbk+xoo="),
        "the accept value must match RFC 6455: {head}"
    );
    return TestConnection {
        stream,
        channel,
        join,
    };
}

fn next_event(
    channel: &Channel<AtDriverEvent>,
    timeout: Duration,
) -> AtDriverEvent {
    let deadline = Instant::now() + timeout;
    loop {
        match channel.try_recv() {
            Ok(event) => return event,
            Err(TryRecvError::Empty) => {
                assert!(
                    Instant::now() < deadline,
                    "timed out waiting for an AT Driver event"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(TryRecvError::Disconnected) => panic!("the AT Driver event channel closed"),
        }
    }
}

fn connected_outbound(channel: &Channel<AtDriverEvent>) -> std::sync::mpsc::SyncSender<Outbound> {
    match next_event(channel, Duration::from_secs(5)) {
        AtDriverEvent::Connected {
            outbound,
            ..
        } => return outbound,
        other => panic!("expected Connected, got {other:?}"),
    }
}

fn encode_masked_frame(
    first_byte: u8,
    payload: &[u8],
) -> Vec<u8> {
    let mask = [0x11_u8, 0x22, 0x33, 0x44];
    let mut frame = Vec::with_capacity(payload.len() + 14);
    frame.push(first_byte);
    if payload.len() <= 125 {
        frame.push(0x80 | payload.len() as u8);
    } else if payload.len() <= 65_535 {
        frame.push(0x80 | 126);
        frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    } else {
        frame.push(0x80 | 127);
        frame.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    }
    frame.extend_from_slice(&mask);
    for (index, byte) in payload.iter().enumerate() {
        frame.push(byte ^ mask[index % 4]);
    }
    return frame;
}

fn send_masked_frame(
    stream: &mut TcpStream,
    first_byte: u8,
    payload: &[u8],
) {
    let frame = encode_masked_frame(first_byte, payload);
    stream.write_all(&frame).expect("write masked frame");
    stream.flush().expect("flush masked frame");
}

fn send_raw_frame(
    stream: &mut TcpStream,
    first_byte: u8,
    payload: &[u8],
) {
    let mut frame = Vec::with_capacity(payload.len() + 10);
    frame.push(first_byte);
    if payload.len() <= 125 {
        frame.push(payload.len() as u8);
    } else if payload.len() <= 65_535 {
        frame.push(126);
        frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    } else {
        frame.push(127);
        frame.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    }
    frame.extend_from_slice(payload);
    stream.write_all(&frame).expect("write raw frame");
    stream.flush().expect("flush raw frame");
}

fn send_declared_length_header(
    stream: &mut TcpStream,
    declared_length: u64,
) {
    let mut frame = Vec::with_capacity(14);
    frame.push(0x81);
    frame.push(0x80 | 127);
    frame.extend_from_slice(&declared_length.to_be_bytes());
    frame.extend_from_slice(&[0x11_u8, 0x22, 0x33, 0x44]);
    stream
        .write_all(&frame)
        .expect("write declared frame header");
    stream.flush().expect("flush declared frame header");
}

fn read_server_frame(stream: &mut TcpStream) -> (u8, Vec<u8>) {
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("set server frame read timeout");
    let mut header = [0_u8; 2];
    stream
        .read_exact(&mut header)
        .expect("read server frame header");
    let opcode = header[0] & 0x0f;
    let mut length = u64::from(header[1] & 0x7f);
    if length == 126 {
        let mut extended = [0_u8; 2];
        stream
            .read_exact(&mut extended)
            .expect("read 16-bit server frame length");
        length = u64::from(u16::from_be_bytes(extended));
    } else if length == 127 {
        let mut extended = [0_u8; 8];
        stream
            .read_exact(&mut extended)
            .expect("read 64-bit server frame length");
        length = u64::from_be_bytes(extended);
    }
    let mut payload = vec![0_u8; usize::try_from(length).expect("frame length fits memory")];
    if !payload.is_empty() {
        stream
            .read_exact(&mut payload)
            .expect("read server frame payload");
    }
    return (opcode, payload);
}

fn read_close_frame(stream: &mut TcpStream) -> (u16, String) {
    let (opcode, payload) = read_server_frame(stream);
    assert_eq!(opcode, 0x8, "expected a close frame, got opcode {opcode}");
    let code = if payload.len() >= 2 {
        u16::from_be_bytes([payload[0], payload[1]])
    } else {
        1005
    };
    let reason = if payload.len() > 2 {
        String::from_utf8_lossy(&payload[2..]).into_owned()
    } else {
        String::new()
    };
    return (code, reason);
}

fn close_frame_payload(
    code: u16,
    reason: &str,
) -> Vec<u8> {
    let mut payload = Vec::with_capacity(2 + reason.len());
    payload.extend_from_slice(&code.to_be_bytes());
    payload.extend_from_slice(reason.as_bytes());
    return payload;
}

#[test]
fn handshake_refuses_wrong_path_with_404_and_origin_with_403() {
    let (wrong_path_head, wrong_path_join) = probe_handshake(TEST_SECRET, "/wrong/session", None);
    assert!(
        wrong_path_head.starts_with("HTTP/1.1 404 "),
        "a wrong path must be refused with 404: {wrong_path_head}"
    );
    wrong_path_join.join().expect("wrong path handler exits");

    let (missing_secret_head, missing_secret_join) = probe_handshake(TEST_SECRET, "/session", None);
    assert!(
        missing_secret_head.starts_with("HTTP/1.1 404 "),
        "a path without the secret must be refused with 404: {missing_secret_head}"
    );
    missing_secret_join
        .join()
        .expect("missing secret handler exits");

    let (origin_head, origin_join) =
        probe_handshake(TEST_SECRET, "/secret/session", Some("http://example.test"));
    assert!(
        origin_head.starts_with("HTTP/1.1 403 "),
        "an Origin header must be refused with 403: {origin_head}"
    );
    origin_join.join().expect("origin handler exits");
}

#[test]
fn handshake_refuses_invalid_upgrade_requests_before_upgrade() {
    let (port, _channel, join) = spawn_connection(TEST_SECRET);
    let invalid_key_request = format!(
        "GET /secret/session HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: not-a-key\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    let (_stream, invalid_key_head) = send_request_and_read_head(port, &invalid_key_request);
    assert!(
        !invalid_key_head.contains("101"),
        "an invalid Sec-WebSocket-Key must not upgrade: {invalid_key_head}"
    );
    join.join().expect("invalid key handler exits");

    let (missing_key_port, _missing_key_channel, missing_key_join) = spawn_connection(TEST_SECRET);
    let missing_key_request = format!(
        "GET /secret/session HTTP/1.1\r\nHost: 127.0.0.1:{missing_key_port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    let (_missing_stream, missing_key_head) =
        send_request_and_read_head(missing_key_port, &missing_key_request);
    assert!(
        !missing_key_head.contains("101"),
        "a missing Sec-WebSocket-Key must not upgrade: {missing_key_head}"
    );
    missing_key_join.join().expect("missing key handler exits");
}

#[test]
fn connection_accepts_handshake_without_query_or_origin() {
    let connection = open_connection();
    let _outbound = connected_outbound(&connection.channel);
    let mut stream = connection.stream;
    send_masked_frame(&mut stream, 0x88, &close_frame_payload(1000, ""));
    let (code, _reason) = read_close_frame(&mut stream);
    assert_eq!(code, 1000);
    connection.join.join().expect("connection handler exits");
}

#[test]
fn connection_delivers_text_and_binary_and_answers_ping() {
    let connection = open_connection();
    let _outbound = connected_outbound(&connection.channel);
    let mut stream = connection.stream;

    send_masked_frame(&mut stream, 0x81, b"hello");
    match next_event(&connection.channel, Duration::from_secs(5)) {
        AtDriverEvent::Text {
            connection: id,
            text,
        } => {
            assert_eq!(id, 7);
            assert_eq!(text, "hello");
        }
        other => panic!("expected Text event, got {other:?}"),
    }

    send_masked_frame(&mut stream, 0x82, &[1, 2, 3]);
    match next_event(&connection.channel, Duration::from_secs(5)) {
        AtDriverEvent::Binary {
            connection: id,
        } => assert_eq!(id, 7),
        other => panic!("expected Binary event, got {other:?}"),
    }

    send_masked_frame(&mut stream, 0x89, b"ping-data");
    let (opcode, payload) = read_server_frame(&mut stream);
    assert_eq!(opcode, 0xa, "a ping must be answered with pong");
    assert_eq!(payload, b"ping-data");

    send_masked_frame(&mut stream, 0x88, &close_frame_payload(1000, "done"));
    let (code, reason) = read_close_frame(&mut stream);
    assert_eq!(code, 1000);
    assert_eq!(reason, "done");
    match next_event(&connection.channel, Duration::from_secs(5)) {
        AtDriverEvent::Closed {
            connection: id,
        } => assert_eq!(id, 7),
        other => panic!("expected Closed event, got {other:?}"),
    }
    connection.join.join().expect("connection handler exits");
}

#[test]
fn connection_rejects_unmasked_and_reserved_bit_frames_with_1002() {
    let unmasked_connection = open_connection();
    let _unmasked_outbound = connected_outbound(&unmasked_connection.channel);
    let mut unmasked_stream = unmasked_connection.stream;
    send_raw_frame(&mut unmasked_stream, 0x81, b"hello");
    let (unmasked_code, _unmasked_reason) = read_close_frame(&mut unmasked_stream);
    assert_eq!(unmasked_code, 1002);
    drop(unmasked_stream);
    assert!(matches!(
        next_event(&unmasked_connection.channel, Duration::from_secs(5)),
        AtDriverEvent::Closed { .. }
    ));
    unmasked_connection
        .join
        .join()
        .expect("unmasked handler exits");

    let reserved_connection = open_connection();
    let _reserved_outbound = connected_outbound(&reserved_connection.channel);
    let mut reserved_stream = reserved_connection.stream;
    send_masked_frame(&mut reserved_stream, 0xc1, b"hello");
    let (reserved_code, _reserved_reason) = read_close_frame(&mut reserved_stream);
    assert_eq!(reserved_code, 1002);
    drop(reserved_stream);
    assert!(matches!(
        next_event(&reserved_connection.channel, Duration::from_secs(5)),
        AtDriverEvent::Closed { .. }
    ));
    reserved_connection
        .join
        .join()
        .expect("reserved handler exits");
}

#[test]
fn connection_rejects_oversized_frame_from_header_with_1009() {
    let connection = open_connection();
    let _outbound = connected_outbound(&connection.channel);
    let mut stream = connection.stream;
    send_declared_length_header(&mut stream, MAXIMUM_MESSAGE_BYTES as u64 + 1);
    let (code, reason) = read_close_frame(&mut stream);
    assert_eq!(code, 1009);
    assert_eq!(reason, "message too large");
    assert!(
        matches!(
            connection.channel.try_recv(),
            Err(TryRecvError::Empty | TryRecvError::Disconnected)
        ),
        "an oversized frame must not deliver a message"
    );
    drop(stream);
    connection
        .join
        .join()
        .expect("oversized frame handler exits");
}

#[test]
fn connection_rejects_oversized_fragmented_message_with_1009() {
    let connection = open_connection();
    let _outbound = connected_outbound(&connection.channel);
    let mut stream = connection.stream;
    let half = MAXIMUM_MESSAGE_BYTES / 2 + 1;
    let first_fragment = vec![b'a'; half];
    let second_fragment = vec![b'a'; half];
    send_masked_frame(&mut stream, 0x01, &first_fragment);
    send_masked_frame(&mut stream, 0x80, &second_fragment);
    let (code, reason) = read_close_frame(&mut stream);
    assert_eq!(code, 1009);
    assert_eq!(reason, "message too large");
    assert!(
        matches!(
            connection.channel.try_recv(),
            Err(TryRecvError::Empty | TryRecvError::Disconnected)
        ),
        "an oversized fragmented message must not deliver a message"
    );
    drop(stream);
    connection
        .join
        .join()
        .expect("fragment bound handler exits");
}

#[test]
fn connection_rejects_invalid_utf8_with_1007_and_bad_close_payload_with_1002() {
    let utf8_connection = open_connection();
    let _utf8_outbound = connected_outbound(&utf8_connection.channel);
    let mut utf8_stream = utf8_connection.stream;
    send_masked_frame(&mut utf8_stream, 0x81, &[0xff, 0xfe]);
    let (utf8_code, _utf8_reason) = read_close_frame(&mut utf8_stream);
    assert_eq!(utf8_code, 1007);
    drop(utf8_stream);
    utf8_connection.join.join().expect("utf8 handler exits");

    let close_connection = open_connection();
    let _close_outbound = connected_outbound(&close_connection.channel);
    let mut close_stream = close_connection.stream;
    send_masked_frame(&mut close_stream, 0x88, &[0x03]);
    let (close_code, _close_reason) = read_close_frame(&mut close_stream);
    assert_eq!(close_code, 1002);
    drop(close_stream);
    close_connection
        .join
        .join()
        .expect("bad close handler exits");
}

#[test]
fn connection_refuses_disallowed_peer_close_code_with_1002() {
    let connection = open_connection();
    let _outbound = connected_outbound(&connection.channel);
    let mut stream = connection.stream;
    send_masked_frame(&mut stream, 0x88, &close_frame_payload(1005, "status"));
    let (code, _reason) = read_close_frame(&mut stream);
    assert_eq!(code, 1002);
    drop(stream);
    connection
        .join
        .join()
        .expect("disallowed close handler exits");
}

#[test]
fn connection_closes_with_1011_when_main_queues_a_broken_helper_close() {
    let connection = open_connection();
    let outbound = connected_outbound(&connection.channel);
    let mut stream = connection.stream;
    outbound
        .try_send(Outbound::Close {
            code: 1011,
            reason: "speech helper exited".to_string(),
        })
        .expect("queue broken helper close");
    let (code, reason) = read_close_frame(&mut stream);
    assert_eq!(code, 1011);
    assert_eq!(reason, "speech helper exited");
    send_masked_frame(&mut stream, 0x88, &close_frame_payload(1011, ""));
    match next_event(&connection.channel, Duration::from_secs(5)) {
        AtDriverEvent::Closed {
            connection: id,
        } => assert_eq!(id, 7),
        other => panic!("expected Closed event, got {other:?}"),
    }
    connection.join.join().expect("broken helper handler exits");
}

#[test]
fn websocket_config_uses_equal_frame_and_message_bounds() {
    let config = websocket_config();
    assert_eq!(config.max_frame_size, Some(MAXIMUM_MESSAGE_BYTES));
    assert_eq!(config.max_message_size, Some(MAXIMUM_MESSAGE_BYTES));
    assert!(config.max_write_buffer_size > config.write_buffer_size);
    assert!(!config.accept_unmasked_frames);
}

#[test]
fn close_frame_truncates_reason_within_the_control_frame_limit() {
    let long_reason = "é".repeat(100);
    let frame = close_frame(1011, &long_reason);
    assert_eq!(frame.code, CloseCode::Error);
    assert!(frame.reason.as_bytes().len() <= MAXIMUM_CLOSE_REASON_BYTES);
    assert_eq!(frame.reason.as_bytes().len(), 122);
    let short = close_frame(1000, "normal");
    assert_eq!(short.code, CloseCode::Normal);
    assert_eq!(short.reason, "normal");
}

#[test]
fn handshake_is_refused_when_the_compositor_does_not_take_the_connection() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind test listener");
    let port = listener.local_addr().expect("read listener address").port();
    let (sender, _receiver) = channel::<AtDriverEvent>();
    let secret_text = TEST_SECRET.to_string();
    let join = std::thread::spawn(move || {
        let (stream, _address) = listener.accept().expect("accept test connection");
        serve_connection(
            Arc::new(stream),
            secret_text,
            7,
            sender,
            Arc::new(AtomicBool::new(false)),
        );
    });
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect test client");
    stream
        .set_read_timeout(Some(EVENT_LOOP_WAIT_BOUND + Duration::from_secs(5)))
        .expect("set test read timeout");
    let request = build_upgrade_request(port, "/secret/session", None);
    stream
        .write_all(request.as_bytes())
        .expect("write handshake request");
    stream.flush().expect("flush handshake request");
    let mut head = Vec::new();
    let mut byte = [0_u8; 1];
    loop {
        match stream.read(&mut byte) {
            Ok(0) => break,
            Ok(_count) => {
                head.push(byte[0]);
                if head.windows(4).any(|window| return window == b"\r\n\r\n") {
                    break;
                }
            }
            Err(_error) => break,
        }
    }
    drop(stream);
    join.join().expect("connection handler exits");
    let text = String::from_utf8_lossy(&head);
    assert!(
        text.starts_with("HTTP/1.1 503 "),
        "a handshake no compositor took must hear an HTTP refusal: {text}"
    );
}

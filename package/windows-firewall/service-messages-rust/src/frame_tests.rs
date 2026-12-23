//! Controls for the message framing,
//! version,
//! size limit and refusals.

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `std::io::Cursor` reads a byte list like a stream in tests.
/// Why:
///     The frame reader works over any byte stream and a cursor lets tests feed it bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `Readable.from(buffer)` in Node.
/// ```
use std::io::Cursor;

/// What:
///     `crate::types::{ Reply, Request }` are the request and reply values the tests round-trip.
/// Why:
///     The tests build one request and one reply of realistic shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, Request } from './types.ts';
/// ```
use crate::types::{
    Reply,
    Request,
};

/// A read-state request round-trips and keeps its version.
#[test]
fn client_request_round_trips() {
    let message: ClientMessage = ClientMessage {
        version: PROTOCOL_VERSION,
        request: Request::ReadState,
    };
    let body: Vec<u8> = encode_client_message(&message).expect("the request encodes");
    let decoded: ClientMessage =
        decode_client_message(body.as_slice()).expect("the request decodes");
    assert_eq!(decoded, message);
}

/// A reply with a stopped list round-trips.
#[test]
fn server_reply_round_trips() {
    let message: ServerMessage = ServerMessage {
        version: PROTOCOL_VERSION,
        reply: Reply::Undone,
    };
    let body: Vec<u8> = encode_server_message(&message).expect("the reply encodes");
    let decoded: ServerMessage = decode_server_message(body.as_slice()).expect("the reply decodes");
    assert_eq!(decoded, message);
}

/// A client message with another version is refused and names both versions.
#[test]
fn client_version_mismatch_is_refused() {
    let message: ClientMessage = ClientMessage {
        version: PROTOCOL_VERSION + 1,
        request: Request::ReadState,
    };
    let body: Vec<u8> = encode_client_message(&message).expect("the request encodes");
    let error: FrameError =
        decode_client_message(body.as_slice()).expect_err("another version is refused");
    assert_eq!(
        error,
        FrameError::VersionMismatch {
            found: PROTOCOL_VERSION + 1,
            supported: PROTOCOL_VERSION,
        }
    );
    assert!(error.to_string().contains("version"));
}

/// A server message with another version is refused too.
#[test]
fn server_version_mismatch_is_refused() {
    let message: ServerMessage = ServerMessage {
        version: 0,
        reply: Reply::NothingToUndo,
    };
    let body: Vec<u8> = encode_server_message(&message).expect("the reply encodes");
    let error: FrameError =
        decode_server_message(body.as_slice()).expect_err("another version is refused");
    assert_eq!(
        error,
        FrameError::VersionMismatch {
            found: 0,
            supported: PROTOCOL_VERSION,
        }
    );
}

/// Broken JSON is refused as invalid JSON.
#[test]
fn broken_json_is_refused() {
    let error: FrameError =
        decode_client_message(b"{not json").expect_err("broken JSON is refused");
    assert!(matches!(error, FrameError::InvalidJson(_)));
    assert!(error.to_string().contains("JSON"));
}

/// An empty body is refused.
#[test]
fn empty_body_is_refused() {
    let error: FrameError = decode_client_message(b"").expect_err("an empty body is refused");
    assert_eq!(error, FrameError::Empty);
    assert_eq!(error.to_string(), "the message is empty");
}

/// A body over the size limit is refused before parsing.
#[test]
fn oversized_body_is_refused() {
    let huge: Vec<u8> = vec![b' '; MAX_MESSAGE_BYTES + 1];
    let error: FrameError =
        decode_server_message(huge.as_slice()).expect_err("an oversized body is refused");
    assert_eq!(
        error,
        FrameError::TooLarge {
            found: MAX_MESSAGE_BYTES + 1,
            limit: MAX_MESSAGE_BYTES,
        }
    );
    assert!(error.to_string().contains("limit"));
}

/// Encoding a value over the size limit is refused.
#[test]
fn oversized_value_is_not_encoded() {
    let long_word: String = "a".repeat(MAX_MESSAGE_BYTES + 1);
    let message: ClientMessage = ClientMessage {
        version: PROTOCOL_VERSION,
        request: Request::ResolveWord {
            word: long_word,
            last_shown: Vec::new(),
        },
    };
    let error: FrameError =
        encode_client_message(&message).expect_err("an oversized value is refused");
    assert!(matches!(error, FrameError::TooLarge { .. }));
}

/// A body round-trips through the length-prefixed frame helpers.
#[test]
fn frame_round_trips() {
    let body: Vec<u8> = b"{\"version\":1}".to_vec();
    let mut buffer: Vec<u8> = Vec::new();
    write_frame(&mut buffer, body.as_slice()).expect("the frame writes");
    let mut reader: Cursor<Vec<u8>> = Cursor::new(buffer);
    let read_back: Vec<u8> = read_frame(&mut reader).expect("the frame reads");
    assert_eq!(read_back, body);
}

/// Writing an empty body is refused.
#[test]
fn writing_empty_frame_is_refused() {
    let mut buffer: Vec<u8> = Vec::new();
    let error: FrameError = write_frame(&mut buffer, b"").expect_err("an empty body is refused");
    assert_eq!(error, FrameError::Empty);
}

/// Writing an oversized body is refused without writing a prefix.
#[test]
fn writing_oversized_frame_is_refused() {
    let mut buffer: Vec<u8> = Vec::new();
    let body: Vec<u8> = vec![b'x'; MAX_MESSAGE_BYTES + 1];
    let error: FrameError =
        write_frame(&mut buffer, body.as_slice()).expect_err("an oversized body is refused");
    assert!(matches!(error, FrameError::TooLarge { .. }));
    assert!(buffer.is_empty());
}

/// A stream at its end reads as an empty message.
#[test]
fn end_of_stream_reads_empty() {
    let mut reader: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    let error: FrameError = read_frame(&mut reader).expect_err("no bytes is empty");
    assert_eq!(error, FrameError::Empty);
}

/// A zero length prefix is refused.
#[test]
fn zero_length_prefix_is_refused() {
    let mut reader: Cursor<Vec<u8>> = Cursor::new(vec![0u8, 0, 0, 0]);
    let error: FrameError = read_frame(&mut reader).expect_err("zero length is empty");
    assert_eq!(error, FrameError::Empty);
}

/// An oversized length prefix is refused before the body is read.
#[test]
fn oversized_prefix_is_refused() {
    let too_large: u32 = (MAX_MESSAGE_BYTES + 1) as u32;
    let mut reader: Cursor<Vec<u8>> = Cursor::new(too_large.to_be_bytes().to_vec());
    let error: FrameError = read_frame(&mut reader).expect_err("an oversized prefix is refused");
    assert_eq!(
        error,
        FrameError::TooLarge {
            found: MAX_MESSAGE_BYTES + 1,
            limit: MAX_MESSAGE_BYTES,
        }
    );
}

/// A body cut short is an I/O refusal.
#[test]
fn truncated_body_is_refused() {
    let mut bytes: Vec<u8> = 10u32.to_be_bytes().to_vec();
    bytes.extend_from_slice(b"short");
    let mut reader: Cursor<Vec<u8>> = Cursor::new(bytes);
    let error: FrameError = read_frame(&mut reader).expect_err("a cut body is refused");
    assert!(matches!(error, FrameError::Io(_)));
    assert!(error.to_string().contains("connection failed"));
}

/// An unsupported other-rule shape still round-trips through JSON.
#[test]
fn other_rule_round_trips() {
    let rule: crate::types::OtherRule = crate::types::OtherRule {
        name: "Java".to_string(),
        description: String::new(),
        grouping: "Windows".to_string(),
        application_name: r"C:\Java\bin\java.exe".to_string(),
        service_name: String::new(),
        protocol: 6,
        local_ports: String::new(),
        remote_ports: "25565".to_string(),
        local_addresses: "*".to_string(),
        remote_addresses: "*".to_string(),
        icmp_types_and_codes: String::new(),
        interface_types: "All".to_string(),
        interfaces: Vec::new(),
        direction: wfwc_rule_core::Direction::Incoming,
        action: wfwc_rule_core::Action::Allow,
        networks: wfwc_rule_core::Networks::ALL,
        enabled: true,
        edge_traversal: false,
        edge_traversal_options: 0,
        package_id: String::new(),
        user_owner: String::new(),
        user_authorized: String::new(),
        remote_users_authorized: String::new(),
        remote_machines_authorized: String::new(),
        secure_flags: 0,
    };
    let message: ClientMessage = ClientMessage {
        version: PROTOCOL_VERSION,
        request: Request::DeleteOtherRule {
            seen: Box::new(rule),
        },
    };
    let body: Vec<u8> = encode_client_message(&message).expect("the request encodes");
    let decoded: ClientMessage =
        decode_client_message(body.as_slice()).expect("the request decodes");
    assert_eq!(decoded, message);
}

/// The left-alone reply and its reason kinds round-trip over the read channel.
#[test]
fn takeover_kept_reply_round_trips() {
    let view: crate::types::TakeoverKeptView = crate::types::TakeoverKeptView {
        rules: vec![crate::types::KeptRuleView {
            name: "wfwc bbbb old.exe".to_string(),
            program: r"C:\Tools\old.exe".to_string(),
            reason: wfwc_rule_core::left_alone::LeftAloneReason::ServiceTied,
            rule: None,
        }],
        folders: vec![crate::types::KeptFolderView {
            id: "aaaaaaaaaaaa".to_string(),
            root: r"C:\Old\Folder".to_string(),
            reason: wfwc_rule_core::left_alone::LeftAloneReason::FolderExceptions,
        }],
    };
    let message: ServerMessage = ServerMessage {
        version: PROTOCOL_VERSION,
        reply: Reply::TakeoverKept {
            list: view.clone(),
        },
    };
    let body: Vec<u8> = encode_server_message(&message).expect("the reply encodes");
    let decoded: ServerMessage = decode_server_message(body.as_slice()).expect("the reply decodes");
    assert_eq!(decoded, message);
}

/// The waiting-program reply round-trips and carries only port,
/// program and service over the channel.
#[test]
fn waiting_program_reply_round_trips_with_only_allowed_fields() {
    let view: crate::types::WaitingProgramView = crate::types::WaitingProgramView {
        port: 135,
        program: Some(wfwc_rule_core::WindowsPath::new(
            r"C:\Windows\System32\svchost.exe",
        )),
        services: vec![
            "RPC Endpoint Mapper".to_string(),
            "Remote Procedure Call (RPC)".to_string(),
        ],
    };
    let message: ServerMessage = ServerMessage {
        version: PROTOCOL_VERSION,
        reply: Reply::WaitingProgram {
            listeners: vec![view],
        },
    };
    let body: Vec<u8> = encode_server_message(&message).expect("the reply encodes");
    let text: String = String::from_utf8(body.clone()).expect("JSON is text");
    for allowed in ["port", "program", "services"] {
        assert!(text.contains(allowed), "reply carries {allowed}: {text}");
    }
    for forbidden in ["pid", "process_id", "user", "address", "computer"] {
        assert!(
            !text.contains(forbidden),
            "reply leaves out {forbidden}: {text}"
        );
    }
    let decoded: ServerMessage = decode_server_message(body.as_slice()).expect("the reply decodes");
    assert_eq!(decoded, message);
}

/// An unnamed waiting program also round-trips as a program without a path.
#[test]
fn unnamed_waiting_program_round_trips() {
    let request: ClientMessage = ClientMessage {
        version: PROTOCOL_VERSION,
        request: Request::ReadWaitingProgram {
            port: 18080,
            protocol: wfwc_rule_core::PortProtocol::Tcp,
        },
    };
    let body: Vec<u8> = encode_client_message(&request).expect("the request encodes");
    let decoded: ClientMessage =
        decode_client_message(body.as_slice()).expect("the request decodes");
    assert_eq!(decoded, request);
    let reply: ServerMessage = ServerMessage {
        version: PROTOCOL_VERSION,
        reply: Reply::WaitingProgram {
            listeners: vec![crate::types::WaitingProgramView {
                port: 18080,
                program: None,
                services: Vec::new(),
            }],
        },
    };
    let reply_body: Vec<u8> = encode_server_message(&reply).expect("the reply encodes");
    let decoded_reply: ServerMessage =
        decode_server_message(reply_body.as_slice()).expect("the reply decodes");
    assert_eq!(decoded_reply, reply);
}

/// A malformed unknown request kind is invalid JSON rather than a panic.
#[test]
fn unknown_request_kind_is_refused() {
    let body: &[u8] = b"{\"version\":1,\"request\":{\"kind\":\"nonsense\"}}";
    let error: FrameError =
        decode_client_message(body).expect_err("an unknown request kind is refused");
    assert!(matches!(error, FrameError::InvalidJson(_)));
}

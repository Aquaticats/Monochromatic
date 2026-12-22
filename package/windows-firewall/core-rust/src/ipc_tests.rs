//! Tests for `ipc.rs`.

use super::*;

#[test]
fn a_request_round_trips_through_a_frame() {
    let mut buf = Vec::new();
    write_frame(&mut buf, &Request::Sync).expect("test step succeeds");

    let mut cursor = std::io::Cursor::new(buf);
    assert!(matches!(
        read_frame::<_, Request>(&mut cursor).expect("test step succeeds"),
        Request::Sync
    ));
}

#[test]
fn several_frames_can_share_one_stream() {
    // The length prefix is what makes this work on a byte-mode pipe, where the
    // OS provides no message boundaries of its own.
    let mut buf = Vec::new();
    write_frame(&mut buf, &Request::Ping).expect("test step succeeds");
    write_frame(&mut buf, &Request::Status).expect("test step succeeds");
    write_frame(&mut buf, &Request::Sync).expect("test step succeeds");

    let mut cursor = std::io::Cursor::new(buf);
    assert!(matches!(
        read_frame::<_, Request>(&mut cursor).expect("test step succeeds"),
        Request::Ping
    ));
    assert!(matches!(
        read_frame::<_, Request>(&mut cursor).expect("test step succeeds"),
        Request::Status
    ));
    assert!(matches!(
        read_frame::<_, Request>(&mut cursor).expect("test step succeeds"),
        Request::Sync
    ));
}

#[test]
fn responses_round_trip_with_their_payloads() {
    let mut buf = Vec::new();
    write_frame(
        &mut buf,
        &Response::Synced {
            added: 3,
            removed: 1,
            discovered: 42,
        },
    )
    .expect("test step succeeds");

    let mut cursor = std::io::Cursor::new(buf);
    match read_frame::<_, Response>(&mut cursor).expect("test step succeeds") {
        Response::Synced {
            added,
            removed,
            discovered,
        } => {
            assert_eq!((added, removed, discovered), (3, 1, 42));
        }
        other => panic!("got {other:?}"),
    }
}

#[test]
fn an_absurd_length_prefix_is_rejected_before_allocating() {
    // A malformed or hostile frame header must not be able to make us try to
    // allocate four gigabytes.
    let mut buf = u32::MAX.to_le_bytes().to_vec();
    buf.extend_from_slice(b"{}");

    let mut cursor = std::io::Cursor::new(buf);
    let err = read_frame::<_, Request>(&mut cursor).unwrap_err();
    assert!(err.to_string().contains("exceeds"), "got {err}");
}

#[test]
fn a_truncated_frame_is_an_error_not_a_hang() {
    // Claims 100 bytes, supplies 2.
    let mut buf = 100u32.to_le_bytes().to_vec();
    buf.extend_from_slice(b"{}");

    let mut cursor = std::io::Cursor::new(buf);
    assert!(read_frame::<_, Request>(&mut cursor).is_err());
}

#[test]
fn an_empty_stream_is_an_error_not_a_panic() {
    let mut cursor = std::io::Cursor::new(Vec::new());
    assert!(read_frame::<_, Request>(&mut cursor).is_err());
}

#[test]
fn the_pipe_name_is_in_the_local_namespace() {
    // `\\.\pipe\` is this machine only. A `\\<host>\pipe\` name would be
    // reachable over the network, which this service has no business being.
    assert!(PIPE_NAME.starts_with(r"\\.\pipe\"), "got {PIPE_NAME}");
}

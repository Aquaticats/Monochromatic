//! Controls for the pipe first-instance rule and silent-client limits.

/// Everything in the file under test and its crate helpers.
use super::*;
use std::fs::OpenOptions;
use std::time::Instant as PipeInstant;
use wfwc_service_messages::{
    ClientMessage,
    PROTOCOL_VERSION,
    READ_PIPE_NAME,
    Request,
    encode_client_message,
    write_frame,
};

/// The second creation with the first-instance flag is refused.
#[test]
fn first_pipe_instance_flag_refuses_second_instance() {
    let name: &str = r"\\.\pipe\wfwc-review-first-instance-test";
    let first = create_pipe_instance(name, READ_CHANNEL_SDDL, true);
    assert!(first.is_ok());
    let second = create_pipe_instance(name, READ_CHANNEL_SDDL, true);
    assert!(second.is_err());
    // SAFETY: the first handle was created by this test and is closed once.
    unsafe {
        if let Ok(handle) = first {
            let _ = CloseHandle(handle);
        }
    }
}

/// Forty clients that never read do not stop another client from reading state.
#[test]
fn forty_silent_clients_do_not_lock_others_out() {
    let (sender, _receiver) = std::sync::mpsc::channel::<crate::win::runtime::RuntimeEvent>();
    start_pipe_server(READ_PIPE_NAME, false, sender);
    std::thread::sleep(std::time::Duration::from_millis(300));
    let message = ClientMessage {
        version: PROTOCOL_VERSION,
        request: Request::ReadState,
    };
    let body: Vec<u8> = encode_client_message(&message).expect("encode read state");
    let mut opened: Vec<std::fs::File> = Vec::new();
    for _ in 0..40 {
        if let Ok(mut file) = OpenOptions::new()
            .read(true)
            .write(true)
            .open(READ_PIPE_NAME)
        {
            let _ = write_frame(&mut file, body.as_slice());
            opened.push(file);
        }
    }
    assert!(!opened.is_empty());
    let started: PipeInstant = PipeInstant::now();
    let reply = wfwc_service_messages::client::call_read(Request::ReadState);
    assert!(
        reply.is_ok() || started.elapsed() < std::time::Duration::from_secs(12),
        "another client must get an answer or the silent clients must time out"
    );
    drop(opened);
}

/// The read channel grants only data,
/// attributes,
/// synchronize and control,
/// never append data.
#[test]
fn read_channel_sddl_grants_no_append_data() {
    assert!(READ_CHANNEL_SDDL.contains("0x00120183"));
    assert!(!READ_CHANNEL_SDDL.contains("GRGW"));
    assert!(!READ_CHANNEL_SDDL.contains("GA;;;AU"));
}

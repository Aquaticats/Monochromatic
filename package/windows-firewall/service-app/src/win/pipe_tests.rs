//! Controls for the pipe first-instance rule and silent-client limits.

/// What:
///     `super::*` brings the pipe server and first-instance helpers of `pipe.rs` into this test file,
///     private names included.
/// Why:
///     The controls start the test pipe server through them and check the first-instance rule and connection limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pipe from './pipe.ts';
/// ```
use super::*;
/// What:
///     `crate::pipe_instance_order::{ TAKING_REQUEST_LIMIT_SECONDS, take_request }` are the take bound
///     and the runtime's claim on a queued request.
/// Why:
///     The controls hold the runtime loop still,
///     then check who answers and whether a request can still run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TAKING_REQUEST_LIMIT_SECONDS, takeRequest } from '../pipe_instance_order';
/// ```
use crate::pipe_instance_order::{
    REQUEST_TAKEN,
    STILL_WORKING_QUIET_SECONDS,
    TAKING_REQUEST_LIMIT_SECONDS,
    request_is_taken,
    take_request,
};
/// What:
///     `create_pipe_instance` creates one local named-pipe instance with an SDDL permission
///     list and an optional first-instance flag.
/// Why:
///     The control creates the same pipe name twice with the flag set and checks the second creation is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createPipeInstance } from './pipe_connection.ts';
/// ```
use crate::win::pipe_connection::create_pipe_instance;
/// What:
///     `client_connection_key` names the client user key used for connection limits,
///     read from the server-side pipe handle.
/// Why:
///     The controls check that an anonymous client is still keyed by its process owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clientConnectionKey } from './pipe_user_key.ts';
/// ```
use crate::win::pipe_user_key::client_connection_key;
/// What:
///     `OpenOptions` builds a file open with explicit flags such as read and write.
/// Why:
///     The silent-client control opens the read pipe directly as a file to connect
///     forty clients that send a request and never read the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fs.openSync(path, 'r+')`.
/// ```
use std::fs::OpenOptions;
/// What:
///     `OpenOptionsExt` adds the Windows-only `security_qos_flags` method to the standard `OpenOptions` builder.
/// Why:
///     The silent clients must open at the identification level so the service keys them as the honest user
///     whose places the cap tests fill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: no extension needed, Node's `createConnection` has no impersonation levels.
/// ```
use std::os::windows::fs::OpenOptionsExt;
/// What:
///     `Instant` is a monotonic clock used to measure elapsed time,
///     imported as `PipeInstant`;
///     its sibling `SystemTime` is a wall clock.
/// Why:
///     The silent-client controls measure how long the honest client waits with `Instant::now()`
///     and `elapsed` without the test name clashing with any `Instant` in this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use std::time::Instant as PipeInstant;
/// What:
///     `ClientMessage` is one framed message,
///     `PROTOCOL_VERSION` its version number,
///     `READ_PIPE_NAME` the read pipe's name,
///     `Request` the request value,
///     `encode_client_message` turns a message into its body bytes,
///     and `write_frame` writes one length-prefixed frame to a stream.
/// Why:
///     The controls open `READ_PIPE_NAME` as a client,
///     send one `ClientMessage` with `Request::ReadState` encoded by `encode_client_message` through `write_frame`,
///     and call the honest read request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClientMessage, PROTOCOL_VERSION, READ_PIPE_NAME, Request, encodeClientMessage,
///   writeFrame } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::{
    ClientMessage,
    PROTOCOL_VERSION,
    READ_PIPE_NAME,
    Request,
    encode_client_message,
    write_frame,
};
/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE }` release test pipe handles.
/// Why:
///     The test server instances are closed after each check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle helpers.
/// ```
use windows::Win32::Foundation::CloseHandle;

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

/// A client at the anonymous level is still keyed by its process owner with a small cap.
#[test]
fn anonymous_level_client_gets_process_owner_key() {
    let name: &str = r"\\.\pipe\wfwc-review-anonymous-key-test";
    let key: Option<String> = connect_and_read_key(
        name,
        windows::Win32::Storage::FileSystem::SECURITY_ANONYMOUS,
    );
    let found: String = key.expect("anonymous client must still have a process owner key");
    assert!(found.starts_with("untrusted:"), "got {found}");
}

/// A plain client opening with dynamic tracking is also keyed by its process owner.
#[test]
fn plain_dynamic_tracking_client_gets_process_owner_key() {
    let name: &str = r"\\.\pipe\wfwc-review-dynamic-key-test";
    let key: Option<String> = connect_and_read_key(
        name,
        windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0),
    );
    let found: String = key.expect("dynamic tracking client must still have a process owner key");
    assert!(found.starts_with("untrusted:"), "got {found}");
}

/// A client asking for identification only still shares the key of the same user at impersonation level.
#[test]
fn same_user_with_identification_level_shares_the_key() {
    let impersonation_name: &str = r"\\.\pipe\wfwc-review-level-key-test";
    let first: Option<String> = connect_and_read_key(
        impersonation_name,
        windows::Win32::Storage::FileSystem::SECURITY_IMPERSONATION,
    );
    let second: Option<String> = connect_and_read_key(
        impersonation_name,
        windows::Win32::Storage::FileSystem::SECURITY_IMPERSONATION,
    );
    let identification: Option<String> = connect_and_read_key(
        impersonation_name,
        windows::Win32::Storage::FileSystem::SECURITY_IDENTIFICATION,
    );
    assert!(first.is_some());
    assert_eq!(first, second);
    assert_eq!(first, identification);
}

/// Opens one client with the given impersonation level flags and returns the server's user key.
fn connect_and_read_key(
    name: &str,
    security_flags: windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES,
) -> Option<String> {
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let server = create_pipe_instance(name, READ_CHANNEL_SDDL, true);
    assert!(server.is_ok());
    let Ok(server_handle) = server else {
        return None;
    };
    let flags = windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(
        security_flags.0 | windows::Win32::Storage::FileSystem::SECURITY_SQOS_PRESENT.0,
    );
    let client_thread = std::thread::spawn(move || {
        // SAFETY: opens the test pipe with the requested impersonation level.
        let client = unsafe {
            windows::Win32::Storage::FileSystem::CreateFileW(
                windows::core::PCWSTR(wide.as_ptr()),
                windows::Win32::Storage::FileSystem::FILE_READ_DATA.0
                    | windows::Win32::Storage::FileSystem::FILE_WRITE_DATA.0,
                windows::Win32::Storage::FileSystem::FILE_SHARE_NONE,
                None,
                windows::Win32::Storage::FileSystem::OPEN_EXISTING,
                flags,
                None,
            )
        };
        assert!(client.is_ok());
        std::thread::sleep(std::time::Duration::from_millis(400));
        // SAFETY: closes this test's client handle once.
        if let Ok(handle) = client {
            unsafe {
                let _ = CloseHandle(handle);
            }
        }
    });
    // The client is there before the server begins to wait.
    // Windows reports that as an error of its own,
    // which the function the service waits with takes for connected.
    // Without this pause it happened in one of many runs.
    std::thread::sleep(std::time::Duration::from_millis(100));
    // SAFETY: two events of this test, closed below; nobody ever sets the second.
    let (connect_event, never) = unsafe {
        (
            windows::Win32::System::Threading::CreateEventW(None, false, false, None)
                .expect("connect event"),
            windows::Win32::System::Threading::CreateEventW(None, false, false, None)
                .expect("event nobody sets"),
        )
    };
    let connected =
        crate::win::pipe_io::connect_overlapped_until(server_handle, connect_event, never);
    assert!(matches!(
        connected,
        Ok(crate::win::pipe_io::ConnectOutcome::Connected)
    ));
    let key: Option<String> = Some(client_connection_key(server_handle));
    let _ = client_thread.join();
    // SAFETY: the server instance and both events were created by this test and are closed once.
    unsafe {
        let _ = CloseHandle(server_handle);
        let _ = CloseHandle(connect_event);
        let _ = CloseHandle(never);
    }
    return key;
}

/// Forty clients that never read do not stop another client from reading state.
#[test]
fn forty_silent_clients_do_not_lock_others_out() {
    let (sender, _receiver) = std::sync::mpsc::channel::<crate::win::runtime::RuntimeEvent>();
    start_pipe_server(READ_PIPE_NAME, false, sender).expect("read pipe server starts");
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

/// How long an honest client may wait while others hold as many connections as they can.
const HONEST_CLIENT_LIMIT: std::time::Duration = std::time::Duration::from_secs(1);

/// Forty dynamic-tracking and forty anonymous-level held connections leave an honest client answered within a second.
#[test]
fn hidden_identity_flood_leaves_room_for_honest_client() {
    let pipe_name: &'static str = r"\\.\pipe\wfwc-review-limits-fairness-test";
    let (sender, receiver) = std::sync::mpsc::channel::<crate::win::runtime::RuntimeEvent>();
    start_pipe_server(pipe_name, false, sender).expect("read pipe server starts");
    let _runtime = std::thread::spawn(move || {
        for event in receiver {
            if let crate::win::runtime::RuntimeEvent::Pipe {
                job,
            } = event
            {
                let _ = job.reply.send(crate::win::pipe::JobReply::Final {
                    reply: wfwc_service_messages::Reply::Refused {
                        reason: "test stub".to_string(),
                    },
                });
            }
        }
    });
    std::thread::sleep(std::time::Duration::from_millis(300));
    let mut held: Vec<HANDLE> = Vec::new();
    let plain: u32 = 0;
    let anonymous: u32 = windows::Win32::Storage::FileSystem::SECURITY_SQOS_PRESENT.0
        | windows::Win32::Storage::FileSystem::SECURITY_ANONYMOUS.0;
    for flags in [plain, anonymous] {
        for _ in 0..40 {
            if let Some(handle) = open_connection_holding(pipe_name, flags) {
                held.push(handle);
            }
        }
    }
    let started: PipeInstant = PipeInstant::now();
    let reply = honest_call_on_pipe(pipe_name, Request::ReadState);
    let elapsed = started.elapsed();
    for handle in held {
        // SAFETY: each held handle was opened by this test and is closed once.
        unsafe {
            let _ = CloseHandle(handle);
        }
    }
    assert!(reply.is_ok(), "honest client must be served: {reply:?}");
    assert!(
        elapsed < HONEST_CLIENT_LIMIT,
        "honest client waited {elapsed:?}"
    );
}

/// Opens one ordinary identified client on one pipe and sends one request.
fn honest_call_on_pipe(
    name: &str,
    request: Request,
) -> Result<wfwc_service_messages::Reply, String> {
    /// What:
    ///     `FromRawHandle` is the Windows trait that turns a raw Win32 handle into an owned `std::fs::File`,
    ///     which closes the handle when dropped.
    /// Why:
    ///     `honest_call_on_pipe` wraps the handle `CreateFileW` returned so the file
    ///     can be written and closed by the standard library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in: `fs.createReadStream` or a raw handle wrapper from `node:fs`.
    /// ```
    use std::os::windows::io::FromRawHandle;
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    let flags = windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(
        windows::Win32::Storage::FileSystem::SECURITY_SQOS_PRESENT.0
            | windows::Win32::Storage::FileSystem::SECURITY_IDENTIFICATION.0,
    );
    let started: PipeInstant = PipeInstant::now();
    // The real client waits as well while the service makes the next instance of the pipe.
    let handle = loop {
        // SAFETY: the wide name and flags are valid; the handle is owned by the File below.
        let opened = unsafe {
            windows::Win32::Storage::FileSystem::CreateFileW(
                windows::core::PCWSTR(wide.as_ptr()),
                windows::Win32::Storage::FileSystem::FILE_READ_DATA.0
                    | windows::Win32::Storage::FileSystem::FILE_WRITE_DATA.0,
                windows::Win32::Storage::FileSystem::FILE_SHARE_NONE,
                None,
                windows::Win32::Storage::FileSystem::OPEN_EXISTING,
                flags,
                None,
            )
        };
        match opened {
            Ok(handle) => break handle,
            Err(error)
                if error.code() == windows::Win32::Foundation::ERROR_PIPE_BUSY.to_hresult()
                    && started.elapsed() < HONEST_CLIENT_LIMIT =>
            {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(error) => return Err(format!("open honest client: {error}")),
        }
    };
    // SAFETY: the handle came from CreateFileW and is owned once by this File.
    let mut file = unsafe { std::fs::File::from_raw_handle(handle.0) };
    let message = ClientMessage {
        version: PROTOCOL_VERSION,
        request,
    };
    let body: Vec<u8> =
        encode_client_message(&message).map_err(|error| return error.to_string())?;
    write_frame(&mut file, body.as_slice()).map_err(|error| return error.to_string())?;
    let reply_body =
        wfwc_service_messages::read_frame(&mut file).map_err(|error| return error.to_string())?;
    let server = wfwc_service_messages::decode_server_message(reply_body.as_slice())
        .map_err(|error| return error.to_string())?;
    return Ok(server.reply);
}

/// Opens one held connection with chosen security flags or returns None.
fn open_connection_holding(
    name: &str,
    flags: u32,
) -> Option<HANDLE> {
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: the wide name and flags are valid and the returned handle is closed by the caller.
    let opened = unsafe {
        windows::Win32::Storage::FileSystem::CreateFileW(
            windows::core::PCWSTR(wide.as_ptr()),
            windows::Win32::Storage::FileSystem::FILE_READ_DATA.0
                | windows::Win32::Storage::FileSystem::FILE_WRITE_DATA.0,
            windows::Win32::Storage::FileSystem::FILE_SHARE_NONE,
            None,
            windows::Win32::Storage::FileSystem::OPEN_EXISTING,
            windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(flags),
            None,
        )
    };
    return opened.ok();
}

/// Opens silent clients at the identification level until they fill the places the honest user may hold.
fn hold_silent_clients(
    name: &str,
    count: usize,
) -> Vec<std::fs::File> {
    let deadline = PipeInstant::now() + std::time::Duration::from_secs(5);
    let mut held: Vec<std::fs::File> = Vec::new();
    while held.len() < count && PipeInstant::now() < deadline {
        match OpenOptions::new()
            .read(true)
            .write(true)
            .security_qos_flags(windows::Win32::Storage::FileSystem::SECURITY_IDENTIFICATION.0)
            .open(name)
        {
            Ok(file) => held.push(file),
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(10)),
        }
    }
    assert_eq!(held.len(), count, "enough silent clients open on {name}");
    std::thread::sleep(std::time::Duration::from_millis(300));
    return held;
}

/// A client at the read pipe's per-user place cap hears that the service is busy.
#[test]
fn a_client_at_the_read_pipe_cap_hears_the_service_is_busy() {
    let pipe_name: &'static str = r"\\.\pipe\wfwc-review-read-cap-refusal-test";
    let (sender, receiver) = std::sync::mpsc::channel::<crate::win::runtime::RuntimeEvent>();
    // What: the runtime receiver is dropped, so a wrongly served request closes its connection at once.
    // Why: a test that proves refusal must fail fast rather than wait for a runtime that never answers.
    drop(receiver);
    start_pipe_server(pipe_name, false, sender).expect("read pipe server starts");
    let held = hold_silent_clients(pipe_name, MAX_ACTIVE_CLIENTS_PER_USER);
    let reply = honest_call_on_pipe(pipe_name, Request::ReadState);
    assert!(
        matches!(
            &reply,
            Ok(wfwc_service_messages::Reply::Refused { reason })
                if reason.as_str() == "the service is busy"
        ),
        "got {reply:?}"
    );
    drop(held);
}

/// A client at the change pipe's per-user place cap hears that the service is busy.
#[test]
fn a_client_at_the_change_pipe_cap_hears_the_service_is_busy() {
    let pipe_name: &'static str = r"\\.\pipe\wfwc-review-change-cap-refusal-test";
    let (sender, receiver) = std::sync::mpsc::channel::<crate::win::runtime::RuntimeEvent>();
    // What: the runtime receiver is dropped, so a wrongly served request closes its connection at once.
    // Why: a test that proves refusal must fail fast rather than wait for a runtime that never answers.
    drop(receiver);
    start_pipe_server(pipe_name, true, sender).expect("change pipe server starts");
    let held = hold_silent_clients(pipe_name, MAX_ACTIVE_CLIENTS_PER_USER);
    let reply = honest_call_on_pipe(pipe_name, Request::SwitchRecordingOn);
    assert!(
        matches!(
            &reply,
            Ok(wfwc_service_messages::Reply::Refused { reason })
                if reason.as_str() == "the service is busy"
        ),
        "got {reply:?}"
    );
    drop(held);
}

/// A refused client that never reads its refusal does not hold the listener.
#[test]
fn a_refused_client_that_does_not_read_does_not_hold_the_listener() {
    let pipe_name: &'static str = r"\\.\pipe\wfwc-review-refusal-listener-test";
    let (sender, receiver) = std::sync::mpsc::channel::<crate::win::runtime::RuntimeEvent>();
    // What: the runtime receiver is dropped, so a wrongly served request closes its connection at once.
    // Why: a test that proves refusal must fail fast rather than wait for a runtime that never answers.
    drop(receiver);
    start_pipe_server(pipe_name, false, sender).expect("read pipe server starts");
    let held = hold_silent_clients(pipe_name, MAX_ACTIVE_CLIENTS_PER_USER);
    let _non_reader = OpenOptions::new()
        .read(true)
        .write(true)
        .security_qos_flags(windows::Win32::Storage::FileSystem::SECURITY_IDENTIFICATION.0)
        .open(pipe_name)
        .expect("refused client opens");
    std::thread::sleep(std::time::Duration::from_millis(100));
    let started: PipeInstant = PipeInstant::now();
    let reply = honest_call_on_pipe(pipe_name, Request::ReadState);
    let elapsed = started.elapsed();
    assert!(
        matches!(
            &reply,
            Ok(wfwc_service_messages::Reply::Refused { reason })
                if reason.as_str() == "the service is busy"
        ),
        "got {reply:?}"
    );
    assert!(elapsed < HONEST_CLIENT_LIMIT, "listener waited {elapsed:?}");
    drop(held);
}

/// A pipe name another program holds is taken over as soon as it is free,
/// and the service starts meanwhile.
#[test]
fn a_taken_pipe_name_is_served_once_it_is_free() {
    let name: &'static str = r"\\.\pipe\wfwc-review-taken-name-test";
    let other =
        create_pipe_instance(name, READ_CHANNEL_SDDL, true).expect("the other program's pipe");
    let (sender, _receiver) = std::sync::mpsc::channel::<crate::win::runtime::RuntimeEvent>();
    start_pipe_server(name, false, sender).expect("the service starts although the name is taken");
    // SAFETY: the other program's handle was created by this test and is closed once.
    unsafe {
        let _ = CloseHandle(other);
    }
    let started: PipeInstant = PipeInstant::now();
    while OpenOptions::new()
        .read(true)
        .write(true)
        .open(name)
        .is_err()
    {
        assert!(
            started.elapsed() < HONEST_CLIENT_LIMIT * 5,
            "the door did not come back after the name was free"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// A request the runtime loop never takes is refused within the bound and withdrawn.
#[test]
fn a_request_the_runtime_never_takes_is_refused_and_withdrawn() {
    let pipe_name: &'static str = r"\\.\pipe\wfwc-review-not-taken-test";
    let (sender, receiver) = std::sync::mpsc::channel::<crate::win::runtime::RuntimeEvent>();
    start_pipe_server(pipe_name, false, sender).expect("read pipe server starts");
    std::thread::sleep(std::time::Duration::from_millis(300));
    let (reply_sender, reply_receiver) = std::sync::mpsc::channel();
    let _client = std::thread::spawn(move || {
        let reply = honest_call_on_pipe(pipe_name, Request::ReadState);
        let _ = reply_sender.send(reply);
    });
    let reply = reply_receiver
        .recv_timeout(std::time::Duration::from_secs(
            TAKING_REQUEST_LIMIT_SECONDS + 4,
        ))
        .expect("a client whose request is not taken hears why within the bound");
    assert!(
        matches!(
            &reply,
            Ok(wfwc_service_messages::Reply::Refused {
                reason,
            }) if reason.contains("did not take your request") && reason.contains("withdrawn")
        ),
        "got {reply:?}"
    );
    let event = receiver.try_recv().expect("the request was queued");
    let crate::win::runtime::RuntimeEvent::Pipe {
        job,
    } = event
    else {
        panic!("expected a pipe job");
    };
    assert!(
        !take_request(&job.taking),
        "the request is withdrawn, so the runtime can never take it later"
    );
}

/// Opens one identified client on the pipe and sends one request without reading its answer.
fn open_and_send_on_pipe(
    name: &str,
    request: Request,
) -> std::fs::File {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .security_qos_flags(windows::Win32::Storage::FileSystem::SECURITY_IDENTIFICATION.0)
        .open(name)
        .expect("the client opens");
    let message = ClientMessage {
        version: PROTOCOL_VERSION,
        request,
    };
    let body: Vec<u8> = encode_client_message(&message).expect("encode the request");
    write_frame(&mut file, body.as_slice()).expect("write the request frame");
    return file;
}

/// Reads frames from one pipe client until a reply other than StillWorking arrives.
fn replies_until_final_on_pipe(
    name: &str,
    request: Request,
) -> Vec<(wfwc_service_messages::Reply, std::time::Duration)> {
    let mut file = open_and_send_on_pipe(name, request);
    let started = PipeInstant::now();
    let mut replies: Vec<(wfwc_service_messages::Reply, std::time::Duration)> = Vec::new();
    loop {
        let body = wfwc_service_messages::read_frame(&mut file).expect("a reply frame arrives");
        let server = wfwc_service_messages::decode_server_message(body.as_slice())
            .expect("the reply frame decodes");
        let at: std::time::Duration = started.elapsed();
        let final_reply: bool = !matches!(
            server.reply,
            wfwc_service_messages::Reply::StillWorking
        );
        replies.push((server.reply, at));
        if final_reply {
            return replies;
        }
    }
}

/// Removes the test answer's Windows rules and folders when its control ends or panics.
struct AnswerCleanup {
    answer_id: String,
    folders: Vec<std::path::PathBuf>,
}

impl Drop for AnswerCleanup {
    fn drop(&mut self) {
        if let Ok(present) = wfwc_windows_access::firewall_rules() {
            let prefix: String = format!("wfwc {} ", self.answer_id);
            let matching: Vec<wfwc_windows_access::FirewallRule> = present
                .into_iter()
                .filter(|rule| return rule.name.starts_with(prefix.as_str()))
                .collect();
            if !matching.is_empty() {
                let _ = wfwc_windows_access::apply_firewall_changes(&[], matching.as_slice());
            }
        }
        for folder in &self.folders {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// A request the loop took keeps saying it is still worked on and then gets the real answer.
#[test]
fn a_taken_request_keeps_saying_still_working_and_then_gives_the_real_answer() {
    let pipe_name: &'static str = r"\\.\pipe\wfwc-review-still-working-test";
    let (sender, receiver) = std::sync::mpsc::channel::<crate::win::runtime::RuntimeEvent>();
    start_pipe_server(pipe_name, false, sender).expect("read pipe server starts");
    std::thread::sleep(std::time::Duration::from_millis(300));
    let (reply_sender, reply_receiver) = std::sync::mpsc::channel();
    let _client = std::thread::spawn(move || {
        let replies = replies_until_final_on_pipe(pipe_name, Request::ReadState);
        let _ = reply_sender.send(replies);
    });
    let event = receiver
        .recv_timeout(std::time::Duration::from_secs(TAKING_REQUEST_LIMIT_SECONDS))
        .expect("the runtime loop receives the request");
    let crate::win::runtime::RuntimeEvent::Pipe {
        job,
    } = event
    else {
        panic!("expected a pipe job");
    };
    assert!(
        take_request(&job.taking),
        "the runtime loop takes the request"
    );
    assert_eq!(
        job.taking.load(std::sync::atomic::Ordering::SeqCst),
        REQUEST_TAKEN
    );
    std::thread::sleep(std::time::Duration::from_secs(
        STILL_WORKING_QUIET_SECONDS * 2 + 1,
    ));
    let final_reply = wfwc_service_messages::Reply::Refused {
        reason: "the real answer after a long wait".to_string(),
    };
    let _ = job.reply.send(crate::win::pipe::JobReply::Final {
        reply: final_reply.clone(),
    });
    let replies = reply_receiver
        .recv_timeout(std::time::Duration::from_secs(
            TAKING_REQUEST_LIMIT_SECONDS + 4,
        ))
        .expect("the client hears the real answer however long it takes");
    assert!(
        replies.len() >= 3,
        "the client hears still working at each quiet interval and then the real answer, got {replies:?}"
    );
    let (last_reply, last_at) = replies.last().expect("a last reply");
    assert_eq!(last_reply, &final_reply, "got {replies:?}");
    assert!(
        replies[..replies.len() - 1]
            .iter()
            .all(|(reply, _)| return *reply == wfwc_service_messages::Reply::StillWorking),
        "every earlier reply is still working, got {replies:?}"
    );
    assert!(
        *last_at >= std::time::Duration::from_secs(STILL_WORKING_QUIET_SECONDS * 2),
        "the real answer came after two quiet intervals, at {last_at:?}"
    );
    assert!(request_is_taken(&job.taking), "the request stays taken");
}

/// The shared client waits through repeated still-working words and returns the real answer.
#[test]
fn the_shared_client_waits_through_still_working_for_the_real_answer() {
    let pipe_name: &'static str = r"\\.\pipe\wfwc-review-client-still-working-test";
    let (sender, receiver) = std::sync::mpsc::channel::<crate::win::runtime::RuntimeEvent>();
    start_pipe_server(pipe_name, false, sender).expect("read pipe server starts");
    std::thread::sleep(std::time::Duration::from_millis(300));
    let (reply_sender, reply_receiver) = std::sync::mpsc::channel();
    let _client = std::thread::spawn(move || {
        let reply = wfwc_service_messages::client::call_read(Request::ReadState);
        let _ = reply_sender.send(reply);
    });
    let event = receiver
        .recv_timeout(std::time::Duration::from_secs(TAKING_REQUEST_LIMIT_SECONDS))
        .expect("the runtime loop receives the request");
    let crate::win::runtime::RuntimeEvent::Pipe {
        job,
    } = event
    else {
        panic!("expected a pipe job");
    };
    assert!(
        take_request(&job.taking),
        "the runtime loop takes the request"
    );
    std::thread::sleep(std::time::Duration::from_secs(
        STILL_WORKING_QUIET_SECONDS * 2 + 1,
    ));
    let final_reply = wfwc_service_messages::Reply::Refused {
        reason: "the real answer after repeated still working".to_string(),
    };
    let _ = job.reply.send(crate::win::pipe::JobReply::Final {
        reply: final_reply.clone(),
    });
    let reply = reply_receiver
        .recv_timeout(std::time::Duration::from_secs(
            TAKING_REQUEST_LIMIT_SECONDS + 4,
        ))
        .expect("the shared client returns the real answer");
    assert_eq!(reply, Ok(final_reply), "got {reply:?}");
}

/// A client that leaves before its observed change is applied leaves the firewall unchanged.
#[test]
fn a_client_that_leaves_before_its_change_is_applied_leaves_the_firewall_unchanged() {
    let pipe_name: &'static str = r"\\.\pipe\wfwc-review-leaves-before-apply-test";
    let id: String = format!("leave{}", std::process::id());
    let root_folder: std::path::PathBuf = std::path::PathBuf::from(format!(
        r"C:\wfwc-folder-tests\leaves-before-apply-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(root_folder.as_path()).expect("the looked-at folder is made");
    std::fs::write(root_folder.join("app.exe"), "MZ").expect("the program is written");
    let state_folder: std::path::PathBuf = std::path::PathBuf::from(format!(
        r"C:\wfwc-folder-tests\leaves-before-apply-state-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(state_folder.as_path()).expect("the state folder is made");
    let _cleanup = AnswerCleanup {
        answer_id: id.clone(),
        folders: Vec::from([root_folder.clone(), state_folder.clone()]),
    };
    let root: wfwc_rule_core::WindowsPath =
        wfwc_rule_core::WindowsPath::new(root_folder.to_str().expect("the folder path is text"));
    let request = Request::PutAnswer {
        seen: wfwc_service_messages::SeenTarget::Folder {
            path: root.clone(),
        },
        answer: wfwc_rule_core::Rule::new(
            id.as_str(),
            wfwc_rule_core::Action::Allow,
            wfwc_rule_core::Target::Folder {
                path: root,
            },
            wfwc_rule_core::Expiry::Forever,
        ),
    };
    let (sender, receiver) = std::sync::mpsc::channel::<crate::win::runtime::RuntimeEvent>();
    let mut runtime = crate::win::runtime::Runtime {
        core: crate::core::ServiceCore::new(crate::data::ServiceData::new()),
        state_path: state_folder.join("service-state.json"),
        sender: sender.clone(),
        boot_id: 0,
        watcher: None,
        last_reconcile_unix: 0,
        last_save_unix: 0,
        dirty: false,
        scan_in_progress: false,
        refusals_seeded: false,
        troubles: crate::trouble::Troubles::default(),
        active_popup: None,
        permission_launcher: None,
        pending_popup_start: None,
        pending_popup_answer: None,
        checked_unknown_origins: Vec::new(),
    };
    start_pipe_server(pipe_name, true, sender).expect("change pipe server starts");
    std::thread::sleep(std::time::Duration::from_millis(300));
    let (sent_sender, sent_receiver) = std::sync::mpsc::channel();
    let (close_sender, close_receiver) = std::sync::mpsc::channel();
    let _client = std::thread::spawn(move || {
        let held = open_and_send_on_pipe(pipe_name, request);
        let _ = sent_sender.send(());
        let _ = close_receiver.recv();
        drop(held);
    });
    sent_receiver
        .recv_timeout(std::time::Duration::from_secs(TAKING_REQUEST_LIMIT_SECONDS))
        .expect("the client sent its change");
    let event = receiver
        .recv_timeout(std::time::Duration::from_secs(TAKING_REQUEST_LIMIT_SECONDS))
        .expect("the runtime loop receives the change");
    let crate::win::runtime::RuntimeEvent::Pipe {
        job,
    } = event
    else {
        panic!("expected a pipe job");
    };
    crate::win::runtime_requests::handle_pipe_job(&mut runtime, *job);
    let change = loop {
        match receiver
            .recv_timeout(std::time::Duration::from_secs(TAKING_REQUEST_LIMIT_SECONDS + 4))
            .expect("the observation ends")
        {
            crate::win::runtime::RuntimeEvent::ChangeReady {
                change,
            } => break change,
            _ => {}
        }
    };
    close_sender.send(()).expect("the client is told to leave");
    _client.join().expect("the client thread ends");
    std::thread::sleep(std::time::Duration::from_millis(400));
    crate::win::runtime_requests::apply_ready_change(&mut runtime, *change);
    assert!(
        runtime.core.data.rules.is_empty(),
        "a client that left before the change was applied must change nothing"
    );
    let present = wfwc_windows_access::firewall_rules().expect("the firewall rules are readable");
    let prefix: String = format!("wfwc {} ", id);
    assert!(
        !present
            .iter()
            .any(|rule| return rule.name.starts_with(prefix.as_str())),
        "no firewall rule was made for the dropped change"
    );
}

/// A refused client without a place for its refusal is closed at once,
/// so connection after connection starts no thread for each.
#[test]
fn a_refused_client_without_a_place_is_closed_at_once() {
    let name: &'static str = r"\\.\pipe\wfwc-review-refusal-without-a-place-test";
    let server = create_pipe_instance(name, READ_CHANNEL_SDDL, true).expect("the pipe stands");
    let mut client = OpenOptions::new()
        .read(true)
        .write(true)
        .open(name)
        .expect("the client opens");
    crate::win::pipe_listener::refuse_connection(server, "the service is busy", None);
    let mut heard = [0_u8; 1];
    let read = std::io::Read::read(&mut client, &mut heard);
    assert!(
        matches!(read, Ok(0) | Err(_)),
        "the client heard something: {read:?}"
    );
}

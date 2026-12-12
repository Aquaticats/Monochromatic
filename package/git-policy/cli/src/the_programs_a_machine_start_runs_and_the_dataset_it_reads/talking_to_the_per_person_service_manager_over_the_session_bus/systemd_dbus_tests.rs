//! Controls for the minimal D-Bus client:
//! the layout of a call against the specification worked out by hand,
//! the reading
//!  of replies built by hand,
//! and whole exchanges against a peer that speaks the bus's side.
//! The ban on the client's module reads each call of the wire format by its name and refuses a rename of a
//! builder;
//! it does not see a call a macro of another file expands to,
//! nor a name a glob import (`use super::*;`)
//! brings into scope,
//! so a reader checks each of those in a file that adds one.

use super::*;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_manager_calls_and_error_names::MANAGER_INTERFACE;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_manager_calls_and_error_names::MANAGER_NAME;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_manager_calls_and_error_names::MANAGER_PATH;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_manager_calls_and_error_names::NO_SUCH_UNIT;
#[cfg(test)]
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_session_address::is_the_system_bus;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_session_address::session_bus_path;
/// A comparison of two names that the control of issue 6813 asks about,
/// which is named beside the other names this file reads rather than in the module it belongs to.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_session_address::the_same_socket;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::CallError;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::Reply;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::Target;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::decode_reply;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::encode_call;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::*;
use crate::checking_the_source_tree_against_the_rules::{
    HoldingLine,
    MayHold,
    anchors_the_scope_no_longer_holds,
    entries_that_match_nothing,
    lines_calling_one_of,
    lines_holding_one_of,
    lines_naming_one_of,
    lines_no_entry_excuses,
    module_name_of,
    modules_the_scope_no_longer_reads,
    release_sources_named,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// What:
///  The target the two layout controls build a call against:
///  a member of the user manager that this release
///  asks for nowhere.
/// Why:
///  The layout of a call against the specification is the same for every member,
///  and a target the client sends is held by the client's own member list;
///  a control that reads bytes needs a name nothing else depends on,
///  so this one is the control's own.
const A_MEMBER_NOTHING_ASKS_FOR: Target<'static> = Target {
    destination: MANAGER_NAME,
    path: MANAGER_PATH,
    interface: MANAGER_INTERFACE,
    member: "ResetFailedUnit",
};

/// A directory whose path is short enough for a socket,
/// in the agent scratch directory.
fn short_directory(name: &str) -> std::path::PathBuf {
    let scratch = std::path::PathBuf::from(std::env::var_os("HOME").expect("a home directory"))
        .join("temp/agent");
    let directory = scratch.join(format!("dbus-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("scratch directory");
    return directory;
}
use std::io::{
    Read,
    Write,
};
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};

/// A string-like header field written out byte by byte:
/// code,
/// a one-character signature,
/// the length,
/// the text and its end.
fn hand_field(
    code: u8,
    kind: u8,
    text: &str,
) -> Vec<u8> {
    let mut bytes: Vec<u8> = vec![code, 1, kind, 0];
    bytes.extend(u32::try_from(text.len()).expect("short").to_le_bytes());
    bytes.extend(text.as_bytes());
    bytes.push(0);
    return bytes;
}

/// Pads to the next multiple of eight.
fn pad8(bytes: &mut Vec<u8>) {
    while bytes.len() % 8 != 0 {
        bytes.push(0);
    }
}

/// A message built by hand:
/// the fixed header,
/// the header fields each starting on an eight-byte boundary,
/// and the body.
fn hand_message(
    kind: u8,
    serial: u32,
    fields: &[Vec<u8>],
    body: &[u8],
) -> Vec<u8> {
    let mut array: Vec<u8> = Vec::new();
    for field in fields {
        pad8(&mut array);
        array.extend(field);
    }
    let mut message: Vec<u8> = vec![b'l', kind, 0, 1];
    message.extend(u32::try_from(body.len()).expect("short").to_le_bytes());
    message.extend(serial.to_le_bytes());
    message.extend(u32::try_from(array.len()).expect("short").to_le_bytes());
    message.extend(array);
    pad8(&mut message);
    message.extend(body);
    return message;
}

/// A call without arguments has the layout the specification gives:
/// sixteen bytes of fixed header and array length,
/// then
///  four fields on eight-byte boundaries,
/// the whole header padded to eight,
/// and no body.
#[test]
fn a_call_without_arguments_has_the_specified_layout() {
    let wanted: Vec<u8> = hand_message(
        METHOD_CALL,
        1,
        &[
            hand_field(FIELD_PATH, b'o', MANAGER_PATH),
            hand_field(FIELD_DESTINATION, b's', "org.freedesktop.systemd1"),
            hand_field(FIELD_INTERFACE, b's', MANAGER_INTERFACE),
            hand_field(FIELD_MEMBER, b's', "ResetFailedUnit"),
        ],
        &[],
    );
    assert_eq!(encode_call(1, &A_MEMBER_NOTHING_ASKS_FOR, &[]), wanted);
    // The numbers worked out by hand from the specification: 34, 33, 43 and 24 bytes of fields at offsets 16, 56, 96 and 144.
    assert_eq!(wanted.len(), 168);
    assert_eq!(
        u32::from_le_bytes([wanted[12], wanted[13], wanted[14], wanted[15]]),
        152
    );
}

/// A call with two strings carries their signature and the strings,
/// each on a four-byte boundary,
/// in the body.
#[test]
fn a_call_with_two_strings_carries_them_in_the_body() {
    let message: Vec<u8> = encode_call(
        7,
        &A_MEMBER_NOTHING_ASKS_FOR,
        &["cli-git.socket", "replace"],
    );
    let mut body: Vec<u8> = Vec::new();
    for text in ["cli-git.socket", "replace"] {
        while body.len() % 4 != 0 {
            body.push(0);
        }
        body.extend(u32::try_from(text.len()).expect("short").to_le_bytes());
        body.extend(text.as_bytes());
        body.push(0);
    }
    let split: usize = message.len() - body.len();
    assert_eq!(split % 8, 0, "the body starts on an eight-byte boundary");
    assert_eq!(&message[split..], body.as_slice());
    assert_eq!(
        u32::from_le_bytes([message[4], message[5], message[6], message[7]]) as usize,
        body.len()
    );
    assert_eq!(
        u32::from_le_bytes([message[8], message[9], message[10], message[11]]),
        7
    );
    let signature: Vec<u8> = vec![FIELD_SIGNATURE, 1, b'g', 0, 2, b's', b's', 0];
    assert!(message.windows(signature.len()).any(|window| {
        return window == signature.as_slice();
    }));
}

/// The reply-serial field of a hand-built reply.
fn serial_field(serial: u32) -> Vec<u8> {
    let mut field: Vec<u8> = vec![FIELD_REPLY_SERIAL, 1, b'u', 0];
    field.extend(serial.to_le_bytes());
    return field;
}

/// A return reply whose only field is the number of the call it answers is read,
/// and an error reply gives its name and text.
#[test]
fn replies_built_by_hand_are_read() {
    let returned: Vec<u8> = hand_message(METHOD_RETURN, 2, &[serial_field(5)], &[]);
    assert_eq!(
        decode_reply(&returned),
        Ok(Reply {
            kind: METHOD_RETURN,
            reply_serial: Some(5),
            error_name: None,
            first_text: None
        })
    );
    let mut body: Vec<u8> = Vec::new();
    body.extend(7u32.to_le_bytes());
    body.extend(b"no room\0");
    let failed: Vec<u8> = hand_message(
        ERROR,
        3,
        &[
            hand_field(
                FIELD_ERROR_NAME,
                b's',
                "org.freedesktop.systemd1.NoSuchUnit",
            ),
            serial_field(9),
            vec![FIELD_SIGNATURE, 1, b'g', 0, 1, b's', 0],
        ],
        &body,
    );
    assert_eq!(
        decode_reply(&failed),
        Ok(Reply {
            kind: ERROR,
            reply_serial: Some(9),
            error_name: Some(String::from("org.freedesktop.systemd1.NoSuchUnit")),
            first_text: Some(String::from("no room"))
        })
    );
}

/// Truncated and foreign replies are refused,
/// not guessed.
#[test]
fn damaged_replies_are_refused() {
    let whole: Vec<u8> = hand_message(METHOD_RETURN, 2, &[serial_field(1)], &[]);
    assert!(matches!(
        decode_reply(&whole[..10]),
        Err(CallError::Malformed(_))
    ));
    let mut big_endian: Vec<u8> = whole.clone();
    big_endian[0] = b'B';
    assert!(matches!(
        decode_reply(&big_endian),
        Err(CallError::Malformed(_))
    ));
    let mut lies: Vec<u8> = whole.clone();
    lies[4..8].copy_from_slice(&1000u32.to_le_bytes());
    assert!(matches!(decode_reply(&lies), Err(CallError::Malformed(_))));
    let mut long_fields: Vec<u8> = whole;
    long_fields[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        decode_reply(&long_fields),
        Err(CallError::Malformed(_))
    ));
}

/// Every prefix and every single-byte change of well-formed replies is answered with a result,
/// never a panic.
#[test]
fn the_reader_is_total_over_damaged_input() {
    let mut body: Vec<u8> = Vec::new();
    body.extend(3u32.to_le_bytes());
    body.extend(b"abc\0");
    let samples: Vec<Vec<u8>> = vec![
        hand_message(METHOD_RETURN, 2, &[serial_field(1)], &[]),
        hand_message(
            ERROR,
            3,
            &[
                hand_field(FIELD_ERROR_NAME, b's', "a.b.C"),
                serial_field(2),
                vec![FIELD_SIGNATURE, 1, b'g', 0, 1, b's', 0],
            ],
            &body,
        ),
    ];
    for sample in samples {
        for length in 0..=sample.len() {
            let _ = decode_reply(&sample[..length]);
        }
        for at in 0..sample.len() {
            for value in [0u8, 1, 0x7f, 0x80, 0xff] {
                let mut changed: Vec<u8> = sample.clone();
                changed[at] = value;
                let _ = decode_reply(&changed);
            }
        }
    }
}

/// The session bus path is the address variable's `unix:path=` entry,
/// else the runtime directory's `bus`.
#[test]
fn the_session_bus_path_is_found() {
    let runtime: &Path = Path::new("/run/user/1000");
    assert_eq!(
        session_bus_path(Some("unix:path=/run/user/1000/bus"), None),
        Some(std::path::PathBuf::from("/run/user/1000/bus"))
    );
    assert_eq!(
        session_bus_path(
            Some("unix:abstract=/tmp/x,guid=1;unix:guid=2,path=/tmp/other"),
            None
        ),
        Some(std::path::PathBuf::from("/tmp/other"))
    );
    assert_eq!(
        session_bus_path(Some("unix:abstract=/tmp/x"), Some(runtime)),
        Some(runtime.join("bus"))
    );
    assert_eq!(
        session_bus_path(Some("unix:path=/a%20b"), Some(runtime)),
        Some(runtime.join("bus"))
    );
    assert_eq!(
        session_bus_path(None, Some(runtime)),
        Some(runtime.join("bus"))
    );
    assert_eq!(session_bus_path(None, None), None);
}

/// What a peer that plays the bus does with each call,
/// in order.
struct Script {
    answers: Vec<Vec<Vec<u8>>>,
}

/// A peer on the bus's side:
/// the line-based authentication,
/// then for each call the messages the script gives (a signal first,
///  to show it is skipped).
fn serve_bus(
    listener: UnixListener,
    script: Script,
    seen: std::sync::mpsc::Sender<(String, Vec<Vec<u8>>)>,
) {
    std::thread::spawn(move || {
        let (mut stream, first) = accept_and_authenticate(&listener);
        let mut calls: Vec<Vec<u8>> = Vec::new();
        for answers in script.answers {
            let call = read_call(&mut stream);
            let serial = serial_of(&call);
            calls.push(call);
            for answer in answers {
                stream
                    .write_all(&answering(answer, serial))
                    .expect("answer");
            }
        }
        let _sent = seen.send((first, calls));
    });
}

/// The line a connection opens with on the bus:
/// a NUL byte,
/// `AUTH EXTERNAL`,
/// and this account's user id,
/// which is the one thing on that line a peer can hold the client to.
fn the_identity_line_of_this_account() -> String {
    // What: `MetadataExt::uid` is the owner of a file, and the owner of this process's own folder in `/proc` is the
    //       account the process runs as. Its sibling read is the group, which says nothing about identity here.
    // Why:  The number must be this account's, read from the kernel, rather than one typed into the control.
    // Gotcha: a container may map the number, so the answer is uids as this process sees them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uid = stat('/proc/self').uid;
    // // the id is the decimal number as text, and each byte of that text is written in hexadecimal
    // const id = [...String(uid)].map((c) => c.charCodeAt(0).toString(16).padStart(2, '0')).join('');
    // return `\0AUTH EXTERNAL ${id}\r\n`;
    // ```
    let uid: u32 = std::os::unix::fs::MetadataExt::uid(
        &std::fs::metadata("/proc/self").expect("this process"),
    );
    let digits: String = uid.to_string();
    let id: String = digits
        .as_bytes()
        .iter()
        .map(|byte| return format!("{byte:02x}"))
        .collect();
    return format!("\0AUTH EXTERNAL {id}\r\n");
}

/// Accepts a client and takes it through the line-based authentication;
/// its first line is given back.
fn accept_and_authenticate(listener: &UnixListener) -> (UnixStream, String) {
    let (mut stream, _) = listener.accept().expect("a client");
    let mut one: [u8; 1] = [0];
    let mut first: Vec<u8> = Vec::new();
    while !first.ends_with(b"\r\n") {
        stream.read_exact(&mut one).expect("auth bytes");
        first.push(one[0]);
    }
    stream
        .write_all(b"OK 00112233445566778899aabbccddeeff\r\n")
        .expect("ok");
    // zbus pipelines `NEGOTIATE_UNIX_FD` and `BEGIN` after the answer; the peer agrees to the first and stops at the second.
    loop {
        let mut line: Vec<u8> = Vec::new();
        while !line.ends_with(b"\r\n") {
            stream.read_exact(&mut one).expect("begin bytes");
            line.push(one[0]);
        }
        if line == b"NEGOTIATE_UNIX_FD\r\n" {
            stream.write_all(b"AGREE_UNIX_FD\r\n").expect("agree");
        } else {
            break;
        }
    }
    return (stream, String::from_utf8_lossy(&first).into_owned());
}

/// The serial number of a call:
/// zbus counts serials for the whole process,
/// so a peer must answer the number it was given.
fn serial_of(call: &[u8]) -> u32 {
    return u32::from_le_bytes([call[8], call[9], call[10], call[11]]);
}

/// A prebuilt answer with its `reply_serial` field set to `serial`.
fn answering(
    mut answer: Vec<u8>,
    serial: u32,
) -> Vec<u8> {
    if let Some(at) = answer.windows(4).position(|window| {
        return window == [5, 1, b'u', 0];
    }) {
        answer[at + 4..at + 8].copy_from_slice(&serial.to_le_bytes());
    }
    return answer;
}

/// Reads one whole method call from the client.
fn read_call(stream: &mut UnixStream) -> Vec<u8> {
    let mut header: Vec<u8> = vec![0; 16];
    stream.read_exact(&mut header).expect("header");
    let body: usize = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
    let fields: usize =
        u32::from_le_bytes([header[12], header[13], header[14], header[15]]) as usize;
    let mut rest: Vec<u8> = vec![0; (16 + fields).div_ceil(8) * 8 + body - 16];
    stream.read_exact(&mut rest).expect("rest");
    header.extend(rest);
    return header;
}

/// A signal the bus sends right after `Hello`,
/// which a client must skip.
fn name_acquired() -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    body.extend(5u32.to_le_bytes());
    body.extend(b":1.42\0");
    // A real signal carries a path, an interface and a member; zbus refuses one without them, the hand client skipped any signal.
    return hand_message(
        4,
        1,
        &[
            hand_field(1, b'o', "/org/freedesktop/DBus"),
            hand_field(2, b's', "org.freedesktop.DBus"),
            hand_field(FIELD_MEMBER, b's', "NameAcquired"),
            vec![FIELD_SIGNATURE, 1, b'g', 0, 1, b's', 0],
        ],
        &body,
    );
}

fn string_return(
    serial: u32,
    text: &str,
) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    body.extend(u32::try_from(text.len()).expect("short").to_le_bytes());
    body.extend(text.as_bytes());
    body.push(0);
    return hand_message(
        METHOD_RETURN,
        serial + 10,
        &[
            serial_field(serial),
            vec![FIELD_SIGNATURE, 1, b'g', 0, 1, b's', 0],
        ],
        &body,
    );
}

/// A return whose body is one object path.
fn path_return(
    serial: u32,
    text: &str,
) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    body.extend(u32::try_from(text.len()).expect("short").to_le_bytes());
    body.extend(text.as_bytes());
    body.push(0);
    return hand_message(
        METHOD_RETURN,
        serial + 10,
        &[
            serial_field(serial),
            vec![FIELD_SIGNATURE, 1, b'g', 0, 1, b'o', 0],
        ],
        &body,
    );
}

/// A return whose body is one variant holding a string (or,
/// with `inner` other than `s`,
/// a value of that type).
fn variant_return(
    serial: u32,
    inner: u8,
    text: &str,
) -> Vec<u8> {
    // The variant's own signature (length, type, end), one byte of padding to the four-byte boundary, then the value.
    let mut body: Vec<u8> = vec![1, inner, 0, 0];
    body.extend(u32::try_from(text.len()).expect("short").to_le_bytes());
    body.extend(text.as_bytes());
    body.push(0);
    return hand_message(
        METHOD_RETURN,
        serial + 10,
        &[
            serial_field(serial),
            vec![FIELD_SIGNATURE, 1, b'g', 0, 1, b'v', 0],
        ],
        &body,
    );
}

/// An error reply for the call `serial`,
/// with the manager's error name and a text.
fn error_return(
    serial: u32,
    name: &str,
    text: &str,
) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    body.extend(u32::try_from(text.len()).expect("short").to_le_bytes());
    body.extend(text.as_bytes());
    body.push(0);
    return hand_message(
        ERROR,
        serial + 10,
        &[
            hand_field(FIELD_ERROR_NAME, b's', name),
            serial_field(serial),
            vec![FIELD_SIGNATURE, 1, b'g', 0, 1, b's', 0],
        ],
        &body,
    );
}

/// An object path and a variant holding a string are read as the first text of a reply;
/// a variant holding another type,
/// or
///  one cut short,
/// is not.
#[test]
fn an_object_path_and_a_string_variant_are_read() {
    assert_eq!(
        decode_reply(&path_return(
            4,
            "/org/freedesktop/systemd1/unit/a_2eservice"
        ))
        .expect("read")
        .first_text
        .as_deref(),
        Some("/org/freedesktop/systemd1/unit/a_2eservice")
    );
    let variant: Vec<u8> = variant_return(4, b's', "deactivating");
    assert_eq!(
        decode_reply(&variant).expect("read").first_text.as_deref(),
        Some("deactivating")
    );
    assert_eq!(
        decode_reply(&variant_return(4, b'u', "xxxx"))
            .expect("read")
            .first_text,
        None
    );
    for length in 0..variant.len() {
        let _ = decode_reply(&variant[..length]);
    }
    for at in 0..variant.len() {
        for value in [0u8, 1, 0x7f, 0x80, 0xff] {
            let mut changed: Vec<u8> = variant.clone();
            changed[at] = value;
            let _ = decode_reply(&changed);
        }
    }
}

/// The text of a reply's body string,
/// for the controls that damage the end of a string.
const STATE_TEXT: &str = "deactivating";

/// The first text of a decoded reply message.
fn first_text(message: &[u8]) -> Option<String> {
    return decode_reply(message).expect("a message").first_text;
}

/// A signature field for a reply whose body is a string,
/// with the given end byte.
fn string_signature(end: u8) -> Vec<u8> {
    return vec![FIELD_SIGNATURE, 1, b'g', 0, 1, b's', end];
}

/// A string reply whose byte after the text is not the end byte is no text;
/// the same reply with it is read.
#[test]
fn a_body_string_without_its_end_byte_is_not_read() {
    let intact: Vec<u8> = string_return(4, STATE_TEXT);
    assert_eq!(first_text(&intact).as_deref(), Some(STATE_TEXT));
    let mut unterminated: Vec<u8> = intact;
    let end: usize = unterminated.len() - 1;
    unterminated[end] = b'X';
    assert_eq!(first_text(&unterminated), None);
}

/// A string whose end byte lies past the declared body is no text,
/// even when a byte that would end it follows the message.
#[test]
fn a_body_string_whose_end_byte_lies_outside_the_declared_body_is_not_read() {
    let mut body: Vec<u8> = Vec::new();
    body.extend(
        u32::try_from(STATE_TEXT.len())
            .expect("short")
            .to_le_bytes(),
    );
    body.extend(STATE_TEXT.as_bytes());
    let mut outside: Vec<u8> = hand_message(
        METHOD_RETURN,
        14,
        &[serial_field(4), string_signature(0)],
        &body,
    );
    outside.push(0);
    assert_eq!(first_text(&outside), None);
}

/// A variant holding a string is read;
/// one whose string lacks its end byte,
/// or whose own signature lacks its end byte,
/// is not.
#[test]
fn a_variant_without_an_end_byte_is_not_read() {
    let variant: Vec<u8> = variant_return(4, b's', STATE_TEXT);
    assert_eq!(first_text(&variant).as_deref(), Some(STATE_TEXT));
    let mut value_unterminated: Vec<u8> = variant.clone();
    let value_end: usize = value_unterminated.len() - 1;
    value_unterminated[value_end] = b'X';
    assert_eq!(
        first_text(&value_unterminated),
        None,
        "a variant string whose end byte is another byte"
    );
    // The variant's own signature is its length, its type and its end byte, at the start of the body.
    let body_length: usize = 4 + 4 + STATE_TEXT.len() + 1;
    let body_start: usize = variant.len() - body_length;
    let mut signature_unterminated: Vec<u8> = variant;
    signature_unterminated[body_start + 2] = b'X';
    assert_eq!(
        first_text(&signature_unterminated),
        None,
        "a variant signature whose end byte is another byte"
    );
}

/// A reply whose own signature field lacks its end byte is not interpreted by that signature.
#[test]
fn a_signature_field_without_its_end_byte_is_not_obeyed() {
    let mut body: Vec<u8> = Vec::new();
    body.extend(
        u32::try_from(STATE_TEXT.len())
            .expect("short")
            .to_le_bytes(),
    );
    body.extend(STATE_TEXT.as_bytes());
    body.push(0);
    let ended: Vec<u8> = hand_message(
        METHOD_RETURN,
        14,
        &[serial_field(4), string_signature(0)],
        &body,
    );
    assert_eq!(first_text(&ended).as_deref(), Some(STATE_TEXT));
    let unended: Vec<u8> = hand_message(
        METHOD_RETURN,
        14,
        &[serial_field(4), string_signature(b'X')],
        &body,
    );
    assert_eq!(first_text(&unended), None);
}

/// The state query asks `GetUnit`,
/// then reads `ActiveState` from the unit's object,
/// and a unit the manager does not hold has no
///  state.
#[test]
fn the_state_of_a_unit_is_read_from_its_object_and_an_unloaded_unit_has_none() {
    let root = short_directory("state");
    let socket = root.join("bus");
    let listener = UnixListener::bind(&socket).expect("listen");
    let (sender, receiver) = std::sync::mpsc::channel();
    let script: Script = Script {
        answers: vec![
            vec![string_return(1, ":1.42")],
            vec![path_return(
                2,
                "/org/freedesktop/systemd1/unit/cli_2dgit_2eservice",
            )],
            vec![variant_return(3, b's', "deactivating")],
            vec![error_return(4, NO_SUCH_UNIT, "not loaded")],
        ],
    };
    serve_bus(listener, script, sender);
    let mut bus: Bus = Bus::connect(socket.as_path(), Duration::from_secs(10)).expect("connected");
    assert_eq!(
        bus.active_state("cli-git.service"),
        Ok(Some(String::from("deactivating")))
    );
    assert_eq!(bus.active_state("cli-git.socket"), Ok(None));
    let (_auth, calls) = receiver.recv().expect("seen");
    let property: Target<'_> = Target {
        destination: MANAGER_NAME,
        path: "/org/freedesktop/systemd1/unit/cli_2dgit_2eservice",
        interface: "org.freedesktop.DBus.Properties",
        member: "Get",
    };
    // Layouts are zbus's own now; the members called, in order, are what the exchange must show.
    let _unused = &property;
    let members: Vec<bool> = [
        b"GetUnit".as_slice(),
        b"Get".as_slice(),
        b"GetUnit".as_slice(),
    ]
    .iter()
    .enumerate()
    .map(|(at, member)| {
        return calls[at + 1].windows(member.len()).any(|window| {
            return window == *member;
        });
    })
    .collect();
    assert_eq!(members, vec![true, true, true]);
    remove(root.as_path());
}

/// What:
///  Only a missing or masked key service gives a proved absence.
/// Why:
///  An installed service can be disabled,
///  and a failed lookup leaves its status unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await manager.available("disabled.service")).toBe(true);
/// ```
#[test]
fn installed_disabled_masked_and_unreadable_services_give_different_answers() {
    use super::super::systemd_dbus_manager_calls_and_error_names::EXCHANGE_WAIT;

    let root = short_directory("files");
    let socket = root.join("bus");
    let listener = UnixListener::bind(&socket).expect("listen");
    let (sender, receiver) = std::sync::mpsc::channel();
    let script = Script {
        answers: vec![
            vec![string_return(1, ":1.42")],
            vec![string_return(2, "generated")],
            vec![string_return(3, "disabled")],
            vec![string_return(4, "masked")],
            vec![string_return(5, "masked-runtime")],
            vec![error_return(
                6,
                "org.freedesktop.DBus.Error.FileNotFound",
                "absent",
            )],
            vec![error_return(7, NO_SUCH_UNIT, "absent")],
            vec![error_return(
                8,
                "org.freedesktop.DBus.Error.AccessDenied",
                "unreadable",
            )],
            vec![string_return(9, "bad")],
        ],
    };
    serve_bus(listener, script, sender);
    let bus = Bus::connect(&socket, EXCHANGE_WAIT).expect("connected");
    let name = "zfs-load-key@pool-root.service";
    for present in [true, true, false, false, false, false] {
        assert_eq!(bus.unit_file_is_available(name), Ok(present));
    }
    assert!(matches!(
        bus.unit_file_is_available(name),
        Err(CallError::Manager { .. })
    ));
    assert!(matches!(
        bus.unit_file_is_available(name),
        Err(CallError::Malformed(_))
    ));
    let (_auth, calls) = receiver.recv().expect("the listener saw every call");
    for call in calls.iter().skip(1) {
        for text in ["GetUnitFileState", name] {
            assert!(
                call.windows(text.len())
                    .any(|part| return part == text.as_bytes())
            );
        }
    }
    remove(&root);
}

/// A peer that answers `Hello`,
/// reads the next call,
/// answers it after `delay` (never,
/// when it has no `answer`) and then holds the
///  connection open for `hold`.
fn serve_after_hello(
    listener: UnixListener,
    delay: Duration,
    answer: Option<Vec<u8>>,
    hold: Duration,
) {
    std::thread::spawn(move || {
        let (mut stream, _) = accept_and_authenticate(&listener);
        let hello = read_call(&mut stream);
        stream
            .write_all(&answering(string_return(1, ":1.42"), serial_of(&hello)))
            .expect("the answer to hello");
        let call = read_call(&mut stream);
        std::thread::sleep(delay);
        if let Some(bytes) = answer {
            let _written = stream.write_all(&answering(bytes, serial_of(&call)));
        }
        std::thread::sleep(hold);
    });
}

/// A call that gets no answer within the time it was given fails as a timeout within that time,
/// whatever time the connection
///  was given;
/// a silent bus is not a refused or a broken connection.
#[test]
fn a_call_is_bounded_by_the_time_it_was_given_and_a_timeout_is_told_apart() {
    let root = short_directory("within-bound");
    let socket = root.join("bus");
    let listener = UnixListener::bind(&socket).expect("listen");
    let wait: Duration = Duration::from_millis(300);
    let patience: Duration = Duration::from_secs(10);
    // The bus holds the connection for ten minutes without answering: a call that is not bounded by the time it was given
    // hangs, and the per-test limit reports it; a call that is bounded ends as a timeout, which only the bound produces.
    serve_after_hello(listener, patience, None, Duration::from_secs(600));
    let mut bus: Bus = Bus::connect(socket.as_path(), patience).expect("connected");
    bus.within(wait);
    assert_eq!(bus.stop_unit("cli-git.socket"), Err(CallError::TimedOut));
    remove(root.as_path());
}

/// The time given to the calls that follow replaces what was left of the connection's own,
/// so a phase that was slow does not
///  make the next one fail.
#[test]
fn a_new_time_replaces_what_was_left_of_the_connections() {
    let root = short_directory("within-extends");
    let given: Duration = Duration::from_millis(200);
    let spent: Duration = given * 2;
    let patience: Duration = Duration::from_secs(10);
    // The control: without a new time, a call made after the connection's time is spent times out.
    // The connection is given `patience` and then its own time with `within`, because the time of a connect also bounds the
    //  handshake and `Hello`, and under a loaded suite those two took longer than 200 ms, so the control failed as
    //  "connected: TimedOut" (`a_new_time_replaces_what_was_left_of_the_connections`, the suite of 2026-11-10).
    let control_socket = root.join("control");
    serve_after_hello(
        UnixListener::bind(&control_socket).expect("listen"),
        Duration::ZERO,
        Some(hand_message(METHOD_RETURN, 12, &[serial_field(2)], &[])),
        Duration::from_secs(1),
    );
    let mut control: Bus = Bus::connect(control_socket.as_path(), patience).expect("connected");
    control.within(given);
    std::thread::sleep(spent);
    assert_eq!(
        control.stop_unit("cli-git.socket"),
        Err(CallError::TimedOut),
        "the connection's own time is spent"
    );
    // With a new time, the same call after the same delay succeeds.
    let socket = root.join("bus");
    serve_after_hello(
        UnixListener::bind(&socket).expect("listen"),
        Duration::ZERO,
        Some(hand_message(METHOD_RETURN, 12, &[serial_field(2)], &[])),
        Duration::from_secs(1),
    );
    let mut bus: Bus = Bus::connect(socket.as_path(), patience).expect("connected");
    bus.within(given);
    std::thread::sleep(spent);
    bus.within(patience);
    assert_eq!(bus.stop_unit("cli-git.socket"), Ok(()));
    remove(root.as_path());
}

/// An error reply comes back with the manager's name and text.
#[test]
fn an_error_reply_names_the_error() {
    let root = short_directory("error");
    let socket = root.join("bus");
    let listener = UnixListener::bind(&socket).expect("listen");
    let (sender, _receiver) = std::sync::mpsc::channel();
    let mut body: Vec<u8> = Vec::new();
    body.extend(9u32.to_le_bytes());
    body.extend(b"not found\0");
    let error: Vec<u8> = hand_message(
        ERROR,
        12,
        &[
            hand_field(
                FIELD_ERROR_NAME,
                b's',
                "org.freedesktop.systemd1.NoSuchUnit",
            ),
            serial_field(2),
            vec![FIELD_SIGNATURE, 1, b'g', 0, 1, b's', 0],
        ],
        &body,
    );
    serve_bus(
        listener,
        Script {
            answers: vec![vec![string_return(1, ":1.42")], vec![error]],
        },
        sender,
    );
    let mut bus: Bus = Bus::connect(socket.as_path(), Duration::from_secs(10)).expect("connected");
    assert_eq!(
        bus.stop_unit("x.socket"),
        Err(CallError::Manager {
            name: String::from("org.freedesktop.systemd1.NoSuchUnit"),
            text: String::from("not found")
        })
    );
    remove(root.as_path());
}

/// A refused authentication,
/// a socket nobody listens on,
/// and a bus that never answers are told apart,
/// the last within
///  the bound.
#[test]
fn refusals_missing_sockets_and_silence_are_told_apart() {
    let root = short_directory("refused");
    let socket = root.join("bus");
    let listener = UnixListener::bind(&socket).expect("listen");
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("a client");
        let mut one: [u8; 1] = [0];
        let mut seen: Vec<u8> = Vec::new();
        while !seen.ends_with(b"\r\n") {
            stream.read_exact(&mut one).expect("bytes");
            seen.push(one[0]);
        }
        stream.write_all(b"REJECTED EXTERNAL\r\n").expect("reject");
    });
    assert!(matches!(
        Bus::connect(socket.as_path(), Duration::from_secs(10)),
        Err(CallError::Authentication(_))
    ));
    assert!(matches!(
        Bus::connect(root.join("nobody").as_path(), Duration::from_secs(10)),
        Err(CallError::Connection(_))
    ));
    let silent = root.join("silent");
    let quiet_listener = UnixListener::bind(&silent).expect("listen");
    // The silent peer holds its end until the connect has ended, so only the bound of the connect can end it.
    let (release, held) = std::sync::mpsc::channel::<()>();
    let holder = std::thread::spawn(move || {
        let (stream, _) = quiet_listener.accept().expect("a client");
        let _released = held.recv();
        drop(stream);
    });
    let wait: Duration = Duration::from_millis(300);
    assert!(Bus::connect(silent.as_path(), wait).is_err());
    release.send(()).expect("the holder lets go");
    holder.join().expect("holder");
    remove(root.as_path());
}

/// A stop that spares the units requiring the stopped one names the job mode that says so,
/// and the plain stop keeps `replace`.
#[test]
fn a_stop_that_spares_the_dependent_units_names_the_mode_that_ignores_dependencies() {
    let root = short_directory("stop-alone");
    let socket = root.join("bus");
    let listener = UnixListener::bind(&socket).expect("listen");
    let (sender, receiver) = std::sync::mpsc::channel();
    let script: Script = Script {
        answers: vec![
            vec![string_return(1, ":1.42"), name_acquired()],
            vec![hand_message(METHOD_RETURN, 12, &[serial_field(2)], &[])],
            vec![hand_message(METHOD_RETURN, 13, &[serial_field(3)], &[])],
        ],
    };
    serve_bus(listener, script, sender);
    let mut bus: Bus = Bus::connect(socket.as_path(), Duration::from_secs(10)).expect("connected");
    bus.stop_unit("a.socket").expect("stopped");
    bus.stop_unit_alone("b.socket").expect("stopped alone");
    let (auth, calls) = receiver.recv().expect("seen");
    assert_eq!(
        auth,
        the_identity_line_of_this_account(),
        "a connection tells the bus who it is: `AUTH EXTERNAL` and this account's user id in hexadecimal"
    );
    // The layout of each call is zbus's own now; what the exchange must show is the member, the unit and the job mode of each call.
    let shows = |call: &[u8], words: [&str; 3]| -> bool {
        return words.iter().all(|word| {
            return call.windows(word.len()).any(|window| {
                return window == word.as_bytes();
            });
        });
    };
    assert!(shows(
        calls[1].as_slice(),
        ["StopUnit", "a.socket", "replace"]
    ));
    assert!(shows(
        calls[2].as_slice(),
        ["StopUnit", "b.socket", "ignore-dependencies"]
    ));
    assert!(
        !shows(
            calls[1].as_slice(),
            ["StopUnit", "a.socket", "ignore-dependencies"]
        ),
        "the plain stop must keep `replace`"
    );
    remove(root.as_path());
}

/// A bus that accepts the connection and then says nothing at all ends the whole exchange,
/// handshake included,
/// at the deadline.
#[test]
fn a_bus_that_accepts_and_never_answers_ends_at_the_deadline() {
    let root = short_directory("never-answers");
    let path = root.join("bus");
    let listener = std::os::unix::net::UnixListener::bind(&path).expect("bound");
    let holder = std::thread::spawn(move || {
        let (stream, _) = listener.accept().expect("accepted");
        std::thread::sleep(Duration::from_secs(4));
        drop(stream);
    });
    let wait = Duration::from_secs(1);
    let began = Instant::now();
    let result = Bus::connect(path.as_path(), wait);
    let elapsed = began.elapsed();
    assert!(
        matches!(result, Err(CallError::TimedOut)),
        "expected a timeout, got {:?}",
        result.as_ref().err()
    );
    assert!(
        elapsed >= wait && elapsed < wait + Duration::from_millis(500),
        "ended after {elapsed:?} for a deadline of {wait:?}"
    );
    holder.join().expect("holder");
}

/// The client speaks through `zbus` (the owner,
/// 2026-11-07:
/// "zbus 6,
/// and I suppose the lack of a blocking api can be worked
///  around.")
/// and no longer writes the wire itself:
/// no socket of its own,
/// no hand-written call or reply.
///
/// What:
///  `THE_CLIENT_MODULES` names the release sources of the D-Bus client by module name:
///  the client,
///  the names the manager is reached by,
///  its failures,
///  where the session bus listens,
///  the calls a stop asks,
///  and the wire format,
///  each a module whose own name is this one or begins it on an underscore.
/// Why:
///  The ban below is about the client's module,
///  and the alpha.48 split spread that module over five more files,
///  so the scope is stated as the module's name rather than as the one file it used to be
///  (issue 6599).
///  A module name and its underscore siblings are what a move leaves alone:
///  the layout rounds carry a folder's files into the target folders their modules belong to,
///  and a path written as a prefix names nothing once that folder scatters.
///  A file of the client named without this name is one this ban does not read,
///  and `SCOPE_ANCHORS` is what fails when the scope stops reaching the client at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CLIENT_MODULES = ['systemd_dbus'];
/// ```
const THE_CLIENT_MODULES: &[&str] = &["systemd_dbus"];

/// What:
///  `THE_TREE_MODULES` is every module the client was split into,
///  which the reading of `THE_CLIENT_MODULES` must still answer for.
/// Why:
///  A name that stops matching is a scope that quietly shrank,
///  and the ban would pass over no file at all;
///  a module the split renames fails here,
///  and the round that renames it writes the new name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TREE_MODULES = ['systemd_dbus', 'systemd_dbus_failures', 'systemd_dbus_manager_calls_and_error_names', 'systemd_dbus_session_address', 'systemd_dbus_the_calls_a_stop_asks', 'systemd_dbus_wire_format'];
/// ```
const THE_TREE_MODULES: &[&str] = &[
    "systemd_dbus",
    "systemd_dbus_failures",
    "systemd_dbus_manager_calls_and_error_names",
    "systemd_dbus_session_address",
    "systemd_dbus_the_calls_a_stop_asks",
    "systemd_dbus_wire_format",
];

/// What:
///  `the_client_sources()` is every release source of the client's modules,
///  each named by its module's own file name (`systemd_dbus_wire_format.rs`) and read with its text.
/// Why:
///  The ban below is about the client,
///  and a module name is what the layout rounds' folder move leaves alone,
///  so the files are found by module name and named the same way here:
///  the excuse list and the two readings below name a module's file and never the folder it stands in.
///  A reading that named the folder would refuse the move that scatters it,
///  which is why no line here writes a folder's own name with the slash after it.
///  A module name that two files answer for is a red a reader places,
///  as the shared scan says of its own reading of module names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theClientSources = (): [string, string][] => { const found = releaseSourcesNamed(THE_CLIENT_MODULES); const unread = modulesTheScopeNoLongerReads(found, THE_TREE_MODULES); if (unread.length !== 0) throw new Error(unread.join('\n')); return found.map(([file, text]) => [`${moduleNameOf(file)}.rs`, text] as [string, string]); };
/// ```
fn the_client_sources() -> Vec<(String, String)> {
    // What: every release source whose module name is the client's or begins it on an underscore.
    // Why:  a module name is what a move leaves alone, so the client is read wherever its files stand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = releaseSourcesNamed(THE_CLIENT_MODULES);
    // ```
    let found: Vec<(String, String)> =
        release_sources_named(THE_CLIENT_MODULES).expect("the crate's release sources");
    // What: every module of the client that no file of that reading answers to.
    // Why:  a scope of nothing passes every tree, so a module that stops answering is red here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unread = modulesTheScopeNoLongerReads(found, THE_TREE_MODULES);
    // ```
    let unread: Vec<String> = modules_the_scope_no_longer_reads(found.as_slice(), THE_TREE_MODULES);
    assert!(
        unread.is_empty(),
        "these modules of the D-Bus client answer to no release file, so the ban reaches less than it \
         says:\n{}",
        unread.join("\n")
    );
    // What: each pair named by the module's own file name, which is the name the lists below spell.
    // Why:  the folder a file stands in is what a move changes and a module name is what it keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found.map(([file, text]) => [`${moduleNameOf(file)}.rs`, text]);
    // ```
    return found
        .into_iter()
        .map(|(relative, text)| {
            return (format!("{}.rs", module_name_of(relative.as_str())), text);
        })
        .collect();
}

/// What:
///  `THE_WIRE_ITSELF` is how a file writes the bus's wire format by hand:
///  a call of one of the format's two builders,
///  and a read of a socket's bytes.
/// Why:
///  The client speaks through `zbus`,
///  so a socket,
///  a call builder or a reply reader of its own is the finding,
///  and a builder is read by its name where a line spells it as a call,
///  as a path's last segment,
///  or with its types written out.
///  The client re-exports both builders under their own names,
///  which a `use` list writes without a call and the ban allows;
///  a rename of one would hide the call it makes,
///  so `THE_RENAMED_BUILDERS` refuses that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WIRE_ITSELF = { calls: ['encode_call', 'decode_reply', 'read_exact'], types: ['UnixStream'], renamed: ['encode_call as ', 'decode_reply as '] };
/// ```
const THE_WIRE_CALLS: &[&str] = &["encode_call", "decode_reply", "read_exact"];

/// What:
///  `THE_WIRE_TYPES` is the socket type the client no longer names.
/// Why:
///  A socket is named in a `use` list and in a signature as well as at a call,
///  so the type is read wherever a line writes it.
const THE_WIRE_TYPES: &[&str] = &["UnixStream"];

/// What:
///  `THE_RENAMED_BUILDERS` is the rename that would hide a builder behind another name.
/// Why:
///  A call through a renamed builder spells nothing the ban reads,
///  so the line that renames it is the finding.
const THE_RENAMED_BUILDERS: &[&str] = &["encode_call as ", "decode_reply as "];

/// What:
///  `lines_the_client_may_not_hold(sources)` is every code line of those sources that names the wire itself.
/// Why:
///  The ban is one list of findings over one scope,
///  so the three readings are joined here rather than in each control that asks what the ban found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesTheClientMayNotHold = (sources) => [...linesCallingOneOf(sources, THE_WIRE_CALLS), ...linesNamingOneOf(sources, THE_WIRE_TYPES), ...linesHoldingOneOf(sources, THE_RENAMED_BUILDERS)];
/// ```
fn lines_the_client_may_not_hold(sources: &[(String, String)]) -> Vec<HoldingLine> {
    let mut holding: Vec<HoldingLine> = lines_calling_one_of(sources, THE_WIRE_CALLS);
    holding.extend(lines_naming_one_of(sources, THE_WIRE_TYPES));
    holding.extend(lines_holding_one_of(sources, THE_RENAMED_BUILDERS));
    return holding;
}

/// What:
///  `MAY_HOLD` is the wire-format module's file,
///  each entry naming the line of the one builder it holds and the reason it writes what the client no longer does.
/// Why:
///  The format needs no socket and stays testable by bytes alone,
///  and the controls' fake bus and the fuzz target are what reach it now;
///  it is no call of the client's.
///  An entry names the module's own file and never the folder it stands in,
///  so the folder move of the layout rounds leaves this list as it is;
///  an entry whose line went fails here instead of excusing the file for ever,
///  and a second call of either builder in that file fails,
///  because the entry names one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAY_HOLD = [{ file: 'systemd_dbus_wire_format.rs', text: 'encode_call', line: '...', why: '...' }];
/// ```
const MAY_HOLD: &[MayHold] = &[
    MayHold {
        file: "systemd_dbus_wire_format.rs",
        text: "encode_call",
        line: "pub fn encode_call(",
        why: "the format a call is written in, which the controls' fake bus and the fuzz target build by hand; \
              the client itself sends none of it",
    },
    MayHold {
        file: "systemd_dbus_wire_format.rs",
        text: "decode_reply",
        line: "pub fn decode_reply(bytes: &[u8]) -> Result<Reply, CallError> {",
        why: "the same format read back, which only the controls' fake bus and the fuzz target read",
    },
];

/// What:
///  `SCOPE_ANCHORS` is the text that proves the scope still reaches the client this ban was written for.
/// Why:
///  A reading that reached nothing would pass every tree,
///  and `zbus::` is what the client speaks through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCOPE_ANCHORS = [['zbus::', 'no file of the client's module speaks through zbus any more']];
/// ```
const SCOPE_ANCHORS: &[(&str, &str)] = &[(
    "zbus::",
    "no release file of the D-Bus client's module speaks through zbus any more, so this ban reaches nothing",
)];

/// What:
///  `THE_CLIENT` is the one module's file the owner's ruling is about,
///  named as `the_client_sources()` names every file of the scope.
/// Why:
///  The module's other files may name `zbus::` and still leave the client hand-writing the wire,
///  so the client itself is checked by name among the files the scope reads,
///  and a module name is what a move leaves alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CLIENT = 'systemd_dbus.rs';
/// ```
const THE_CLIENT: &str = "systemd_dbus.rs";

#[test]
fn the_client_speaks_through_zbus_and_no_longer_writes_the_wire_itself() {
    // What: the client's release sources, each named by its module's own file name.
    // Why:  the files are found by module name, so a move that scatters the folder changes nothing here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources = theClientSources();
    // ```
    let sources: Vec<(String, String)> = the_client_sources();
    let abandoned: Vec<String> =
        anchors_the_scope_no_longer_holds(sources.as_slice(), SCOPE_ANCHORS);
    assert!(
        abandoned.is_empty(),
        "the scope reached no file holding what this ban is about:\n{}",
        abandoned.join("\n")
    );
    let holding: Vec<HoldingLine> = lines_the_client_may_not_hold(sources.as_slice());
    let unexplained: Vec<String> = lines_no_entry_excuses(holding.as_slice(), MAY_HOLD);
    assert!(
        unexplained.is_empty(),
        "the client speaks through zbus and writes no wire of its own:\n{}",
        unexplained.join("\n")
    );
    let stale: Vec<String> = entries_that_match_nothing(holding.as_slice(), MAY_HOLD);
    assert!(
        stale.is_empty(),
        "an entry names a line that no longer holds its text, so the list can only shrink:\n{}",
        stale.join("\n")
    );
    let client: &(String, String) = sources
        .iter()
        .find(|(file, _)| return file == THE_CLIENT)
        .expect("the client file is a release source of its own module");
    assert!(client.1.contains("zbus::"), "the client does not use zbus");
}

/// What:
///  Every spelling of the wire the client may not write:
///  a socket's type wherever it is named,
///  a builder called by its
///  path or with its types written out,
///  a read of a socket,
///  and a rename of a builder.
/// Why:
///  The review of release 0.6.1-alpha.50 found that other guards' substring bans missed a rename and a turbofish
///  (issue 6613),
///  and this one held the same shape.
const SPELLINGS_OF_THE_WIRE: &[&str] = &[
    "let _socket = std::os::unix::net::UnixStream::pair();",
    "fn held(socket: UnixStream) -> UnixStream { socket }",
    "let _bytes = encode_call(serial);",
    "let _bytes = crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::encode_call(serial);",
    "let _bytes = encode_call::<u8>(serial);",
    "let _ = stream.read_exact(&mut one);",
    "use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::encode_call as make_call;",
];

/// What:
///  The lines the client's module may still write:
///  the `use` list that re-exports the format under its own names,
///  and
///  the format's own two builders.
/// Why:
///  The client re-exports `decode_reply` and `encode_call` so the format has one name,
///  which writes no call,
///  and the format's own definitions are the entries `MAY_HOLD` names.
const THE_WIRE_ITSELF_TO_READ: &[(&str, &str)] = &[
    (
        "systemd_dbus.rs",
        "pub use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::talking_to_the_per_person_service_manager_over_the_session_bus::systemd_dbus_wire_format::{CallError, Reply, Target, decode_reply, encode_call};",
    ),
    ("systemd_dbus_wire_format.rs", "pub fn encode_call("),
    (
        "systemd_dbus_wire_format.rs",
        "pub fn decode_reply(bytes: &[u8]) -> Result<Reply, CallError> {",
    ),
];

/// The scan flags a socket a split carried into a receiver,
/// in every spelling of the wire,
/// and reads the format's re-export and its own two builders as no finding.
#[test]
fn the_scan_flags_a_socket_in_a_receiver_file() {
    for spelling in SPELLINGS_OF_THE_WIRE {
        let planted: Vec<(String, String)> = vec![(
            String::from("systemd_dbus_planted.rs"),
            format!("fn planted() {{\n    {spelling}\n}}\n"),
        )];
        let holding: Vec<HoldingLine> = lines_the_client_may_not_hold(planted.as_slice());
        let unexplained: Vec<String> = lines_no_entry_excuses(holding.as_slice(), MAY_HOLD);
        assert!(
            !unexplained.is_empty(),
            "{spelling} writes a wire and is a finding"
        );
    }
    for (file, line) in THE_WIRE_ITSELF_TO_READ {
        let planted: Vec<(String, String)> = vec![(String::from(*file), format!("{line}\n"))];
        assert_eq!(
            lines_no_entry_excuses(
                lines_the_client_may_not_hold(planted.as_slice()).as_slice(),
                MAY_HOLD
            ),
            Vec::<String>::new(),
            "{line} in {file} is one the ban lets stand"
        );
    }
    let second_builder: Vec<(String, String)> = vec![(
        String::from("systemd_dbus_wire_format.rs"),
        String::from(
            "fn built(serial: u32) { let _ = encode_call(serial); }\nfn built_again(serial: u32) { let _ = encode_call(serial); }\n",
        ),
    )];
    let twice: Vec<HoldingLine> = lines_the_client_may_not_hold(second_builder.as_slice());
    let excused: Vec<String> = lines_no_entry_excuses(twice.as_slice(), MAY_HOLD);
    assert_eq!(
        excused.len(),
        2,
        "a second call of a builder in the file the entry excuses fails, because the entry names one line: {excused:?}"
    );
}

/// What:
///  An address variable that names the machine's system manager answers no session bus,
///  and the stop this crate sends answers its own refusal instead of asking it.
/// Why:
///  The wrapper asks only the account's own session manager,
///  The removal's stop of a worktree's units reads its socket from an address variable nothing else checks.
///  Such a socket could be the system manager's,
///  which a person's command never asks
///  (the alpha.58 read's finding 15).
#[test]
fn an_address_that_names_the_system_bus_is_no_session_bus() {
    let runtime: &Path = Path::new("/run/user/1000");
    let system: &str = "unix:path=/run/dbus/system_bus_socket";
    assert!(
        is_the_system_bus(Path::new("/run/dbus/system_bus_socket")),
        "the machine's system bus socket is named by its own path"
    );
    assert_eq!(
        session_bus_path(Some(system), Some(runtime)),
        None,
        "an address that names the system manager is no session bus, and no route falls back to the runtime directory"
    );
    // The stop this crate sends refuses by name, before it connects.
    let refused =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_service_unit_stopped_through_the_accounts_manager::stop_the_unit(
            Path::new("/run/dbus/system_bus_socket"),
            &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_service_unit_stopped_through_the_accounts_manager::TheUnitsStop {
                unit: "a-unit.service",
                cgroup: "/user.slice/a-unit.service",
                tasks_cgroup: Path::new("/proc/1/cgroup"),
                namespace: Path::new("/proc/1/ns/mnt"),
                identity: "mnt:[4026531840]",
            },
            std::time::Duration::from_millis(1),
        );
    let refusal = refused.expect_err("the system bus is not the account's own manager");
    assert!(
        refusal.said().contains("system manager"),
        "the refusal says which manager the socket belongs to: {}",
        refusal.said()
    );
}

/// What:
///  Every name that leads to one socket answers as that socket,
///  and a name that leads elsewhere answers no.
/// Why:
///  The guard keeps a stop away from the machine's system manager,
///  and the address it reads may spell the machine's bus socket by any name that leads there:
///  this account's own `/var/run` reaching `/run`,
///  a `..` part in the middle of the name,
///  a link made anywhere,
///  and a second name the kernel gives one file.
///  The file system decides which names are one place,
///  and never the two texts
///  (`SPEC.md`,
///  "the file system decides that question and never the two texts";
///  issue 6813,
///  which is the first page's L10 and the second page's L9 of the two reads of `0.6.1-alpha.59`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theSameSocket(`${root}/var/run/dbus/system_bus_socket`, socket)).toBe(true);
/// expect(theSameSocket(`${root}/user/1000/bus`, socket)).toBe(false);
/// ```
#[test]
fn every_name_that_leads_to_one_socket_answers_as_that_socket() {
    // What: `crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture(name)` makes one empty folder for this call of this test,
    //  and the thread's own fixtures remove it however the test ends; `PathBuf` is the owned path,
    //  whose sibling `Path` only borrows one.
    // Why: every name below is made inside a folder of this test's own, so no other test's work and no place of
    //  the real machine is read.
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("the-names-one-socket-has");
    // What: the fixture's own `run/dbus` folder, standing where this machine's `/run/dbus` stands.
    let bus_folder: std::path::PathBuf = root.join("run").join("dbus");
    std::fs::create_dir_all(bus_folder.as_path()).expect("the bus folder of the fixture");
    // What: the file the guard is about, at the name the machine gives it.
    // Why: the comparison reads the file a name reaches and not what that file is, so an empty plain file stands
    //  in for the socket at its own path.
    let socket: std::path::PathBuf = bus_folder.join("system_bus_socket");
    std::fs::write(socket.as_path(), b"").expect("the stand-in socket");
    // What: `var/run` reaching `run` by a link, which is the shape this account's own `/var/run` has
    //  (`/var/run -> ../run`),
    //  and `std::os::unix::fs::symlink(target, link)` makes it with the target written first.
    // Why: a name that spells the socket through that link is one of the spellings the guard must answer as the
    //  socket itself.
    let var_folder: std::path::PathBuf = root.join("var");
    std::fs::create_dir_all(var_folder.as_path()).expect("the var folder of the fixture");
    let var_run: std::path::PathBuf = var_folder.join("run");
    std::os::unix::fs::symlink(root.join("run"), var_run.as_path()).expect("the var/run link");
    let through_var: std::path::PathBuf = var_run.join("dbus").join("system_bus_socket");
    assert!(
        the_same_socket(through_var.as_path(), socket.as_path()),
        "a name that reaches the socket through `var/run`, a link to `run`, is the same socket: {}",
        through_var.display()
    );
    // What: the same socket spelled with a `..` part, which the file system reads against the parts before it.
    let through_dot_dot: std::path::PathBuf =
        bus_folder.join("..").join("dbus").join("system_bus_socket");
    assert!(
        the_same_socket(through_dot_dot.as_path(), socket.as_path()),
        "a name with a `..` part in it is the same socket: {}",
        through_dot_dot.display()
    );
    // What: a link made anywhere at all, and a second link that leads through the first.
    let elsewhere: std::path::PathBuf = root.join("elsewhere");
    std::fs::create_dir_all(elsewhere.as_path()).expect("the elsewhere folder of the fixture");
    let a_link: std::path::PathBuf = elsewhere.join("a-link");
    std::os::unix::fs::symlink(socket.as_path(), a_link.as_path()).expect("the link to the socket");
    assert!(
        the_same_socket(a_link.as_path(), socket.as_path()),
        "a link that leads to the socket is the same socket: {}",
        a_link.display()
    );
    let a_link_to_a_link: std::path::PathBuf = elsewhere.join("a-link-to-a-link");
    std::os::unix::fs::symlink(a_link.as_path(), a_link_to_a_link.as_path())
        .expect("the link to the link");
    assert!(
        the_same_socket(a_link_to_a_link.as_path(), socket.as_path()),
        "a link on the way to the socket is the same socket: {}",
        a_link_to_a_link.display()
    );
    // What: a second name the kernel gives the one file, which no link leads from one name to the other for
    //  (`std::fs::hard_link(from, to)`).
    // Why: two names that reach one file are one place even where the file system's resolved spelling of each
    //  differs, and the kernel's own record of the file is what says so.
    let another_name: std::path::PathBuf = elsewhere.join("another-name");
    std::fs::hard_link(socket.as_path(), another_name.as_path()).expect("the second name");
    assert!(
        the_same_socket(another_name.as_path(), socket.as_path()),
        "a second name of the one file is the same socket: {}",
        another_name.display()
    );
    // What: the socket a session of this account listens on, which is not the machine's,
    //  and a name nothing stands at.
    // Why: the comparison has to be able to answer no, or the arms above prove nothing about it.
    let session_bus: std::path::PathBuf = root.join("run").join("user").join("1000").join("bus");
    std::fs::create_dir_all(session_bus.parent().expect("the user folder"))
        .expect("the user folder");
    std::fs::write(session_bus.as_path(), b"").expect("the stand-in session bus");
    assert!(
        !the_same_socket(session_bus.as_path(), socket.as_path()),
        "a socket of the session's own is not the machine's: {}",
        session_bus.display()
    );
    let nowhere: std::path::PathBuf = root.join("nowhere").join("at-all");
    assert!(
        !the_same_socket(nowhere.as_path(), socket.as_path()),
        "a name the file system cannot answer for proves nothing: {}",
        nowhere.display()
    );
    // What: the entry the callers ask, about the fixture's own socket.
    assert!(
        !is_the_system_bus(socket.as_path()),
        "the fixture's socket is not the machine's system bus socket: {}",
        socket.display()
    );
}

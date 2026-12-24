//! Log names inside a machine's shared folder and per-call tokens.

/// Import the rented action type whose word becomes part of the action log's name.
use crate::remote_machine_action_words::RentedAction;
/// Import the file handle the call token is read from.
use std::fs::File;
/// Import the `Read` trait:
/// the random bytes of the call token are read through its `read_exact` method.
use std::io::Read;

/// The prefix each action's log name begins with,
/// followed by the action word and the call token.
const ACTION_LOG_PREFIX: &str = "rented-action";
/// The prefix of the log the machine's preparation writes.
const PREPARE_LOG_PREFIX: &str = "rented-prepare";
/// The prefix of the log a rented gate call streams.
const GATE_STREAM_LOG_PREFIX: &str = "rented-gate-stream";
/// The prefix of the log the commit fetch writes.
const FETCH_LOG_PREFIX: &str = "rented-fetch";
/// How many random bytes a call token is made of,
/// printed as hex so two calls in one shared folder never share a log name.
const CALL_TOKEN_BYTES: usize = 16;

/// The word that tells one call from every other call.
pub fn call_token_of() -> String {
    let mut bytes: [u8; CALL_TOKEN_BYTES] = [0; CALL_TOKEN_BYTES];
    let mut file: File = File::open("/dev/urandom").expect("urandom opens");
    file.read_exact(&mut bytes).expect("urandom yields bytes");
    let mut token: String = String::with_capacity(CALL_TOKEN_BYTES * 2);
    for byte in bytes {
        token.push_str(&format!("{byte:02x}"));
    }
    return token;
}

/// The log one call's action writes inside the shared folder.
pub fn action_log_of(
    action: RentedAction,
    call_token: &str,
) -> String {
    return format!("{ACTION_LOG_PREFIX}-{}-{call_token}.log", action.as_str());
}

/// The log one rented gate call streams.
pub fn gate_stream_log_of(call_token: &str) -> String {
    return format!("{GATE_STREAM_LOG_PREFIX}-{call_token}.log");
}

/// The log one call's preparation writes.
pub fn prepare_log_of(call_token: &str) -> String {
    return format!("{PREPARE_LOG_PREFIX}-{call_token}.log");
}

/// The log one call's commit fetch writes.
pub fn fetch_log_of(call_token: &str) -> String {
    return format!("{FETCH_LOG_PREFIX}-{call_token}.log");
}

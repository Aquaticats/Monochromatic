//! Log names inside a machine's shared folder and per-call tokens.

use crate::remote_machine_action_words::RentedAction;
use std::fs::File;
use std::io::Read;

const ACTION_LOG_PREFIX: &str = "rented-action";
const PREPARE_LOG_PREFIX: &str = "rented-prepare";
const GATE_STREAM_LOG_PREFIX: &str = "rented-gate-stream";
const FETCH_LOG_PREFIX: &str = "rented-fetch";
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
pub fn action_log_of(action: RentedAction, call_token: &str) -> String {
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

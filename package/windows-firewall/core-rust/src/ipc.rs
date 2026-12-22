//! The CLI ↔ service protocol.
//!
//! # Why a pipe at all
//!
//! The service is the sole owner of watch-derived rules while it is running.
//! Routing watch mutations through it means one process decides what those rules
//! should be,
//! rather than two processes racing to compute the same answer.
//!
//! # Security
//!
//! The pipe's DACL grants access only to `LocalSystem` and
//! `BUILTIN\Administrators`.
//! **The ACL is the authorisation check** — an
//! unprivileged process cannot open the pipe at all,
//! so the server does not
//! impersonate callers or inspect tokens.
//! This matters:
//! an unprivileged process
//! able to instruct a LocalSystem service to write firewall rules would be a
//! privilege-escalation path,
//! and the cheapest way to not have that bug is to
//! make the conversation impossible.
//!
//! Reads do not go through the pipe.
//! Rule enumeration needs no privilege and the
//! watch list is world-readable,
//! so `wfwc watch list` and `wfwc rule list` work
//! unelevated with no service involved.
//!
//! # Framing
//!
//! A byte-mode pipe carrying length-prefixed JSON:
//! a four-byte little-endian
//! length,
//! then that many bytes of UTF-8.
//! Byte mode rather than message mode so
//! the client can be an ordinary `std::fs::File`;
//! the explicit length is what
//! makes the framing unambiguous without it.

use std::io::{
    Read,
    Write,
};

use serde::{
    Deserialize,
    Serialize,
};

use crate::error::{
    Result,
    WfwcError,
};

/// The pipe's path.
/// `\\.\pipe\` is the local machine's pipe namespace.
pub const PIPE_NAME: &str = r"\\.\pipe\wfwc";

/// Refuse to allocate for an implausible frame.
/// The largest legitimate message
/// is a sweep report over a few thousand rules,
/// comfortably inside this.
const MAX_FRAME: u32 = 16 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
pub enum Request {
    /// Liveness probe.
    /// Also how the CLI decides whether to route work to the
    /// service or do it itself.
    Ping,
    /// Reload the watch list and reconcile now.
    Sync,
    /// Report what the service is doing.
    Status,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Response {
    Pong {
        version: String,
    },
    Synced {
        added: usize,
        removed: usize,
        discovered: usize,
    },
    Status {
        watches: usize,
        rules: usize,
        last_sweep_secs_ago: Option<u64>,
    },
    Error {
        message: String,
    },
}

/// Write one length-prefixed JSON frame.
pub fn write_frame<W: Write, T: Serialize>(
    w: &mut W,
    value: &T,
) -> Result<()> {
    let body = serde_json::to_vec(value)?;
    let len = u32::try_from(body.len())
        .map_err(|_| return WfwcError::Invalid("ipc message too large".into()))?;
    w.write_all(&len.to_le_bytes())?;
    w.write_all(&body)?;
    w.flush()?;
    return Ok(());
}

/// Read one length-prefixed JSON frame.
pub fn read_frame<R: Read, T: for<'de> Deserialize<'de>>(r: &mut R) -> Result<T> {
    let mut len_bytes = [0u8; 4];
    r.read_exact(&mut len_bytes)?;
    let len = u32::from_le_bytes(len_bytes);

    if len > MAX_FRAME {
        return Err(WfwcError::Malformed {
            what: "ipc frame".into(),
            detail: format!("declared length {len} exceeds the {MAX_FRAME}-byte limit"),
        });
    }

    let mut body = vec![0u8; len as usize];
    r.read_exact(&mut body)?;
    return Ok(serde_json::from_slice(&body)?);
}

#[cfg(test)]
#[path = "ipc_tests.rs"]
mod tests;

//! The CLI ↔ service protocol.
//!
//! # Why a pipe at all
//!
//! The service is the sole owner of watch-derived rules while it is running.
//! Routing watch mutations through it means one process decides what those rules should be,
//! rather than two processes racing to compute the same answer.
//!
//! # Security
//!
//! The pipe's DACL grants access only to `LocalSystem` and `BUILTIN\Administrators`.
//! **The ACL is the authorisation check** — an unprivileged process cannot open the pipe at all,
//! so the server does not impersonate callers or inspect tokens.
//! This matters:
//! an unprivileged process able to instruct a LocalSystem service to write firewall rules would be a
//! privilege-escalation path,
//! and the cheapest way to not have that bug is to make the conversation impossible.
//!
//! Reads do not go through the pipe.
//! Rule enumeration needs no privilege and the watch list is world-readable,
//! so `wfwc rules` works unelevated with no service involved.
//!
//! # Framing
//!
//! A byte-mode pipe carrying length-prefixed JSON:
//! a four-byte little-endian length,
//! then that many bytes of UTF-8.
//! Byte mode rather than message mode so the client can be an ordinary `std::fs::File`;
//! the explicit length is what makes the framing unambiguous without it.

/// What:
///     `use std::io::{ Read, Write, };` imports `Read`,
///     `Write` from Rust's standard input/output traits and helpers.
/// Why:
///     This file needs `Read`,
///     `Write` for its job:
///     The CLI ↔ service protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node streams and `node:fs` read/write helpers.
/// ```
use std::io::{
    Read,
    Write,
};

/// What:
///     `use serde::{ Deserialize, Serialize, };` imports `Deserialize`,
///     `Serialize` from Serde's `Serialize` and `Deserialize` derive macros and traits for turning types into data formats such as JSON.
/// Why:
///     This file needs `Deserialize`,
///     `Serialize` for its job:
///     The CLI ↔ service protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.parse` and `JSON.stringify` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     The CLI ↔ service protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};

/// The pipe's path.
/// `\\.\pipe\` is the local machine's pipe namespace.
pub const PIPE_NAME: &str = r"\\.\pipe\wfwc";

/// Refuse to allocate for an implausible frame.
/// The largest legitimate message is a sweep report over a few thousand rules,
/// comfortably inside this.
const MAX_FRAME: u32 = 16 * 1024 * 1024;

/// What:
///     `pub enum Request` declares the enum `Request`,
///     used for request in this file.
/// Why:
///     It bundles the data or cases `Request` needs for this file's job:
///     The CLI ↔ service protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { kind: string; /* variants */ };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
pub enum Request {
    /// Liveness probe.
    /// Also how the CLI decides whether to route work to the service or do it itself.
    Ping,
    /// Reload the watch list and reconcile now.
    Sync,
    /// Report what the service is doing.
    Status,
}

/// What:
///     `pub enum Response` declares the enum `Response`,
///     used for response in this file.
/// Why:
///     It bundles the data or cases `Response` needs for this file's job:
///     The CLI ↔ service protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Response = { kind: string; /* variants */ };
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Response {
    /// What:
    ///     `Pong` is the `Response` variant for pong.
    /// Why:
    ///     It names one allowed case of `Response`,
    ///     so code that matches on `Response` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Pong" }
    /// ```
    Pong {
        /// What:
        ///     `version: String` holds version as an owned,
        ///     heap-allocated growable UTF-8 string `String` (its sibling `&str` is a borrowed view that does not own its bytes).
        /// Why:
        ///     It records version for `Response`;
        ///     `String` is used because the text must outlive the call that produced it,
        ///     so it owns its bytes rather than borrowing them.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// string
        /// ```
        version: String,
    },
    /// What:
    ///     `Synced` is the `Response` variant for synced.
    /// Why:
    ///     It names one allowed case of `Response`,
    ///     so code that matches on `Response` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Synced" }
    /// ```
    Synced {
        /// What:
        ///     `added: usize` holds added as an unsigned memory-sized integer `usize` (its fixed-width siblings are `u32`,
        ///     `u64`,
        ///     `i32` and `i64`).
        /// Why:
        ///     It records added for `Response`;
        ///     `usize` is used because it counts or indexes memory and matches the standard library's size type without casts.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// number
        /// ```
        added: usize,
        /// What:
        ///     `removed: usize` holds removed as an unsigned memory-sized integer `usize` (its fixed-width siblings are `u32`,
        ///     `u64`,
        ///     `i32` and `i64`).
        /// Why:
        ///     It records removed for `Response`;
        ///     `usize` is used because it counts or indexes memory and matches the standard library's size type without casts.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// number
        /// ```
        removed: usize,
        /// What:
        ///     `discovered: usize` holds discovered as an unsigned memory-sized integer `usize` (its fixed-width siblings are `u32`,
        ///     `u64`,
        ///     `i32` and `i64`).
        /// Why:
        ///     It records discovered for `Response`;
        ///     `usize` is used because it counts or indexes memory and matches the standard library's size type without casts.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// number
        /// ```
        discovered: usize,
    },
    /// What:
    ///     `Status` is the `Response` variant for status.
    /// Why:
    ///     It names one allowed case of `Response`,
    ///     so code that matches on `Response` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Status" }
    /// ```
    Status {
        /// What:
        ///     `watches: usize` holds watches as an unsigned memory-sized integer `usize` (its fixed-width siblings are `u32`,
        ///     `u64`,
        ///     `i32` and `i64`).
        /// Why:
        ///     It records watches for `Response`;
        ///     `usize` is used because it counts or indexes memory and matches the standard library's size type without casts.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// number
        /// ```
        watches: usize,
        /// What:
        ///     `rules: usize` holds rules as an unsigned memory-sized integer `usize` (its fixed-width siblings are `u32`,
        ///     `u64`,
        ///     `i32` and `i64`).
        /// Why:
        ///     It records rules for `Response`;
        ///     `usize` is used because it counts or indexes memory and matches the standard library's size type without casts.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// number
        /// ```
        rules: usize,
        /// What:
        ///     `last_sweep_secs_ago: Option<u64>` holds last sweep secs ago as an optional value `Option<u64>` that is either present or absent (Rust's explicit nullable wrapper around a fixed-width integer `u64` (its siblings include `usize` and the other signed or unsigned widths);
        ///     a sibling would be a bare nullable pointer or sentinel value).
        /// Why:
        ///     It records last sweep secs ago for `Response`;
        ///     `Option<u64>` is used because the value may genuinely be absent,
        ///     and the ``Option<u64>`` type forces every reader to check before using it;
        ///     the value mirrors a Windows API code or counter whose width is fixed at `u64`.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// number | undefined
        /// ```
        last_sweep_secs_ago: Option<u64>,
    },
    /// What:
    ///     `Error` is the `Response` variant for error.
    /// Why:
    ///     It names one allowed case of `Response`,
    ///     so code that matches on `Response` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Error" }
    /// ```
    Error {
        /// What:
        ///     `message: String` holds message as an owned,
        ///     heap-allocated growable UTF-8 string `String` (its sibling `&str` is a borrowed view that does not own its bytes).
        /// Why:
        ///     It records message for `Response`;
        ///     `String` is used because the text must outlive the call that produced it,
        ///     so it owns its bytes rather than borrowing them.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// string
        /// ```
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

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `ipc.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "ipc_tests.rs"]
mod tests;

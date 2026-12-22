//! What:
//! `wfwc` target parsing turns what a person typed into a port,
//! program or folder.
//! Why:
//! Every command that accepts a target needs the same three accepted forms.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseTarget(text: string): Target;
//! ```

/// What:
/// imports `PathBuf`,
/// the owned growable filesystem path type whose sibling `Path` is a borrowed path slice.
/// Why:
/// `Target::parse` builds a path from user text and may canonicalize it,
/// which needs an owned buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PathBuf } from 'std/path';
/// ```
use std::path::PathBuf;

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// parsing either returns a target or one error explaining the accepted forms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no import: failures throw Error.
/// ```
use wfwc_core::Result;

/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `Invalid` variant carries user-facing text.
/// Why:
/// rejected target text is a validation failure,
/// so it needs that variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;

/// What:
/// imports the protocol constants `PROTOCOL_TCP` and `PROTOCOL_UDP`,
/// the Windows IP protocol numbers for TCP and UDP.
/// Why:
/// parsing `53/udp` stores the numeric UDP protocol instead of relying on text later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROTOCOL_TCP, PROTOCOL_UDP } from './model';
/// ```
use wfwc_core::model::{
    PROTOCOL_TCP,
    PROTOCOL_UDP,
};

/// What:
/// imports `resolve_program` and `strip_verbatim`,
/// helpers that normalize a found program path and remove Windows' `\\?\` prefix.
/// Why:
/// Windows expects rules to name the resolved path without a verbatim prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveProgram, stripVerbatim } from './scanPath';
/// ```
use wfwc_core::scan_path::{
    resolve_program,
    strip_verbatim,
};

/// What:
/// `enum Target` is a tagged union of port,
/// program and folder targets.
/// Why:
/// commands must tell a port from a path before deciding which rule fields to fill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Target =
///   | { kind: 'Port'; port: number; protocol: number }
///   | { kind: 'Program'; path: string }
///   | { kind: 'Folder'; path: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// What:
    /// `Port` carries `port: u16` and `protocol: i32`;
    /// `u16` holds 0 to 65535,
    /// its wider siblings are `u32` and `u64`.
    /// Why:
    /// a network port is exactly 16 bits,
    /// so `u16` prevents values outside the range.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Port'; port: number; protocol: number }
    /// ```
    Port {
        /// What:
        /// `port: u16` is the port number;
        /// its siblings are `u32` and `u64`.
        /// Why:
        /// Windows ports are 16-bit,
        /// so the narrower type matches the valid range.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// port: number;
        /// ```
        port: u16,
        /// What:
        /// `protocol: i32` is the IP protocol number;
        /// its siblings are `u8` and `u16`.
        /// Why:
        /// Windows stores protocol as a signed 32-bit integer,
        /// so the API keeps that width.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// protocol: number;
        /// ```
        protocol: i32,
    },
    /// What:
    /// `Program` is the program-file target variant.
    /// Why:
    /// a program target names one executable rather than a folder or port.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Program'; path: string }
    /// ```
    Program(/** Holds an owned program path in a growable text buffer. */ String),
    /// What:
    /// `Folder` is the folder target variant.
    /// Why:
    /// a folder target names a directory whose programs each need a rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'Folder'; path: string }
    /// ```
    Folder(/** Holds an owned folder path in a growable text buffer. */ String),
}

/// What:
/// `impl Target` holds parsing for target text.
/// Why:
/// every command uses the same parser,
/// so the accepted forms stay identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace Target { export function parse(text: string): Target; }
/// ```
impl Target {
    /// What:
    /// `Target::parse` reads a port number,
    /// a `/tcp` or `/udp` suffix,
    /// or an existing file or folder.
    /// Why:
    /// one parser gives every command the same accepted target shapes and error hint.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parse(text: string): Target;
    /// ```
    pub fn parse(text: &str) -> Result<Self> {
        // What: `match text.split_once('/')` splits once on slash; `Some((number, "tcp" | "TCP"))` maps the recognized protocol suffix and `_` covers no suffix.
        // Why: a port may carry a protocol word, while a path may contain slashes and must stay whole.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [number, protocol] = splitOnce(text, '/') ?? [text, undefined];
        // ```
        let (number, protocol) = match text.split_once('/') {
            Some((number, "tcp" | "TCP")) => (number, Some(PROTOCOL_TCP)),
            Some((number, "udp" | "UDP")) => (number, Some(PROTOCOL_UDP)),
            _ => (text, None),
        };
        // What: `if let Ok(port) = number.parse::<u16>()` uses `Ok` to test successful numeric parsing; `&& port > 0` rejects zero and `Some` below is the present option wrapper.
        // Why: only a positive number in the 16-bit port range is a port, so everything else falls through to path handling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const port = Number(number);
        // if (Number.isInteger(port) && port > 0 && port <= 65535) return { kind: 'Port', port, protocol: protocol ?? PROTOCOL_TCP };
        // ```
        if let Ok(port) = number.parse::<u16>()
            && port > 0
        {
            // What: `Ok(Self::Port { ... })` wraps the successful parse result; `protocol.unwrap_or(PROTOCOL_TCP)` falls back to TCP when the suffix was absent.
            // Why: a bare port number means TCP, matching Windows' usual port rule default.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'Port', port, protocol: protocol ?? PROTOCOL_TCP };
            // ```
            return Ok(Self::Port {
                port,
                protocol: protocol.unwrap_or(PROTOCOL_TCP),
            });
        }
        // `PathBuf::from(text)` turns the text into an owned path value for the filesystem tests below.
        let path = PathBuf::from(text);
        if path.is_dir() {
            // What: `std::fs::canonicalize(&path)?` resolves `..` and links; `&path` borrows the path read-only and `?` propagates the filesystem error.
            // Why: a folder rule must name the stable real folder, not a relative spelling.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const full = fs.realpathSync(path);
            // ```
            let full = std::fs::canonicalize(&path)?;
            // `.to_string_lossy().into_owned()` converts the returned path to text and copies it into an owned string.
            return Ok(Self::Folder(
                strip_verbatim(&full).to_string_lossy().into_owned(),
            ));
        }
        if path.is_file() {
            // `resolve_program(&path)?` borrows the path and `?` returns early when Windows cannot resolve the file.
            return Ok(Self::Program(resolve_program(&path)?));
        }
        // What: `return Err(WfwcError::Invalid(format!(...)))` builds the failure variant with owned text; `{text:?}` prints the quoted input.
        // Why: the person needs to see what was rejected and the three forms that would work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`${JSON.stringify(text)} is not a port, a program or a folder\nhint: ...`);
        // ```
        return Err(WfwcError::Invalid(format!(
            "{text:?} is not a port, a program or a folder\n\
             hint: a port looks like 22, 6739/tcp or 53/udp; a path must exist on this computer"
        )));
    }
}

/// What:
/// `mod tests` attaches the separate target test file to this module only in test builds.
/// Why:
/// keeping tests in a sidecar keeps this production file small while still testing its parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tests live in a sibling file.
/// ```
#[cfg(test)]
#[path = "target_tests.rs"]
mod tests;

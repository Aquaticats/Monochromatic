#![allow(dead_code)]
//! What:
//!     Reads the UTM calls the stand-in `utmctl` recorded.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use crate::Sandbox;
/// Import a type the helpers in this module use.
use std::fs;

/// Read the calls the stand-in `utmctl` recorded.
pub(crate) fn recorded_utm_calls(sandbox: &Sandbox) -> Vec<String> {
    let text: String = fs::read_to_string(sandbox.utm_calls.as_path()).unwrap_or_default();
    return text.lines().map(str::to_owned).collect();
}

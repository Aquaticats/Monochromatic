#![allow(dead_code)]
//! What:
//!     Reads the current moment as milliseconds since 1970 and as an ISO timestamp.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use jiff::Timestamp;
/// Import a type the helpers in this module use.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Milliseconds since 1970 of the current moment.
pub(crate) fn now_ms() -> i64 {
    let span = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock must be after 1970");
    return i64::try_from(span.as_millis()).expect("the clock must fit in milliseconds");
}

/// Format the current moment as an ISO timestamp with milliseconds.
pub(crate) fn iso_now() -> String {
    let instant = Timestamp::from_millisecond(now_ms()).expect("moment must be in range");
    return instant.strftime("%Y-%m-%dT%H:%M:%S.%3fZ").to_string();
}

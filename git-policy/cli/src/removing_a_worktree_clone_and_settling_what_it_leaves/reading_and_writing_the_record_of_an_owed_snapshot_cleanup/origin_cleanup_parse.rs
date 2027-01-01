//! What:
//!  Reading an origin cleanup record's bytes back:
//!  the header line,
//!  then the keys in the grammar's order,
//!  with each state's lines required or forbidden by the state beside them.
//! Why:
//!  The reader refuses rather than repairs,
//!  because a record that does not read is the only evidence of what the cleanup owes
//!  (`doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
//!  "The lines,
//! the encodings and the order the reader requires").
//!  A key outside the list,
//!  a key out of order,
//!  a repeated key,
//!  a line that does not parse,
//!  and a missing key the state does not excuse each refuse the whole record,
//!  and nothing is read as a partial record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const record = parseRecord(bytes); // throws CleanupRefusal
//! ```

use super::origin_cleanup_bounds::{
    ORIGIN_CLEANUP_MAXIMUM_BYTES,
    field_maximum_bytes,
};
use super::origin_cleanup_parse_the_record::the_record;
use super::origin_cleanup_record::OriginCleanupRecord;
use super::origin_cleanup_refusal::{
    CleanupRefusal,
    CleanupRefusalCause,
};
use super::origin_cleanup_words::{
    ORIGIN_CLEANUP_HEADER,
    ORIGIN_CLEANUP_KEYS_IN_ORDER,
};

/// What:
///  One record's bytes as its value,
///  with every rule the grammar holds checked.
/// Why:
///  The look destroys a snapshot on this record's word,
///  so the bytes are read whole and the identity lines are required:
///  a record missing one of them could name a snapshot without the dataset that proves it.
///
/// # Throws
/// The key,
/// the line or the state that refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = parseCleanupRecord(bytes);
/// ```
pub fn parse_the_record(bytes: &[u8]) -> Result<OriginCleanupRecord, CleanupRefusal> {
    if bytes.len() as u64 > ORIGIN_CLEANUP_MAXIMUM_BYTES {
        return Err(CleanupRefusal::of(
            CleanupRefusalCause::Oversized,
            format!(
                "{} bytes where the bound is {}",
                bytes.len(),
                ORIGIN_CLEANUP_MAXIMUM_BYTES
            ),
        ));
    }
    let text: &str = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => {
            return Err(CleanupRefusal::of(
                CleanupRefusalCause::NotCanonical,
                error.to_string(),
            ));
        }
    };
    let mut region: &str = text;
    let first: &str = take_line(&mut region)?;
    if first != ORIGIN_CLEANUP_HEADER {
        return Err(CleanupRefusal::at(
            CleanupRefusalCause::NotCanonical,
            "header",
            String::from(first),
        ));
    }
    let mut held: Vec<(&str, &str)> = Vec::with_capacity(ORIGIN_CLEANUP_KEYS_IN_ORDER.len());
    while !region.is_empty() {
        let line: &str = take_line(&mut region)?;
        let Some((key, value)) = line.split_once('=') else {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::NotCanonical,
                "record",
                String::from(line),
            ));
        };
        if !ORIGIN_CLEANUP_KEYS_IN_ORDER.contains(&key) {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::UnknownKey,
                key,
                String::from("the grammar holds no such key"),
            ));
        }
        let widest: usize = field_maximum_bytes(key).unwrap_or(0);
        if value.len() > widest {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::FieldTooWide,
                key,
                String::from(value),
            ));
        }
        held.push((key, value));
    }
    return the_record(&held);
}

/// One line of the region and the region after it,
/// refused when the region holds no line at all.
fn take_line<'a>(region: &mut &'a str) -> Result<&'a str, CleanupRefusal> {
    let Some(end) = region.find('\n') else {
        return Err(CleanupRefusal::of(
            CleanupRefusalCause::EndsEarly,
            String::from(*region),
        ));
    };
    let line: &'a str = &region[..end];
    *region = &region[end + 1..];
    return Ok(line);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "origin_cleanup_parse_tests.rs"]
mod tests;

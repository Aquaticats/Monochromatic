//! What:
//!  Text operations with the exact semantics of the JavaScript built-ins the incumbent
//!       applies to strings it shares with the native wrapper.
//! Why:
//!  Durable strings such as process birth identities are produced by `.trim()` in the incumbent;
//!  the native wrapper must produce byte-identical strings,
//!  and Rust's `str::trim` uses a different whitespace set (it trims U+0085 and keeps U+FEFF).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! text.trim()
//! ```

/// What:
///  The positive safe integer an all-digit text spells,
///  or nothing.
/// Why:
///   Leading zeros read as `Number` reads them;
///  an empty text,
///  a zero,
///  a non-digit or a value beyond 2^53 - 1 is no number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^[0-9]+$/.test(text) && Number.isSafeInteger(Number(text)) && Number(text) > 0 ? Number(text) : undefined
/// ```
pub fn decimal_attempt(text: &str) -> Option<i64> {
    if text.is_empty() || !text.as_bytes().iter().all(u8::is_ascii_digit) {
        return None;
    }
    let value: i64 = text.parse::<i64>().ok()?;
    if !(1..=crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::MAX_SAFE_INTEGER).contains(&value) {
        return None;
    }
    return Some(value);
}

/// The whitespace table stays out of the release executable.
#[cfg(test)]
#[path = "text_operations_like_javascript_tests.rs"]
mod tests;

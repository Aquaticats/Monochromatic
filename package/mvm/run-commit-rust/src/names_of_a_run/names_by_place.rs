//! What:
//!     Machine,
//!     template and named-template names cut to one place's limits.
//! Why:
//!     Each provider side hands in its own limits;
//!     this crate names no provider.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/run-commit-name-words.ts
//! ```

/// Import one place's limits.
use super::place_name_limits::PlaceNameLimits;
/// Import the word cut,
/// head fallback and UTF-16 slice helpers.
use super::words::{
    head_within,
    js_slice_prefix,
    js_utf16_len,
};
/// Import the digest helper.
use crate::sha256_text::sha256_hex_of_parts;

/// What:
///     `fn machine_name_head_for(limits: &PlaceNameLimits, words: &str) -> String`
///     cuts words to the room left by the random suffix.
/// Why:
///     The machine name must fit its place before the random digits are added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineNameHeadFor({ limits, words }: { limits: PlaceNameLimits; words: string }): string
/// ```
pub fn machine_name_head_for(
    limits: &PlaceNameLimits,
    words: &str,
) -> String {
    let suffix_length = 2 + limits.machine_random_hex_digits;
    return head_within(
        words,
        limits.machine_name_max_chars as i64 - suffix_length as i64,
    );
}

/// What:
///     `fn machine_name_for(limits: &PlaceNameLimits, words: &str, random_bytes: &[u8]) -> String`
///     builds one machine name with `-e` and the hexadecimal random digits.
/// Why:
///     Two concurrent runs get different machine names within the place's limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineNameFor({ limits, words }: { limits: PlaceNameLimits; words: string }): string
/// ```
pub fn machine_name_for(
    limits: &PlaceNameLimits,
    words: &str,
    random_bytes: &[u8],
) -> String {
    let mut hex = String::with_capacity(random_bytes.len() * 2);
    for byte in random_bytes {
        hex.push_str(format!("{byte:02x}").as_str());
    }
    let random = js_slice_prefix(hex.as_str(), limits.machine_random_hex_digits);
    let head = machine_name_head_for(limits, words);
    return format!("{head}-e{random}");
}

/// What:
///     `fn template_name_for(limits: &PlaceNameLimits, words: &str, digest: &str) -> String`
///     builds one template name from words and the worktree digest.
/// Why:
///     The same worktree finds its template again and another worktree never does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function templateNameFor({ digest, limits, words }: { digest: string; limits: PlaceNameLimits; words: string }): string
/// ```
pub fn template_name_for(
    limits: &PlaceNameLimits,
    words: &str,
    digest: &str,
) -> String {
    let digest_part = js_slice_prefix(digest, limits.template_hash_hex_digits);
    let suffix = format!("-{digest_part}");
    let budget = limits.template_name_max_chars as i64 - js_utf16_len(suffix.as_str()) as i64;
    let head = head_within(words, budget);
    return format!("{head}{suffix}");
}

/// What:
///     `fn named_template_name_for(limits: &PlaceNameLimits, name: &str) -> String`
///     shortens a caller's `--name` to fit one place.
/// Why:
///     A long name keeps whole words and a digest of the full name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedTemplateNameFor({ limits, name }: { limits: PlaceNameLimits; name: string }): string
/// ```
pub fn named_template_name_for(
    limits: &PlaceNameLimits,
    name: &str,
) -> String {
    if js_utf16_len(name) <= limits.template_name_max_chars {
        return String::from(name);
    }
    let digest = js_slice_prefix(
        sha256_hex_of_parts(&[name]).as_str(),
        limits.template_hash_hex_digits,
    );
    let suffix = format!("-{digest}");
    let budget = limits.template_name_max_chars as i64 - js_utf16_len(suffix.as_str()) as i64;
    let head = head_within(name, budget);
    return format!("{head}{suffix}");
}

//! What:
//!     Percent-encodes one URL path segment as JavaScript's encodeURIComponent does.
//! Why:
//!     Google Cloud and Amazon requests encode a project,
//!     zone or schedule the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const encode = (value: string) => encodeURIComponent(value);
//! ```

/// Import the percent encoder.
use percent_encoding::{
    AsciiSet,
    NON_ALPHANUMERIC,
    utf8_percent_encode,
};

/// Characters kept unencoded in one path segment as JavaScript's `encodeURIComponent` keeps them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEGMENT = NON_ALPHANUMERIC.delete('-_.!~*\'()');
/// ```
const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

/// Percent-encode one path segment as JavaScript's `encodeURIComponent` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encode = (value: string) => encodeURIComponent(value);
/// ```
pub(crate) fn encode_component(value: &str) -> String {
    return utf8_percent_encode(value, PATH_SEGMENT).to_string();
}

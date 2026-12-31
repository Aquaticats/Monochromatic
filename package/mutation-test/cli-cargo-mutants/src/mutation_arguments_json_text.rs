//! What:
//!  JavaScript-compatible text rendering used inside captured error messages.
//! Why:
//!  The TypeScript messages interpolate `JSON.stringify(value)` and optional values,
//!  and rejected inputs in the fixture corpus pin those bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.stringify(value); value ?? 'undefined'
//! ```

/// What:
///  Render an optional text as the TypeScript template interpolation did.
/// Why:
///  The campaign option messages print `undefined` for an absent value and the raw text otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value)
/// ```
pub fn optional_text(value: Option<&str>) -> &str {
    return match value {
        Some(text) => text,
        None => "undefined",
    };
}

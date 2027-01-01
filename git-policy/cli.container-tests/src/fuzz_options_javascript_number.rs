//! What:
//!  The ECMAScript string-to-number conversion used for `--seconds-per-target`.
//! Why:
//!  The TypeScript option parser applies `Number(text)`,
//!  which accepts leading and trailing whitespace,
//!  hexadecimal,
//!  binary and octal spellings,
//!  an exponent and a trailing decimal point,
//!  while invalid spellings and NaN share one rejection path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Number(text);
//! ```

/// What:
///  `javascript_number_to_f64` converts text the way `Number(text)` does,
///  returning `None` for `NaN`.
/// Why:
///  The option parser checks whole-number bounds after this conversion,
///  so invalid spellings and `NaN` share one rejection path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function javascriptNumberToF64(text: string): number | undefined {
///   const value = Number(text);
///   return Number.isNaN(value) ? undefined : value;
/// }
/// ```
pub(crate) fn javascript_number_to_f64(text: &str) -> Option<f64> {
    let value: f64 = monochromatic_javascript_text::parse_javascript_number(text);
    if value.is_nan() {
        return None;
    }
    return Some(value);
}

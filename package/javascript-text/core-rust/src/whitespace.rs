//! What:
//!  The whitespace `String.prototype.trim`,
//!  `trimStart` and `trimEnd` remove.
//! Why:
//!  Rust's `char::is_whitespace` includes U+0085 (NEL) and excludes U+FEFF (the byte-order mark),
//!  while ECMAScript's `WhiteSpace` and `LineTerminator` do the reverse for those two.
//!  Every trim of a ported TypeScript program must use this set.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! text.trim(); text.trimStart(); text.trimEnd();
//! ```

/// What:
///  Whether one character is ECMAScript `WhiteSpace` or `LineTerminator`.
/// Why:
///  `String.prototype.trim`,
///  `trimStart` and `trimEnd` remove exactly this set,
///  and `trim_matches` takes a named predicate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^[\t\n\u000B\f\r \u00A0\u1680\u2000-\u200A\u2028\u2029\u202F\u205F\u3000\uFEFF]$/.test(character);
/// ```
pub fn is_javascript_whitespace(character: char) -> bool {
    let _ = character;
    todo!("the implementation lands after the red test run");
}

/// What:
///  Remove leading and trailing ECMAScript whitespace,
///  as `String.prototype.trim` does.
/// Why:
///  Shared strings must be trimmed exactly as JavaScript trims them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim();
/// ```
pub fn trim_javascript(text: &str) -> &str {
    let _ = text;
    todo!("the implementation lands after the red test run");
}

/// What:
///  Remove leading ECMAScript whitespace,
///  as `String.prototype.trimStart` does.
/// Why:
///  Line readers strip indentation before they compare a line's first word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trimStart();
/// ```
pub fn trim_javascript_start(text: &str) -> &str {
    let _ = text;
    todo!("the implementation lands after the red test run");
}

/// What:
///  Remove trailing ECMAScript whitespace,
///  as `String.prototype.trimEnd` does.
/// Why:
///  Git output and PID file text are trimmed at the end before the rest is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trimEnd();
/// ```
pub fn trim_javascript_end(text: &str) -> &str {
    let _ = text;
    todo!("the implementation lands after the red test run");
}

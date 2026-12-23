//! What:
//!  Path resolution and the JavaScript-number parsing the reference program uses for its text options.
//! Why:
//!  Both the program and the scratch root resolve relative paths the way `node:path` does,
//!  and numeric flags accept the same Number text as the existing command line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { resolve } from 'node:path';
//! const samples = Number(values.samples);
//! ```

/// What:
///  `Path` and `PathBuf` represent borrowed and owned file-system paths.
/// Why:
///  Options arrive as text and are joined or resolved as paths before use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { string } from 'node:path';
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// What:
///  Resolve a path against the current directory and normalize its `.` and `..` segments.
/// Why:
///  The reference `path.resolve` returns an absolute normalized path without requiring the target to exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return resolve(value);
/// ```
pub fn resolve_path(value: &Path) -> Result<PathBuf, crate::measure_git_error::MeasureGitError> {
    // What: `absolute` starts from the value when absolute, otherwise from the current directory.
    // Why:  `resolve` never returns a relative path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = isAbsolute(value) ? value : join(process.cwd(), value);
    // ```
    let absolute: PathBuf = if value.is_absolute() {
        value.to_path_buf()
    } else {
        // What: `current_dir()` reads this process's directory without changing it.
        // Why:  a relative option path is resolved from the caller's directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.cwd()
        // ```
        let current: PathBuf = std::env::current_dir()?;
        current.join(value)
    };
    // What: `normalized` collects one output component per normalized segment.
    // Why:  `.` is dropped and `..` removes the previous normal component exactly once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: string[] = [];
    // ```
    let mut normalized: Vec<Component<'_>> = Vec::new();
    for component in absolute.components() {
        // What: Match each path segment to keep or drop it.
        // Why:  the resulting path has no `.` or leftover `..` segments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const part of value.split('/')) { ... }
        // ```
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                // What: Remove a previous normal segment when one exists.
                // Why:  a parent segment cancels the segment before it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (parts.length > 0 && parts.at(-1) !== '..') parts.pop();
                // ```
                match normalized.last() {
                    Some(Component::Normal(_)) => {
                        let _removed: Option<Component<'_>> = normalized.pop();
                    }
                    _ => normalized.push(component),
                }
            }
            // What: Keep root, prefix and normal components in order.
            // Why:  those segments are what makes the path absolute and names its target.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // parts.push(part);
            // ```
            Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
                // `push` owns the component reference for the rebuild below.
                normalized.push(component);
            }
        }
    }
    // What: `resolved` rebuilds a path from the remaining components.
    // Why:  callers receive a normalized absolute path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parts.join('/');
    // ```
    let mut resolved: PathBuf = PathBuf::new();
    for component in normalized {
        // `push` appends one normalized segment.
        resolved.push(component.as_os_str());
    }
    return Ok(resolved);
}

/// What:
///  Parse a text value the way the reference `Number(text)` conversion does for integer flags.
/// Why:
///  Both `--samples`,
///  `--files`,
///  `--new-files` and `--pause` read their value through Number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberValue(text: string): number { return Number(text); }
/// ```
pub fn parse_js_number(text: &str) -> f64 {
    // What: `trimmed` removes surrounding whitespace before decimal parsing.
    // Why:  JavaScript Number ignores leading and trailing spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = text.trim();
    // ```
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        // What: `0.0` is the Number value of an empty or space-only string.
        // Why:  `Number('')` is 0 rather than an error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        return 0.0;
    }
    // What: Handle the two hexadecimal prefixes Number accepts for unsigned integers.
    // Why:  `Number('0x10')` returns 16 like decimal text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hex = /^0[xX][0-9a-fA-F]+$/.test(trimmed);
    // ```
    let hex_text: Option<&str> = trimmed
        .strip_prefix("0x")
        .or_else(|| { return trimmed.strip_prefix("0X"); });
    if let Some(digits) = hex_text {
        // What: Parse the unsigned hexadecimal digits as a 128-bit count.
        // Why:  `u128` matches the integer family the reference accepts before checking the range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return parseInt(digits, 16);
        // ```
        return match u128::from_str_radix(digits, 16) {
            Ok(value) => value as f64,
            Err(_invalid) => f64::NAN,
        };
    }
    // What: Parse decimal, Infinity and NaN text through Rust's floating-point parser.
    // Why:  the recognized forms carry the values JavaScript's Number returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(trimmed);
    // ```
    return match trimmed.parse::<f64>() {
        Ok(value) => value,
        Err(_invalid) => f64::NAN,
    };
}

/// What:
///  Format a finite number the way JavaScript `String(number)` writes an integer option or random value.
/// Why:
///  Error messages and the edit line print numbers without Rust's forced decimal point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return String(value);
/// ```
pub fn format_js_number(value: f64) -> String {
    if value.is_nan() {
        // What: `String::from("NaN")` keeps the JavaScript spelling of a non-number.
        // Why:  error sentences can mention an out-of-range numeric text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'NaN';
        // ```
        return String::from("NaN");
    }
    if value == f64::INFINITY {
        // `String::from` owns the word for positive infinity.
        return String::from("Infinity");
    }
    if value == f64::NEG_INFINITY {
        // `String::from` owns the word for negative infinity.
        return String::from("-Infinity");
    }
    if value == 0.0 {
        // What: JavaScript prints both signed zeroes as `0`.
        // Why:  a negative zero count or pause prints without a sign.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '0';
        // ```
        return String::from("0");
    }
    if value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_992.0 {
        // What: Cast an exact integral number to a 64-bit signed integer.
        // Why:  `i64` prints whole numbers without a fractional part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return String(Math.trunc(value));
        // ```
        return format!("{}", value as i64);
    }
    // What: Format a fractional value with Rust's shortest decimal form.
    // Why:  short decimals such as 0.5 match String(number).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return String(value);
    // ```
    return format!("{value}");
}

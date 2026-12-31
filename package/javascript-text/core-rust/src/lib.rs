//! What:
//!  The text rules of ECMAScript,
//!  so a Rust program reads and writes text as JavaScript does.
//! Why:
//!  Programs that reproduce a TypeScript tool need the same rules:
//!  which characters
//!  `String.prototype.trim` removes,
//!  what `Number(text)` answers,
//!  the order `Array.prototype.sort`
//!  compares strings in,
//!  how `JSON.stringify` quotes a string,
//!  and what `Math.min` and `Math.max`
//!  answer on NaN and negative zero.
//!  Each is stated once here,
//!  so every user gets the same answer.
//!  [The README](../README.md) lists what the crate holds and why.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `whitespace.rs`:
//!   the ECMAScript whitespace set and the three trims.
//! - `number.rs`:
//!   the `Number(text)` conversion and the safe-integer predicates.
//! - `json_string.rs`:
//!   JSON string quoting with JavaScript's escapes.
//! - `utf16_order.rs`:
//!   UTF-16 code-unit order for comparison and sorting.
//! - `math.rs`:
//!   `Math.min` and `Math.max` with NaN and signed zero.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './whitespace.ts';
//! export * from './number.ts';
//! export * from './json_string.ts';
//! export * from './utf16_order.ts';
//! export * from './math.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// JSON string quoting with the escapes `JSON.stringify` writes.
pub mod json_string;
/// `Math.min` and `Math.max`,
/// with JavaScript's NaN and signed-zero answers.
pub mod math;
/// The `Number(text)` conversion and the number predicates and spelling beside it.
pub mod number;
/// UTF-16 code-unit order,
/// as JavaScript compares and sorts strings.
pub mod utf16_order;
/// Whitespace,
/// the set `String.prototype.trim`,
/// `trimStart` and `trimEnd` remove.
pub mod whitespace;

/// Quoting a string as `JSON.stringify` does it.
pub use json_string::{
    javascript_json_string,
    push_javascript_json_string,
};
/// `Math.min` and `Math.max` as JavaScript answers them.
pub use math::{
    javascript_max,
    javascript_min,
};
/// Reading a number as `Number(text)` does it,
/// and its predicates.
pub use number::{
    MAX_SAFE_INTEGER,
    is_integer,
    is_safe_integer,
    parse_javascript_number,
    positive_safe_integer,
};
/// The order in which JavaScript sorts strings.
pub use utf16_order::{
    by_javascript_order,
    javascript_order,
    sort_javascript_order,
};
/// The trims and the set of characters they remove.
pub use whitespace::{
    is_javascript_whitespace,
    trim_javascript,
    trim_javascript_end,
    trim_javascript_start,
};

/// Tests of the answers a real Node.js run gave.
#[cfg(test)]
#[path = "javascript_answers_tests.rs"]
mod javascript_answers_tests;
/// Tests of the quoting of a string.
#[cfg(test)]
#[path = "json_string_tests.rs"]
mod json_string_tests;
/// Tests of the smaller and the larger number.
#[cfg(test)]
#[path = "math_tests.rs"]
mod math_tests;
/// Tests of the reading of a number.
#[cfg(test)]
#[path = "number_tests.rs"]
mod number_tests;
/// Tests of the order of strings.
#[cfg(test)]
#[path = "utf16_order_tests.rs"]
mod utf16_order_tests;
/// Tests of the trims.
#[cfg(test)]
#[path = "whitespace_tests.rs"]
mod whitespace_tests;

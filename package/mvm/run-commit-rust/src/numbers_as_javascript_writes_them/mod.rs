//! The JavaScript number spellings the summary lines,
//! the size line and the record text write.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `number_text_and_fixed_decimals.rs`:
//!   `String(value)` and `value.toFixed(decimals)` as JavaScript writes them.

/// Declare the file that writes numbers as JavaScript does.
mod number_text_and_fixed_decimals;

/// Re-export the JavaScript number writers:
/// the report,
/// the size line and the record text spell numbers with them.
pub(crate) use number_text_and_fixed_decimals::{
    javascript_number_text,
    javascript_to_fixed,
};

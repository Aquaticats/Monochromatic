//! What:
//!  The miner's command line defaults and its `--limit` validation.
//! Why:
//!  The reference miner rejects a zero,
//!  negative,
//!  fractional,
//!  non-numeric or unsafe limit with a `RangeError` before reading Git,
//!  and the captured error fixtures pin those messages.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit-shape-trace-generator.ts
//! const DEFAULT_COMMIT_LIMIT = 4_000;
//! function parseGeneratorOptions(argv: readonly string[]): { repository?, revision, limit };
//! ```

/// What:
///  `fmt` supplies the `Display` implementation for the option error.
/// Why:
///  The CLI prints the error name and message without a conversion helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import needed: toString is built in.
/// ```
use std::fmt;

/// What:
///  The JavaScript number rules the limit validation uses.
/// Why:
///  `Number(values.limit)` accepts whitespace and exponent spellings,
///  and `Number.isSafeInteger` sets the upper bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limit = Number(values.limit);
/// if (!Number.isSafeInteger(limit) || limit <= 0) throw new RangeError(...);
/// ```
use crate::commit_shape_js_number::safe_integer_from_text;

/// What:
///  The default number of newest non-merge commits mined.
/// Why:
///  The reference generator uses this value when `--limit` is omitted,
///  and the committed trace records its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_COMMIT_LIMIT = 4_000;
/// ```
pub const DEFAULT_COMMIT_LIMIT: &str = "4000";

/// What:
///  The default revision whose history is mined.
/// Why:
///  The reference uses `HEAD` when `--revision` is omitted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_REVISION = 'HEAD';
/// ```
pub const DEFAULT_REVISION: &str = "HEAD";

/// What:
///  The miner rejected an option value.
/// Why:
///  The reference throws `RangeError` for a bad `--limit`,
///  and the fixture records its name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new RangeError(`--limit must be a positive integer, got ${value}`);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommitShapeMinerOptionError {
    /// The pinned range error text.
    message: String,
}

/// What:
///  Build and describe an option rejection.
/// Why:
///  Fixture comparisons check the `RangeError` name and exact message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: error.name, message: error.message }
/// ```
impl CommitShapeMinerOptionError {
    /// What:
    ///  Create an option rejection carrying its message.
    /// Why:
    ///  `parse_commit_limit` is the only producer of this error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new CommitShapeMinerOptionError(message);
    /// ```
    fn new(message: String) -> CommitShapeMinerOptionError {
        return CommitShapeMinerOptionError {
            message,
        };
    }

    /// What:
    ///  The error name captured by the limit fixtures.
    /// Why:
    ///  The CLI prints the same name Node raised.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return 'RangeError';
    /// ```
    pub fn name(&self) -> &'static str {
        return "RangeError";
    }

    /// What:
    ///  The error message captured by the limit fixtures.
    /// Why:
    ///  The option tests compare it byte for byte with each fixture.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error.message;
    /// ```
    pub fn message(&self) -> &str {
        return &self.message;
    }
}

/// What:
///  Print only the rejection message.
/// Why:
///  The fixture split keeps the error name beside the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
impl fmt::Display for CommitShapeMinerOptionError {
    /// What:
    ///  Write the stored reason.
    /// Why:
    ///  `Error` displays use the message field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(this.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(&self.message);
    }
}

/// What:
///  Validate the `--limit` text as a positive safe integer.
/// Why:
///  The reference validates the parsed number before starting Git,
///  keeping the original text in the error message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseLimit(raw: string): number;
/// ```
pub fn parse_commit_limit(raw: &str) -> Result<u64, CommitShapeMinerOptionError> {
    let parsed: Option<i64> = safe_integer_from_text(raw);
    return match parsed {
        Some(limit) if limit > 0 => Ok(limit as u64),
        _ => Err(CommitShapeMinerOptionError::new(format!(
            "--limit must be a positive integer, got {raw}"
        ))),
    };
}

/// What:
///  Tests for the miner option defaults and limit validation.
/// Why:
///  The captured limit rejection fixtures and the accepted limits are checked here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // commit_shape_miner_options_tests.rs
/// ```
#[cfg(test)]
#[path = "commit_shape_miner_options_tests.rs"]
mod tests;

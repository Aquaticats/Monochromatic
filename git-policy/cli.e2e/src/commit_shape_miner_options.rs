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

git_policy_cli_container_tests::message_only_error!(
    /// The miner rejected an option value.
    ///
    /// What:
    ///  The reference throws `RangeError` for a bad `--limit`,
    ///  and the fixture records its class name and message.
    /// Why:
    ///  `parse_commit_limit` refuses a non-positive or unsafe limit before Git runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new RangeError(`--limit must be a positive integer, got ${value}`);
    /// ```
    CommitShapeMinerOptionError,
    "RangeError",
    private constructor
);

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

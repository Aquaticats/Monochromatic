//! What:
//!     Whether a present file was checked for a signature and what it names.
//! Why:
//!     An optional company cannot tell an unchecked file from a checked unsigned one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Signature = { kind: 'unchecked' } | { kind: 'unsigned' } | { kind: 'signed'; company: string };
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` store the signature state in the service state.
/// Why:
///     The state file keeps the three cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON serialization.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `Signature` says whether a file was checked and what its valid signature names.
///     Its sibling is an optional string,
///     which cannot tell a file never checked from one checked and found unsigned.
/// Why:
///     A folder scan does not pay for signatures,
///     while a checked unsigned file must not keep an older company's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Signature = { kind: 'unchecked' } | { kind: 'unsigned' } | { kind: 'signed'; company: string };
/// ```
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Signature {
    /// The signature was not looked at.
    Unchecked,
    /// The signature was checked and names no valid company.
    Unsigned,
    /// The signature is valid and names this company.
    Signed {
        /// The signing company text.
        company: String,
    },
}
/// Reading the company from a signature state.
impl Signature {
    /// What:
    ///     `company` returns the signed company text,
    ///     or `None` when unchecked or unsigned.
    /// Why:
    ///     Matching code that needs a company compares signed companies only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// company(): string | undefined
    /// ```
    pub fn company(&self) -> Option<&str> {
        // What: `match self` reads the variant without moving the value;
        //       `Some(company.as_str())` wraps a borrowed company text,
        //       and `None` is the absent variant for the other two states.
        // Why: A folder scan may leave a file unchecked, and only a signed file names a company.
        return match self {
            Signature::Signed {
                company,
            } => Some(company.as_str()),
            Signature::Unchecked | Signature::Unsigned => None,
        };
    }
}

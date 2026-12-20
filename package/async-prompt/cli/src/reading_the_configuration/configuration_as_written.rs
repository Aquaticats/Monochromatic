//! What:
//! What a configuration file may hold,
//! as types that are filled in from the file.
//! Why:
//! The types are the whole description of the format:
//! which keys there are,
//! which of them may be left out,
//! and what each of them takes.
//! `serde` does the reading and words what does not fit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WrittenConfiguration = { lines?: LineLayout[]; segments?: Record<string, WrittenSegment> };
//! type WrittenSegment = { rewrite?: WrittenRewrite; cut?: 'start' | 'end'; ... };
//! ```

/// What:
/// Import the promise of a type that it can be read.
/// `serde` is by far the most used library for turning data into types in Rust.
/// Its aim is that a type describes itself once and every format can fill it in.
/// `#[derive(Deserialize)]` above a type writes the reading code while the program is built.
/// Why:
/// Nothing here walks through a file by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as v from 'valibot';
/// ```
use serde::Deserialize;

/// What:
/// Import the object type that keeps each key of a segment table once.
/// `monochromatic-jsonc-edit` is the JSONC library of this repository.
/// `JsoncPairs` is an object as a list of its keys and values in the order they were written.
/// Why:
/// The library already reads JSONC for this repository,
/// and keeping the pairs lets the segment names stay in the order a person wrote them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsoncPairs<T> = [key: string, value: T][];
/// ```
use monochromatic_jsonc_edit::JsoncPairs;

/// What:
/// One line of the prompt as a configuration file writes it.
/// `#[serde(default)]` gives an omitted list an empty one.
/// Why:
/// A line with only a start group or only an end group is still a valid line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LineLayout = { start: string[]; end: string[] };
/// ```
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(
    deny_unknown_fields,
    expecting = "a line, which is an object with \"start\" and \"end\""
)]
pub struct LineLayout {
    /// The segments placed from the left in order.
    #[serde(default)]
    pub start: Vec<String>,
    /// The segments placed at the right edge of the last row.
    #[serde(default)]
    pub end: Vec<String>,
}

/// What:
/// Which end of an over-wide segment is removed.
/// `#[serde(rename_all = "lowercase")]` writes and reads the names as `start` and `end`.
/// Why:
/// A branch name differs at its end,
/// so the draft keeps the end by cutting the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CutEnd = 'start' | 'end';
/// ```
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CutEnd {
    /// Remove the start of the segment and keep its end.
    Start,
    /// Remove the end of the segment and keep its start.
    #[default]
    End,
}

/// What:
/// A `rewrite` as a configuration file writes it.
/// `value` is optional because a segment with one value names no value.
/// Why:
/// `gcloud` has an account and a region,
/// and the mask applies only to the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenRewrite = { value?: string; replace: string; with: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(
    deny_unknown_fields,
    expecting = "an object with \"replace\" and \"with\", and optionally \"value\""
)]
pub struct WrittenRewrite {
    /// The value of the segment the rewrite applies to,
    /// when the segment has more than one.
    pub value: Option<String>,
    /// The pattern for the text to replace.
    pub replace: String,
    /// The text to put there.
    pub with: String,
}

/// What:
/// One segment's settings as a configuration file writes them.
/// Every field may be left out,
/// because a person changes only what they name.
/// Why:
/// The shipped default fills in whatever a file leaves out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenSegment = {
///   rewrite?: WrittenRewrite;
///   cut?: CutEnd;
///   'when-folder-has'?: string[];
///   'when-folder-has-extension'?: string[];
///   'when-folder-has-folder'?: string[];
///   'when-env'?: string[];
///   run?: string[];
///   'output-pattern'?: string;
///   'unmask-account'?: boolean;
/// };
/// ```
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, expecting = "a segment, which is an object")]
pub struct WrittenSegment {
    /// A rewrite applied to the segment's value.
    pub rewrite: Option<WrittenRewrite>,
    /// Which end of an over-wide segment is removed.
    pub cut: Option<CutEnd>,
    /// File names in the folder that switch the segment on.
    /// A name starting with `!` switches it off when present.
    #[serde(rename = "when-folder-has")]
    pub when_folder_has: Option<Vec<String>>,
    /// File extensions in the folder that switch the segment on.
    /// An entry starting with `!` switches it off when present.
    #[serde(rename = "when-folder-has-extension")]
    pub when_folder_has_extension: Option<Vec<String>>,
    /// Direct child folder names that switch the segment on.
    /// A name starting with `!` switches it off when present.
    #[serde(rename = "when-folder-has-folder")]
    pub when_folder_has_folder: Option<Vec<String>>,
    /// Environment variable names that switch the segment on.
    /// A name starting with `!` switches it off when present.
    #[serde(rename = "when-env")]
    pub when_env: Option<Vec<String>>,
    /// The program and its arguments a declared segment runs.
    pub run: Option<Vec<String>>,
    /// A pattern whose first capture group,
    /// or whole match when it has none,
    /// is kept from the command's output.
    #[serde(rename = "output-pattern")]
    pub output_pattern: Option<String>,
    /// Says in so many words that the Google Cloud account may show unmasked.
    #[serde(rename = "unmask-account")]
    pub unmask_account: Option<bool>,
}

/// What:
/// One file of configuration as it was written.
/// Why:
/// Every key may be left out,
/// so a person writes only what they change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenConfiguration = { lines?: LineLayout[]; segments?: JsoncPairs<WrittenSegment> };
/// ```
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(
    deny_unknown_fields,
    expecting = "an object with \"lines\" and \"segments\""
)]
pub struct WrittenConfiguration {
    /// The lines of the prompt,
    /// replacing all lines of the default when present.
    pub lines: Option<Vec<LineLayout>>,
    /// Settings by segment name.
    pub segments: Option<JsoncPairs<WrittenSegment>>,
}

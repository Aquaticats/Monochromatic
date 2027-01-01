//! What:
//! The data one folder keeps between prompts:
//! the rows a prompt at each width needed and each slow segment's last shown value.
//! Why:
//! Every reader and writer of the state file works with these two maps,
//! so their names and types live in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_what_a_folder_needed/kept_for_a_folder.ts
//! type KeptForFolder = {
//!   rowsByWidth: Map<number, number>;
//!   lastValues: Map<string, string>;
//! };
//! ```

/// Import the sorted map.
/// What:
/// `BTreeMap` holds key-value pairs sorted by the key and finds a value by its key.
/// Its sibling `HashMap` finds values faster but keeps an order that changes between runs;
/// its sibling `Vec<(K, V)>` keeps insertion order and searches by looking at each pair.
/// Why:
/// Writing the maps in sorted order makes the file hold the same text for the same state,
/// and a window width or segment name finds its value without a scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const rowsByWidth = new Map<number, number>();
/// ```
use std::collections::BTreeMap;

/// What:
/// Everything one folder kept for its next prompt.
/// Why:
/// This is what the state file stores,
/// and what `read_kept_state` and `write_kept_state` exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptForFolder = {
///   rowsByWidth: Map<number, number>;
///   lastValues: Map<string, string>;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct KeptForFolder {
    /// What:
    /// How many rows the last prompt ended up needing at each window width.
    /// The key is a width in columns and the value is a count of rows,
    /// both `usize` because this platform addresses memory and indexes columns with it;
    /// its siblings `u32`,
    /// `u64`,
    /// `i32` and `i64` would each need a conversion before layout code uses them.
    /// Why:
    /// Bash and PowerShell reserve that many rows for the next prompt in the same folder at that width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const rowsByWidth: Map<number, number> = new Map();
    /// ```
    pub rows_by_width: BTreeMap<usize, usize>,

    /// What:
    /// The last shown text of each slow segment,
    /// with the segment's name as the key.
    /// `String` is an owned growable text buffer;
    /// its sibling `&str` is a borrowed text slice that cannot outlive the function that made it.
    /// Why:
    /// The state lives past the function that read it and is written from a configuration's segment names,
    /// which are not known while the program is built.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lastValues: Map<string, string> = new Map();
    /// ```
    pub last_values: BTreeMap<String, String>,
}

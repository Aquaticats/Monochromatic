//! What:
//!  The names in a merge record folder that are records,
//!  separate from the claim siblings beside them.
//! Why:
//!  Every reader of the folder asks the same question,
//!  and a claim or its private clearing name must never be settled or reported as a merge record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const isMergeRecordName = (name: string) => name.endsWith('.json') && !name.startsWith('.') && !name.includes('.claim');
//! ```

/// What:
///  Whether a name in the merge record folder is a record and not a claim or its private aside.
/// Why:
///  `<record>.claim` and `.claim-clearing-*` are siblings of a record,
///  never records a reader settles or lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMergeRecordName = (name) => name.endsWith('.json') && !name.startsWith('.') && !name.includes('.claim');
/// ```
pub(crate) fn is_merge_record_name(name: &str) -> bool {
    return name.ends_with(".json") && !name.starts_with('.') && !name.contains(".claim");
}

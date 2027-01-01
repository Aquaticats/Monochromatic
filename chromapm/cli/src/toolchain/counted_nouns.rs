//! The numbers in the last lines of the lock,
//! list and update reports.
//! Only the summary uses these words.
//! The tool records keep their fixed status words.

/// What:
/// A count with the singular or plural noun it needs.
/// Why:
/// An update can move one tool and hold several or the other way round.
/// Each count chooses its own noun.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function counted(count: number, one: string, many: string): string
/// ```
pub(super) fn counted(
    count: usize,
    one: &str,
    many: &str,
) -> String {
    if count == 1 {
        return format!("1 {one}");
    }
    return format!("{count} {many}");
}

/// The tool count shared by the lock,
/// list and update summaries.
pub(super) fn counted_tools(count: usize) -> String {
    return counted(count, "tool", "tools");
}

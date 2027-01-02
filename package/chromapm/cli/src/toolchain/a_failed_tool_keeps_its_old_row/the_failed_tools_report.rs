//! What:
//! The JSON file the `install --write-failed-tools <json file>` option always writes:
//! one list named `failed`,
//! holding each failed tool's id and reason,
//! empty when nothing failed.
//! Why:
//! The daily update reads which tools failed and why from this one file,
//! and the shape is what both sides of the update agreed on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function writeTheFailedToolsReport(failedFile: string, failed: [string, string][]): void;
//! ```

/// Imports `Path` from `std::path`,
/// the borrowed path type the file option is.
use std::path::Path;

/// Imports the trait that lets the report be written as JSON.
use serde::Serialize;

/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the atomic write from `super::super::publish`.
use super::super::publish::write_atomically;

/// What:
/// One failed tool in the JSON file:
/// its id and the reason the install gave.
/// Why:
/// The reason is the tool's own failure text unchanged,
/// so a reader learns what stopped the install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneFailedTool = { id: string; reason: string };
/// ```
#[derive(Serialize)]
struct OneFailedTool<'a> {
    /// The tool's id as the plan and lock spell it.
    id: &'a str,
    /// The failure text the install reported for it.
    reason: &'a str,
}

/// What:
/// The JSON file's document:
/// one list named `failed`,
/// empty when nothing failed.
/// Why:
/// The list is always there so a reader never has to tell absent from empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFailedToolsFile = { failed: OneFailedTool[] };
/// ```
#[derive(Serialize)]
struct TheFailedToolsFile<'a> {
    /// The failed tools in the order the report named them.
    failed: Vec<OneFailedTool<'a>>,
}

/// What:
/// Builds one JSON entry from one failure pair.
/// Why:
/// `Iterator::map` takes a named function here,
/// so the entry builder needs a name.
/// In TS you'd write (pseudocode):
/// `(failure) => ({ id: failure[0], reason: failure[1] })`
fn one_failed_tool(failure: &(String, String)) -> OneFailedTool<'_> {
    return OneFailedTool {
        id: failure.0.as_str(),
        reason: failure.1.as_str(),
    };
}

/// What:
/// Writes the failed tools and their reasons to `failed_file` as compact JSON.
/// Why:
/// The file is the program's whole answer about which tools failed,
/// and it is written even when the list is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheFailedToolsReport(failedFile: string, failed: [string, string][]): void {
///   const document = { failed: failed.map(([id, reason]) => ({ id, reason })) };
///   writeFileSync(failedFile, JSON.stringify(document));
/// }
/// ```
pub(super) fn write_the_failed_tools_report(
    failed_file: &Path,
    failed: &[(String, String)],
) -> Result<(), ToolchainError> {
    // What: one JSON entry per failed tool, borrowing the install report's own texts.
    // Why: the reasons are copied without rewriting them.
    // In TS you'd write (pseudocode): `const entries = failed.map(([id, reason]) => ({ id, reason }));`
    let entries: Vec<OneFailedTool<'_>> = failed.iter().map(one_failed_tool).collect();
    // What: the document with its always-present `failed` list.
    // Why: the report file is read even when there was no failure.
    // In TS you'd write (pseudocode): `const document = { failed: entries };`
    let document = TheFailedToolsFile {
        failed: entries,
    };
    // What: the document as compact JSON text, or the failure to render it.
    // Why: the file carries the failed list and its reasons to the daily update.
    // In TS you'd write (pseudocode): `const text = JSON.stringify(document);`
    let text: String = match serde_json::to_string(&document) {
        Ok(rendered) => rendered,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot render the failed tools report: {error}"
            )));
        }
    };
    // What: the text written atomically to the file the option named.
    // Why: a reader sees the whole file or the old one, never half of it.
    // In TS you'd write (pseudocode): `writeFileSync(failedFile, text);`
    write_atomically(failed_file, &text)?;
    return Ok(());
}

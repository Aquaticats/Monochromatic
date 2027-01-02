//! What:
//! The text `install` prints for a sync:
//! the line for a tool it locked,
//! the line for a plan change it wrote into the lock,
//! the sentence for a version a killed install left unfinished,
//! and the whole report.
//! Why:
//! `sync.rs` holds the sync itself and stays under the file-size limit by keeping the wording in a file of its own;
//! the report type stays in `sync.rs`,
//! which uses nothing from here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function formatSyncReport(report: SyncReport): string
//! ```

/// Imports the report the text describes.
use super::sync::SyncReport;
/// Imports the lines about old copies of tools that the report ends with.
use super::sync_old_copies::old_copy_lines_text;
/// Import the JSON value types.
/// What:
///     `Map` is the ordered object of string keys to `Value`;
///     its siblings are a sorted map and a vector of pairs.
///     `Value` is any JSON value:
/// object,
/// array,
/// string,
/// number,
/// boolean or null.
/// Why:
///     The machine-readable last line is built as JSON value fields
///     so its text is escaped by the JSON writer rather than by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: JSON.stringify builds the object.
/// ```
use serde_json::{
    Map,
    Value,
};

/// The line `install` prints for a plan change it wrote into the lock without a lookup.
pub fn rewritten_line(description: &str) -> String {
    return format!("chromapm install: lock updated from the plan: {description}\n");
}

/// The line `install` prints for a tool it locked itself.
pub fn locked_line(
    id: &str,
    version: &str,
) -> String {
    return format!(
        "chromapm install: locked {id} {version} (the plan was ahead of the lock; resolved alone, no other lock row moved)\n"
    );
}

/// The text `install` prints for a report (the tools it locked first,
/// then warnings,
/// the counts and each failure).
pub fn format_sync_report(report: &SyncReport) -> String {
    let mut text: String = String::new();
    for (id, version) in &report.resolved {
        text.push_str(&locked_line(id, version));
    }
    for description in &report.rewritten {
        text.push_str(&rewritten_line(description));
    }
    for warning in &report.warnings {
        text.push_str(&format!("chromapm install: warning: {warning}\n"));
    }
    text.push_str(&format!(
        "chromapm install: {} installed, {} unchanged, {} failed, {} stayed behind\n",
        report.installed.len(),
        report.unchanged.len(),
        report.failed.len(),
        report.stayed_behind_tools.len()
    ));
    if !report.system_packages.is_empty() {
        text.push_str(&format!(
            "chromapm install: using system packages for {}\n",
            report.system_packages.join(", ")
        ));
    }
    if !report.reused_account.is_empty() {
        text.push_str(&format!(
            "chromapm install: reused from the account's default toolchain: {}\n",
            report.reused_account.join(", ")
        ));
    }
    for line in &report.reconciled {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    for line in &report.recovered {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    text.push_str(&old_copy_lines_text(report));
    for line in &report.retired_links {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    // What: the launchers, their records and the links that reached them, one line each.
    // Why: they stand after the retired postinstall links, because a link of a tool the lock no longer
    //  declares is retired before the launcher it reaches, and the report reads in the order the run worked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of report.retiredLaunchers) text += `chromapm install: ${line}\n`;
    // ```
    for line in &report.retired_launchers {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    for line in &report.manager_installs_forgotten {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    // What: the notices about what this run could not read, before any line about an install it removed.
    // Why: `install` prints its removals and then the lines about what stays, so a notice about a question that held
    //  every rustup entry back has to be printed first, or it explains a removal a person already read
    //  (F2 of the second-pass read of `0.2.7-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of report.managerInstallNotices) text += `chromapm install: ${line}\n`;
    // ```
    for line in &report.manager_install_notices {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    for line in &report.removed_manager_installs {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    for line in &report.manager_installs_left {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    for line in &report.removed_exposure_links {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    for line in &report.exposure_links_left {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    if !report.exported_env.is_empty() {
        text.push_str(&format!(
            "chromapm install: declared tool environment: {}\n",
            report.exported_env.join(", ")
        ));
    }
    for line in &report.stayed_behind {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    for (id, message) in &report.failed {
        text.push_str(&format!("chromapm install: {id} failed: {message}\n"));
    }
    // What: the sentence for each tool this run did not install while the plan declared a bin for it,
    //  which comes before the line that names the links the folder does not hold.
    // Why: that line changes no status, and a reader has to know which of its names belong to a tool that is missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of report.notInstalled) text += `chromapm install: ${line}\n`;
    // ```
    for line in &report.not_installed {
        text.push_str(&format!("chromapm install: {line}\n"));
    }
    if !report.missing_bins.is_empty() {
        text.push_str(&format!(
            "chromapm install: unresolved bins: {}\n",
            report.missing_bins.join(", ")
        ));
    }
    // What: the machine-readable answer for the rows this run could not install.
    // Why: the daily update reads which rows failed from a JSON line rather than parsing prose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (report.failed.length > 0) text += failed_rows_json_line(report) + '\n';
    // ```
    if let Some(line) = failed_rows_json_line(report) {
        text.push_str(line.as_str());
        text.push('\n');
    }
    return text;
}

/// What:
///     `failed_rows_json_line` builds one JSON object naming each failed tool id and its reason,
///     or `None` when the report has no failed row.
/// Why:
///     A program reading the install report needs the failed rows as data,
///     independent of the words a person reads around them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failedRowsJsonLine(report: SyncReport): string | undefined {
///   if (report.failed.length === 0) return undefined;
///   return JSON.stringify({ chromapmInstall: { failed: report.failed.map(([id, reason]) => ({ id, reason })) } });
/// }
/// ```
fn failed_rows_json_line(report: &SyncReport) -> Option<String> {
    if report.failed.is_empty() {
        return None;
    }
    // What: the failed rows as JSON objects; `Vec<Value>` owns the list serde_json serializes as an array,
    //  the growable sibling of a borrowed slice and a fixed-size array.
    // Why: each row holds two named fields, so an array cannot hold them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: unknown[] = [];
    // ```
    let mut rows: Vec<Value> = Vec::new();
    for (id, reason) in &report.failed {
        // What: one row as a JSON object with its `id` and `reason` fields.
        // Why: a caller needs both the tool to put back and the reason to tell the owner.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = { id, reason };
        // ```
        let mut row: Map<String, Value> = Map::new();
        row.insert("id".to_string(), Value::String(id.clone()));
        row.insert("reason".to_string(), Value::String(reason.clone()));
        rows.push(Value::Object(row));
    }
    // What: the report's answer object holding the `failed` array.
    // Why: the field name gives the caller one fixed shape to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inner = { failed: rows };
    // ```
    let mut inner: Map<String, Value> = Map::new();
    inner.insert("failed".to_string(), Value::Array(rows));
    // What: the whole line as the single top-level object its caller looks for.
    // Why: one JSON object on its own last line is a self-contained value to parse and name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.stringify({ chromapmInstall: inner });
    // ```
    let mut root: Map<String, Value> = Map::new();
    root.insert("chromapmInstall".to_string(), Value::Object(inner));
    return Some(Value::Object(root).to_string());
}

/// The unit tests of the report text.
#[cfg(test)]
#[path = "sync_report_text_tests.rs"]
mod sync_report_text_tests;

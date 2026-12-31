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
    if !report.reused_source.is_empty() {
        text.push_str(&format!(
            "chromapm install: reused from the source folder: {}\n",
            report.reused_source.join(", ")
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
    return text;
}

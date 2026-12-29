//! What:
//!  What the Cargo repair does with a package's `cargo metadata` failure:
//!  ask the source checkout the same question once,
//!  pass the package over when the source fails with the same words,
//!  and keep the notice with a pasteable command when the source reads it.
//! Why:
//!  A manifest Cargo cannot read in the source either was not broken by the copy,
//!  so a notice for it is a step that cannot help,
//!  and a person who reads several such lines with every add stops reading them.
//!  A manifest Cargo reads in the source and not in the copy was broken by the copy,
//!  and the source's own workspace names the members its command can clean.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finding = await failedCopyRead({ tool, failure, directory, destination, source });
//! // undefined when the package is passed over after one journal line.
//! ```

/// Import the command a person runs in place of a failed clean.
use crate::repairing_installed_packages::package_repair_cargo_clean_arguments::manual_command;
/// Import the Cargo program and bounds one read runs under,
/// and the tag every line of this repair carries.
use crate::repairing_installed_packages::package_repair_cargo_one_workspace::{
    CargoTool,
    TAG,
};
/// Import the failed read's record,
/// the workspace a successful read answers,
/// and the reader that keeps Cargo's own failure words.
use crate::repairing_installed_packages::package_repair_cargo_workspaces::{
    Workspace,
    WorkspaceReadFailure,
    read_workspace_failure_awaiting,
};
/// Import the finding a failed read reports,
/// and the one-line spelling of its reason for the journal.
use crate::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
    single_line,
};
/// Import the borrowed and owned paths the checkouts and their package directories are named by.
use std::path::{
    Path,
    PathBuf,
};

/// The service log's route word,
/// which makes this line an entry of the service's or the add's journal rather than a notice to the person.
const SERVICE_LOG_ROUTE: &str = "service-log";

/// The placeholder existing notices carry when no workspace members are known to name a real one.
const PLACEHOLDER_MEMBER: &str = "<member>";

/// What:
///  One failed read of a package in the copied worktree,
///  with the roots needed to ask the source checkout and to word the command.
/// Why:
///  The Cargo repair's loop has these values in hand,
///  and one record keeps the four paths and the failure together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FailedCopyRead = { tool: CargoTool; failure: WorkspaceReadFailure; directory: string; destination: string; source: string };
/// ```
pub(super) struct FailedCopyRead<'a> {
    /// The Cargo program and the bounds a read runs under.
    pub(super) tool: &'a CargoTool,
    /// The failed read of the copied package's manifest directory.
    pub(super) failure: WorkspaceReadFailure,
    /// The manifest directory in the copy that Cargo could not read.
    pub(super) directory: &'a Path,
    /// The copied worktree the manifest directory stands in.
    pub(super) destination: &'a Path,
    /// The checkout the worktree was copied from.
    pub(super) source: &'a Path,
}

/// What:
///  The finding for a copied package whose Cargo workspace could not be read,
///  or nothing when the source checkout fails the same way and the package is passed over.
/// Why:
///  A package broken in the source too was not broken by the copy,
///  so it gets one journal line instead of a notice,
///  while a package Cargo reads in the source keeps its notice with a command naming the source's members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function findingOfAFailedCopyReadAwaiting(read: FailedCopyRead): Promise<Finding | undefined>;
/// ```
pub(super) async fn finding_of_a_failed_copy_read_awaiting(
    read: FailedCopyRead<'_>
) -> Option<Finding> {
    let FailedCopyRead {
        tool,
        failure,
        directory,
        destination,
        source,
    } = read;
    let WorkspaceReadFailure {
        reported,
        cargo_failure,
    } = failure;
    let placeholder: String = manual_command(directory, &[String::from(PLACEHOLDER_MEMBER)]);
    // What: only a cargo run that exited with failure asks the source checkout;
    // a timeout or unreadable output keeps its notice as before.
    // Why: there are no Cargo failure words to compare with the source's.
    let Some(copy_failure) = cargo_failure else {
        return Some(failed(reported, placeholder));
    };
    let destination_root: PathBuf = match std::fs::canonicalize(destination) {
        Ok(real) => real,
        Err(_cannot_be_resolved) => destination.to_path_buf(),
    };
    let source_root: PathBuf = match std::fs::canonicalize(source) {
        Ok(real) => real,
        Err(_cannot_be_resolved) => source.to_path_buf(),
    };
    // What: the copy directory's relative name under the worktree root,
    // tried against both the resolved and the named root.
    // Why: the manifest listing names the copy by the path the command gave, while Cargo resolves its real path.
    let relative: Option<PathBuf> = match directory.strip_prefix(destination_root.as_path()) {
        Ok(rest) => Some(rest.to_path_buf()),
        Err(_not_below_the_real_root) => match directory.strip_prefix(destination) {
            Ok(rest) => Some(rest.to_path_buf()),
            Err(_not_below_the_named_root) => None,
        },
    };
    let Some(relative_directory) = relative else {
        return Some(failed(reported, placeholder));
    };
    let source_directory: PathBuf = source_root.join(relative_directory.as_path());
    let source_read: Result<Workspace, WorkspaceReadFailure> = read_workspace_failure_awaiting(
        tool.program.as_path(),
        source_directory.as_path(),
        tool.limits,
    )
    .await;
    match source_read {
        Err(source_failure) => {
            let same_words: bool = match source_failure.cargo_failure.as_deref() {
                Some(source_words) => {
                    let copy_words: String = words_without_the_checkout_root(
                        copy_failure.as_str(),
                        checkout_roots(destination, destination_root.as_path()).as_slice(),
                    );
                    let source_words_without_root: String = words_without_the_checkout_root(
                        source_words,
                        checkout_roots(source, source_root.as_path()).as_slice(),
                    );
                    copy_words == source_words_without_root
                }
                None => false,
            };
            if same_words {
                let words: String = single_line(
                    format!(
                        "monochromatic-git-policy-cli: the worktree {} passed over the Cargo package at {} because cargo metadata fails the same way in the source checkout: {}",
                        destination.display(),
                        directory.display(),
                        copy_failure.as_str()
                    )
                    .as_str(),
                );
                tracing::error!(
                    tag = TAG,
                    message = words.as_str(),
                    route = SERVICE_LOG_ROUTE
                );
                return None;
            }
            return Some(failed(reported, placeholder));
        }
        Ok(source_workspace) => {
            let copy_workspace_root: PathBuf =
                match source_workspace.root.strip_prefix(source_root.as_path()) {
                    Ok(relative_root) => destination_root.join(relative_root),
                    Err(_not_below_the_source_root) => directory.to_path_buf(),
                };
            let advice: String = manual_command(
                copy_workspace_root.as_path(),
                source_workspace.members.as_slice(),
            );
            return Some(failed(reported, advice));
        }
    }
}

/// What:
///  The finding for one failed read with the reason and the command that finishes the repair.
/// Why:
///  Every branch that reports a failure words it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failed = (reason: string, runInstead: string): Finding => ({ tool: 'Cargo', outcome: { kind: 'failed', reason, runInstead } });
/// ```
fn failed(
    reason: String,
    run_instead: String,
) -> Finding {
    return Finding {
        tool: Tool::Cargo,
        outcome: Outcome::Failed {
            reason,
            run_instead,
        },
        note: None,
    };
}

/// What:
///  The two spellings of one checkout root,
///  longest first,
///  so replacing one never leaves part of the other behind.
/// Why:
///  A Cargo failure prints the root as the directory or through a link,
///  and both spellings name the same checkout when the source and copy words are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkoutRoots = (named: string, real: string): string[] => [named, real].filter(unique).sort(byLengthDescending);
/// ```
fn checkout_roots(
    named: &Path,
    real: &Path,
) -> Vec<PathBuf> {
    if real == named {
        return vec![named.to_path_buf()];
    }
    if real.as_os_str().len() > named.as_os_str().len() {
        return vec![real.to_path_buf(), named.to_path_buf()];
    }
    return vec![named.to_path_buf(), real.to_path_buf()];
}

/// What:
///  Failure words with each checkout root replaced by one placeholder.
/// Why:
///  Cargo prints an absolute path in its failure,
///  so the same broken manifest in the source and in the copy differs only in which checkout it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsWithoutTheCheckoutRoot = (words: string, roots: string[]): string => roots.reduce((text, root) => text.split(root).join('<checkout>'), words);
/// ```
fn words_without_the_checkout_root(
    words: &str,
    roots: &[PathBuf],
) -> String {
    let mut normalized: String = words.to_owned();
    for root in roots {
        let shown: std::borrow::Cow<'_, str> = root.to_string_lossy();
        if !shown.is_empty() {
            normalized = normalized.replace(shown.as_ref(), "<checkout>");
        }
    }
    return normalized;
}

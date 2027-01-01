//! What:
//!  What the Cargo repair does with a package's `cargo metadata` failure:
//!  pass it over when the file system answers that the source manifest refuses the same way,
//!  ask the source checkout the same question once when that cannot be told,
//!  and keep the notice with a pasteable command when the source reads it.
//! Why:
//!  A manifest Cargo cannot read in the source either was not broken by the copy,
//!  so a notice for it is a step that cannot help,
//!  and a person who reads several such lines with every add stops reading them.
//!  A manifest Cargo reads in the source and not in the copy was broken by the copy,
//!  and the source's own workspace names the members its command can clean.
//!  The file-system answer covers a manifest unreadable in both checkouts
//!  and a path dependency whose manifest is missing in both;
//!  it covers no other Cargo refusal,
//!  such as an invalid workspace or a version conflict,
//!  and those still ask the source Cargo once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finding = await failedCopyRead({ tool, failure, directory, destination, source });
//! // undefined when the package is passed over after one diagnostic line.
//! ```

/// Import the Cargo program and bounds one read runs under,
/// and the tag every line of this repair carries.
use crate::repairing_installed_packages::package_repair_cargo_one_workspace::{
    CargoTool,
    TAG,
};
/// Import the failed read's record,
/// the workspace a successful read answers,
/// the manifest name,
/// and the reader that keeps Cargo's own failure words.
use crate::repairing_installed_packages::package_repair_cargo_workspaces::{
    MANIFEST,
    Workspace,
    WorkspaceReadFailure,
    read_workspace_failure_awaiting,
};
/// Import the finding a failed read reports,
/// and the one-line spelling of its reason for the diagnostic line.
use crate::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
    single_line,
};
/// Import the command a person runs in place of a failed clean.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::clean_arguments::manual_command;
/// Import the borrowed and owned paths the checkouts and their package directories are named by.
use std::path::{
    Path,
    PathBuf,
};

/// The placeholder existing notices carry when no workspace members are known to name a real one.
const PLACEHOLDER_MEMBER: &str = "<member>";

/// The three dependency tables a Cargo manifest writes in its package and target tables.
const DEPENDENCY_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// The table name of the dependencies a workspace members inherit their path from.
const WORKSPACE_TABLE: &str = "workspace";

/// The table name of the per-target dependency tables.
const TARGET_TABLE: &str = "target";

/// The field name of a dependency's path.
const PATH_FIELD: &str = "path";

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
///  so it gets one line that only the verbose switch shows instead of a notice,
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
    let Some(source_directory) = source_directory_of_copy(directory, destination, source) else {
        return Some(failed(reported, placeholder));
    };
    if source_manifest_refuses_the_same_way(directory, source_directory.as_path()) {
        log_passed_over(
            destination,
            directory,
            "its source manifest refuses it the same way",
            copy_failure.as_str(),
        );
        return None;
    }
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
                log_passed_over(
                    destination,
                    directory,
                    "cargo metadata fails the same way in the source checkout",
                    copy_failure.as_str(),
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
///  The source directory that corresponds to one copied manifest directory.
/// Why:
///  Both checkouts have the same relative tree,
///  and the copy may be named through a link while Cargo answers its real path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sourceDirectoryOfCopy = (directory, destination, source) => sourceRootFor(destination).join(relativeUnder(directory, destination));
/// ```
pub(super) fn source_directory_of_copy(
    directory: &Path,
    destination: &Path,
    source: &Path,
) -> Option<PathBuf> {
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
    let relative: &Path = match directory.strip_prefix(destination_root.as_path()) {
        Ok(rest) => rest,
        Err(_not_below_the_real_root) => match directory.strip_prefix(destination) {
            Ok(rest) => rest,
            Err(_not_below_the_named_root) => return None,
        },
    };
    return Some(source_root.join(relative));
}

/// What:
///  Whether the file system or the two manifests prove that the source package refuses as the copy does.
/// Why:
///  A manifest unreadable in both checkouts and a path dependency missing in both make Cargo fail in both,
///  so no second Cargo start is needed to know the copy broke nothing;
///  every other refusal answers false and asks Cargo in the source instead.
pub(super) fn source_manifest_refuses_the_same_way(
    copy_directory: &Path,
    source_directory: &Path,
) -> bool {
    let copy_manifest_path: PathBuf = copy_directory.join(MANIFEST);
    let source_manifest_path: PathBuf = source_directory.join(MANIFEST);
    let copied_text: Result<String, std::io::Error> =
        std::fs::read_to_string(copy_manifest_path.as_path());
    let source_read: Result<String, std::io::Error> =
        std::fs::read_to_string(source_manifest_path.as_path());
    let (copy_text, source_text): (String, String) = match (copied_text, source_read) {
        (Err(copy_error), Err(source_error)) => {
            return copy_error.kind() == source_error.kind();
        }
        (Err(_copy_only), Ok(_source_reads)) => return false,
        (Ok(_copy_reads), Err(_source_only)) => return false,
        (Ok(copy), Ok(source)) => (copy, source),
    };
    let copy_manifest: Result<toml::Table, toml::de::Error> = toml::from_str(copy_text.as_str());
    let source_manifest: Result<toml::Table, toml::de::Error> =
        toml::from_str(source_text.as_str());
    return match (copy_manifest, source_manifest) {
        (Err(_copy_invalid), Err(_source_invalid)) => true,
        (Ok(copy), Ok(_source)) => {
            for dependency_path in path_dependency_paths(&copy) {
                if manifest_target_is_missing(copy_directory, dependency_path.as_str())
                    && manifest_target_is_missing(source_directory, dependency_path.as_str())
                {
                    return true;
                }
            }
            false
        }
        (Err(_), Ok(_)) | (Ok(_), Err(_)) => false,
    };
}

/// What:
///  Every path a manifest writes in its dependency tables,
///  the target tables and the workspace dependencies table.
/// Why:
///  Cargo reads the manifest of a path dependency whichever table names it,
///  and a missing one refuses in both checkouts.
fn path_dependency_paths(manifest: &toml::Table) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for table_name in DEPENDENCY_TABLES {
        collect_path_dependencies(manifest.get(table_name), &mut found);
    }
    if let Some(targets) = manifest.get(TARGET_TABLE).and_then(toml::Value::as_table) {
        for target in targets.values() {
            for table_name in DEPENDENCY_TABLES {
                collect_path_dependencies(target.get(table_name), &mut found);
            }
        }
    }
    if let Some(workspace) = manifest.get(WORKSPACE_TABLE) {
        collect_path_dependencies(workspace.get("dependencies"), &mut found);
    }
    return found;
}

/// What:
///  Append the path of every dependency table entry that names one.
/// Why:
///  A dependency written as a version text names no folder.
fn collect_path_dependencies(
    table: Option<&toml::Value>,
    found: &mut Vec<String>,
) {
    let Some(dependencies) = table.and_then(toml::Value::as_table) else {
        return;
    };
    for dependency in dependencies.values() {
        if let Some(path) = dependency.get(PATH_FIELD).and_then(toml::Value::as_str) {
            found.push(path.to_owned());
        }
    }
}

/// What:
///  Whether the Cargo.toml a path dependency names is absent in one checkout.
/// Why:
///  A path dependency whose target directory lacks its manifest is the refusal this check can name
///  without asking Cargo.
fn manifest_target_is_missing(
    directory: &Path,
    dependency_path: &str,
) -> bool {
    let target: PathBuf = directory.join(dependency_path).join(MANIFEST);
    return matches!(
        std::fs::metadata(target),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound
    );
}

/// What:
///  Say in the diagnostic log that one package was passed over and why.
/// Why:
///  Both the file-system answer and the source Cargo answer word the verbose line the same way.
fn log_passed_over(
    destination: &Path,
    directory: &Path,
    because: &str,
    reason: &str,
) {
    let words: String = single_line(
        format!(
            "the worktree {} passed over the Cargo package at {} because {because}: {reason}",
            destination.display(),
            directory.display(),
        )
        .as_str(),
    );
    tracing::debug!(tag = TAG, message = words.as_str());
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

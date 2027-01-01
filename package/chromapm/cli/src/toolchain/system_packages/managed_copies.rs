//! What:
//! Removes the managed copies of a row that the distribution supplies through `options.systemPackage`.
//! Why:
//! Such a row is never kept in a managed copy on a mutable Linux.
//! Links that resolve to a copy are removed first because the distribution supplies no exposure link for it,
//! and a copy stays when a place that could hold a link cannot be searched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // managed-copies.ts
//! export function retireManagedCopies(ctx: Context, failed: [string, string][]): OldCopyOutcome;
//! ```

/// Imports the context of one install.
use super::super::context::Context;
/// Imports the directory helpers.
use super::super::layout::{
    find_bin_under,
    is_executable,
    tool_directory,
    tool_install_dir,
};
/// Imports the cleanup outcome shape and the link helper.
use super::super::old_copy_apply::OldCopyOutcome;
/// Imports the link places and their one-pass search.
use super::super::old_copy_places::{
    Places,
    links_to_copy,
    places_of,
};
/// Imports the version listing of one archive tool.
use super::super::published_archive::version_names;
/// Imports the running processes of this account that execute or map a copy,
/// and the words for how many still use it.
use super::super::the_processes_using_a_copy::{
    ProcessesUsingCopies,
    processes_still_using_it,
};
/// Imports the primary program of a declared bin.
use super::primary;
/// Imports the path sentence rule for printed lines.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// Imports the filesystem operations.
use std::fs;
/// Imports the missing-file error kind.
use std::io::ErrorKind;

/// One managed version file of the tool in one root.
fn version_files(
    root: &std::path::Path,
    tool: &super::super::model::LockedTool,
) -> Vec<(String, std::path::PathBuf)> {
    let mut files: Vec<(String, std::path::PathBuf)> = Vec::new();
    let id: &str = &tool.declaration.id;
    for version in version_names(root, id) {
        let Ok(directory) = tool_install_dir(root, id, &version) else {
            continue;
        };
        for bin in &tool.declaration.bins {
            let primary_name: &str = primary(tool, bin);
            if let Some(file) = find_bin_under(&directory, primary_name) {
                files.push((bin.clone(), file));
            }
        }
    }
    return files;
}

/// A warning for copies that stay.
fn kept_warning(
    id: &str,
    root: &std::path::Path,
    reason: &str,
) -> String {
    return format!(
        "managed copies of {id} in {} are kept: {reason}",
        shown_in_a_sentence(root)
    );
}

/// What:
/// Whether any system-supplied row has a managed copy that may be removed.
/// Why:
/// Reading the process table is only needed for a copy this run might remove,
/// and an idle install removes none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function aManagedCopyMayBeRemoved(ctx: Context, failed: [string, string][]): boolean
/// ```
pub(super) fn a_managed_copy_may_be_removed(
    ctx: &Context,
    failed: &[(String, String)],
) -> bool {
    for tool in ctx.tools {
        let id: &str = &tool.declaration.id;
        if tool.declaration.options.system_package.is_none() {
            continue;
        }
        let Some(system_directory) = ctx.scope.system_tools.get(id) else {
            continue;
        };
        if failed.iter().any(|(failed_id, _)| return failed_id == id) {
            continue;
        }
        let mut program_missing: bool = false;
        for bin in &tool.declaration.bins {
            if !is_executable(&system_directory.join(primary(tool, bin))) {
                program_missing = true;
                break;
            }
        }
        if program_missing {
            continue;
        }
        for root in [
            ctx.scope.toolchain_root.clone(),
            ctx.scope.other_toolchain_root.clone(),
        ] {
            let Ok(tool_dir) = tool_directory(&root, id) else {
                continue;
            };
            if tool_dir.exists() {
                return true;
            }
        }
    }
    return false;
}

/// What:
/// Removes links from managed copies of each system-supplied row,
/// then removes the managed copies and their downloads.
/// Why:
/// No exposure link stands for a distribution-supplied tool,
/// a place that could not be read keeps the copies rather than leaving a link dangling,
/// and a copy whose link could not be removed stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retireManagedCopies(ctx: Context, failed: [string, string][]): OldCopyOutcome
/// ```
pub(super) fn retire_managed_copies(
    ctx: &Context,
    failed: &[(String, String)],
    processes: &ProcessesUsingCopies,
) -> OldCopyOutcome {
    let mut outcome: OldCopyOutcome = OldCopyOutcome::default();
    let mut places: Option<Places> = None;
    for tool in ctx.tools {
        let id: &str = &tool.declaration.id;
        if tool.declaration.options.system_package.is_none() {
            continue;
        }
        let Some(system_directory) = ctx.scope.system_tools.get(id) else {
            continue;
        };
        if failed.iter().any(|(failed_id, _)| return failed_id == id) {
            outcome.warnings.push(kept_warning(
                id,
                &ctx.scope.toolchain_root,
                "the install of the row failed in this run",
            ));
            continue;
        }
        let mut missing_program: Option<String> = None;
        for bin in &tool.declaration.bins {
            if !is_executable(&system_directory.join(primary(tool, bin))) {
                missing_program = Some(bin.clone());
                break;
            }
        }
        if let Some(bin) = missing_program {
            outcome.warnings.push(kept_warning(
                id,
                &ctx.scope.toolchain_root,
                &format!("the distribution program {bin} is missing or not executable"),
            ));
            continue;
        }
        let roots: [std::path::PathBuf; 2] = [
            ctx.scope.toolchain_root.clone(),
            ctx.scope.other_toolchain_root.clone(),
        ];
        let mut present_roots: Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::new();
        let mut links: Vec<(std::path::PathBuf, std::path::PathBuf)> = Vec::new();
        let mut unreadable: Vec<std::path::PathBuf> = Vec::new();
        for root in roots {
            let Ok(tool_dir) = tool_directory(&root, id) else {
                continue;
            };
            if !tool_dir.exists() {
                continue;
            }
            present_roots.push((root.clone(), tool_dir));
            for (_, file) in version_files(&root, tool) {
                let searched: &Places = places_of(&mut places, ctx.scope, ctx.env, ctx.runner);
                let scan = links_to_copy(searched, &file);
                unreadable.extend(scan.unreadable);
                for found in scan.found {
                    links.push((found.path, file.clone()));
                }
            }
        }
        if present_roots.is_empty() {
            continue;
        }
        let searched: &Places = places_of(&mut places, ctx.scope, ctx.env, ctx.runner);
        if !searched.incomplete.is_empty() || !unreadable.is_empty() {
            let mut reasons: Vec<String> = searched.incomplete.clone();
            for directory in &unreadable {
                reasons.push(format!(
                    "{} could not be listed, so links in it are unseen",
                    shown_in_a_sentence(directory)
                ));
            }
            let reason: String = reasons.join("; ");
            for (_, tool_dir) in &present_roots {
                outcome.warnings.push(kept_warning(
                    id,
                    tool_dir,
                    &format!("a place that could hold a link could not be searched: {reason}"),
                ));
            }
            continue;
        }
        links.sort_by(|left, right| return left.0.cmp(&right.0));
        links.dedup_by(|left, right| return left.0 == right.0);
        let mut blocked: bool = false;
        for (link, target) in &links {
            match fs::remove_file(link) {
                Ok(()) => outcome.lines.push(format!(
                    "removed the link {} (it pointed at {}), because the distribution supplies {id}",
                    shown_in_a_sentence(link),
                    shown_in_a_sentence(target)
                )),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => {
                    blocked = true;
                    outcome.failed.push((
                        format!("managed copies of {id}"),
                        format!(
                            "cannot remove {}: {error}",
                            shown_in_a_sentence(link)
                        ),
                    ));
                }
            }
        }
        for (root, tool_dir) in present_roots {
            if blocked {
                outcome.warnings.push(kept_warning(
                    id,
                    &tool_dir,
                    "a link to it could not be removed",
                ));
                continue;
            }
            let mut remaining_link: bool = false;
            for (_, file) in version_files(&root, tool) {
                let remaining_places: &Places =
                    places_of(&mut places, ctx.scope, ctx.env, ctx.runner);
                let scan = links_to_copy(remaining_places, &file);
                if !scan.found.is_empty() || !scan.unreadable.is_empty() {
                    remaining_link = true;
                    break;
                }
            }
            if remaining_link {
                outcome.warnings.push(kept_warning(
                    id,
                    &tool_dir,
                    "a link still resolves to it, so removing it would leave that link dangling",
                ));
                continue;
            }
            let held_by: usize = processes.count_holding(&tool_dir);
            if held_by > 0 {
                outcome.warnings.push(format!(
                    "managed copy {} of {id} is kept: {}; a later install removes it once none does",
                    shown_in_a_sentence(&tool_dir),
                    processes_still_using_it(held_by)
                ));
                continue;
            }
            match fs::remove_dir_all(&tool_dir) {
                Ok(()) => outcome.lines.push(format!(
                    "removed the managed copies of {id} in {} (the distribution supplies {})",
                    shown_in_a_sentence(&tool_dir),
                    tool.declaration.bins.join(", ")
                )),
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => outcome.failed.push((
                    format!("managed copies of {id}"),
                    format!("cannot remove {}: {error}", shown_in_a_sentence(&tool_dir)),
                )),
            }
            let downloads: std::path::PathBuf = root.join("downloads");
            if let Ok(download_dir) = tool_directory(&downloads, id)
                && download_dir.exists()
            {
                match fs::remove_dir_all(&download_dir) {
                    Ok(()) => outcome.lines.push(format!(
                        "removed the downloads of {id} in {}",
                        shown_in_a_sentence(&download_dir)
                    )),
                    Err(error) if error.kind() == ErrorKind::NotFound => {}
                    Err(error) => outcome.failed.push((
                        format!("managed copies of {id}"),
                        format!(
                            "cannot remove {}: {error}",
                            shown_in_a_sentence(&download_dir)
                        ),
                    )),
                }
            }
        }
    }
    return outcome;
}

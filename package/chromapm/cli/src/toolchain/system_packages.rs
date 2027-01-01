//! Prefer installed distribution packages when every command has the locked upstream version.
//!
//! The decision lasts for one install or inventory.
//! Neither the portable lock nor a manager's ownership record identifies a machine's package.
//! They must stay useful on another machine.

/// The shared ownership and identity rules for published archives.
use super::cargo_installs::is_repository_published;
/// The current lock,
/// host and filesystem locations.
use super::context::Context;
/// A row can be specific to one operating system.
use super::layout::applies_to_family;
/// Only self-contained programs are substitutable.
use super::model::{
    LockedTool,
    OsFamily,
    Route,
};
/// One scope with the selected directories for this invocation.
use super::scope::Scope;
/// Printable names for paths that may contain unusual bytes.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// Only clone the scope when we actually have an installed alternative.
use std::borrow::Cow;
/// The selected tools in deterministic order.
use std::collections::BTreeMap;
/// The directory an installed command lives in.
use std::path::{
    Path,
    PathBuf,
};

/// Read the installed package database only on a Linux host.
#[cfg(target_os = "linux")]
mod linux;

/// Install a missing distribution package on a mutable Linux.
#[cfg(target_os = "linux")]
mod distribution_installs;

/// Remove managed copies of rows the distribution supplies.
mod managed_copies;

/// Installs or names the missing distribution packages of `options.systemPackage` rows.
/// In a background form it runs no package manager and puts one install line in the warnings.
pub(super) fn prepare_distribution_rows(
    ctx: &Context,
    background: bool,
    unavailable: &mut Vec<String>,
    report: &mut super::sync::SyncReport,
) {
    if background {
        #[cfg(target_os = "linux")]
        for (id, message) in distribution_installs::missing_lines(ctx) {
            unavailable.push(id);
            report.warnings.push(message);
        }
        #[cfg(not(target_os = "linux"))]
        let _ = ctx;
    } else {
        #[cfg(target_os = "linux")]
        let missing = distribution_installs::install_missing(ctx);
        #[cfg(not(target_os = "linux"))]
        let missing: Vec<(String, String)> = {
            let _ = ctx;
            Vec::new()
        };
        for (id, message) in missing {
            unavailable.push(id.clone());
            report.failed.push((id, message));
        }
    }
}

/// Whether a system-supplied row has a managed copy that may be removed.
pub(super) fn a_managed_copy_may_be_removed(
    ctx: &Context,
    failed: &[(String, String)],
) -> bool {
    return managed_copies::a_managed_copy_may_be_removed(ctx, failed);
}

/// The cleanup outcome for managed copies of system-supplied rows.
pub(super) fn retire_system_managed_copies(
    ctx: &Context,
    failed: &[(String, String)],
    processes: &super::the_processes_using_a_copy::ProcessesUsingCopies,
) -> super::old_copy_apply::OldCopyOutcome {
    return managed_copies::retire_managed_copies(ctx, failed, processes);
}

/// A tool with aliases must use the same primary executable for both verification and linking.
pub(super) fn primary<'a>(
    tool: &'a LockedTool,
    name: &'a str,
) -> &'a str {
    return tool
        .declaration
        .options
        .bin_aliases
        .as_deref()
        .unwrap_or_default()
        .iter()
        .find(|(alias, _)| return alias == name)
        .map_or(name, |(_, target)| return target.as_str());
}

/// Keep project releases,
/// environment roots and toolchains with requested components managed.
/// A distribution version alone cannot prove their extra requirements.
fn eligible(tool: &LockedTool) -> bool {
    let declaration = &tool.declaration;
    let options = &declaration.options;
    return matches!(
        declaration.route,
        Route::Archive
            | Route::BinSourced
            | Route::CargoBinstall
            | Route::Pnpm
            | Route::Uv
            | Route::GoInstall
    ) && applies_to_family(&declaration.os, Some(OsFamily::Linux))
        && !is_repository_published(tool)
        && !declaration.bins.is_empty()
        && declaration.env.is_empty()
        && options.postinstall.is_none()
        && options.bootstrap.is_none()
        && options.cargo_features.is_none()
        && !options.cargo_no_default_features
        && options.rust_components.is_none()
        && options.rust_targets.is_none();
}

/// The directory is local to this pass.
/// A later package upgrade must cause a fresh decision.
pub(super) fn for_install_or_list<'a>(context: &Context<'a>) -> Cow<'a, Scope> {
    let mut scope = Cow::Borrowed(context.scope);
    if context.host.family == Some(OsFamily::Linux)
        && let Some(root) = context.runner.system_root()
    {
        let candidates: Vec<&LockedTool> = context
            .tools
            .iter()
            .filter(|row| return eligible(row))
            .collect();
        let choices = installed(root, &candidates);
        if !choices.is_empty() {
            scope.to_mut().system_tools = choices;
        }
    }
    return scope;
}

/// Other hosts retain the lock's normal installation routes.
#[cfg(not(target_os = "linux"))]
fn installed(
    _root: &Path,
    _candidates: &[&LockedTool],
) -> BTreeMap<String, PathBuf> {
    return BTreeMap::new();
}

/// A missing or unreadable database leaves the managed installer in charge.
#[cfg(target_os = "linux")]
fn installed(
    root: &Path,
    candidates: &[&LockedTool],
) -> BTreeMap<String, PathBuf> {
    return linux::installed(root, candidates).unwrap_or_default();
}

/// The installed package can supply the exposed command even if a manager's own directory wins in the invoking shell.
/// Preserve that program and name both paths.
pub(super) fn manager_precedence(
    context: &Context,
    tool: &LockedTool,
) -> Option<String> {
    if !matches!(tool.declaration.route, Route::Pnpm | Route::Uv) {
        return None;
    }
    let directory = context.scope.system_tools.get(&tool.declaration.id)?;
    let path = context.env.path_variable()?;
    for name in &tool.declaration.bins {
        let Some(current) = std::env::split_paths(&path)
            .map(|entry| return entry.join(name))
            .find(|candidate| return super::layout::is_executable(candidate))
        else {
            continue;
        };
        let preferred = directory.join(primary(tool, name));
        if current == context.scope.exposure_dir.join(name)
            || current == preferred
            || (current.canonicalize().ok().is_some_and(|actual| {
                return preferred.canonicalize().ok().as_ref() == Some(&actual);
            }))
        {
            continue;
        }
        return Some(format!(
            "PATH reaches {} before the system package. The existing command is unchanged. Use {} directly or put {} earlier on PATH.",
            shown_in_a_sentence(&current),
            shown_in_a_sentence(&preferred),
            shown_in_a_sentence(directory),
        ));
    }
    return None;
}

/// Inventory checks the links in both directions.
/// A matching package can still have stale links.
/// A managed backup can hide a link to a system package that no longer matches.
pub(super) fn system_link_drift(
    context: &Context,
    tool: &LockedTool,
) -> Option<&'static str> {
    let directory = context.runner.system_root()?.join("usr/bin");
    let selected = context
        .scope
        .system_tools
        .contains_key(&tool.declaration.id);
    if !selected && !eligible(tool) {
        return None;
    }
    for name in &tool.declaration.bins {
        let link = std::fs::read_link(context.scope.exposure_dir.join(name)).ok();
        if selected {
            if link.is_some() {
                return Some("a distribution command still has an exposure link");
            }
            continue;
        }
        let Some(exposure_link) = link else {
            return Some("a command is missing from the exposure folder");
        };
        if exposure_link == directory.join(primary(tool, name)) {
            return Some("cannot verify the linked system package");
        }
    }
    return None;
}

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

/// What:
/// Installs the distribution package of every missing `options.systemPackage` row,
/// returning the failures that stop the install.
/// Why:
/// A missing row never falls back to the locked archive on a mutable Linux;
/// another host keeps the managed installer.
pub(super) fn install_missing_distribution_packages(ctx: &Context) -> Vec<(String, String)> {
    #[cfg(target_os = "linux")]
    return distribution_installs::install_missing(ctx);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = ctx;
        return Vec::new();
    }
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
            shown_in_a_sentence(&directory),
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
) -> Option<String> {
    let directory = context.runner.system_root()?.join("usr/bin");
    let selected = context
        .scope
        .system_tools
        .contains_key(&tool.declaration.id);
    if !selected && !eligible(tool) {
        return None;
    }
    for name in &tool.declaration.bins {
        // What: the link's own path and its target when one stands there.
        // Why: The unit question takes the path, and the missing-link arm judges the target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const linkPath = join(context.scope.exposureDir, name);
        // const link = readlink(linkPath);
        // ```
        let link_path: PathBuf = context.scope.exposure_dir.join(name);
        let link = std::fs::read_link(&link_path).ok();
        if selected {
            if link.is_some() {
                // What: a unit that names this link's path, when one does.
                // Why: The kept link is drift with the unit and line that fix it,
                // and a link no unit names keeps the older sentence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const mention = theUnitThatNames(context, linkPath);
                // ```
                if let Ok(Some(mention)) =
                    super::the_systemd_units_that_name_a_link::the_unit_that_names(
                        context, &link_path,
                    )
                {
                    let program: &str = primary(tool, name);
                    let distribution: PathBuf = directory.join(program);
                    return Some(super::the_systemd_units_that_name_a_link::the_drift_reason(
                        &link_path,
                        &mention,
                        program,
                        Some(&distribution),
                    ));
                }
                return Some("a distribution command still has an exposure link".to_string());
            }
            continue;
        }
        let Some(link) = link else {
            return Some("a command is missing from the exposure folder".to_string());
        };
        if link == directory.join(primary(tool, name)) {
            return Some("cannot verify the linked system package".to_string());
        }
    }
    return None;
}

//! Prefer installed distribution packages when every command has the locked upstream version.
//!
//! The decision lasts for one install or inventory. Neither the portable lock nor a manager's
//! ownership record identifies a machine's package. They must stay useful on another machine.

/// The shared ownership and identity rules for published archives.
use super::cargo_installs::is_repository_published;
/// The current lock, host and filesystem locations.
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

/// Keep project releases, environment roots and toolchains with requested components managed.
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

/// The directory is local to this pass. A later package upgrade must cause a fresh decision.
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

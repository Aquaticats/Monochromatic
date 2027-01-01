//! What:
//! The one switch from a tool's route to the function that installs it.
//! Why:
//! `install` calls `install_tool` for any tool;
//! the match is exhaustive over `Route`,
//! so a new route cannot be added without deciding how it installs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // install.ts
//! export function installTool(ctx: Context, tool: LockedTool): void
//! ```

/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `install_archive` from `super::install_archive`.
use super::install_archive::install_archive;
/// Imports `install_bin_sourced` from `super::install_bin`.
use super::install_bin::install_bin_sourced;
/// Imports what this module uses from `super::install_cargo`.
use super::install_cargo::{
    install_cargo_binstall,
    install_cargo_git,
};
/// Imports `install_deb` from `super::install_deb`.
use super::install_deb::install_deb;
/// Imports what this module uses from `super::install_managers`.
use super::install_managers::{
    install_go_install,
    install_pnpm,
    install_uv,
};
/// Imports what this module uses from `super::install_rust_android`.
use super::install_rust_android::{
    check_the_default_scope,
    install_android_sdk,
    install_rust_components,
    install_rust_toolchain,
    reconcile_rustup_default,
};
/// Imports what this module uses from `super::model`.
use super::model::{
    LockedTool,
    Route,
};
/// Imports the settlement of the link beside the versions of a tool whose variable names its folder.
use super::the_current_link_beside_versions::{
    CurrentLinkOutcome,
    foreign_entry_warning,
    settle_after_install,
};

/// What:
/// Installs one tool by its route,
/// then (for a Rust toolchain) its components and targets.
/// Why:
/// The components step follows every route that carries `rustComponents` or `rustTargets`,
/// as the TypeScript sync did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installTool(ctx: Context, tool: LockedTool): void
/// ```
pub fn install_tool(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Vec<String>, ToolchainError> {
    check_the_default_scope(ctx, tool)?;
    let mut warnings: Vec<String> = Vec::new();
    match tool.declaration.route {
        Route::BinSourced => install_bin_sourced(ctx, tool)?,
        Route::Archive => warnings.extend(install_archive(ctx, tool)?),
        Route::CargoBinstall => warnings.extend(install_cargo_binstall(ctx, tool)?),
        Route::CargoGit => warnings.extend(install_cargo_git(ctx, tool)?),
        Route::Pnpm => install_pnpm(ctx, tool)?,
        Route::Uv => install_uv(ctx, tool)?,
        Route::GoInstall => install_go_install(ctx, tool)?,
        Route::RustupToolchain => install_rust_toolchain(ctx, tool)?,
        Route::RustupComponents => {}
        Route::AndroidSdk => install_android_sdk(ctx, tool)?,
        Route::Deb => warnings.extend(install_deb(ctx, tool)?),
    }
    let options = &tool.declaration.options;
    if options.rust_components.is_some() || options.rust_targets.is_some() {
        install_rust_components(ctx, tool)?;
    }
    // What: the account's default is settled only after the toolchain and its components are complete.
    // Why: a default naming a toolchain whose parts are not all installed would be read by every terminal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reconcileRustupDefault(ctx, tool);  // throws on a refusal
    // ```
    reconcile_rustup_default(ctx, tool)?;
    // What: the `current` link is settled only after the route's install finished,
    //  so a new version becomes the link target only once its copy is complete.
    // Why: an account's environment names this link at every moment,
    //  and a failed install leaves the link on the version that still works.
    if let CurrentLinkOutcome::ForeignEntry {
        path,
        description,
    } = settle_after_install(&ctx.scope.toolchain_root, tool)?
    {
        warnings.push(foreign_entry_warning(&path, &description));
    }
    return Ok(warnings);
}

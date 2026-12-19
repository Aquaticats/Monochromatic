//! What:
//! The two cargo routes:
//! `cargo-binstall` (`cargo binstall --no-confirm --root <version directory> --version <locked> <crate>`,
//!           with `--features` and `--no-default-features` when the row names them) and
//!           `cargo-git` (`cargo install --git <url> --rev <rev> --root <install dir> <package>`).
//! Why:
//! Cargo receives the exact version or revision selected by the lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // install-cargo.ts
//! export function installCargoBinstall(ctx: Context, tool: LockedTool): void
//! export function installCargoGit(ctx: Context, tool: LockedTool): void
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports `PathBuf` from `std::path`.
use std::path::PathBuf;

/// Imports the hidden name a build is made under,
/// the removal of what a failed attempt left,
/// the question what the plan declares that the build holds,
/// and the marker the adopted build of an earlier release is given.
use super::archive_staging::{
    discard_path,
    staging_dir_of,
    write_completion_marker_without_a_digest,
};
/// Imports `no_archive_failure` from `super::binstall_no_archive`.
use super::binstall_no_archive::no_archive_failure;
/// Imports what a build that finished is measured by,
/// the record that says an earlier release's build finished,
/// and how a finished build is published.
use super::cargo_git::{
    a_cargo_record_says_the_build_finished,
    no_install_from_this_build,
    publish_the_finished_build,
    the_bins_the_plan_declares_that_are_missing,
};
/// Imports what this module uses from `super::cargo_installs`.
use super::cargo_installs::{
    is_repository_published,
    point_current_at_newest,
    remove_older_than_newest_with_kept,
    version_directory,
};
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports what this module uses from `super::install_support`.
use super::install_support::{
    failed_step,
    run_checked,
};
/// Imports `tool_install_dir` from `super::layout`.
use super::layout::tool_install_dir;
/// Imports what this module uses from `super::model`.
use super::model::{
    LockedTool,
    Origin,
};
/// Imports `package_name` from `super::observe`.
use super::observe::package_name;
/// Imports what this module uses from `super::runner`.
use super::runner::{
    RunOutcome,
    RunRequest,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Installs one crate with `cargo binstall --root <version directory>` into the crate's own version-keyed cargo root,
/// passing the GitHub token when one is available.
/// A crate this repository publishes also gets `--disable-strategies compile,quick-install`
/// (owner decision 2026-11-04,
/// "A:
/// one flag,
/// our crates"):
/// cargo-binstall resolves the release archive from the crate's own published metadata (no URL is passed here),
/// and the install fails with a message naming what to do when none fits;
/// only a third-party crate may fall back to compiling or to the third-party quick-install host.
/// For a repository-published crate it then points `current` at the newest installed version and deletes every
/// older one.
/// Why:
/// `--root` (unlike `--install-path`) also covers the build-from-source fallback:
/// cargo-binstall 1.26.1 passes `--root` on to `cargo install`,
/// and with `--install-path` it refuses to build instead
/// (`crates/binstalk/src/ops/resolve/resolution.rs`,
/// `CargoInstallDoesNotSupportInstallPath`).
/// Tracking stays on,
/// so the root's `.crates.toml` is the record `list` reads and cargo-binstall's own lock covers two trees
/// installing the same version at once.
/// Nothing is written to `$CARGO_HOME/bin` or `$CARGO_HOME/.crates.toml`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installCargoBinstall(ctx: Context, tool: LockedTool): void
/// ```
pub fn install_cargo_binstall(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Vec<String>, ToolchainError> {
    let crate_name: String = package_name(tool);
    let root: PathBuf = version_directory(&ctx.scope.toolchain_root, &crate_name, &tool.version);
    if let Err(error) = fs::create_dir_all(&root) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(&root)
        )));
    }
    let mut args: Vec<String> = vec![
        "binstall".to_string(),
        "--no-confirm".to_string(),
        "--root".to_string(),
        root.to_string_lossy().to_string(),
        "--version".to_string(),
        tool.version.clone(),
    ];
    // A crate this repository publishes installs from its own release archive or fails loudly: never from source,
    // never from the third-party quick-install host.
    let repository_crate: bool = is_repository_published(tool);
    if repository_crate {
        args.push("--disable-strategies".to_string());
        args.push("compile,quick-install".to_string());
    }
    for feature in tool
        .declaration
        .options
        .cargo_features
        .clone()
        .unwrap_or_default()
    {
        args.push(format!("--features={feature}"));
    }
    // What: pass cargo's own switch to `cargo binstall` when the row sets `cargoNoDefaultFeatures`.
    // Why: a crate whose default features link a library this machine lacks is built only with them off,
    //  and `cargo binstall` hands the switch to the `cargo install` it falls back to
    //  (its own help lists `--no-default-features` beside `--features`, both taking effect only on that fallback).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (tool.declaration.options.cargoNoDefaultFeatures) args.push('--no-default-features');
    // ```
    if tool.declaration.options.cargo_no_default_features {
        args.push("--no-default-features".to_string());
    }
    args.push(crate_name.clone());
    let mut env = ctx.path_env();
    if let Some(token) = ctx.github_token() {
        env.insert("GITHUB_TOKEN".to_string(), token);
    }
    let request: RunRequest = RunRequest {
        command: "cargo".to_string(),
        args,
        env: Some(env),
        cwd: None,
        // A compile or an install from crates.io is waited for however long it needs;
        // only the two read-only `rustup` questions carry a deadline.
        deadline: None,
    };
    let outcome: RunOutcome = ctx.run(&request);
    if !outcome.succeeded() {
        if repository_crate
            && let Some(error) = no_archive_failure(
                ctx.scope.kind,
                &tool.declaration.id,
                &crate_name,
                &tool.version,
                &outcome,
            )
        {
            return Err(error);
        }
        return Err(failed_step(
            "cargo binstall",
            &tool.declaration.id,
            &outcome,
        ));
    }
    let mut warnings: Vec<String> = Vec::new();
    if repository_crate {
        point_current_at_newest(&ctx.scope.toolchain_root, &crate_name)?;
        let (_removed, kept) =
            remove_older_than_newest_with_kept(&ctx.scope.toolchain_root, &crate_name)?;
        warnings.extend(kept);
    }
    return Ok(warnings);
}

/// What:
/// Installs one crate from a git source at a pinned revision into the tool's own install directory.
/// Why:
/// The revision is the request's range with a leading `ref:` removed,
/// or the range as it stands.
/// A request that pins no revision carries the range `latest`,
/// which is passed to `--rev` unchanged and that cargo refuses,
/// so a git entry must pin the revision it wants.
/// The build is made in a hidden directory beside the version's name and given that name only when it has finished,
/// because `cargo install --root` creates the directory it is given before it fetches anything,
/// so a refused fetch would otherwise leave an empty directory every later run reads as an installed tool
/// (`cargo_git`,
/// issue 6682).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installCargoGit(ctx: Context, tool: LockedTool): void
/// ```
pub fn install_cargo_git(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Vec<String>, ToolchainError> {
    let Origin::Git(url) = tool.declaration.request.origin() else {
        return Err(ToolchainError::failure(format!(
            "toolchain plan entry {} installs from git but its request is not git:<url>@<revision>",
            tool.declaration.id
        )));
    };
    let revision: String = tool
        .declaration
        .request
        .range
        .strip_prefix("ref:")
        .unwrap_or(&tool.declaration.request.range)
        .to_string();
    let install_dir: PathBuf = tool_install_dir(
        &ctx.scope.toolchain_root,
        &tool.declaration.id,
        &tool.version,
    )?;
    // What: the hidden directory this run builds in,
    //  named after the version and this process.
    // Why: a `cargo install --root` that fails must leave nothing at the version's name,
    //  and the name records the process that made it, so a later run can tell it from a live one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staging = stagingDirOf(installDir);
    // ```
    // What: the version's name already holds a build an earlier release made, which this run adopts.
    // Why: that release wrote no completion marker,
    //  so the tool reads as absent and would be rebuilt from source once on every machine after upgrading,
    //  while cargo's own record and every declared program tell a finished build from a killed one
    //  (`a_cargo_record_says_the_build_finished` says why the record can be trusted).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (aCargoRecordSaysTheBuildFinished(tool, installDir)) { writeCompletionMarkerWithoutADigest(installDir, tool.id, tool.version); return; }
    // ```
    if a_cargo_record_says_the_build_finished(tool, &install_dir) {
        return write_completion_marker_without_a_digest(
            &install_dir,
            &tool.declaration.id,
            &tool.version,
        )
        .map(|()| return Vec::new());
    }
    let staging: PathBuf = staging_dir_of(&install_dir);
    // A leftover of a killed run that had this process id would be built into.
    discard_path(&staging);
    if let Err(error) = fs::create_dir_all(&staging) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(&staging)
        )));
    }
    let staging_text: String = staging.to_string_lossy().to_string();
    let package: String = package_name(tool);
    let request: RunRequest = ctx.request(
        "cargo",
        &[
            "install",
            "--git",
            &url,
            "--rev",
            &revision,
            "--root",
            &staging_text,
            &package,
        ],
    );
    if let Err(error) = run_checked(ctx, &request, "cargo install --git", &tool.declaration.id) {
        discard_path(&staging);
        return Err(error);
    }
    // What: the executables the exposure folder is about to link, looked for in the build that just finished.
    // Why: a build that holds none of them installs nothing a person can run, and the version's name must not be given it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missing = theBinsThePlanDeclaresThatAreMissing(tool, staging);
    // ```
    let missing: Vec<String> = the_bins_the_plan_declares_that_are_missing(tool, &staging);
    if !missing.is_empty() {
        discard_path(&staging);
        return Err(no_install_from_this_build(tool, &staging, &missing));
    }
    return publish_the_finished_build(tool, &staging, &install_dir).map(|()| return Vec::new());
}

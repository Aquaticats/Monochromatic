//! What:
//! The uv route's two-step install:
//! uv first builds and installs the wanted version in a staging folder of its own,
//! which fills uv's cache and leaves the real tool untouched,
//! and only after that succeeds does uv touch the real tool,
//! with a copy of the old environment and its entrypoints restored when the real step fails.
//! Why:
//! uv 0.14.0 removes an existing tool environment before it builds the new version's wheels
//! (`crates/uv-tool-commands/src/install.rs` `create_environment`,
//! then `sync_environment`'s failure cleanup),
//! so one refused compiler in the new version deleted the working old program.
//! Staging makes every build failure happen before the real tool is touched,
//! and the backup keeps a failure of the real step from losing the old program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function installUvWithAStagedReplacement(ctx: Context, tool: LockedTool, uvText: string, args: string[], mayCompile: boolean): void
//! ```

/// Imports `BTreeMap` from `std::collections`,
/// the sorted map a child's environment is carried in.
use std::collections::BTreeMap;
/// Imports `fs` from `std`,
/// which copies,
/// removes and reads the tool folder.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the answer of an installer that could only build.
use super::super::compiling_on_this_computer::would_compile;
/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports the shared link write and failure sentence from `super::super::install_support`.
use super::super::install_support::{
    atomic_symlink,
    failed_step,
};
/// Imports the two uv directories from `super::super::layout`.
use super::super::layout::{
    uv_tool_bin_dir,
    uv_tool_dir,
};
/// Imports uv's own tool name rule from `super::super::manager_installs`.
use super::super::manager_installs::the_uv_name;
/// Imports `LockedTool` from `super::super::model`.
use super::super::model::LockedTool;
/// Imports what this module uses from `super::super::observe`.
use super::super::observe::{
    observe_tool,
    package_name,
    satisfies_lock,
};
/// Imports the request a program is started with and the answer it gives.
use super::super::runner::{
    RunOutcome,
    RunRequest,
};
/// Imports the compiler refusal folder,
/// its environment,
/// its text helper and the refusal reader.
use super::super::the_folder_that_refuses_compilers::{
    env_text,
    refused_compiler_lines,
    the_environment_that_refuses_compilers,
    the_folder_that_refuses_compilers,
};
/// Imports the rule a path in a printed refusal obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Installs `tool` through `uv tool install --force` once when it has no old environment,
/// and otherwise in a staging folder first,
/// then in the real uv folder with a backup of the old environment.
/// Why:
/// A build failure in the staging step leaves the real tool exactly as it was,
/// and a failure of the real step restores the old environment and entrypoints,
/// so an old program stays runnable after either failure;
/// a fresh tool has nothing old to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installUvKeepingTheOldTool(ctx, tool, uvText, args, mayCompile) {
///   if (!oldEnvironmentExists()) return installUvOnce(...);
///   stage(); backupOld(); tryReal(); readBack(); cleanup();
/// }
/// ```
pub(super) fn install_uv_keeping_the_old_tool(
    ctx: &Context,
    tool: &LockedTool,
    uv_text: &str,
    args: &[&str],
    may_compile: bool,
) -> Result<(), ToolchainError> {
    let package: String = package_name(tool);
    let name: String = the_uv_name(&package);
    let real_tool_root: PathBuf = uv_tool_dir(ctx.env, &ctx.scope.home);
    let real_environment: PathBuf = real_tool_root.join(&name);
    if fs::symlink_metadata(&real_environment).is_err() {
        return install_uv_once(ctx, tool, uv_text, args, may_compile);
    }
    let real_bin: PathBuf = uv_tool_bin_dir(ctx.env, &ctx.scope.home);
    let operation: String = std::process::id().to_string();
    let staging_root: PathBuf = ctx
        .scope
        .state_dir
        .join("uv-install-staging")
        .join(&operation);
    let staging_tool_root: PathBuf = staging_root.join("tools");
    let staging_bin: PathBuf = staging_root.join("bin");
    if let Err(error) = fs::create_dir_all(&staging_bin) {
        return Err(ToolchainError::failure(format!(
            "cannot create the uv staging folder at {}: {error}",
            shown_in_a_sentence(&staging_root)
        )));
    }
    // What: the compiler refusal folder when this run may not compile, or nothing when it may.
    // Why: both installs need the same fence, and the staging one is the call that meets a build.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = mayCompile ? undefined : theFolderThatRefusesCompilers(ctx.scope.stateDir);
    // ```
    let folder: Option<PathBuf> = if may_compile {
        None
    } else {
        Some(the_folder_that_refuses_compilers(&ctx.scope.state_dir)?)
    };
    let staging_env: BTreeMap<String, String> =
        the_uv_environment(ctx, folder.as_deref(), &staging_tool_root, &staging_bin);
    let staging_outcome: RunOutcome =
        ctx.run(&RunRequest::new(uv_text, args).with_env(staging_env));
    if !staging_outcome.succeeded() {
        remove_quietly(&staging_root);
        return Err(the_uv_failure(tool, &staging_outcome, may_compile));
    }
    // What: the old environment's entrypoint links, read before uv can remove them.
    // Why: a failure of the real step restores these links, including when the old receipt was missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldEntrypoints = symlinksInto(realBin, realEnvironment);
    // ```
    let old_entrypoints: Vec<(PathBuf, PathBuf)> =
        entrypoints_into(&real_bin, &real_environment);
    let had_environment: bool = fs::symlink_metadata(&real_environment).is_ok();
    let backup_root: PathBuf = ctx
        .scope
        .state_dir
        .join("uv-install-backup")
        .join(&operation);
    let backup_environment: PathBuf = backup_root.join("environment");
    if had_environment
        && let Err(error) = copy_a_directory(&real_environment, &backup_environment)
    {
        remove_quietly(&staging_root);
        remove_quietly(&backup_root);
        return Err(ToolchainError::failure(format!(
            "cannot copy the old uv tool environment at {} before replacing it: {error}",
            shown_in_a_sentence(&real_environment)
        )));
    }
    let real_env: BTreeMap<String, String> =
        the_uv_environment(ctx, folder.as_deref(), &real_tool_root, &real_bin);
    let real_outcome: RunOutcome = ctx.run(&RunRequest::new(uv_text, args).with_env(real_env));
    if !real_outcome.succeeded() {
        let failure: ToolchainError = the_uv_failure(tool, &real_outcome, may_compile);
        return Err(restore_or_join(
            &real_environment,
            &backup_environment,
            had_environment,
            &old_entrypoints,
            &staging_root,
            &backup_root,
            failure,
        ));
    }
    if let Err(read_back_error) = read_back_installed_uv_tool(ctx, tool) {
        return Err(restore_or_join(
            &real_environment,
            &backup_environment,
            had_environment,
            &old_entrypoints,
            &staging_root,
            &backup_root,
            read_back_error,
        ));
    }
    remove_quietly(&staging_root);
    remove_quietly(&backup_root);
    return Ok(());
}

/// What:
/// Installs `tool` through `uv tool install --force` once,
/// when it has no old environment to keep.
/// Why:
/// A tool that is not installed has no old program to lose,
/// so the single call with the compiler fence behaves as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installUvOnce(ctx, tool, uvText, args, mayCompile): void
/// ```
fn install_uv_once(
    ctx: &Context,
    tool: &LockedTool,
    uv_text: &str,
    args: &[&str],
    may_compile: bool,
) -> Result<(), ToolchainError> {
    let folder: Option<PathBuf> = if may_compile {
        None
    } else {
        Some(the_folder_that_refuses_compilers(&ctx.scope.state_dir)?)
    };
    let real_tool_root: PathBuf = uv_tool_dir(ctx.env, &ctx.scope.home);
    let real_bin: PathBuf = uv_tool_bin_dir(ctx.env, &ctx.scope.home);
    let env: BTreeMap<String, String> =
        the_uv_environment(ctx, folder.as_deref(), &real_tool_root, &real_bin);
    let outcome: RunOutcome = ctx.run(&RunRequest::new(uv_text, args).with_env(env));
    if !outcome.succeeded() {
        return Err(the_uv_failure(tool, &outcome, may_compile));
    }
    return read_back_installed_uv_tool(ctx, tool);
}

/// What:
/// The environment one uv install call gets:
/// the compiler fence when `folder` is present,
/// else the ordinary toolchain environment,
/// with `UV_TOOL_DIR` and `UV_TOOL_BIN_DIR` set to the two folders it is to use.
/// Why:
/// The staging call and the real call differ only in those two folders,
/// so one builder keeps every other variable the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUvEnvironment(ctx, folder, toolRoot, binDir): Record<string, string>
/// ```
fn the_uv_environment(
    ctx: &Context,
    folder: Option<&Path>,
    tool_root: &Path,
    bin_dir: &Path,
) -> BTreeMap<String, String> {
    let mut env: BTreeMap<String, String> = match folder {
        Some(folder) => the_environment_that_refuses_compilers(ctx.scope, ctx.env, folder),
        None => ctx.path_env(),
    };
    env.insert("UV_TOOL_DIR".to_string(), env_text(tool_root));
    env.insert("UV_TOOL_BIN_DIR".to_string(), env_text(bin_dir));
    return env;
}

/// What:
/// The failure a failed uv install answer becomes:
/// a "would compile" answer when a compiler stand-in refused and this run may not compile,
/// else the ordinary failed-step sentence.
/// Why:
/// The staging step is where a build refusal arrives,
/// and the sync treats that answer as a tool that stays behind instead of a failed install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUvFailure(tool, outcome, mayCompile): ToolchainError
/// ```
fn the_uv_failure(
    tool: &LockedTool,
    outcome: &RunOutcome,
    may_compile: bool,
) -> ToolchainError {
    if !may_compile {
        let refused: Vec<String> = refused_compiler_lines(&outcome.stderr);
        if !refused.is_empty() {
            let mut why: Vec<String> = refused;
            why.push(
                "uv would have had to build it, or a package it depends on, from source, and no compiler was started"
                    .to_string(),
            );
            return would_compile(why);
        }
    }
    return failed_step("uv tool install", &tool.declaration.id, outcome);
}

/// What:
/// The symlinks in `bin_dir` whose target lies inside `environment`,
/// as `(link, target)` pairs.
/// Why:
/// uv records a tool's programs only as symlinks into its environment folder,
/// and a half-made environment may have lost its receipt while these links still name the old program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entrypointsInto(binDir: Path, environment: Path): [Path, Path][]
/// ```
fn entrypoints_into(
    bin_dir: &Path,
    environment: &Path,
) -> Vec<(PathBuf, PathBuf)> {
    let Ok(entries) = fs::read_dir(bin_dir) else {
        return Vec::new();
    };
    let mut found: Vec<(PathBuf, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        let Ok(target) = fs::read_link(&path) else {
            continue;
        };
        if target.starts_with(environment) {
            found.push((path, target));
        }
    }
    return found;
}

/// What:
/// Copies the directory tree at `source` to `destination`,
/// keeping symlinks as symlinks.
/// Why:
/// A uv tool environment is a virtual environment of files,
/// directories and symlinks,
/// and the old one has to survive uv removing the real folder during its install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyADirectory(source: Path, destination: Path): Result<void, io::Error>
/// ```
fn copy_a_directory(
    source: &Path,
    destination: &Path,
) -> Result<(), std::io::Error> {
    // What: the pairs of source and destination folders still to copy.
    // Why: an explicit stack copies a deep environment without recursion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending: [Path, Path][] = [[source, destination]];
    // ```
    let mut pending: Vec<(PathBuf, PathBuf)> =
        vec![(source.to_path_buf(), destination.to_path_buf())];
    while let Some((from, to)) = pending.pop() {
        fs::create_dir_all(&to)?;
        for entry in fs::read_dir(&from)? {
            let entry = entry?;
            let target: PathBuf = to.join(entry.file_name());
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                let link: PathBuf = fs::read_link(entry.path())?;
                std::os::unix::fs::symlink(&link, &target)?;
            } else if kind.is_dir() {
                pending.push((entry.path(), target));
            } else {
                fs::copy(entry.path(), &target)?;
                let permissions = fs::metadata(entry.path())?.permissions();
                fs::set_permissions(&target, permissions)?;
            }
        }
    }
    return Ok(());
}

/// What:
/// Restores a backed-up uv tool after a failed real step and returns `failure`,
/// joined with the restore failure when the restore itself failed.
/// Why:
/// The old program must be runnable after any failure,
/// and a restore that failed has to be visible rather than hidden by the original failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreOrJoin(realEnv, backupEnv, hadEnv, entrypoints, stagingRoot, backupRoot, failure): ToolchainError
/// ```
fn restore_or_join(
    real_environment: &Path,
    backup_environment: &Path,
    had_environment: bool,
    entrypoints: &[(PathBuf, PathBuf)],
    staging_root: &Path,
    backup_root: &Path,
    failure: ToolchainError,
) -> ToolchainError {
    let restored: Result<(), ToolchainError> = restore_the_old_uv_tool(
        real_environment,
        backup_environment,
        had_environment,
        entrypoints,
    );
    remove_quietly(staging_root);
    remove_quietly(backup_root);
    return match restored {
        Ok(()) => failure,
        Err(restore_error) => ToolchainError::failure(format!(
            "{}; restoring the old uv tool also failed: {}",
            failure.text(),
            restore_error.text()
        )),
    };
}

/// What:
/// Puts the backed-up environment and entrypoints back in place.
/// Why:
/// uv removes both the old environment and its entrypoints before it builds a new tool,
/// so after a failed real step both the folder and its links have to come back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreTheOldUvTool(realEnv, backupEnv, hadEnv, entrypoints): void
/// ```
fn restore_the_old_uv_tool(
    real_environment: &Path,
    backup_environment: &Path,
    had_environment: bool,
    entrypoints: &[(PathBuf, PathBuf)],
) -> Result<(), ToolchainError> {
    if had_environment {
        remove_a_path(real_environment)?;
        copy_a_directory(backup_environment, real_environment).map_err(|error| {
            ToolchainError::failure(format!(
                "cannot copy {} back to {}: {error}",
                shown_in_a_sentence(backup_environment),
                shown_in_a_sentence(real_environment)
            ))
        })?;
    }
    for (link, target) in entrypoints {
        remove_a_path(link)?;
        atomic_symlink(link, target).map_err(|error| {
            ToolchainError::failure(format!(
                "cannot restore the uv entrypoint {}: {}",
                shown_in_a_sentence(link),
                error.text()
            ))
        })?;
    }
    return Ok(());
}

/// What:
/// Removes one path if it exists,
/// whether it is a directory,
/// a symlink or a file.
/// Why:
/// uv may have left a directory,
/// a link or nothing at the name being replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAPath(path: Path): void
/// ```
fn remove_a_path(path: &Path) -> Result<(), ToolchainError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read {} while restoring the uv tool: {error}",
                shown_in_a_sentence(path)
            )));
        }
    };
    let kind = metadata.file_type();
    let removed: std::io::Result<()> = if kind.is_dir() && !kind.is_symlink() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    if let Err(error) = removed {
        return Err(ToolchainError::failure(format!(
            "cannot remove {} while restoring the uv tool: {error}",
            shown_in_a_sentence(path)
        )));
    }
    return Ok(());
}

/// What:
/// Removes a temporary staging or backup folder,
/// ignoring a failure.
/// Why:
/// Cleanup after the real work must not hide the answer the install already has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeQuietly(path: Path): void { fs.rmSync(path, { recursive: true, force: true }); }
/// ```
fn remove_quietly(path: &Path) {
    let _ = fs::remove_dir_all(path);
}

/// What:
/// Reads the installed tool back with `uv tool list` after a successful install,
/// and fails when the package is absent or listed at another version.
/// Why:
/// The listing is the same one `list` reads,
/// so a tool uv wrote where its own listing cannot read it fails here,
/// naming the package,
/// the locked version,
/// what the listing said and the directory to check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBackInstalledUvTool(ctx, tool): void
/// ```
fn read_back_installed_uv_tool(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    let package: String = package_name(tool);
    let observed: Option<String> = observe_tool(ctx, tool)?;
    if let Some(version) = observed.as_deref()
        && satisfies_lock(tool, version)
    {
        return Ok(());
    }
    return Err(ToolchainError::failure(format!(
        "`uv tool install` exited 0 for {package} {} (tool {}), but `uv tool list` then reports {package} {}; \
         uv left nothing its own listing can read. Check that the tool's directory, which `uv tool dir` names, resolves \
         and that `uv tool list` names {package}, then run the install again",
        tool.version,
        tool.declaration.id,
        match observed.as_deref() {
            Some(version) => format!("listed at version {version}"),
            None => "absent".to_string(),
        }
    )));
}

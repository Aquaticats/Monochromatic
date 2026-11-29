//! What:
//! The installed version of a tool whose record is a file the installer left:
//! cargo's own `.crates.toml` in the crate's version directory,
//! the Android command-line tools' directory with the programs the plan declares,
//! the version directory an archive install left,
//! the finished build a `git` install left,
//! and the executables a Go install wrote.
//! Why:
//! A version directory proves nothing where a program is the record:
//! `install` creates the directory before `go` runs,
//! so reading it would report a tool with no binaries as installed,
//! and the executables in the route's `bin` directory are the whole record.
//! A directory cargo never recorded is an unfinished install and counts as absent,
//! and so is a directory a `cargo install --git` left before its build finished
//! (`cargo_git`:
//! the marker and the executables the plan declares are what a finished build leaves).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function observeCargoBinstall(ctx: Context, tool: LockedTool): string | undefined
//! export function observeCargoGit(scope: Scope, tool: LockedTool): string | undefined
//! export function observeAndroidSdk(ctx: Context, tool: LockedTool): string | undefined
//! export function observeVersionDirectory(ctx: Context, tool: LockedTool): string | undefined
//! export function observeGoInstall(ctx: Context, tool: LockedTool): string | undefined
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the question whether a build from a Git source finished.
use super::super::cargo_git::the_build_is_finished;
/// Imports `observed_cargo_version` from `super::super::cargo_installs`.
use super::super::cargo_installs::observed_cargo_version;
/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports what this module uses from `super::super::layout`.
use super::super::layout::{
    find_tool_bin,
    go_bin_dir_of,
    is_executable,
    tool_directory,
    tool_install_dir,
};
/// Imports `LockedTool` from `super::super::model`.
use super::super::model::LockedTool;
/// Imports `Scope` from `super::super::scope`.
use super::super::scope::Scope;
/// Imports the question whether a finished copy lost a program its own record names.
use super::super::the_programs_a_finished_install_recorded::a_recorded_program_is_missing;

/// The cargo install root of the crate's version directory,
/// for the cargo-binstall route (never `cargo binstall --list` or `$CARGO_HOME`,
/// which describe the shared install).
pub(super) fn observe_cargo_binstall(
    ctx: &Context,
    tool: &LockedTool,
) -> Option<String> {
    return observed_cargo_version(ctx.scope, tool);
}

/// What:
/// The Android command-line tools directory for the locked version,
/// together with every program the plan declares,
/// for the android-sdk route.
/// Why:
/// The unpacking of the command-line tools finishes before `android sdk install` runs the packages,
/// so a directory named for the version proves that the tools were unpacked and not that the packages are there:
/// a package step that failed left no `adb` and nothing that reads the directory would say so.
/// The declared programs are what the exposure folder links,
/// so they are what an install has to hold,
/// and the search is the same one the farm makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function observeAndroidSdk(ctx: Context, tool: LockedTool): string | undefined {
///   const install = toolInstallDir(ctx.scope.toolchainRoot, tool.id, tool.version);
///   if (!exists(join(install, 'cmdline-tools', tool.version))) return undefined;
///   for (const name of tool.bins) if (!findToolBin(tool, name, ctx.scope, ctx.env, [], undefined)) return undefined;
///   return tool.version;
/// }
/// ```
pub(super) fn observe_android_sdk(
    ctx: &Context,
    tool: &LockedTool,
) -> Option<String> {
    // A name that is not one plain directory name is refused where the lock is decoded; for any other value the
    // answer "not installed" is the safe one.
    let install: PathBuf = tool_install_dir(
        &ctx.scope.toolchain_root,
        &tool.declaration.id,
        &tool.version,
    )
    .ok()?;
    if !install.join("cmdline-tools").join(&tool.version).exists() {
        return None;
    }
    for name in &tool.declaration.bins {
        // What: the same search the farm makes for that program, whose answer is discarded.
        // Why: the question is whether it is there; a `None` is the answer that the package step did not run.
        find_tool_bin(tool, name, ctx.scope, ctx.env, &[], None)?;
    }
    return Some(tool.version.clone());
}

/// What:
/// The version a build from a Git source is at,
/// for the cargo-git route:
/// the locked version when its directory holds a finished build,
/// otherwise the first other version directory that does,
/// otherwise `None`.
/// Why:
/// `cargo install --root` creates the directory it is given before it fetches anything,
/// so an empty directory named for a revision is what a refused fetch leaves,
/// and reading it as installed made `list` print `ok` for a tool that was never installed and no
/// later `install` retry it (issue 6682).
/// A finished build is the marker written last and every executable the plan declares,
/// which is the same question the install itself asks before it gives the version its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function observeCargoGit(scope: Scope, tool: LockedTool): string | undefined {
///   const root = toolDirectory(scope.toolchainRoot, tool.id);
///   for (const name of [tool.version, ...versionDirectoryNames(root).filter((n) => n !== tool.version)])
///     if (theBuildIsFinished(tool, join(root, name))) return name;
///   return undefined;
/// }
/// ```
pub(super) fn observe_cargo_git(
    scope: &Scope,
    tool: &LockedTool,
) -> Option<String> {
    let tool_root: PathBuf = tool_directory(&scope.toolchain_root, &tool.declaration.id).ok()?;
    let mut candidates: Vec<String> = vec![tool.version.clone()];
    for name in version_directory_names(&tool_root) {
        if name != tool.version {
            candidates.push(name);
        }
    }
    for name in candidates {
        let Ok(directory) = tool_install_dir(&scope.toolchain_root, &tool.declaration.id, &name)
        else {
            continue;
        };
        if the_build_is_finished(tool, &directory) {
            return Some(name);
        }
    }
    return None;
}

/// The names of the version directories directly inside one tool's directory,
/// sorted (a missing or unreadable directory has none).
fn version_directory_names(tool_root: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(tool_root) else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().to_string();
        if entry.path().is_dir() && !name.starts_with('.') {
            names.push(name);
        }
    }
    names.sort();
    return names;
}

/// What:
/// The tool's own install directory,
/// for the routes that leave no record elsewhere (archive,
/// rustup-components):
/// the locked version when its directory exists and holds every program its record names,
/// otherwise the first other version directory that does,
/// otherwise `None`.
/// Why:
/// An archive install writes the programs it placed into the version directory's record,
/// because the directory alone says nothing about which of the plan's programs the archive held;
/// a copy that lost one is drift the next install replaces
/// (issue 6682's second ask,
/// M3 of the second-pass read of `0.2.7-alpha.23`).
/// A copy an earlier release left carries no record,
/// and is read as the directory alone was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function observeVersionDirectory(ctx: Context, tool: LockedTool): string | undefined
/// ```
pub(super) fn observe_version_directory(
    ctx: &Context,
    tool: &LockedTool,
) -> Option<String> {
    let tool_root: PathBuf =
        tool_directory(&ctx.scope.toolchain_root, &tool.declaration.id).ok()?;
    let mut candidates: Vec<String> = vec![tool.version.clone()];
    for name in version_directory_names(&tool_root) {
        if name != tool.version {
            candidates.push(name);
        }
    }
    for name in candidates {
        let Ok(directory) =
            tool_install_dir(&ctx.scope.toolchain_root, &tool.declaration.id, &name)
        else {
            continue;
        };
        if !directory.is_dir() {
            continue;
        }
        // What: whether a program this install placed is gone from the copy.
        // Why: such a copy is unfinished, so the next install replaces it rather than reading it as ok.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (aRecordedProgramIsMissing(directory) !== undefined) continue;
        // ```
        if a_recorded_program_is_missing(&directory).is_some() {
            continue;
        }
        return Some(name);
    }
    return None;
}

/// Whether the `bin` directory of one Go-installed version holds what `go install` writes there:
/// every executable the declaration names,
/// or any executable file when it names none.
fn go_bins_present(
    bin_dir: &Path,
    tool: &LockedTool,
) -> bool {
    if tool.declaration.bins.is_empty() {
        let Ok(entries) = fs::read_dir(bin_dir) else {
            return false;
        };
        for entry in entries.flatten() {
            if is_executable(&entry.path()) {
                return true;
            }
        }
        return false;
    }
    for name in &tool.declaration.bins {
        if !is_executable(&bin_dir.join(name)) {
            return false;
        }
    }
    return true;
}

/// What:
/// The version a Go-installed tool is at,
/// for the go-install route:
/// the locked version when the `bin` directory this route gives `go install` as `GOBIN` holds the executables it was
/// to write,
/// otherwise the first other version whose `bin` directory does,
/// otherwise `None`.
/// Why:
/// A Go install writes no record anywhere:
/// its executables are the whole record,
/// in the same way cargo's record is the whole record of a cargo install.
/// The version directory is not a record at all,
/// because the installer creates it before `go` runs,
/// so reading it would report a tool with no binaries as installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function observeGoInstall(ctx: Context, tool: LockedTool): string | undefined
/// ```
pub(super) fn observe_go_install(
    ctx: &Context,
    tool: &LockedTool,
) -> Option<String> {
    let mut candidates: Vec<String> = vec![tool.version.clone()];
    let Ok(tool_root) = tool_directory(&ctx.scope.toolchain_root, &tool.declaration.id) else {
        return None;
    };
    for name in version_directory_names(&tool_root) {
        if name != tool.version {
            candidates.push(name);
        }
    }
    for name in candidates {
        let Ok(bin_dir) = go_bin_dir_of(&ctx.scope.toolchain_root, &tool.declaration.id, &name)
        else {
            continue;
        };
        if go_bins_present(&bin_dir, tool) {
            return Some(name);
        }
    }
    return None;
}

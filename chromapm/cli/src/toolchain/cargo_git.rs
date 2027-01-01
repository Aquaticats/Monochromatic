//! What:
//! What a build from a Git source leaves,
//! and when it counts as finished:
//! the build is made in a hidden directory beside the version's name,
//! the completion marker is written there last,
//! and the finished build is then given the version's name in one rename.
//! Why:
//! `cargo install --root <directory>` creates that directory before it fetches anything,
//! so a build whose `git fetch` is refused left an empty directory named for the locked revision;
//! every later run read that directory as an installed tool,
//! `list` printed `ok`,
//! and the next `install` counted the tool unchanged and retried nothing (issue 6682).
//! A directory at the version's name is now a build that finished:
//! the marker is written after `cargo` exited 0 and after every executable the plan declares was found,
//! so a build that fails or is killed leaves only a hidden name that no version scan lists,
//! which is the rule the `archive` route keeps for the same reason
//! (`archive_staging`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cargo-git.ts
//! export function theBinsThePlanDeclaresThatAreMissing(tool: LockedTool, directory: string): string[];
//! export function aCargoRecordSaysTheBuildFinished(tool: LockedTool, directory: string): boolean;
//! export function theBuildIsFinished(tool: LockedTool, versionDirectory: string): boolean;
//! export function noInstallFromThisBuild(tool: LockedTool, directory: string, missing: string[]): ToolchainError;
//! export function publishTheFinishedBuild(tool: LockedTool, staging: string, versionDirectory: string): void;
//! ```

/// Imports `Path` from `std::path`.
use std::path::Path;

/// Imports the marker a build with no archive digest writes,
/// the question whether a directory carries it,
/// and the publish that gives a version its name.
use super::archive_staging::{
    has_complete_marker,
    publish_staged,
    write_completion_marker_without_a_digest,
};
/// Imports cargo's own record reader,
/// the file a build from a Git source leaves under its root,
/// from `super::cargo_record`.
use super::cargo_record::read_recorded_installs;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports the bounded search for one executable below a directory.
use super::layout::find_bin_under;
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;
/// Imports `package_name` from `super::observe`.
use super::observe::package_name;

/// What:
/// What a later install does with the finished build a failed publish names,
/// as the sentence of that failure says it.
/// Why:
/// The copy is a whole build of the version,
/// and no lock can vouch for bytes no hash checked,
/// so a later install builds the version again rather than publishing that copy;
/// the sentence says which run removes the directory and which one leaves it,
/// so a person reading the failure knows what to do with what it named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHAT_A_LATER_INSTALL_DOES_WITH_A_FINISHED_BUILD =
///   'A later install of that version builds it again rather than publishing that copy, ...';
/// ```
pub(crate) const WHAT_A_LATER_INSTALL_DOES_WITH_A_FINISHED_BUILD: &str = "A later install of that version builds it again rather than publishing that copy, because nothing hashed those bytes before the build finished; no install publishes or removes that directory, store prune removes it once the process that made it has ended, and that prune names the one it cannot judge and leaves it";

/// What:
/// The executables the plan declares for `tool` that `directory` does not hold.
/// Why:
/// The exposure folder links exactly these names,
/// so a build that holds none of them installs nothing a person can run,
/// and the same question decides what `list` reads of a finished build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theBinsThePlanDeclaresThatAreMissing(tool: LockedTool, directory: string): string[];
/// ```
pub fn the_bins_the_plan_declares_that_are_missing(
    tool: &LockedTool,
    directory: &Path,
) -> Vec<String> {
    let mut missing: Vec<String> = Vec::new();
    for name in &tool.declaration.bins {
        if find_bin_under(directory, name).is_none() {
            missing.push(name.clone());
        }
    }
    return missing;
}

/// What:
/// Whether the version directory holds a build that finished:
/// the completion marker is there,
/// and every executable the plan declares was found before it was written.
/// Why:
/// A directory alone proves nothing,
/// and neither does a marker alone:
/// the marker is written last,
/// so both are the install's own record that the build ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theBuildIsFinished(tool: LockedTool, versionDirectory: string): boolean;
/// ```
pub fn the_build_is_finished(
    tool: &LockedTool,
    version_dir: &Path,
) -> bool {
    if !has_complete_marker(version_dir) {
        return false;
    }
    return the_bins_the_plan_declares_that_are_missing(tool, version_dir).is_empty();
}

/// What:
/// Whether cargo's own record says a build of `tool` finished in `directory`,
/// and the directory still holds every program the plan declares:
/// `.crates.toml` names the crate with every one of them,
/// and each of them is still found there as an executable file.
/// Why:
/// A version directory an earlier release left for this route carries no completion marker,
/// because that marker is this release's,
/// so `list` reads it as absent and the first install after upgrading rebuilds a tool that works.
/// Cargo writes that record only after it moved every program into place
/// (`cargo_install::install_one` copies the binaries into a staging directory under the root,
/// renames them into `bin`,
/// and saves the tracker last),
/// so a populated record naming the crate,
/// beside every declared program,
/// is a finished build rather than a killed one:
/// a killed build leaves the two record files empty,
/// because the tracker creates them before it compiles anything.
/// A record that names a program the directory no longer holds is not this,
/// so a lost program still costs a rebuild (`the_build_is_finished` asks the same of a marked copy).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function aCargoRecordSaysTheBuildFinished(tool: LockedTool, directory: string): boolean
/// ```
pub fn a_cargo_record_says_the_build_finished(
    tool: &LockedTool,
    directory: &Path,
) -> bool {
    let crate_name: String = package_name(tool);
    for install in read_recorded_installs(directory).unwrap_or_default() {
        if install.crate_name != crate_name {
            continue;
        }
        for name in &tool.declaration.bins {
            if !install.bins.contains(name) {
                return false;
            }
        }
        return the_bins_the_plan_declares_that_are_missing(tool, directory).is_empty();
    }
    return false;
}

/// What:
/// The failure of a `cargo install --git` that exited 0 but wrote none of the executables the plan declares.
/// Why:
/// Nothing of such a build is exposed,
/// so the install did not happen and the plan is what has to change:
/// the message names the directory,
/// the programs the plan asks for,
/// and that remedy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function noInstallFromThisBuild(tool: LockedTool, directory: string, missing: string[]): ToolchainError;
/// ```
pub fn no_install_from_this_build(
    tool: &LockedTool,
    directory: &Path,
    missing: &[String],
) -> ToolchainError {
    let mut named: Vec<String> = Vec::new();
    for name in missing {
        named.push(format!("`{name}`"));
    }
    return ToolchainError::failure(format!(
        "`cargo install --git` exited 0 for {} at the locked version {} (tool {}), but {} then does not hold every executable the plan declares ({}); \
         a build from a Git source writes one executable per program into the `bin` directory of the root it is given, so the plan's `bins` for {} must \
         name programs the crate holds. Nothing was installed from that build: no version's name was given to it and the exposure folder links none of them",
        package_name(tool),
        tool.version,
        tool.declaration.id,
        directory.display(),
        named.join(", "),
        tool.declaration.id
    ));
}

/// What:
/// Gives the version's name the build that finished in `staging`,
/// writing the completion marker last.
/// Why:
/// The marker is what makes the version's name a finished build rather than a directory some process may still be writing.
/// The publish is the archive route's own,
/// with every program the plan declares as the question it asks of a copy already at the version's name,
/// so a copy another install published in the instant between is kept and this one is dropped,
/// while a copy that lost a declared program is replaced instead of making every later run throw its build away.
/// A publish that fails keeps the finished build under the hidden name this run holds it at,
/// and the failure ends with what a later install does with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function publishTheFinishedBuild(tool: LockedTool, staging: string, versionDirectory: string): void;  // throws
/// ```
pub fn publish_the_finished_build(
    tool: &LockedTool,
    staging: &Path,
    version_dir: &Path,
) -> Result<(), ToolchainError> {
    write_completion_marker_without_a_digest(staging, &tool.declaration.id, &tool.version)?;
    // What: the archive route's publish,
    //  which keeps a copy another install put at the version's name only when it holds every declared program,
    //  and drops this one then.
    // Why: the question `list` asks of the version's name and the question the publish asks of it must be the same,
    //  or a marked copy that lost a program reads drift while every install throws its fresh build away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // publishStaged(staging, versionDirectory, tool.bins);
    // ```
    if let Err(error) = publish_staged(staging, version_dir, &tool.declaration.bins) {
        return Err(ToolchainError::failure(format!(
            "{}. {WHAT_A_LATER_INSTALL_DOES_WITH_A_FINISHED_BUILD}",
            error.text()
        )));
    }
    return Ok(());
}

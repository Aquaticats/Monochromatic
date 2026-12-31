//! What:
//! Switching a tool's program link to a build program and back to the released one,
//! and the question `list` asks whether a tool runs from a build.
//! Why:
//! The version folder's program link is the one thing a switch writes in the toolchain store,
//! and it is written with the shared atomic symlink:
//! a temporary link in the same folder renamed over the program link,
//! so a kill at any moment leaves either the released program or the build program and never none.
//! The build program lies inside the same version folder,
//! under a folder whose name starts with the program's name,
//! which is the only place the machine's rule for the Git wrapper allows it,
//! and the link names it by a relative path.
//! The lock file is read and never written,
//! and the released program file is never changed or deleted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-program-switch.ts
//! export function useABuildProgram(scope, runner, toolId, file): string
//! export function useTheReleasedProgram(scope, toolId): string
//! export function whatAToolRunsFrom(scope, tool): BuildRun | undefined
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the system clock and the Unix epoch.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Imports the toolchain error type.
use super::super::error::ToolchainError;
/// Imports the shared atomic link write.
use super::super::install_support::atomic_symlink;
/// Imports the version directory builder.
use super::super::layout::tool_install_dir;
/// Imports the locked tool type `list` asks about.
use super::super::model::LockedTool;
/// Imports the rule that says a tool is a release archive this repository publishes.
use super::super::published_archive::is_published_archive;
/// Imports the runner seam that asks the build `--version`.
use super::super::runner::Runner;
/// Imports the scope type.
use super::super::scope::Scope;
/// Imports the atomic file write the record uses.
use super::super::util::write_atomically;

/// Imports the winning copy across both toolchain roots.
use super::super::across_roots::winning_copy;
/// Imports the check of the program file.
use super::a_program_this_machine_can_start::a_program_this_machine_can_start;
/// Imports what this module uses from the build copy and its record.
use super::the_build_copy::{
    BuildUseRecord,
    compact_stamp,
    copy_the_program,
    format_utc_timestamp,
    read_record,
    record_path,
    render_record,
    what_the_build_says_about_itself,
};
/// Imports the installed program resolution.
use super::the_installed_program::an_installed_program;

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What `list` names for a tool running from a build:
/// the moment the switch was made and what the build says about itself.
/// Why:
/// A person has to see which tools run builds rather than released programs,
/// and which build each one is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuildRun = { switchedAt: string; selfDescription: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildRun {
    /// The UTC moment of the switch.
    pub switched_at: String,
    /// What the build printed for `--version`.
    pub self_description: String,
}

/// The methods of `BuildRun`.
impl BuildRun {
    /// What:
    /// The one sentence a status line carries after it,
    /// without the parentheses.
    /// Why:
    /// The moment and the build's own words read as one clause,
    /// and the text form is written in one place so `format_status` does not repeat its wording.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sentence(): string
    /// ```
    pub fn sentence(&self) -> String {
        if self.self_description.is_empty() {
            return format!("runs a build switched at {}", self.switched_at);
        }
        return format!(
            "runs a build switched at {}: {}",
            self.switched_at, self.self_description
        );
    }
}

/// What:
/// Switches the program link of `tool_id` to a copy of `given` inside the tool's version folder and answers the one
/// line the command prints.
/// Why:
/// The checks run before any write,
/// the copy and its record are written before the link moves,
/// and the link moves in the shared atomic symlink as a relative path into the build folder,
/// so a kill at any instruction leaves the released program or the build program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function useABuildProgram(scope: Scope, runner: &Runner, toolId: string, given: string): string
/// ```
pub fn use_a_build_program(
    scope: &Scope,
    runner: &dyn Runner,
    tool_id: &str,
    given: &Path,
) -> Result<String, ToolchainError> {
    let target = an_installed_program(scope, tool_id)?;
    if let Err(reason) = a_program_this_machine_can_start(given) {
        return Err(ToolchainError::failure(format!(
            "use: {} is not a program this machine can start: {reason}",
            shown_in_a_sentence(given)
        )));
    }
    let record: PathBuf = record_path(&target.version_dir, &target.program);
    let existing: Option<BuildUseRecord> = read_record(&record);
    let released_target: PathBuf = match existing {
        Some(record) if !record.released_target.is_empty() => {
            PathBuf::from(&record.released_target)
        }
        _ => match fs::read_link(&target.program_link) {
            Ok(found) => found,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "use: cannot read the released link {}: {error}",
                    shown_in_a_sentence(&target.program_link)
                )));
            }
        },
    };
    let seconds: u64 = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_secs(),
        Err(_) => 0,
    };
    let switched_at: String = format_utc_timestamp(seconds);
    let stamp: String = compact_stamp(&switched_at);
    let (build_folder, build_path): (String, PathBuf) = copy_the_program(
        &target.version_dir,
        &target.program,
        &target.version,
        given,
        &stamp,
    )?;
    let self_description: String = what_the_build_says_about_itself(runner, &build_path);
    let written: BuildUseRecord = BuildUseRecord {
        tool: tool_id.to_string(),
        version: target.version.clone(),
        program: target.program.clone(),
        released_target: released_target.to_string_lossy().to_string(),
        build_folder: build_folder.clone(),
        switched_at: switched_at.clone(),
        self_description: self_description.clone(),
    };
    write_atomically(&record, render_record(&written).as_bytes())?;
    let relative_target: PathBuf = Path::new(&build_folder).join(&target.program);
    atomic_symlink(&target.program_link, &relative_target)?;
    if self_description.is_empty() {
        return Ok(format!(
            "use: {tool_id} {} now runs the build switched at {switched_at}",
            target.version
        ));
    }
    return Ok(format!(
        "use: {tool_id} {} now runs the build switched at {switched_at}: {self_description}",
        target.version
    ));
}

/// What:
/// Points the program link of `tool_id` back at the released program and answers the one line the command prints.
/// Why:
/// The released program file never moved and the record names the link target it had,
/// so the undo is the same atomic rename the switch made in the other direction;
/// a tool that already runs the released program is left unchanged and answered in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function useTheReleasedProgram(scope: Scope, toolId: string): string
/// ```
pub fn use_the_released_program(
    scope: &Scope,
    tool_id: &str,
) -> Result<String, ToolchainError> {
    let target = an_installed_program(scope, tool_id)?;
    let record: PathBuf = record_path(&target.version_dir, &target.program);
    let active: Option<BuildUseRecord> = match read_record(&record) {
        Some(found) => {
            let build_path: PathBuf = target
                .version_dir
                .join(&found.build_folder)
                .join(&target.program);
            if link_points_at_build(&target.program_link, &build_path) {
                Some(found)
            } else {
                None
            }
        }
        None => None,
    };
    let Some(active) = active else {
        let _ = fs::remove_file(&record);
        return Ok(format!(
            "use: {tool_id} {} already runs the released {}",
            target.version, target.program
        ));
    };
    let released_target: PathBuf = PathBuf::from(&active.released_target);
    atomic_symlink(&target.program_link, &released_target)?;
    let _ = fs::remove_file(&record);
    return Ok(format!(
        "use: {tool_id} {} runs the released {}",
        target.version, target.program
    ));
}

/// What:
/// Whether `tool` runs from a build right now,
/// with the moment of the switch and what the build says about itself,
/// or `None` when it runs the released program or is not a release archive this repository publishes.
/// Why:
/// `list` reads the version folder's link and the switch record rather than trusting a record alone,
/// so a later install of a newer version or a link a person restored by hand reads as the released program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function whatAToolRunsFrom(scope: Scope, tool: LockedTool): BuildRun | undefined
/// ```
pub fn what_a_tool_runs_from(
    scope: &Scope,
    tool: &LockedTool,
) -> Option<BuildRun> {
    if !is_published_archive(tool) {
        return None;
    }
    let winner = winning_copy(scope, tool)?;
    let program: &str = tool.declaration.bins.first()?.as_str();
    let version_dir: PathBuf =
        tool_install_dir(&winner.root, &tool.declaration.id, &winner.version).ok()?;
    let link: PathBuf = version_dir.join(program);
    let record_file: PathBuf = record_path(&version_dir, program);
    let recorded: BuildUseRecord = read_record(&record_file)?;
    let build_path: PathBuf = version_dir
        .join(&recorded.build_folder)
        .join(program);
    if !link_points_at_build(&link, &build_path) {
        return None;
    }
    return Some(BuildRun {
        switched_at: recorded.switched_at,
        self_description: recorded.self_description,
    });
}

/// What:
/// Whether the symbolic link at `link` resolves to `build_path`.
/// Why:
/// A record is only the account of a switch that was made,
/// and the link's own target is what proves the tool still runs that build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkPointsAtBuild(link: string, buildPath: string): boolean
/// ```
fn link_points_at_build(
    link: &Path,
    build_path: &Path,
) -> bool {
    let Ok(target) = fs::read_link(link) else {
        return false;
    };
    let resolved: PathBuf = if target.is_absolute() {
        target
    } else {
        match link.parent() {
            Some(parent) => parent.join(target),
            None => target,
        }
    };
    return match (
        fs::canonicalize(&resolved),
        fs::canonicalize(build_path),
    ) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    };
}

//! What:
//! The small file and process helpers every installer shares:
//! a download checked against the lock's SHA-256,
//!           archive extraction,
//! restoring execute bits,
//! an atomic symlink,
//! and the failure message for a program that
//!           exited non-zero.
//! Why:
//! Each helper has one behaviour the installers rely on,
//! and one place to test it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // install-support.ts
//! export function downloadVerified(ctx: Context, url: string, target: string, sha256: string): string
//! export function extractArchive(ctx: Context, archive: string, into: string): void
//! export function restoreExecBits(root: string, names: string[]): string[]
//! export function atomicSymlink(linkPath: string, target: string): void
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};
/// Imports `Duration` from `std::time`,
/// the length of the wait a deadline failure names.
use std::time::Duration;

/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `DEFAULT_MAX_DOWNLOAD_BYTES` from `super::http`.
use super::http::DEFAULT_MAX_DOWNLOAD_BYTES;
/// Imports what this module uses from `super::model`.
use super::model::{
    Artifact,
    LockedTool,
};
/// Imports what this module uses from `super::runner`,
/// including the slowest honest answer the deadline rests on,
/// which the sentence quotes as a ratio,
/// and the three ways a program this command started can end.
use super::runner::{
    RunOutcome,
    RunRequest,
    THE_SLOWEST_HONEST_ANSWER_MEASURED,
    TheEndOfAProgram,
};
/// Imports the shared named helpers.
use super::util::{
    file_name_os,
    file_name_text,
};

/// The one rename of a link write a build made for controls can refuse.
mod a_control_refuses_the_link_move;
/// The one atomic link write every installer shares,
/// and the failure its rename answers with.
mod the_atomic_symlink;
/// The name a link is written under while its write is between its two steps,
/// and what that name says about the install that holds it.
mod the_temporary_link_of_an_installer;

/// Imports the refusal of a link move a control plants,
/// and the function that plants it.
#[cfg(test)]
pub(crate) use self::a_control_refuses_the_link_move::{
    HowOften,
    refusing_the_next_link_move,
};
/// Re-exports the link write every installer shares.
pub use self::the_atomic_symlink::atomic_symlink;
/// Re-exports the name a held link carries,
/// the purpose its name records,
/// and the question the farm's rebuild asks of such a name.
pub(crate) use self::the_temporary_link_of_an_installer::{
    TEMPORARY_PURPOSE,
    liveness_of_the_installer,
    the_temporary_link_of,
};

/// How many levels below the install directory `restore_exec_bits` looks for the launchers.
const EXEC_SCAN_MAX_DEPTH: usize = 3;

/// The archive file-name endings `tar` or `unzip` can unpack.
pub const ARCHIVE_SUFFIXES: [&str; 6] = [".tar.gz", ".tgz", ".tar.xz", ".tar.bz2", ".tar", ".zip"];

/// What:
/// The artifact row of the host's platform for a tool,
/// or an error naming the tool and the platform.
/// Why:
/// A lock without a row for this platform cannot install the tool here;
/// the message says so rather than
///           failing later on an empty URL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function artifactForHost(tool: LockedTool, platform: string): Artifact  // throws
/// ```
pub fn artifact_for_host<'a>(
    scope: super::scope::ScopeKind,
    tool: &'a LockedTool,
    platform: &str,
) -> Result<&'a Artifact, ToolchainError> {
    for (row_platform, artifact) in &tool.artifacts {
        if row_platform == platform {
            return Ok(artifact);
        }
    }
    return Err(ToolchainError::failure(format!(
        "the toolchain lock has no artifact for {} on {platform}; run `{}` on a machine that resolves it, \
         or add the platform to the plan",
        tool.declaration.id,
        super::the_command_a_remedy_prints::the_command(scope, "update", "")
    )));
}

/// What:
/// The error text for a program that failed:
/// what was being done,
/// for which tool,
/// and what the program said.
/// Why:
/// Every installer reports failures the same way,
/// so a person reading the sync report always sees the tool and
///           the tool's own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function failedStep(what: string, tool: string, outcome: RunOutcome): ToolchainError
/// ```
pub fn failed_step(
    what: &str,
    tool_id: &str,
    outcome: &RunOutcome,
) -> ToolchainError {
    return ToolchainError::failure(format!(
        "{what} failed for {tool_id}: {}",
        outcome.failure_text()
    ));
}

/// Runs a request and turns a non-zero exit into a `failed_step` error naming `what` and the tool.
/// A program this command ended at its deadline is a failure of its own:
/// see `the_deadline_failure`.
pub fn run_checked(
    ctx: &Context,
    request: &RunRequest,
    what: &str,
    tool_id: &str,
) -> Result<RunOutcome, ToolchainError> {
    let outcome: RunOutcome = ctx.run(request);
    // What:
    // the two ways a run can end without an answer:
    // the program this command ended at its deadline,
    // and one that failed on its own.
    // Why:
    // An ended program's status is a signal's,
    // not the refusal its caller would read,
    // so it has to be reported as the deadline's own failure rather than as what the program said.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.end.theDeadlineEndedIt()) throw theDeadlineFailure(request, outcome.end); if (!outcome.succeeded()) throw failedStep(what, toolId, outcome);
    // ```
    if outcome.end.the_deadline_ended_it() {
        return Err(the_deadline_failure(request, &outcome.end));
    }
    if !outcome.succeeded() {
        return Err(failed_step(what, tool_id, &outcome));
    }
    return Ok(outcome);
}

/// What:
/// The failure a question becomes when this command ended the program at its deadline:
/// which question it was,
/// how long it waited,
/// that the toolchain's parts could not be read,
/// whether the stop itself was answered,
/// where the bound comes from,
/// and what a person can do next.
/// Why:
/// The two read-only `rustup` questions end at a deadline,
/// and the sentence has to keep their ending apart from an answer:
/// a reader who took it for "the toolchain holds nothing" would believe a state nobody observed,
/// and a reader who did not know the bound came from ordinary answers would take a slow machine for a missing toolchain.
/// A stop the kernel did not act on is a third state again,
/// and a sentence that promised the program ended would be false exactly when a person most needs to know why nothing came back.
/// The measurement is named as one taken for this release,
/// on one machine and on a date,
/// because a sentence that said "on this machine" claimed the figures described the reader's own.
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDeadlineFailure(request: RunRequest, end: TheEndOfAProgram): ToolchainError { return failure(`\`${request.line()}\` was still running ${seconds(end.waited())} s after this command started it,
/// ...`); }
/// ```
pub fn the_deadline_failure(
    request: &RunRequest,
    end: &TheEndOfAProgram,
) -> ToolchainError {
    // What:
    // how long this command waited before its deadline ended the wait,
    // which the sentence gives to a person.
    // Why:
    // The figure is a fact of the run and not of the request,
    // so it comes from the end and not from the bound.
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = end.waited() ?? 0;
    // ```
    let waited: Duration = end.waited().unwrap_or(Duration::ZERO);
    // What:
    // the sentence about the stop itself,
    // which is one of two:
    // the program ended when this command asked,
    // or it was still there when this command stopped asking.
    // Why:
    // The second is the state a bound cannot remove and words can still describe honestly,
    // so the sentence names what the kernel is holding and what ends it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopped = end.stillRunningAfterTheStop() ? ' The program was still there ' + seconds(end.stoppedFor()) + ' s after that stop, so this command stopped waiting for the program itself as well: a program the kernel is holding inside a call acts on no signal until that call returns, so it may still be in the process table and ends when that call does.' : '';
    // ```
    let stopped: String = match end {
        TheEndOfAProgram::StillRunningAfterTheStop { stopped_for, .. } => format!(
            " The program was still there {:.1} s after this command asked it to end, so this command stopped \
             waiting for the program itself as well: a program the kernel is holding inside a call acts on no \
             signal until that call returns, so it may still be in the process table and ends when that call does.",
            stopped_for.as_secs_f64()
        ),
        TheEndOfAProgram::EndedOnItsOwn | TheEndOfAProgram::StoppedAtTheDeadline(_) => String::new(),
    };
    // What:
    // the bound this command gave the question,
    // which is the length of the wait a person has to compare their machine against.
    // Why:
    // The command waits exactly the bound and then stops,
    // so the bound is what a person compares their machine against,
    // and the wait this command really made is a separate figure the sentence's first number gives.
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = request.deadline ?? waited;
    // ```
    let bound: Duration = request.deadline.unwrap_or(waited);
    // What:
    // how many times the slowest honest answer measured the bound is,
    // worked out from the two constants so the sentence cannot drift from them.
    // Why:
    // A stranger reading "0.5 s" has no way to know whether that is generous or tight,
    // and the ratio is what makes the figure judgeable against their own machine.
    // In TS you'd write (pseudocode):
    // ```ts
    // const times = Math.round(bound / THE_SLOWEST_HONEST_ANSWER_MEASURED);
    // ```
    let times: u128 = bound.as_micros() / THE_SLOWEST_HONEST_ANSWER_MEASURED.as_micros().max(1);
    return ToolchainError::failure(format!(
        "`{}` gave no answer within {:.1} s of this command starting it, so this command stopped waiting for it, \
         ending it if it was still running, and the toolchain's parts could not be read.{stopped} That is not an answer \
         that the toolchain holds nothing: this command stops rather than act on an answer that never came, so nothing \
         is installed, removed or written down on the strength of it. The bound is {:.1} s because that is about \
         {times} times the slowest of 1,200 ordinary answers these two questions gave in a measurement taken for this \
         release, on one machine, on 2026-11-30, so a machine whose ordinary answers are slower than that one's gets \
         less room than {times} times. A busy machine, the first question after a boot, or a toolchain folder on a \
         network file system can be slower than the measurement was. Run the command again when the machine is \
         quieter, and if the same question still does not answer, run `{}` yourself: what that prints, or the \
         toolchain folders it reads, is then what to look at",
        request.line(),
        waited.as_secs_f64(),
        bound.as_secs_f64(),
        request.line()
    ));
}

/// What:
/// Downloads `url` to `target`,
/// refusing the file unless its SHA-256 equals `sha256` (the value in the lock).
/// Why:
/// This is the verification step of the bootstrap and of every archive install:
/// the bytes are written beside
///           the target,
/// hashed while they stream in,
/// compared with the lock,
/// and renamed into place only on a match,
///           so an unverified file never sits at the target path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function downloadVerified(ctx: Context, url: string, target: string, sha256: string): string
/// ```
pub fn download_verified(
    ctx: &Context,
    url: &str,
    target: &Path,
    sha256: &str,
) -> Result<PathBuf, ToolchainError> {
    let mut temporary_name = file_name_os(target);
    temporary_name.push(".download");
    let temporary: PathBuf = target.with_file_name(temporary_name);
    let observed: String = match ctx
        .http
        .download(url, &temporary, DEFAULT_MAX_DOWNLOAD_BYTES)
    {
        Ok(hash) => hash,
        Err(error) => {
            // Best effort: a partial download is useless, and the error below is what matters.
            let _ = fs::remove_file(&temporary);
            return Err(ToolchainError::failure(format!("download failed: {error}")));
        }
    };
    if observed != sha256 {
        let _ = fs::remove_file(&temporary);
        return Err(ToolchainError::failure(format!(
            "SHA-256 mismatch for {url}: the lock expects {sha256}, the download is {observed}; \
             the file was discarded and nothing was installed from it"
        )));
    }
    if let Err(error) = fs::rename(&temporary, target) {
        // Best effort: the verified temporary is useless at its name, and the error below is what matters.
        let _ = fs::remove_file(&temporary);
        return Err(ToolchainError::failure(format!(
            "cannot move the verified download to {}: {error}",
            target.display()
        )));
    }
    return Ok(target.to_path_buf());
}

/// What:
/// Unpacks an archive into `into` with the system's `unzip` (for `.zip`) or `tar` (everything else;
/// `tar`
///           detects gzip,
/// xz and bzip2 itself).
/// Why:
/// No zip or xz decoder crate is approved,
/// and these tools exist on every machine the toolchain targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function extractArchive(ctx: Context, archive: string, into: string): void
/// ```
pub fn extract_archive(
    ctx: &Context,
    archive: &Path,
    into: &Path,
) -> Result<(), ToolchainError> {
    if let Err(error) = fs::create_dir_all(into) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            into.display()
        )));
    }
    let archive_text: String = archive.to_string_lossy().to_string();
    let into_text: String = into.to_string_lossy().to_string();
    let request: RunRequest = if archive_text.ends_with(".zip") {
        RunRequest::new("unzip", &["-q", "-o", &archive_text, "-d", &into_text])
    } else {
        RunRequest::new(
            "tar",
            &[
                "--extract",
                "--file",
                &archive_text,
                "--directory",
                &into_text,
            ],
        )
    };
    let outcome: RunOutcome = ctx.run(&request.with_env(ctx.path_env()));
    if !outcome.succeeded() {
        let program: &str = if archive_text.ends_with(".zip") {
            "unzip"
        } else {
            "tar"
        };
        return Err(ToolchainError::failure(format!(
            "{program} failed for {archive_text}: {}",
            outcome.failure_text()
        )));
    }
    return Ok(());
}

/// What:
/// Unpacks a `.conda` package into `into`.
/// A `.conda` file is a zip holding `info-*.tar.zst` and `pkg-*.tar.zst`;
/// the payload is the `pkg-` archive,
/// so `unzip` opens the outer file into a staging directory and `tar --zstd` unpacks the payload.
/// Why:
/// The TypeScript sync copied the `.conda` file as if it were the program,
/// which installed nothing usable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function extractConda(ctx: Context, archive: string, into: string): void
/// ```
pub fn extract_conda(
    ctx: &Context,
    archive: &Path,
    into: &Path,
) -> Result<(), ToolchainError> {
    let staging: PathBuf = into.join(".conda-staging");
    // Best effort: a staging directory left by a killed run is cleared; absence is the normal case.
    let _ = fs::remove_dir_all(&staging);
    if let Err(error) = fs::create_dir_all(&staging) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            staging.display()
        )));
    }
    let archive_text: String = archive.to_string_lossy().to_string();
    let staging_text: String = staging.to_string_lossy().to_string();
    let opened: RunOutcome = ctx.run(
        &RunRequest::new("unzip", &["-q", "-o", &archive_text, "-d", &staging_text])
            .with_env(ctx.path_env()),
    );
    if !opened.succeeded() {
        // Best effort: the staging directory only held the outer archive's members, and the error below is what matters.
        let _ = fs::remove_dir_all(&staging);
        return Err(ToolchainError::failure(format!(
            "unzip failed for {archive_text}: {}",
            opened.failure_text()
        )));
    }
    let mut names: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = fs::read_dir(&staging) {
        for entry in entries.flatten() {
            names.push(entry.path());
        }
    }
    names.sort();
    let mut payload: Option<PathBuf> = None;
    for path in names {
        let name: String = file_name_text(&path);
        if name.starts_with("pkg-") && name.ends_with(".tar.zst") {
            payload = Some(path);
            break;
        }
    }
    let Some(payload_path) = payload else {
        // Best effort: the staging directory only held the outer archive's members, and the error below is what matters.
        let _ = fs::remove_dir_all(&staging);
        return Err(ToolchainError::failure(format!(
            "{archive_text} holds no pkg-*.tar.zst payload"
        )));
    };
    let payload_text: String = payload_path.to_string_lossy().to_string();
    let into_text: String = into.to_string_lossy().to_string();
    let unpacked: RunOutcome = ctx.run(
        &RunRequest::new(
            "tar",
            &[
                "--extract",
                "--zstd",
                "--file",
                &payload_text,
                "--directory",
                &into_text,
            ],
        )
        .with_env(ctx.path_env()),
    );
    // Best effort: the staging directory only held the outer archive's members.
    let _ = fs::remove_dir_all(&staging);
    if !unpacked.succeeded() {
        return Err(ToolchainError::failure(format!(
            "tar --zstd failed for {payload_text}: {}",
            unpacked.failure_text()
        )));
    }
    return Ok(());
}

/// Marks a file executable (mode 0755 on Unix;
/// nothing to do elsewhere).
pub fn make_executable(path: &Path) -> Result<(), ToolchainError> {
    #[cfg(unix)]
    {
        /// Imports `PermissionsExt` from `std::os::unix::fs`.
        use std::os::unix::fs::PermissionsExt;
        if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(0o755)) {
            return Err(ToolchainError::failure(format!(
                "cannot mark {} executable: {error}",
                path.display()
            )));
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    return Ok(());
}

/// What:
/// Marks the files named in `names` executable anywhere within `EXEC_SCAN_MAX_DEPTH` levels below `root`;
///           returns the names it fixed.
/// Why:
/// Some archives (zip files above all) unpack launchers without their execute bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function restoreExecBits(root: string, names: string[]): string[]
/// ```
pub fn restore_exec_bits(
    root: &Path,
    names: &[String],
) -> Vec<String> {
    let mut fixed: Vec<String> = Vec::new();
    let mut level: Vec<PathBuf> = vec![root.to_path_buf()];
    for depth in 0..=EXEC_SCAN_MAX_DEPTH {
        let mut next: Vec<PathBuf> = Vec::new();
        for directory in &level {
            let Ok(entries) = fs::read_dir(directory) else {
                continue;
            };
            let mut paths: Vec<PathBuf> = Vec::new();
            for entry in entries.flatten() {
                paths.push(entry.path());
            }
            paths.sort();
            for path in paths {
                let name: String = file_name_text(&path);
                if path.is_dir() {
                    if depth < EXEC_SCAN_MAX_DEPTH {
                        next.push(path);
                    }
                } else if path.is_file() && names.contains(&name) && make_executable(&path).is_ok()
                {
                    fixed.push(name);
                }
            }
        }
        level = next;
    }
    return fixed;
}

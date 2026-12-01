//! What:
//! The archive file-name endings an installer recognises,
//! and the two ways this command unpacks what it downloaded:
//! the system's `unzip` for a `.zip`,
//! `tar` for everything else,
//! and `unzip` followed by `tar --zstd` for a `.conda` package.
//! Why:
//! No zip or xz decoder crate is approved,
//! and these programs exist on every machine the toolchain targets;
//! a `.conda` file is a zip holding its payload as `pkg-*.tar.zst`,
//! and the TypeScript sync copied that file as if it were the program,
//! which installed nothing usable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-archive-an-installer-unpacks.ts
//! export const ARCHIVE_SUFFIXES: string[] = ['.tar.gz', '.tgz', '.tar.xz', '.tar.bz2', '.tar', '.zip'];
//! export function extractArchive(ctx: Context, archive: string, into: string): void;  // throws
//! export function extractConda(ctx: Context, archive: string, into: string): void;  // throws
//! ```

/// Imports `fs` from `std`,
/// the module that creates the directory an archive is unpacked into.
use std::fs;
/// Imports `Path` and `PathBuf` from `std::path`,
/// the borrowed paths a caller hands in and the owned ones built here.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from the toolchain context module,
/// whose runner starts `unzip` and `tar`.
use super::super::context::Context;
/// Imports `ToolchainError` from the toolchain error module,
/// the failure an unpacking answers with.
use super::super::error::ToolchainError;
/// Imports the request and the outcome from the runner module,
/// the shape a started program is asked for and answers with.
use super::super::runner::{
    RunOutcome,
    RunRequest,
};
/// Imports the file name of a path as text,
/// which the `.conda` payload is recognised by.
use super::super::util::file_name_text;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The archive file-name endings `tar` or `unzip` can unpack.
pub const ARCHIVE_SUFFIXES: [&str; 6] = [".tar.gz", ".tgz", ".tar.xz", ".tar.bz2", ".tar", ".zip"];

/// What:
/// Unpacks an archive into `into` with the system's `unzip` (for `.zip`) or `tar` (everything else;
/// `tar` detects gzip,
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
            shown_in_a_sentence(into)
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
            shown_in_a_sentence(&staging)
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

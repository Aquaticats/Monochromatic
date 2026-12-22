//! What:
//! `wfwc setup` and `uninstall` install or remove everything a new computer needs.
//! Why:
//! setup copies both programs,
//! updates the machine PATH,
//! installs the background service and enables refused-connection recording in one step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function setup(args: SetupArgs): void;
//! function uninstall(args: ApplyArgs): void;
//! ```

/// What:
/// imports `Path` and `PathBuf`;
/// `Path` is a borrowed filesystem path slice and `PathBuf` is the owned growable path.
/// Why:
/// setup passes borrowed paths to copy helpers and owns the install prefix built from options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path, PathBuf } from 'std/path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// imports `Duration` and `Instant` from `std::time`;
/// they represent a timeout length and a clock instant.
/// Why:
/// copying a file waits for a just-stopped service to release its executable until a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() arithmetic replaces Instant and Duration.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// setup performs many fallible filesystem,
/// service and registry steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // failures throw.
/// ```
use wfwc_core::Result;
/// What:
/// imports `WfwcError`,
/// the crate's error enum whose `Invalid` variant carries user-facing text.
/// Why:
/// refused prefixes,
/// missing binaries and copy failures are reported as invalid operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;

/// What:
/// imports `ApplyArgs` and `SetupArgs` from the parsed CLI module.
/// Why:
/// setup reads its options from `SetupArgs` and uninstall reads the shared dry-run and yes flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ApplyArgs, SetupArgs } from './args';
/// ```
use crate::args::{
    ApplyArgs,
    SetupArgs,
};
/// What:
/// imports `GOOD`,
/// `WARN` and `paint` from the output helpers;
/// they are the green success style,
/// yellow warning style and style wrapper.
/// Why:
/// setup and uninstall print styled done and note lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GOOD, WARN, paint } from './output';
/// ```
use crate::output::{
    GOOD,
    WARN,
    paint,
};

/// What:
/// `DEFAULT_PREFIX: &str` is where wfwc installs unless told otherwise.
/// Why:
/// install and uninstall share the default program folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_PREFIX = 'C:\\Program Files\\wfwc';
/// ```
pub const DEFAULT_PREFIX: &str = r"C:\Program Files\wfwc";
/// What:
/// `BINARIES: [&str; 2]` names the two programs shipped together;
/// the fixed-size array holds a known pair.
/// Why:
/// setup copies both the CLI and the background service into the install folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BINARIES = ['wfwc.exe', 'wfwc-svc.exe'];
/// ```
const BINARIES: [&str; 2] = ["wfwc.exe", "wfwc-svc.exe"];
/// What:
/// `SHARING_VIOLATION: i32` is Windows error 32,
/// meaning another process still has the file open.
/// Why:
/// copying waits and retries when a stopped service has not released its executable yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARING_VIOLATION = 32;
/// ```
const SHARING_VIOLATION: i32 = 32;
/// What:
/// `RELEASE_WAIT: Duration` is how long a stopping service gets to exit.
/// Why:
/// a bounded wait avoids hanging setup forever on a stuck service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELEASE_WAIT = 30_000;
/// ```
const RELEASE_WAIT: Duration = Duration::from_secs(30);
/// What:
/// `RELEASE_POLL: Duration` is the pause between copy attempts.
/// Why:
/// polling at a short interval finishes quickly when the file becomes free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RELEASE_POLL = 200;
/// ```
const RELEASE_POLL: Duration = Duration::from_millis(200);

/// What:
/// `fn run` installs wfwc,
/// copies both binaries,
/// adds the PATH entry,
/// installs and starts the service and enables refused-connection recording.
/// Why:
/// a new computer should become ready with one command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(args: SetupArgs): void;
/// ```
pub fn run(args: &SetupArgs) -> Result<()> {
    // What: `args.prefix.clone().unwrap_or_else(|| return PathBuf::from(DEFAULT_PREFIX))` copies the optional prefix and falls back to the default owned path.
    // Why: setup works on an owned install path for the directory and copy operations below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = args.prefix ? path.resolve(args.prefix) : DEFAULT_PREFIX;
    // ```
    let prefix = args
        .prefix
        .clone()
        .unwrap_or_else(|| return PathBuf::from(DEFAULT_PREFIX));
    // A service running as the system must not start a file ordinary users can replace.
    // `prefix.to_string_lossy().to_lowercase().contains(r"\users\")` lowercases the path text and tests for the user-profile folder.
    if prefix.to_string_lossy().to_lowercase().contains(r"\users\") {
        // `Err(WfwcError::Invalid(format!(...)))` builds the refusal message; `prefix.display()` borrows the path for display.
        return Err(WfwcError::Invalid(format!(
            "refusing to set up under {}: ordinary accounts can rewrite files there\nhint: use the default, {DEFAULT_PREFIX}",
            prefix.display()
        )));
    }
    // `std::fs::create_dir_all(&prefix)?` borrows the install path and creates it with parents if needed.
    std::fs::create_dir_all(&prefix)?;
    // `let had_service = crate::cmd_service::is_installed();` records whether a running service must be uninstalled before replacing files.
    let had_service = crate::cmd_service::is_installed();
    if had_service && !args.no_service {
        // The running service holds its program file open, and may point somewhere else.
        crate::cmd_service::uninstall()?;
    }
    // `copy_binaries(&prefix)?` borrows the prefix and copies both programs; `?` returns early on failure.
    copy_binaries(&prefix)?;
    if !args.no_path {
        // `crate::path_variable::add(&prefix)?` borrows the prefix and appends it to the machine PATH.
        crate::path_variable::add(&prefix)?;
    }
    if !args.no_service {
        // `install_from(&prefix)?` registers the service using the copied binary; `start()?` starts it.
        crate::cmd_service::install_from(&prefix)?;
        crate::cmd_service::start()?;
    }
    if !args.no_blocked_log {
        // `wfwc_core::audit::set_records_blocked(true)?` turns on Windows audit recording for refused connections.
        wfwc_core::audit::set_records_blocked(true)?;
        outln!("refused connections are now recorded, for `wfwc blocked`");
    }
    outln!(
        "{} wfwc is set up in {}",
        paint(GOOD, "done:"),
        prefix.display()
    );
    outln!("open a NEW terminal, then type: wfwc");
    return Ok(());
}

/// What:
/// `fn copy_binaries` copies both programs from beside the running executable into `prefix`.
/// Why:
/// setup may be run from a build folder,
/// so the installed copies must come from the running binary's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyBinaries(prefix: Path): void;
/// ```
fn copy_binaries(prefix: &Path) -> Result<()> {
    // `std::env::current_exe()?` returns the running executable's owned path; `?` returns early if unavailable.
    let running = std::env::current_exe()?;
    // What: `.parent().ok_or_else(|| return WfwcError::Invalid(...into()))?` borrows the parent folder or returns a validation error; `.into()` converts the literal to an owned string.
    // Why: the sibling binaries must sit in the running executable's folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = path.dirname(running);
    // ```
    let source = running
        .parent()
        .ok_or_else(|| return WfwcError::Invalid("cannot locate the running wfwc.exe".into()))?;
    // `same_folder(source, prefix)` compares both canonical paths and stops when the binaries are already in place.
    if same_folder(source, prefix) {
        outln!("the programs are already in {}", prefix.display());
        return Ok(());
    }
    // `for name in BINARIES` copies each fixed binary name; `source.join(name)` builds its borrowed source path.
    for name in BINARIES {
        let from = source.join(name);
        if !from.exists() {
            return Err(WfwcError::Invalid(format!(
                "{} not found beside the running program",
                from.display()
            )));
        }
        // `copy_when_free(&from, &prefix.join(name))` borrows both paths; `.map_err(|e| return WfwcError::Invalid(format!(...)))?` wraps OS errors with the destination folder.
        copy_when_free(&from, &prefix.join(name)).map_err(|e| {
            return WfwcError::Invalid(format!("cannot copy {name} to {}: {e}", prefix.display()));
        })?;
        outln!("copied {name}");
    }
    return Ok(());
}

/// What:
/// `fn copy_when_free` copies a file and retries while Windows reports a sharing violation until the deadline.
/// Why:
/// a program that was just stopped may hold its executable open for a short moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyWhenFree(from: Path, to: Path): void;
/// ```
fn copy_when_free(
    from: &Path,
    to: &Path,
) -> std::io::Result<()> {
    // `Instant::now() + RELEASE_WAIT` computes the deadline for retrying.
    let deadline = Instant::now() + RELEASE_WAIT;
    // `loop { match std::fs::copy(from, to) { ... } }` retries until success, a non-sharing error or the deadline.
    loop {
        match std::fs::copy(from, to) {
            // `Ok(_)` ignores the copied byte count and returns success.
            Ok(_) => return Ok(()),
            // `Err(error) if error.raw_os_error() == Some(SHARING_VIOLATION) && Instant::now() < deadline` retries only sharing violations before the deadline.
            Err(error)
                if error.raw_os_error() == Some(SHARING_VIOLATION) && Instant::now() < deadline =>
            {
                // `std::thread::sleep(RELEASE_POLL)` pauses before trying the copy again.
                std::thread::sleep(RELEASE_POLL);
            }
            // `Err(error) => return Err(error)` returns every other copy error immediately.
            Err(error) => return Err(error),
        }
    }
}

/// What:
/// `fn same_folder` compares two paths after canonicalization,
/// falling back to the original path text.
/// Why:
/// setup can be run from the destination folder and should not copy files onto themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameFolder(a: Path, b: Path): boolean;
/// ```
fn same_folder(
    a: &Path,
    b: &Path,
) -> bool {
    // What: `let canonical = |p: &Path| { ... };` defines a closure that borrows a path and canonicalizes it, falling back to an owned copy; `unwrap_or_else(|_| return p.to_path_buf())` handles a missing path.
    // Why: both sides need the same normalization before comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const canonical = (p: Path) => fs.realpathSync(p) ?? p;
    // ```
    let canonical = |p: &Path| {
        return std::fs::canonicalize(p).unwrap_or_else(|_| return p.to_path_buf());
    };
    // `canonical(a) == canonical(b)` compares the two owned normalized paths.
    return canonical(a) == canonical(b);
}

/// What:
/// `fn uninstall` removes the background service and the PATH entry while keeping rules and settings.
/// Why:
/// uninstalling should leave the user's firewall configuration intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uninstall(args: ApplyArgs): void;
/// ```
pub fn uninstall(args: &ApplyArgs) -> Result<()> {
    if args.dry_run {
        outln!("would remove the background service and the PATH entry; rules stay");
        return Ok(());
    }
    // `!args.yes && !crate::confirm::ask(...)?` asks unless `--yes` was passed; the `?` returns early on prompt failure.
    if !args.yes && !crate::confirm::ask("Remove wfwc's background service and PATH entry?")? {
        outln!("nothing was changed");
        return Ok(());
    }
    if crate::cmd_service::is_installed() {
        // `crate::cmd_service::uninstall()?` stops and removes the service before deleting the PATH entry.
        crate::cmd_service::uninstall()?;
    }
    // What: `PathBuf::from(DEFAULT_PREFIX)` owns the default install folder; `path_variable::remove(&prefix)?` borrows it to remove the PATH entry.
    // Why: uninstall removes the default folder that setup adds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // removePath(DEFAULT_PREFIX);
    // ```
    let prefix = PathBuf::from(DEFAULT_PREFIX);
    crate::path_variable::remove(&prefix)?;
    outln!("{} your rules and settings are kept", paint(GOOD, "done:"));
    outln!(
        "{} delete {} to remove the programs",
        paint(WARN, "note:"),
        prefix.display()
    );
    return Ok(());
}

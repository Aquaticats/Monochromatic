//! What:
//! `wfwc backup` saves,
//! restores or resets every firewall rule and setting.
//! Why:
//! Windows' own export format is only reachable through `netsh`,
//! so this runs it for the person.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // backup save file | backup restore file | backup reset
//! ```

/// What:
/// imports `Path`,
/// the borrowed filesystem path slice whose sibling `PathBuf` is the owned path.
/// Why:
/// `netsh` takes an optional borrowed target path from the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path: string;
/// ```
use std::path::Path;
/// What:
/// imports `Command`,
/// the std type that launches a child process with arguments.
/// Why:
/// this command runs Windows' `netsh.exe` to export,
/// import or reset the firewall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
/// imports `Result`,
/// the crate's success-or-error return type.
/// Why:
/// running `netsh` and confirming can fail.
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
/// a refused `netsh` run or existing output file is reported as an invalid request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WfwcError } from './error';
/// ```
use wfwc_core::error::WfwcError;

/// What:
/// imports `ApplyArgs`,
/// `BackupArgs` and `BackupCommand` from the parsed CLI module.
/// Why:
/// `run` matches the backup subcommand and `confirmed` reads the shared dry-run and yes flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ApplyArgs, BackupArgs, BackupCommand } from './args';
/// ```
use crate::args::{
    ApplyArgs,
    BackupArgs,
    BackupCommand,
};
/// What:
/// imports `GOOD` and `paint` from the output helpers;
/// `GOOD` is the green success style and `paint` wraps text in it.
/// Why:
/// the final done line uses the shared success styling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GOOD, paint } from './output';
/// ```
use crate::output::{
    GOOD,
    paint,
};

/// What:
/// `fn netsh` runs one `netsh advfirewall` operation from the system folder and never from the PATH.
/// Why:
/// running an elevation-sensitive Windows tool by absolute path prevents a PATH hijack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function netsh(arguments: string[], target: Path | null): void;
/// ```
fn netsh(
    arguments: &[&str],
    target: Option<&Path>,
) -> Result<()> {
    // What: `std::env::var("SystemRoot").unwrap_or_else(|_| return r"C:\Windows".to_string())` reads the Windows install folder and falls back to `C:\Windows`.
    // Why: `netsh.exe` lives under that folder's `System32` directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = process.env.SystemRoot ?? 'C:\\Windows';
    // ```
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| return r"C:\Windows".to_string());
    // `Path::new(&root).join("System32").join("netsh.exe")` builds the absolute executable path; `Command::new` prepares a child process.
    let mut command = Command::new(Path::new(&root).join("System32").join("netsh.exe"));
    // `.arg("advfirewall").args(arguments)` adds the firewall subcommand and the operation arguments in order.
    command.arg("advfirewall").args(arguments);
    // `if let Some(path) = target` appends the file argument only for export and import operations.
    if let Some(path) = target {
        command.arg(path);
    }
    // `.output()?` runs `netsh` and captures its output; `?` returns early if the process cannot start.
    let output = command.output()?;
    if !output.status.success() {
        // `String::from_utf8_lossy(&output.stdout).trim()` borrows stdout, replaces invalid bytes and trims whitespace for the error.
        return Err(WfwcError::Invalid(format!(
            "Windows refused: {}",
            String::from_utf8_lossy(&output.stdout).trim()
        )));
    }
    // `Ok(())` is the unit-valued success result.
    return Ok(());
}

/// What:
/// `fn confirmed` asks before replacing the whole configuration and returns false for a preview or a no.
/// Why:
/// backup restore and reset delete or replace every rule,
/// so both need consent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmed(question: string, args: ApplyArgs): boolean;
/// ```
fn confirmed(
    question: &str,
    args: &ApplyArgs,
) -> Result<bool> {
    if args.dry_run {
        outln!("nothing was changed (preview)");
        return Ok(false);
    }
    // `if args.yes || crate::confirm::ask(question)?` accepts either the explicit yes flag or an interactive yes.
    if args.yes || crate::confirm::ask(question)? {
        return Ok(true);
    }
    outln!("nothing was changed");
    return Ok(false);
}

/// What:
/// `fn run` dispatches the backup subcommands save,
/// restore and reset.
/// Why:
/// the CLI enters one handler for all three backup operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(args: BackupArgs, json: boolean): void;
/// ```
pub fn run(
    args: &BackupArgs,
    json: bool,
) -> Result<()> {
    // What: `match &args.action` borrows the subcommand and computes a `done` message for each arm; `BackupCommand::Save { file }` destructures the borrowed path.
    // Why: all three operations end with the same JSON or done-line reporting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let done: string;
    // switch (args.action.kind) { ... }
    // ```
    let done = match &args.action {
        BackupCommand::Save {
            file,
        } => {
            // What: `std::path::absolute(file)?` turns a possibly relative file path into an absolute path; `?` returns the filesystem error.
            // Why: `netsh` should write to the exact file the person named no matter the current directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const full = path.resolve(file);
            // ```
            let full = std::path::absolute(file)?;
            if full.exists() {
                // `full.display()` renders the borrowed path for the human-readable error.
                return Err(WfwcError::Invalid(format!(
                    "{} already exists",
                    full.display()
                )));
            }
            // `netsh(&["export"], Some(&full))?` borrows an argument slice and an optional path reference, returning early on failure.
            netsh(&["export"], Some(&full))?;
            // `format!` builds the owned done message with the displayed path.
            format!("saved to {}", full.display())
        }
        BackupCommand::Restore {
            file,
            apply,
        } => {
            // The `?` on `absolute` returns early if the path cannot be made absolute.
            let full = std::path::absolute(file)?;
            if !full.is_file() {
                return Err(WfwcError::Invalid(format!(
                    "{} does not exist",
                    full.display()
                )));
            }
            // `if !confirmed(...)? { return Ok(()); }` stops when the person declines or preview mode is on.
            if !confirmed(
                "Replace every firewall rule and setting with the saved ones?",
                apply,
            )? {
                return Ok(());
            }
            // `Some(&full)` passes the borrowed file path to `netsh import`.
            keep_copy()?;
            netsh(&["import"], Some(&full))?;
            format!("restored from {}", full.display())
        }
        BackupCommand::Reset {
            apply,
        } => {
            // `confirmed` borrows the shared apply options before the destructive reset.
            if !confirmed(
                "Delete every custom rule and put Windows' factory settings back?",
                apply,
            )? {
                return Ok(());
            }
            // `None` means reset takes no file argument; `?` returns early if `netsh` fails.
            keep_copy()?;
            netsh(&["reset"], None)?;
            // `.to_string()` converts the string literal into an owned `String` for the shared done variable.
            "the firewall is back to factory settings".to_string()
        }
    };
    if json {
        // `BTreeMap::from([("done", done)])` builds a sorted map and `&` borrows it for the serializer.
        return crate::output::json(&std::collections::BTreeMap::from([("done", done)]));
    }
    outln!("{} {done}", paint(GOOD, "done:"));
    return Ok(());
}

/// Export the present configuration before it is replaced,
/// and set the change record aside.
///
/// The record describes rules that will no longer exist,
/// so `undo` must not replay it.
fn keep_copy() -> Result<()> {
    wfwc_core::config_store::ensure_data_dir()?;
    let stamp = jiff::Timestamp::now().as_second();
    let copy = wfwc_core::config_store::data_dir().join(format!("before-{stamp}.wfw"));
    netsh(&["export"], Some(&copy))?;
    outln!("the present configuration is saved in {}", copy.display());
    let record = wfwc_core::journal::path();
    if record.exists() {
        std::fs::rename(&record, record.with_extension(format!("{stamp}.jsonl")))?;
    }
    if !wfwc_core::config_store::load()?.watches.is_empty() {
        outln!("folder rules stay, and their Windows rules will be created again");
    }
    return Ok(());
}

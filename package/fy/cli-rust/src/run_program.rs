//! What:
//!     Names the generated program binary,
//!     starts it,
//!     and explains Cargo build failures.
//! Why:
//!     Starting the program while the entry lock is held and translating build failures
//!     are separate from the lock and entry-file steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function runGeneratedBinary(binaryPath: string, words: string[], guard: number): number;
//! function buildFailureMessage(target: CrateTarget, status: ExitStatus, stderr: string): Error;
//! ```

/// What:
///     `CrateTarget` supplies the called crate's target and lock paths for failure messages.
/// Why:
///     Build and lock failures need to name the called crate's files and folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::CrateTarget;
/// What:
///     `EntryPaths` supplies the generated script and binary package names.
/// Why:
///     The binary path uses the unique script stem and the lock path is named in failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type EntryPaths } from './entry_files.ts';
/// ```
use crate::entry_files::EntryPaths;
/// What:
///     `CliError` carries the plain refusal message for standard error.
/// Why:
///     A failure returns a message the entry point prints once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `Value` is `serde_json`'s dynamic JSON value type.
///     Its sibling shape is a typed struct with `Deserialize`,
///     which would need another derive for Cargo's many message reasons.
/// Why:
///     Compiler diagnostics arrive as JSON lines on standard output;
///     reading each message keeps rustc's text out of Cargo's plain stderr classifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse returns a plain object.
/// ```
use serde_json::Value;
/// What:
///     `File` is the open entry-lock descriptor held until the program starts.
/// Why:
///     Keeping the descriptor alive holds the advisory lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an open file descriptor.
/// ```
use std::fs::File;
/// What:
///     `ExitStatusExt` adds `signal` to an exit status on Unix.
///     Its sibling on Windows reports no signal.
/// Why:
///     A program killed by a signal must report the shell convention 128 plus that signal number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node reports `status.signal`; a shell maps it to 128 + signal number.
/// ```
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt as _;
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     The start helper borrows the binary path and returns an owned binary path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Command` starts the built call and `ExitCode` is its returned status.
/// Why:
///     The generated program inherits the command's streams and decides its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitCode,
};

/// What:
///     `FAILURE_EXIT_STATUS` is the fallback numeric status when a status cannot be represented.
/// Why:
///     The named status replaces bare numeric literals in the exit mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILURE_EXIT_STATUS = 1;
/// ```
const FAILURE_EXIT_STATUS: u8 = 1;
/// What:
///     `SIGNAL_EXIT_STATUS_BASE` is the shell convention's base for a signal-killed program.
/// Why:
///     Shells report a signal `n` as status `128 + n`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNAL_EXIT_STATUS_BASE = 128;
/// ```
#[cfg(unix)]
const SIGNAL_EXIT_STATUS_BASE: i32 = 128;
/// What:
///     The plain-word types listed in the compiler guidance.
/// Why:
///     A compile failure on an unsupported parameter names every accepted type without repeating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUPPORTED_WORD_TYPES = '&str, &Path, String, PathBuf, bool, char, and the Rust integer and float types';
/// ```
const SUPPORTED_WORD_TYPES: &str =
    "&str, &Path, String, PathBuf, bool, char, and the Rust integer and float types";

/// What:
///     `is_cargo_error_line` recognizes a top-level `error:` line written by Cargo itself.
/// Why:
///     Compiler diagnostics arrive as JSON on standard output,
///     so Cargo's plain standard error can be classified by its own error lines only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isCargoErrorLine(line: string): boolean {
///   return line === 'error:' || line.startsWith('error: ');
/// }
/// ```
fn is_cargo_error_line(line: &str) -> bool {
    return line == "error:" || line.starts_with("error: ");
}

/// What:
///     `cargo_error_contains` checks only Cargo's own error lines for any listed phrase.
/// Why:
///     Compiler diagnostics are JSON,
///     so only plain Cargo error lines may choose a Cargo explanation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoErrorContains(lines: string[], phrases: string[]): boolean {
///   return lines.some(line => isCargoErrorLine(line) && phrases.some(p => line.includes(p)));
/// }
/// ```
fn cargo_error_contains(
    lines: &[&str],
    phrases: &[&str],
) -> bool {
    for line in lines {
        if !is_cargo_error_line(line) {
            continue;
        }
        for phrase in phrases {
            if line.contains(phrase) {
                return true;
            }
        }
    }
    return false;
}

/// What:
///     One compiler diagnostic parsed from Cargo's JSON message stream.
/// Why:
///     The rendered text goes to the user,
///     the level orders errors before warnings,
///     and the headline carries the word-converter marker without source excerpts.
struct CompilerDiagnostic {
    /// Diagnostic level such as `error` or `warning`.
    level: String,
    /// Diagnostic headline without quoted source lines.
    headline: String,
    /// Rustc's rendered diagnostic text.
    rendered: String,
}

/// What:
///     `compiler_diagnostics` parses Cargo's JSON lines into compiler diagnostics.
/// Why:
///     Taking diagnostics in JSON keeps rustc text out of Cargo's plain stderr classifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compilerDiagnostics(stdout: string): CompilerDiagnostic[] {
///   return stdout.split('\n').flatMap(line => {
///     const value = JSON.parse(line);
///     if (value.reason !== 'compiler-message') return [];
///     return [{ level: value.message.level, headline: value.message.message, rendered: value.message.rendered.trimEnd() }];
///   });
/// }
/// ```
fn compiler_diagnostics(stdout: &str) -> Vec<CompilerDiagnostic> {
    // `diagnostics` collects each compiler-message entry in arrival order.
    let mut diagnostics: Vec<CompilerDiagnostic> = Vec::new();
    for line in stdout.lines() {
        let trimmed: &str = line.trim();
        // Cargo's JSON messages begin with `{`; other lines are not diagnostics.
        if !trimmed.starts_with('{') {
            continue;
        }
        let value: Value = match serde_json::from_str(trimmed) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if value.get("reason").and_then(Value::as_str) != Some("compiler-message") {
            continue;
        }
        let message: &Value = match value.get("message") {
            Some(message) => message,
            None => continue,
        };
        let level: &str = message.get("level").and_then(Value::as_str).unwrap_or("");
        let headline: &str = message.get("message").and_then(Value::as_str).unwrap_or("");
        let rendered: &str = message
            .get("rendered")
            .and_then(Value::as_str)
            .unwrap_or("");
        if rendered.is_empty() && headline.is_empty() {
            continue;
        }
        diagnostics.push(CompilerDiagnostic {
            level: String::from(level),
            headline: String::from(headline),
            rendered: String::from(rendered.trim_end()),
        });
    }
    return diagnostics;
}

/// What:
///     `ordered_diagnostics` renders errors first,
///     then failure notes,
///     then remaining diagnostics.
/// Why:
///     A failed build shows the compiler's error before any warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function orderedDiagnostics(diagnostics: CompilerDiagnostic[]): string {
///   const rank = (d) => d.level === 'error' ? 0 : d.level === 'failure-note' ? 1 : 2;
///   return [...diagnostics].sort((a, b) => rank(a) - rank(b)).map(d => d.rendered).filter(Boolean).join('\n');
/// }
/// ```
fn ordered_diagnostics(diagnostics: &[CompilerDiagnostic]) -> String {
    // `ordered` lists the diagnostics in display order with stable ranks.
    let mut ordered: Vec<&CompilerDiagnostic> = Vec::new();
    for diagnostic in diagnostics {
        if diagnostic.level == "error" {
            ordered.push(diagnostic);
        }
    }
    for diagnostic in diagnostics {
        if diagnostic.level == "failure-note" {
            ordered.push(diagnostic);
        }
    }
    for diagnostic in diagnostics {
        if diagnostic.level != "error" && diagnostic.level != "failure-note" {
            ordered.push(diagnostic);
        }
    }
    let mut text: String = String::new();
    for diagnostic in ordered {
        let body: &str = if diagnostic.rendered.is_empty() {
            diagnostic.headline.as_str()
        } else {
            diagnostic.rendered.as_str()
        };
        if body.is_empty() {
            continue;
        }
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(body);
    }
    return text;
}

/// What:
///     `nightly_cargo_refusal` recognizes Cargo's stable-toolchain refusal of `-Z` flags.
/// Why:
///     The user needs to know nightly Cargo is required and how to select it,
///     not only see a flag name Cargo rejected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nightlyRefusal(stderr: string): Error | undefined {
///   const lines = stderr.split('\n');
///   if (!cargoErrorContains(lines, ['flag is only accepted on the nightly channel', 'requires `-Zscript`'])) return;
///   return new Error('... select a nightly toolchain ...');
/// }
/// ```
pub(crate) fn nightly_cargo_refusal(stderr: &str) -> Option<CliError> {
    let lines: Vec<&str> = stderr.lines().collect();
    if cargo_error_contains(
        &lines,
        &[
            "flag is only accepted on the nightly channel",
            "requires `-Zscript`",
            "requires -Zscript",
        ],
    ) {
        return Some(CliError::new(format!(
            "the cargo on PATH is not a nightly Cargo; rust-cli-fy needs nightly Cargo for Cargo scripts. Install or select a nightly toolchain, for example with `rustup default nightly`, then retry.\n\n{stderr}"
        )));
    }
    return None;
}

/// What:
///     `build_failure_message` turns Cargo's build failure into a plain explanation and its diagnostics.
/// Why:
///     A stale called-crate lock,
///     stable Cargo and an unsupported word type each need a plain fix,
///     while every failure keeps the compiler's own error when there is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildFailure(target: CrateTarget, status: ExitStatus, stdout: string, stderr: string, isExpression: boolean): Error {
///   const diagnostics = compilerDiagnostics(stdout);
///   if (stderr includes classified Cargo lock refusal) return new Error('update the called crate Cargo.lock ...' + orderedDiagnostics(diagnostics));
///   if (stderr includes classified Cargo -Z refusal) return new Error('use nightly Cargo ...');
///   const rendered = orderedDiagnostics(diagnostics);
///   const wordNote = !isExpression && diagnostics.some(d => d.level === 'error' && d.headline.includes('FromCliArgument'));
///   return new Error(`cargo build failed ...\n${rendered}${wordNote ? supportedTypes : ''}${stderr}`);
/// }
/// ```
pub(crate) fn build_failure_message(
    target: &CrateTarget,
    status: std::process::ExitStatus,
    stdout: &str,
    stderr: &str,
    is_expression: bool,
) -> CliError {
    if let Some(error) = nightly_cargo_refusal(stderr) {
        return error;
    }
    let lines: Vec<&str> = stderr.lines().collect();
    let diagnostics: Vec<CompilerDiagnostic> = compiler_diagnostics(stdout);
    let rendered: String = ordered_diagnostics(&diagnostics);
    if cargo_error_contains(
        &lines,
        &[
            "--locked",
            "cannot update the lock file",
            "needs to be updated",
        ],
    ) {
        let mut message: String = format!(
            "the called crate's Cargo.lock at {} does not match its Cargo.toml; Cargo refused to change the copied lock while building. Update the called crate's lockfile with `cargo generate-lockfile` or `cargo update` in {} and retry.",
            target.workspace_lock_path.display(),
            target.crate_directory.display()
        );
        if !rendered.is_empty() {
            message.push_str(&format!("\n\n{rendered}"));
        }
        return CliError::new(message);
    }
    let mut message: String = format!("cargo build failed for the generated call ({status})\n");
    if !rendered.is_empty() {
        message.push_str(&rendered);
        message.push('\n');
    }
    let mut mentions_from_cli_argument: bool = false;
    for diagnostic in &diagnostics {
        if diagnostic.level == "error" && diagnostic.headline.contains("FromCliArgument") {
            mentions_from_cli_argument = true;
            break;
        }
    }
    if !is_expression && mentions_from_cli_argument {
        message.push_str(&format!(
            "the plain-word form supports only function parameters of these types: {SUPPORTED_WORD_TYPES}. `FromCliArgument` in the compiler output is the generated call's word converter, which has no implementation for this parameter type; use a wrapper function with supported parameter types, then retry.\n\n"
        ));
    }
    message.push_str(stderr.trim());
    return CliError::new(message);
}

/// What:
///     `binary_path_for` names the built script binary inside the crate's target directory.
/// Why:
///     Cargo writes debug and release binaries into their separate profile folders,
///     and the script stem's entry hash keeps workspace members on different binaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function binaryPathFor(target: CrateTarget, paths: EntryPaths, release: boolean): string {
///   return join(target.targetDirectory, release ? 'release' : 'debug', paths.scriptPackageName + EXE_SUFFIX);
/// }
/// ```
pub(crate) fn binary_path_for(
    target: &CrateTarget,
    paths: &EntryPaths,
    release: bool,
) -> PathBuf {
    let profile: &str = if release { "release" } else { "debug" };
    let binary_name: String = format!(
        "{}{}",
        paths.script_package_name,
        std::env::consts::EXE_SUFFIX
    );
    return target.target_directory.join(profile).join(binary_name);
}

/// What:
///     `run_generated_binary` starts the built call,
///     releases the entry lock,
///     and returns its exit status.
/// Why:
///     The called program prints its result or error and decides the command's status,
///     and the entry lock stays held until `spawn` has started the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runGeneratedBinary(path: string, words: string[], guard: File): number {
///   const child = spawn(path, words, { stdio: 'inherit' });
///   closeSync(guard);
///   return waitFor(child);
/// }
/// ```
pub(crate) fn run_generated_binary(
    binary_path: &Path,
    words: &[String],
    guard: File,
) -> Result<ExitCode, CliError> {
    let mut command: Command = Command::new(binary_path);
    // `words` passes the runtime words to the generated program without shell parsing.
    command.args(words);
    // `spawn` starts the program and returns after it has exec'd; the entry lock is still held here.
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            drop(guard);
            return Err(CliError::new(format!(
                "cannot run the generated call binary {}: {error}",
                binary_path.display()
            )));
        }
    };
    // The program has started, so another call may now rebuild this entry's script.
    drop(guard);
    // `wait` waits for the started program to end and returns its status.
    let status = match child.wait() {
        Ok(status) => status,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot wait for the generated call binary {}: {error}",
                binary_path.display()
            )));
        }
    };
    if status.success() {
        return Ok(ExitCode::SUCCESS);
    }
    // `status.code` gives the numeric exit status, or None when a signal ended the program.
    if let Some(code) = status.code() {
        // `try_from` keeps the status byte when it fits, and the named fallback otherwise.
        let bounded: u8 = u8::try_from(code).unwrap_or(FAILURE_EXIT_STATUS);
        return Ok(ExitCode::from(bounded));
    }
    #[cfg(unix)]
    {
        // `signal` reads the signal number that ended the program on Unix.
        if let Some(signal) = status.signal() {
            // Shells report a signal as 128 plus its number.
            let code: i32 = SIGNAL_EXIT_STATUS_BASE + signal;
            let bounded: u8 = u8::try_from(code).unwrap_or(FAILURE_EXIT_STATUS);
            return Ok(ExitCode::from(bounded));
        }
    }
    return Ok(ExitCode::from(FAILURE_EXIT_STATUS));
}

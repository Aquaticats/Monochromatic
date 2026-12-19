//! What:
//!     Runs one plain-word call from crate lookup through the generated program to its exit status.
//! Why:
//!     The steps share one entry lock and one sequence:
//!     write the script,
//!     pin its lock,
//!     build it with Cargo,
//!     then start the built binary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function runCall(cli: Cli): ExitCode
//! ```

/// What:
///     `Cli` carries the parsed arguments and the release choice.
/// Why:
///     `run_call` reads only the parsed command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Cli } from './cli.ts';
/// ```
use crate::cli::Cli;
/// What:
///     `locate_crate` returns the package,
///     library target and directories of the called crate.
/// Why:
///     Every later step builds paths and generated code from those facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locateCrate, type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::{
    CrateTarget,
    locate_crate,
};
/// What:
///     The entry helpers build the folder paths,
///     write files and take the entry lock.
/// Why:
///     All generated files stay under the called crate's target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createEntryDirectory, entryPaths, lockEntry, writeAtomic, writeIfChanged, SCRIPT_PACKAGE_NAME, type EntryPaths } from './entry_files.ts';
/// ```
use crate::entry_files::{
    EntryPaths,
    SCRIPT_PACKAGE_NAME,
    create_entry_directory,
    entry_paths,
    lock_entry,
    write_atomic,
    write_if_changed,
};
/// What:
///     `CliError` carries every failure message the command prints.
/// Why:
///     `?` returns a message instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `validate_function_path` refuses characters that could change generated Rust source.
/// Why:
///     Only identifier segments separated by `::` may enter the generated call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateFunctionPath } from './function_path.ts';
/// ```
use crate::function_path::validate_function_path;
/// What:
///     `render_generated_program` fills the Cargo script template for one call.
/// Why:
///     The script names the crate dependency,
///     argument declarations and function call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderGeneratedProgram, type GeneratedCall } from './generated_program.ts';
/// ```
use crate::generated_program::{
    GeneratedCall,
    render_generated_program,
};
/// What:
///     `parse_lockfile` and `verify_generated_lock_matches_source` enforce the copied lock.
/// Why:
///     Generated resolution may add only the script root package,
///     never a dependency version outside the crate's lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseLockfile, verifyGeneratedLockMatchesSource } from './lockfile_policy.ts';
/// ```
use crate::lockfile_policy::{
    parse_lockfile,
    verify_generated_lock_matches_source,
};
/// What:
///     `escape_toml_string` protects the lock path inside Cargo's `--config` value.
/// Why:
///     The config value is a TOML string holding the lockfile path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { escapeTomlString } from './toml_string.ts';
/// ```
use crate::toml_string::escape_toml_string;
/// What:
///     `fs` reads the called crate's lockfile and `Path` borrows paths.
/// Why:
///     The lock bytes are copied into the entry and compared with the snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Paths are passed without moving ownership and the built binary path is owned.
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
///     `Command` starts Cargo and the built call binary,
///     and `ExitCode` is the status returned to the shell.
/// Why:
///     Both children report their own streams and fill the command's exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitCode,
};

/// What:
///     `run_call` executes one call end to end.
/// Why:
///     `main` hands it the parsed options and returns its exit status unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCall(cli: Cli): number { ... }
/// ```
pub(crate) fn run_call(cli: Cli) -> Result<ExitCode, CliError> {
    let target: CrateTarget = locate_crate(&cli.crate_argument)?;
    validate_function_path(&cli.function)?;
    let paths: EntryPaths = entry_paths(&target);
    create_entry_directory(&paths)?;
    // `lock_entry` returns the open file; the guard stays alive until dropped after the build.
    let guard = lock_entry(&paths)?;
    let crate_directory: &str = match target.crate_directory.to_str() {
        Some(text) => text,
        None => {
            return Err(CliError::new(format!(
                "crate folder {} is not valid UTF-8",
                target.crate_directory.display()
            )));
        }
    };
    let generated: GeneratedCall<'_> = GeneratedCall {
        package_name: &target.package_name,
        library_name: &target.library_name,
        crate_directory,
        function_path: &cli.function,
        word_count: cli.words.len(),
    };
    let source: String = render_generated_program(&generated);
    // Only a changed script rewrites the file, so Cargo sees unchanged freshness on repeated calls.
    write_if_changed(&paths.script_path, source.as_bytes())?;
    ensure_lockfile(&target, &paths)?;
    build_generated_call(&target, &paths, cli.release)?;
    // Release the entry lock before the called program runs.
    drop(guard);
    let binary_path: PathBuf = binary_path_for(&target, cli.release);
    return run_generated_binary(&binary_path, &cli.words);
}

/// What:
///     `ensure_lockfile` copies the called crate's lock and verifies Cargo resolved no other version.
/// Why:
///     The generated call stays inside the lock versions the crate's own policy already trusts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureLockfile(target: CrateTarget, paths: EntryPaths): void {
///   const source = readFileSync(target.workspaceLockPath);
///   if (readFileSync(paths.snapshotPath) equals source && exists(paths.lockPath)) return;
///   writeAtomic(paths.lockPath, source);
///   runMetadataUpdate(target, paths);
///   verify(parse(source), parse(paths.lockPath));
///   writeAtomic(paths.snapshotPath, source);
/// }
/// ```
fn ensure_lockfile(
    target: &CrateTarget,
    paths: &EntryPaths,
) -> Result<(), CliError> {
    let source_lock: Vec<u8> = match fs::read(&target.workspace_lock_path) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot read the called crate's Cargo.lock at {}: {error}",
                target.workspace_lock_path.display()
            )));
        }
    };
    // A matching snapshot and an existing entry lock mean the pinned lock is already verified.
    let snapshot_matches: bool = match fs::read(&paths.snapshot_path) {
        Ok(snapshot) => snapshot == source_lock,
        Err(_) => false,
    };
    if snapshot_matches && paths.lock_path.exists() {
        return Ok(());
    }
    write_atomic(&paths.lock_path, &source_lock)?;
    run_metadata_lock_update(target, paths)?;
    // The source lock is UTF-8 text in Cargo's lockfile format.
    let source_text: String = match String::from_utf8(source_lock) {
        Ok(text) => text,
        Err(error) => {
            return Err(CliError::new(format!(
                "the Cargo.lock at {} is not UTF-8: {error}",
                target.workspace_lock_path.display()
            )));
        }
    };
    let generated_text: String = match fs::read_to_string(&paths.lock_path) {
        Ok(text) => text,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot read the generated Cargo.lock {}: {error}",
                paths.lock_path.display()
            )));
        }
    };
    let source_packages = parse_lockfile(&source_text, &target.workspace_lock_path)?;
    let generated_packages = parse_lockfile(&generated_text, &paths.lock_path)?;
    verify_generated_lock_matches_source(
        &source_packages,
        &generated_packages,
        SCRIPT_PACKAGE_NAME,
    )?;
    // The snapshot is written only after verification so a refused entry is retried next time.
    write_atomic(&paths.snapshot_path, source_text.as_bytes())?;
    return Ok(());
}

/// What:
///     `run_metadata_lock_update` lets Cargo add the generated root package to the copied lock.
/// Why:
///     Metadata resolves the script package without compiling or running the called function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runMetadataLockUpdate(target: CrateTarget, paths: EntryPaths): void {
///   const command = cargoScriptCommand(target, paths);
///   command.args(['--quiet', 'metadata', '--format-version', '1', '--manifest-path', paths.scriptPath]);
///   const output = spawnSync(...);
///   if (output.status !== 0) throw new Error(output.stderr);
/// }
/// ```
fn run_metadata_lock_update(
    target: &CrateTarget,
    paths: &EntryPaths,
) -> Result<(), CliError> {
    let mut command: Command = cargo_script_command(target, paths)?;
    command
        .arg("--quiet")
        .arg("metadata")
        .arg("--format-version")
        .arg("1")
        .arg("--manifest-path")
        .arg(&paths.script_path);
    // `output` captures the metadata document and standard error.
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot start cargo to resolve the generated call's lockfile: {error}"
            )));
        }
    };
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(CliError::new(format!(
            "cargo metadata failed while updating the generated lockfile: {}",
            stderr.trim()
        )));
    }
    return Ok(());
}

/// What:
///     `build_generated_call` asks Cargo to check freshness and build the script with its lock held.
/// Why:
///     Cargo sees source,
///     build-script and lock changes on every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildGeneratedCall(target: CrateTarget, paths: EntryPaths, release: boolean): void {
///   const command = cargoScriptCommand(target, paths);
///   command.args(['--locked', '--quiet', 'build']);
///   if (release) command.arg('--release');
///   command.args(['--manifest-path', paths.scriptPath]);
///   if (spawnSync(...).status !== 0) throw new Error('cargo build failed');
/// }
/// ```
fn build_generated_call(
    target: &CrateTarget,
    paths: &EntryPaths,
    release: bool,
) -> Result<(), CliError> {
    let mut command: Command = cargo_script_command(target, paths)?;
    command.arg("--locked").arg("--quiet").arg("build");
    if release {
        command.arg("--release");
    }
    command.arg("--manifest-path").arg(&paths.script_path);
    // `output` captures Cargo's streams so a clean build stays silent and diagnostics are kept on failure.
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot start cargo to build the generated call: {error}"
            )));
        }
    };
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(CliError::new(format!(
            "cargo build failed for the generated call ({})\n{}",
            output.status,
            stderr.trim()
        )));
    }
    return Ok(());
}

/// What:
///     `cargo_script_command` builds the common Cargo script invocation with the crate's directories.
/// Why:
///     Both metadata resolution and building use the same lock path,
///     target directory and build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoScriptCommand(target: CrateTarget, paths: EntryPaths): ChildProcess {
///   const command = spawn('cargo', ['-Zscript', '-Zunstable-options', '--config', `resolver.lockfile-path="${paths.lockPath}"`]);
///   command.cwd = target.crateDirectory;
///   command.env.CARGO_TARGET_DIR = target.targetDirectory;
///   if (target.buildDirectory) command.env.CARGO_BUILD_BUILD_DIR = target.buildDirectory;
///   return command;
/// }
/// ```
fn cargo_script_command(
    target: &CrateTarget,
    paths: &EntryPaths,
) -> Result<Command, CliError> {
    let lock_text: &str = match paths.lock_path.to_str() {
        Some(text) => text,
        None => {
            return Err(CliError::new(format!(
                "generated lockfile path {} is not valid UTF-8",
                paths.lock_path.display()
            )));
        }
    };
    let mut command: Command = Command::new("cargo");
    command.current_dir(&target.crate_directory);
    command.env("CARGO_TARGET_DIR", &target.target_directory);
    // Metadata reports the build directory when the Cargo version knows that setting.
    if let Some(build_directory) = &target.build_directory {
        command.env("CARGO_BUILD_BUILD_DIR", build_directory);
    }
    // Cargo script and the explicit lockfile path are nightly features.
    command
        .arg("-Zscript")
        .arg("-Zunstable-options")
        .arg("--config")
        .arg(format!(
            "resolver.lockfile-path=\"{}\"",
            escape_toml_string(lock_text)
        ));
    return Ok(command);
}

/// What:
///     `binary_path_for` names the built script binary inside the crate's target directory.
/// Why:
///     Cargo writes debug and release binaries into their separate profile folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function binaryPathFor(target: CrateTarget, release: boolean): string {
///   return join(target.targetDirectory, release ? 'release' : 'debug', 'rust_cli_fy_call');
/// }
/// ```
fn binary_path_for(
    target: &CrateTarget,
    release: bool,
) -> PathBuf {
    let profile: &str = if release { "release" } else { "debug" };
    return target
        .target_directory
        .join(profile)
        .join(SCRIPT_PACKAGE_NAME);
}

/// What:
///     `run_generated_binary` starts the built call and returns its exit status.
/// Why:
///     The called program prints its result or error and decides the command's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runGeneratedBinary(path: string, words: string[]): number {
///   const result = spawnSync(path, words, { stdio: 'inherit' });
///   return result.status ?? 1;
/// }
/// ```
fn run_generated_binary(
    binary_path: &Path,
    words: &[String],
) -> Result<ExitCode, CliError> {
    // `status` lets the program inherit standard input, output and error streams.
    let status = match Command::new(binary_path).args(words).status() {
        Ok(status) => status,
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot run the generated call binary {}: {error}",
                binary_path.display()
            )));
        }
    };
    if status.success() {
        return Ok(ExitCode::SUCCESS);
    }
    // `status.code` gives the numeric exit status, or None when a signal ended it.
    match status.code() {
        Some(code) => {
            let bounded: u8 = if (0..=255).contains(&code) {
                code as u8
            } else {
                1
            };
            return Ok(ExitCode::from(bounded));
        }
        None => return Ok(ExitCode::FAILURE),
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "run_call_tests.rs"]
mod tests;

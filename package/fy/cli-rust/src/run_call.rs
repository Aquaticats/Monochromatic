//! What:
//!     Runs one plain-word or expression call from crate lookup through the generated program to its exit status.
//! Why:
//!     The steps share one entry lock and one sequence:
//!     check the input,
//!     write the script,
//!     pin its lock,
//!     build it with Cargo,
//!     then start the built binary while still holding the entry lock.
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
/// import { createEntryDirectory, entryPaths, lockEntry, writeAtomic, writeIfChanged, type EntryPaths } from './entry_files.ts';
/// ```
use crate::entry_files::{
    EntryPaths,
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
///     `validate_expression` refuses empty,
///     comment-only and unterminated-comment expressions.
/// Why:
///     Expression source enters the generated program raw and must not swallow its closing text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateExpression } from './expression_source.ts';
/// ```
use crate::expression_source::validate_expression;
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
///     `render_generated_program` fills the Cargo script template for one call or expression.
/// Why:
///     The script names the crate dependency,
///     argument declarations and function call or expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderGeneratedProgram, type GeneratedCall } from './generated_program.ts';
/// ```
use crate::generated_program::{
    GeneratedCall,
    GeneratedInput,
    render_generated_program,
};
/// What:
///     `locked_dependency_version`, `parse_lockfile` and `verify_generated_lock_matches_source` enforce the copied lock.
/// Why:
///     Generated resolution may add only the script root package,
///     never a dependency version outside the crate's lock,
///     and a Tokio runtime must use the pinned Tokio version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockedDependencyVersion, parseLockfile, verifyGeneratedLockMatchesSource } from './lockfile_policy.ts';
/// ```
use crate::lockfile_policy::{
    lockfile_has_generated_root,
    locked_dependency_version,
    parse_lockfile,
    verify_generated_lock_matches_source,
};
/// What:
///     `run_program` names the binary,
///     starts it,
///     and explains build failures.
/// Why:
///     Lock files and building stay here while program start and failure wording live beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { binaryPathFor, buildFailureMessage, nightlyRefusal, runGeneratedBinary } from './run_program.ts';
/// ```
use crate::run_program::{
    binary_path_for,
    build_failure_message,
    nightly_cargo_refusal,
    run_generated_binary,
};
/// What:
///     `read_source_lock` reads the called crate's workspace Cargo.lock before entry setup.
/// Why:
///     A missing or unreadable lock is refused with a fix before any entry guard file is created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSourceLock } from './source_lock.ts';
/// ```
use crate::source_lock::read_source_lock;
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
///     `fs` removes refused entry files,
///     while `File` is the open entry-lock descriptor kept until the program starts.
/// Why:
///     The lock bytes are copied into the entry and compared with the snapshot,
///     and the guard must stay open while Cargo builds and the binary starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, readFileSync, unlinkSync } from 'node:fs';
/// ```
use std::fs::{
    self,
    File,
};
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
    // What:     `call_input` holds either the validated word call or the Rust expression.
    // Why:      Both input forms share the entry lock, lock policy, build and program start,
    //           while only the generated call line differs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = callInputFromCli(cli);
    // ```
    let call_input: GeneratedInput<'_> = call_input_from_cli(&cli)?;
    // `is_expression` selects the word-form compiler note and the expression scope in the generated body.
    let is_expression: bool = matches!(&call_input, GeneratedInput::Expression(_));
    let target: CrateTarget = locate_crate(&cli.crate_argument)?;
    // The called crate's lock is read before any entry file is created,
    // so a missing lock refuses without leaving a guard file behind.
    let source_lock: Vec<u8> = read_source_lock(&target)?;
    // `tokio_version` is the crate's locked Tokio version when its manifest declares a direct normal Tokio dependency.
    let tokio_version: Option<String> = locked_tokio_version(&target, &source_lock)?;
    // `&target` lends the crate facts to build the entry paths; `paths` owns the entry file paths.
    let paths: EntryPaths = entry_paths(&target);
    create_entry_directory(&paths)?;
    // `lock_entry` returns the open file; the guard stays held until the binary has started.
    let guard: File = lock_entry(&paths)?;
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
        input: call_input,
        tokio_version: tokio_version.as_deref(),
    };
    let source: String = render_generated_program(&generated);
    // Only a changed script rewrites the file, so Cargo sees unchanged freshness on repeated calls.
    write_if_changed(&paths.script_path, source.as_bytes())?;
    // `expected_root_dependencies` names the packages the generated script's root record must list.
    let mut expected_root_dependencies: Vec<&str> = Vec::new();
    // The called package is always a direct dependency of the generated script.
    expected_root_dependencies.push(target.package_name.as_str());
    if tokio_version.is_some() {
        // A Tokio runtime build also lists Tokio as a direct root dependency.
        expected_root_dependencies.push("tokio");
    }
    // `&target` and `&paths` lend the inputs; `?` returns a lock-policy error before building.
    ensure_lockfile(&target, &paths, &source_lock, &expected_root_dependencies)?;
    // `&target` and `&paths` lend the build inputs; `?` returns a build error before starting.
    build_generated_call(&target, &paths, cli.release, is_expression)?;
    // `&target` and `&paths` lend the path inputs; the returned binary path is owned.
    let binary_path: PathBuf = binary_path_for(&target, &paths, cli.release);
    // The guard moves into the start helper, which releases it after `spawn` returns.
    return run_generated_binary(&binary_path, &cli.words, guard);
}

/// What:
///     `locked_tokio_version` reads the Tokio version the called crate's lockfile pins for its Tokio requirement.
/// Why:
///     The generated program must depend on the exact locked Tokio version,
///     and a direct Tokio dependency with no matching locked version needs the lock update fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockedTokioVersion(target: CrateTarget, sourceLock: Uint8Array): string | undefined {
///   if (!target.tokioRequirement) return undefined;
///   const version = lockedDependencyVersion(decodeUtf8(sourceLock), target.workspaceLockPath, 'tokio', target.tokioRequirement);
///   if (version === undefined) throw new Error('... update Cargo.lock ...');
///   return version;
/// }
/// ```
fn locked_tokio_version(
    target: &CrateTarget,
    source_lock: &[u8],
) -> Result<Option<String>, CliError> {
    // `tokio_requirement` is absent when the crate has no direct normal Tokio dependency.
    let requirement = match &target.tokio_requirement {
        Some(requirement) => requirement,
        None => return Ok(None),
    };
    // `from_utf8` reads the lockfile text Cargo wrote so its package records can be parsed.
    let lock_text: &str = match std::str::from_utf8(source_lock) {
        Ok(text) => text,
        Err(error) => {
            return Err(CliError::new(format!(
                "the Cargo.lock at {} is not UTF-8: {error}",
                target.workspace_lock_path.display()
            )));
        }
    };
    // `?` returns a lock parse error or an ambiguous Tokio version refusal from the helper.
    let locked_version: Option<String> = locked_dependency_version(
        lock_text,
        &target.workspace_lock_path,
        "tokio",
        requirement,
    )?;
    match locked_version {
        Some(version) => return Ok(Some(version)),
        None => {
            return Err(CliError::new(format!(
                "the called crate's Cargo.toml depends on tokio, but its Cargo.lock at {} pins no tokio version matching `{requirement}`; update the called crate's Cargo.lock with `cargo generate-lockfile` or `cargo update` in {} and retry",
                target.workspace_lock_path.display(),
                target.crate_directory.display()
            )));
        }
    }
}

/// What:
///     `call_input_from_cli` chooses the word call or expression from the parsed command line.
/// Why:
///     The CLI keeps both fields optional for clap,
///     so this function turns exactly one present input into the generated program's input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callInputFromCli(cli: Cli): GeneratedInput {
///   if (cli.function && cli.expression) throw new CliError('...');
///   if (!cli.function && !cli.expression) throw new CliError('...');
///   if (cli.function) return { kind: 'words', functionPath: cli.function, wordCount: cli.words.length };
///   return { kind: 'expression', expression: cli.expression };
/// }
/// ```
fn call_input_from_cli(cli: &Cli) -> Result<GeneratedInput<'_>, CliError> {
    match (cli.function.as_deref(), cli.expression.as_deref()) {
        // `Some` function and `None` expression is the plain-word call.
        (Some(function), None) => {
            // `function` borrows the parsed path so the validator can refuse characters before source generation.
            validate_function_path(function)?;
            return Ok(GeneratedInput::Words {
                function_path: function,
                word_count: cli.words.len(),
            });
        }
        // `None` function and `Some` expression is the Rust expression call.
        (None, Some(expression)) => {
            validate_expression(expression)?;
            return Ok(GeneratedInput::Expression(expression));
        }
        // Both fields present would ignore one caller-chosen input.
        (Some(_), Some(_)) => {
            return Err(CliError::new("pass either FUNCTION or --expr, not both"));
        }
        // Both fields absent leaves nothing to evaluate.
        (None, None) => {
            return Err(CliError::new("pass FUNCTION or --expr"));
        }
    }
}

/// What:
///     `ensure_lockfile` copies the called crate's lock and verifies Cargo resolved no other version.
/// Why:
///     The generated call stays inside the lock versions the crate's own policy already trusts,
///     and a refused verification leaves neither a copied lock nor a snapshot a later call could trust.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureLockfile(target: CrateTarget, paths: EntryPaths, source: Uint8Array, expectedRootDependencies: string[]): void {
///   if (readFileSync(paths.snapshotPath) equals source && exists(paths.lockPath) && rootLockMatches(expectedRootDependencies)) return;
///   const result = (() => {
///     unlinkSync(paths.snapshotPath); // ignore missing
///     writeAtomic(paths.lockPath, source);
///     runMetadataUpdate(target, paths);
///     verify(parse(source), parse(paths.lockPath));
///     writeAtomic(paths.snapshotPath, source);
///   })();
///   if (result failed) { clearEntryLock(paths); throw result; }
/// }
/// ```
fn ensure_lockfile(
    target: &CrateTarget,
    paths: &EntryPaths,
    source_lock: &[u8],
    expected_root_dependencies: &[&str],
) -> Result<(), CliError> {
    // A matching snapshot and an existing entry lock with this script's root record mean the lock is verified.
    let snapshot_matches: bool = match fs::read(&paths.snapshot_path) {
        Ok(snapshot) => snapshot == source_lock,
        Err(_) => false,
    };
    let entry_lock_ready: bool = snapshot_matches
        && paths.lock_path.exists()
        && match fs::read_to_string(&paths.lock_path) {
            Ok(text) => {
                lockfile_has_generated_root(
                    &text,
                    &paths.lock_path,
                    &paths.script_package_name,
                    expected_root_dependencies,
                )
            }
            Err(_) => false,
        };
    if entry_lock_ready {
        return Ok(());
    }
    // Resolving a changed lock removes the old snapshot first, then removes the lock and snapshot on refusal.
    match resolve_and_verify_lock(target, paths, source_lock) {
        Ok(()) => return Ok(()),
        Err(error) => {
            // If cleanup fails too, keep both facts in the error message.
            if let Err(cleanup_error) = clear_entry_lock(paths) {
                return Err(CliError::new(format!(
                    "{error}; additionally cannot remove the refused entry lock files: {cleanup_error}"
                )));
            }
            return Err(error);
        }
    }
}

/// What:
///     `resolve_and_verify_lock` writes the copied lock,
///     resolves it with Cargo and verifies every version.
/// Why:
///     The snapshot is removed before resolution and written only after verification succeeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveAndVerifyLock(target: CrateTarget, paths: EntryPaths, source: Uint8Array): void {
///   removeIfPresent(paths.snapshotPath);
///   writeAtomic(paths.lockPath, source);
///   runMetadataUpdate(target, paths);
///   const sourceText = decodeUtf8(source);
///   const generatedText = readTextFile(paths.lockPath);
///   verify(parseLockfile(sourceText), parseLockfile(generatedText), paths.scriptPackageName);
///   writeAtomic(paths.snapshotPath, source);
/// }
/// ```
fn resolve_and_verify_lock(
    target: &CrateTarget,
    paths: &EntryPaths,
    source_lock: &[u8],
) -> Result<(), CliError> {
    // Remove any old snapshot first so a crash during resolution never leaves a trusted-looking pair.
    remove_file_if_present(&paths.snapshot_path)?;
    write_atomic(&paths.lock_path, source_lock)?;
    run_metadata_lock_update(target, paths)?;
    // The source lock is UTF-8 text in Cargo's lockfile format.
    let source_text: &str = match std::str::from_utf8(source_lock) {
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
    let source_packages = parse_lockfile(source_text, &target.workspace_lock_path)?;
    let generated_packages = parse_lockfile(&generated_text, &paths.lock_path)?;
    verify_generated_lock_matches_source(
        &source_packages,
        &generated_packages,
        &paths.script_package_name,
    )?;
    // The snapshot is written only after verification so a refused entry is retried next time.
    write_atomic(&paths.snapshot_path, source_lock)?;
    return Ok(());
}

/// What:
///     `clear_entry_lock` removes the copied lock and snapshot of a refused resolution.
/// Why:
///     A later call must not trust a lock this call already refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearEntryLock(paths: EntryPaths): void {
///   removeIfPresent(paths.lockPath);
///   removeIfPresent(paths.snapshotPath);
/// }
/// ```
fn clear_entry_lock(paths: &EntryPaths) -> Result<(), CliError> {
    remove_file_if_present(&paths.lock_path)?;
    remove_file_if_present(&paths.snapshot_path)?;
    return Ok(());
}

/// What:
///     `remove_file_if_present` removes one entry file,
///     treating a missing file as already clean.
/// Why:
///     Cleanup runs on fresh entries too,
///     where one of the files may not exist yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeIfPresent(path: string): void {
///   try { unlinkSync(path); } catch (error) { if (error.code !== 'ENOENT') throw error; }
/// }
/// ```
fn remove_file_if_present(path: &Path) -> Result<(), CliError> {
    // `fs::remove_file` removes the file or reports why it could not.
    match fs::remove_file(path) {
        Ok(()) => return Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot remove the refused entry lock file {}: {error}",
                path.display()
            )));
        }
    }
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
///   if (output.status !== 0) throw cargoFailure(output.stderr);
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
        // A stable Cargo gives the -Zscript refusal a plain nightly explanation.
        if let Some(error) = nightly_cargo_refusal(stderr.trim()) {
            return Err(error);
        }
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
/// function buildGeneratedCall(target: CrateTarget, paths: EntryPaths, release: boolean, isExpression: boolean): void {
///   const command = cargoScriptCommand(target, paths);
///   command.args(['--locked', '--quiet', 'build']);
///   if (release) command.arg('--release');
///   command.args(['--manifest-path', paths.scriptPath]);
///   if (spawnSync(...).status !== 0) throw buildFailure(output.status, output.stderr, isExpression);
/// }
/// ```
fn build_generated_call(
    target: &CrateTarget,
    paths: &EntryPaths,
    release: bool,
    is_expression: bool,
) -> Result<(), CliError> {
    let mut command: Command = cargo_script_command(target, paths)?;
    command.arg("--locked").arg("--quiet").arg("build");
    if release {
        command.arg("--release");
    }
    command
        .arg("--message-format=json")
        .arg("--manifest-path")
        .arg(&paths.script_path);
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
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(build_failure_message(
            target,
            output.status,
            &stdout,
            stderr.trim(),
            is_expression,
        ));
    }
    return Ok(());
}

/// What:
///     `cargo_script_command` builds the common Cargo script invocation with the crate's directories.
/// Why:
///     Both metadata resolution and building use the same lock path,
///     target directory and build directory,
///     and run from the called crate directory so its `.cargo/config.toml` applies.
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
    // `&target.crate_directory` lends the called crate folder so its Cargo config is read.
    command.current_dir(&target.crate_directory);
    // Cargo diagnostics and errors keep their plain text so the classifier sees the same lines on every terminal.
    command.env("CARGO_TERM_COLOR", "never");
    // The called crate's metadata target directory receives the built program and dependencies.
    command.env("CARGO_TARGET_DIR", &target.target_directory);
    // Metadata reports the build directory when the Cargo version knows that setting.
    if let Some(build_directory) = &target.build_directory {
        // The called crate's build directory receives intermediate build output.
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

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "run_call_tests.rs"]
mod tests;

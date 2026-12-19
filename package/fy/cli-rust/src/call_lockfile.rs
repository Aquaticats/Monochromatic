//! What:
//!     Checks and resolves the generated call's copied Cargo.lock inside its entry folder.
//! Why:
//!     The generated program stays inside the called crate's locked dependency versions,
//!     including the exact locked Tokio version when the crate uses Tokio.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function ensureLockfile(target: CrateTarget, paths: EntryPaths, sourceLock: Uint8Array, expectedRootDependencies: string[]): void
//! ```

/// What:
///     `CrateTarget` supplies the workspace lock path and crate folder named in lock failures.
/// Why:
///     Lock resolution and its error messages read the called crate's lock location.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::CrateTarget;
/// What:
///     `EntryPaths` names the copied lock,
///     snapshot and generated script inside the entry folder.
/// Why:
///     Lock resolution reads and writes those files and locks them by path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeAtomic, type EntryPaths } from './entry_files.ts';
/// ```
use crate::entry_files::{
    EntryPaths,
    write_atomic,
};
/// What:
///     `CliError` carries the failure message returned to the command's entry point.
/// Why:
///     `?` returns a lock refusal as a plain message instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     The lockfile policy helpers parse locks,
///     find the locked dependency version and verify every generated package version.
/// Why:
///     The generated lock may add only the script root package,
///     and the Tokio dependency must use the called crate's pinned version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockfileHasGeneratedRoot, lockedDependencyVersion, parseLockfile, verifyGeneratedLockMatchesSource } from './lockfile_policy.ts';
/// ```
use crate::lockfile_policy::{
    locked_dependency_version,
    lockfile_has_generated_root,
    parse_lockfile,
    verify_generated_lock_matches_source,
};
/// What:
///     `nightly_cargo_refusal` turns Cargo's stable-toolchain refusal into the plain nightly explanation.
/// Why:
///     Lock resolution can fail on stable Cargo before the build step runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nightlyCargoRefusal } from './run_program.ts';
/// ```
use crate::run_program::nightly_cargo_refusal;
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
///     `fs` reads and removes entry lock files.
///     Its sibling `File` is not needed because the entry guard remains in the caller.
/// Why:
///     Lock resolution compares the snapshot,
///     reads the generated lock and removes refused files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, unlinkSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed filesystem path.
///     Its sibling `PathBuf` owns one but is not needed because paths come from `EntryPaths`.
/// Why:
///     The missing-file cleanup helper takes one borrowed entry-file path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::Path;
/// What:
///     `Command` starts Cargo for metadata lock resolution and building.
///     Its sibling shape is a shell command string,
///     which would need quoting.
/// Why:
///     The same generated-script invocation carries the copied lock path and target directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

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
pub(crate) fn locked_tokio_version(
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
    let locked_version: Option<String> =
        locked_dependency_version(lock_text, &target.workspace_lock_path, "tokio", requirement)?;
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
pub(crate) fn ensure_lockfile(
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
            Ok(text) => lockfile_has_generated_root(
                &text,
                &paths.lock_path,
                &paths.script_package_name,
                expected_root_dependencies,
            ),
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
pub(crate) fn cargo_script_command(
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

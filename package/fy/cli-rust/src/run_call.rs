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
///     `cargo_script_command` and `ensure_lockfile` resolve the copied lockfile.
/// Why:
///     Lock resolution verifies every generated version against the crate's lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cargoScriptCommand, ensureLockfile } from './call_lockfile.ts';
/// ```
use crate::call_lockfile::{
    cargo_script_command,
    ensure_lockfile,
};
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
    GeneratedTokioRuntime,
    render_generated_program,
};
/// What:
///     `LockfileFailure` distinguishes an unpinned generated package from other lock refusals.
/// Why:
///     A runtime feature that changes lock entries falls back to the standard executor with a diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type LockfileFailure } from './lockfile_policy.ts';
/// ```
use crate::lockfile_policy::LockfileFailure;
/// What:
///     `resolved_tokio_runtime` finds or reuses the called crate's resolved registry Tokio 1.x on this platform.
/// Why:
///     The generated program selects the Tokio runtime and flavor from that resolved graph,
///     and a repeat call reuses the entry's cached decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolvedTokioRuntime, type TokioResolution } from './resolved_tokio_runtime.ts';
/// ```
use crate::resolved_tokio_runtime::{
    TokioResolution,
    resolved_tokio_runtime,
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
/// import { binaryPathFor, buildFailureMessage, runGeneratedBinary } from './run_program.ts';
/// ```
use crate::run_program::{
    binary_path_for,
    build_failure_message,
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
///     `ResolvedTokioRuntime` holds the cached or freshly resolved Tokio version and runtime flavor,
///     and `write_cached_tokio_decision` stores a verified fresh decision.
/// Why:
///     `run_call` borrows those fields into the generated call,
///     and writes the cache only after the generated lock verifies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeCachedTokioDecision, type ResolvedTokioRuntime } from './tokio_decision_cache.ts';
/// ```
use crate::tokio_decision_cache::{
    ResolvedTokioRuntime,
    write_cached_tokio_decision,
};
/// What:
///     `File` is the open entry-lock descriptor kept until the program starts.
///     Its sibling `fs` holds free file functions used by the lock resolution module.
/// Why:
///     The guard must stay open while Cargo builds and the generated binary starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;
/// What:
///     `PathBuf` owns a filesystem path.
///     Its siblings are `Path`,
///     which borrows one,
///     and `String`,
///     which holds path text without path operations.
/// Why:
///     The built binary path is returned as an owned path so it outlives the temporary entry helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::PathBuf;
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
    // `&target` lends the crate facts to build the entry paths; `paths` owns the entry file paths.
    let paths: EntryPaths = entry_paths(&target);
    create_entry_directory(&paths)?;
    // `lock_entry` returns the open file; the guard stays held until the binary has started.
    let guard: File = lock_entry(&paths)?;
    // `resolution` is the crate's cached or resolved registry Tokio 1.x runtime for this entry.
    let resolution: TokioResolution = resolved_tokio_runtime(&target, &paths, &source_lock)?;
    // `tokio_runtime` is the active Tokio runtime while the generated lock is verified.
    let mut tokio_runtime: Option<ResolvedTokioRuntime> = resolution.runtime;
    // `standard_reason` is the cached or fresh one-line fallback diagnostic.
    let mut standard_reason: Option<String> = resolution.standard_reason;
    // `refusal_reason` is the fallback line to print when the standard retry also fails.
    let mut refusal_reason: Option<String> = None;
    // `cacheable` is false for a Tokio failure whose cause the cache key does not decide.
    let mut cacheable: bool = true;
    // `graph_failure` holds the graph read failure whose diagnostic waits for the outcome.
    let graph_failure_info = resolution.graph_failure;
    // `cache_host` and `cache_manifest_paths` are fresh cache inputs written only after verification.
    let cache_host: Option<&'static str> = resolution.host_target;
    let cache_manifest_paths: Option<Vec<String>> = resolution.manifest_paths;
    let crate_directory: &str = match target.crate_directory.to_str() {
        Some(text) => text,
        None => {
            return Err(CliError::new(format!(
                "crate folder {} is not valid UTF-8",
                target.crate_directory.display()
            )));
        }
    };
    if let Some(active) = tokio_runtime.as_ref() {
        // `attempt` renders the Tokio script and verifies its lock.
        match render_and_ensure_script(
            &target,
            &paths,
            crate_directory,
            call_input,
            &source_lock,
            Some(active),
        ) {
            Ok(()) => {}
            Err(failure) => {
                // A registry or source failure must retry Tokio on the next call because the key does not cover it.
                if !matches!(&failure, LockfileFailure::UnpinnedPackage { .. }) {
                    cacheable = false;
                }
                // `lines` are the success and refusal fallback diagnostics for the actual outcome.
                let lines: (String, String) = tokio_fallback_lines(&target, active, &failure);
                standard_reason = Some(lines.0);
                refusal_reason = Some(lines.1);
                tokio_runtime = None;
            }
        }
    }
    if tokio_runtime.is_none() {
        // `standard_result` renders and verifies the standard-executor script.
        match render_and_ensure_script(
            &target,
            &paths,
            crate_directory,
            call_input,
            &source_lock,
            None,
        ) {
            Ok(()) => {}
            Err(failure) => {
                emit_call_diagnostic(
                    &target,
                    &graph_failure_info,
                    &standard_reason,
                    &refusal_reason,
                    true,
                );
                return Err(failure.into_cli_error());
            }
        }
    }
    if let Err(error) = build_generated_call(&target, &paths, cli.release, is_expression) {
        emit_call_diagnostic(
            &target,
            &graph_failure_info,
            &standard_reason,
            &refusal_reason,
            true,
        );
        return Err(error);
    }
    emit_call_diagnostic(
        &target,
        &graph_failure_info,
        &standard_reason,
        &refusal_reason,
        false,
    );
    if cacheable
        && let (Some(host_target), Some(manifest_paths)) = (cache_host, cache_manifest_paths)
    {
        // `write_cached_tokio_decision` stores the verified fresh decision and its manifest inputs.
        write_cached_tokio_decision(
            &paths,
            &source_lock,
            host_target,
            &manifest_paths,
            &tokio_runtime,
            standard_reason.as_deref(),
        )?;
    }
    // `&target` and `&paths` lend the path inputs; the returned binary path is owned.
    let binary_path: PathBuf = binary_path_for(&target, &paths, cli.release);
    // The guard moves into the start helper, which releases it after `spawn` returns.
    return run_generated_binary(&binary_path, &cli.words, guard);
}

/// What:
///     `render_and_ensure_script` renders one generated script and verifies its copied lock.
/// Why:
///     The Tokio attempt and the standard-executor retry share script writing and lock verification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderAndEnsureScript(target, paths, crateDirectory, input, sourceLock, tokioRuntime): void {
///   writeIfChanged(paths.scriptPath, render({ ...input, tokioRuntime }));
///   ensureLockfile(target, paths, sourceLock, ['called', ...(tokioRuntime ? ['tokio'] : [])]);
/// }
/// ```
fn render_and_ensure_script(
    target: &CrateTarget,
    paths: &EntryPaths,
    crate_directory: &str,
    call_input: GeneratedInput<'_>,
    source_lock: &[u8],
    tokio_runtime: Option<&ResolvedTokioRuntime>,
) -> Result<(), LockfileFailure> {
    // `generated_tokio` lends the active runtime fields to the generated call description.
    let generated_tokio: Option<GeneratedTokioRuntime<'_>> =
        tokio_runtime.map(generated_tokio_runtime);
    // `generated` is the complete generated call description for this attempt.
    let generated: GeneratedCall<'_> = GeneratedCall {
        package_name: &target.package_name,
        library_name: &target.library_name,
        crate_directory,
        input: call_input,
        tokio_runtime: generated_tokio,
    };
    // `source` is the rendered Rust program for this attempt.
    let source: String = render_generated_program(&generated);
    // Only a changed script rewrites the file, so Cargo sees unchanged freshness on repeated calls.
    write_if_changed(&paths.script_path, source.as_bytes())?;
    // `expected_root_dependencies` names the packages the generated script's root record must list.
    let mut expected_root_dependencies: Vec<&str> = Vec::new();
    // The called package is always a direct dependency of the generated script.
    expected_root_dependencies.push(target.package_name.as_str());
    if tokio_runtime.is_some() {
        // A Tokio runtime build also lists Tokio as a direct root dependency.
        expected_root_dependencies.push("tokio");
    }
    return ensure_lockfile(target, paths, source_lock, &expected_root_dependencies);
}

/// What:
///     `emit_call_diagnostic` prints the graph or fallback diagnostic for the actual call outcome.
/// Why:
///     A diagnostic printed before build or lock results would claim a run when the call is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emitCallDiagnostic(target, graphFailure, standardReason, refusalReason, refused): void {
///   if (graphFailure) console.error(graphFailure.diagnosticLine(target, refused));
///   if (refused && refusalReason) console.error(refusalReason);
///   else if (!refused && standardReason) console.error(standardReason);
/// }
/// ```
fn emit_call_diagnostic(
    target: &CrateTarget,
    graph_failure: &Option<crate::tokio_graph_failure::GraphFailureInfo>,
    standard_reason: &Option<String>,
    refusal_reason: &Option<String>,
    refused: bool,
) {
    if let Some(failure_info) = graph_failure {
        // `eprintln!` writes the graph diagnostic for the actual outcome.
        eprintln!("{}", failure_info.diagnostic_line(target, refused));
    }
    if refused {
        if let Some(reason) = refusal_reason {
            // `eprintln!` writes the fallback refusal line when the standard retry also fails.
            eprintln!("{reason}");
        }
    } else if let Some(reason) = standard_reason {
        // `eprintln!` writes the cached or fresh standard-executor fallback line.
        eprintln!("{reason}");
    }
}

/// What:
///     `first_line` reduces a failure message to its first trimmed line.
/// Why:
///     A one-line fallback diagnostic must not embed Cargo's multi-line explanation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstLine(text: string): string { return text.split('\n')[0].trim(); }
/// ```
fn first_line(text: &str) -> String {
    return String::from(text.lines().next().unwrap_or("unknown failure").trim());
}

/// What:
///     `tokio_fallback_lines` builds the one-line success and refusal diagnostics for a failed Tokio attempt.
/// Why:
///     Any Tokio attempt failure retries the standard executor and states which outcome the call actually gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tokioFallbackLines(target, active, failure): [string, string] {
///   const reason = failure.kind === 'unpinned' ? `adding the runtime features would pin ${failure.pkg}` : `its generated lock could not be verified: ${firstLine(failure.message)}`;
///   return [`crate ${target.packageName} could not use Tokio ${active.version} because ${reason}; async calls will run on the standard executor; ...`, `... this call is refused because the standard-executor retry failed; ...`];
/// }
/// ```
fn tokio_fallback_lines(
    target: &CrateTarget,
    active: &ResolvedTokioRuntime,
    failure: &LockfileFailure,
) -> (String, String) {
    // `(reason, fixes)` hold the failure cause and the valid repair paths.
    let (reason, fixes): (String, String) = match failure {
        LockfileFailure::UnpinnedPackage {
            package,
        } => (
            format!(
                "adding the runtime features it needs would pin {} {} ({}), which the called crate's Cargo.lock lacks",
                package.name, package.version, package.source
            ),
            String::from(
                "enable those runtime features in the crate's tokio dependency and update Cargo.lock with `cargo generate-lockfile` or `cargo update`, or use a Tokio version whose runtime features add no dependencies",
            ),
        ),
        LockfileFailure::Other {
            error,
        } => (
            format!(
                "its generated lock could not be verified: {}",
                first_line(&error.to_string())
            ),
            String::from(
                "update the called crate's Cargo.lock with `cargo generate-lockfile` or `cargo update`, or vendor the packages its Tokio runtime features need, or use a Tokio version whose runtime features add no dependencies",
            ),
        ),
    };
    // `success_line` states that async calls run on the standard executor.
    let success_line: String = format!(
        "rust-cli-fy: crate {} could not use Tokio {} with the Tokio runtime features the generated call needs because {}; async calls from this crate will run on the standard executor; {}, then retry",
        target.package_name, active.version, reason, fixes
    );
    // `refusal_line` states that the standard retry also failed and the call is refused.
    let refusal_line: String = format!(
        "rust-cli-fy: crate {} could not use Tokio {} with the Tokio runtime features the generated call needs because {}; this call is refused because the standard-executor retry failed; {}",
        target.package_name, active.version, reason, fixes
    );
    return (success_line, refusal_line);
}

/// What:
///     `generated_tokio_runtime` borrows the resolved runtime fields into the generated call description.
/// Why:
///     The generated program needs the exact version and runtime flavor without owning the resolved record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function generatedTokioRuntime(runtime: ResolvedTokioRuntime): GeneratedTokioRuntime {
///   return { version: runtime.version, multiThread: runtime.multiThread };
/// }
/// ```
fn generated_tokio_runtime(runtime: &ResolvedTokioRuntime) -> GeneratedTokioRuntime<'_> {
    return GeneratedTokioRuntime {
        version: runtime.version.as_str(),
        multi_thread: runtime.multi_thread,
    };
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

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "run_call_tests.rs"]
mod tests;

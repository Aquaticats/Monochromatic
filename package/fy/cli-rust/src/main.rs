//! What:
//!     Calls a function or evaluates a Rust expression in a local Rust library crate from the command line,
//!     or lists the crate's public free functions.
//! Why:
//!     It is the Rust counterpart of `cli-fy`:
//!     a call compiles a small Cargo script that names the crate and function or expression and runs it,
//!     while `--list` builds rustdoc JSON on demand and prints callable function paths.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `error.rs`:
//!   the one failure type carrying a message to standard error.
//! - `cli.rs`:
//!   the command line and clap's derive declaration.
//! - `function_path.rs`:
//!   checks function paths before they enter generated Rust source.
//! - `expression_source.rs`:
//!   refuses empty,
//!   comment-only and unterminated-comment expressions before source generation.
//! - `toml_string.rs`:
//!   escapes paths for TOML strings in the manifest and Cargo config value.
//! - `package_argument.rs`:
//!   classifies the crate argument and checks whether a Cargo workspace can stand above a folder.
//! - `repository_crate_search.rs`:
//!   finds a package name in this repository's `package/*/*/Cargo.toml` manifests.
//! - `crate_lookup_message.rs`:
//!   builds the not-found message naming every place searched and every skipped path.
//! - `crate_target.rs`:
//!   finds the crate and reads its library target and directories from Cargo metadata.
//! - `source_lock.rs`:
//!   reads the crate's lockfile and explains missing and stale lock failures.
//! - `generated_program.rs`:
//!   renders the Cargo script from its template.
//! - `lockfile_policy.rs`:
//!   parses Cargo.lock files and checks generated dependency versions against the crate's lock.
//! - `entry_files.rs`:
//!   names the entry files under the crate target and writes and locks them.
//! - `public_function_paths.rs`:
//!   collects public free function paths from parsed rustdoc JSON,
//!   including re-exports.
//! - `rustdoc_json.rs`:
//!   runs cargo rustdoc on demand and reads its JSON with a format-version check.
//! - `run_program.rs`:
//!   names the built binary,
//!   starts it,
//!   and explains Cargo build failures.
//! - `tokio_decision_cache.rs`:
//!   stores the entry's Tokio decision keyed by the lock,
//!   manifests and host target.
//! - `normal_dependency_tree.rs`:
//!   parses cargo tree normal-dependency lines and lists the manifests the decision reads.
//! - `tokio_tree_resolution.rs`:
//!   checks the first tree package and resolves Tokio plus unfiltered manifest packages.
//! - `tokio_graph_failure.rs`:
//!   formats the graph read failure diagnostic for whether the call runs or is refused.
//! - `resolved_tokio_runtime.rs`:
//!   finds or caches a registry Tokio 1.x in the called crate's resolved host dependency graph.
//! - `call_lockfile.rs`:
//!   resolves and verifies the copied call lockfile inside its entry folder.
//! - `run_call.rs`:
//!   runs one call from lookup through the build to the built program's exit status.
//! - `run_list.rs`:
//!   runs `--list` from crate lookup through rustdoc JSON to the printed function paths.
//! - `main.rs`:
//!   parses options and prints a tool failure before returning its exit status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rust-cli-fy.ts: parse the command line, then run one call or listing.
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     Checks and resolves the generated call's copied Cargo.lock inside its entry folder.
/// Why:
///     Lock resolution keeps the generated call inside the called crate's locked versions
///     and pins a Tokio runtime to the crate's locked Tokio version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ensureLockfile } from './call_lockfile.ts';
/// ```
mod call_lockfile;
/// What:
///     The command line struct and clap's `Parser` trait.
/// Why:
///     `Cli::parse` reads the process arguments and handles help,
///     version and usage errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Cli } from './cli.ts';
/// ```
mod cli;
/// What:
///     Builds the not-found message for a bare package name that matched no crate.
/// Why:
///     The lookup passes the searched places and skipped manifests to one message builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { packageNotFoundError } from './crate_lookup_message.ts';
/// ```
mod crate_lookup_message;
/// What:
///     Finds the called crate through Cargo metadata.
/// Why:
///     The library target name can differ from the package name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { locateCrate } from './crate_target.ts';
/// ```
mod crate_target;
/// What:
///     Creates,
///     locks and writes the entry files under the crate's target directory.
/// Why:
///     Generated source and copied locks live next to the crate's own build output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entryPaths } from './entry_files.ts';
/// ```
mod entry_files;
/// What:
///     The failure type every step returns.
/// Why:
///     The entry point prints one error line with the program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
mod error;
/// What:
///     Refuses expressions that would print nothing or swallow generated closing braces.
/// Why:
///     Expression source is inserted into the generated program as Rust text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateExpression } from './expression_source.ts';
/// ```
mod expression_source;
/// What:
///     Validates a function path as identifier segments joined by `::`.
/// Why:
///     The validated path becomes Rust source in the generated call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateFunctionPath } from './function_path.ts';
/// ```
mod function_path;
/// What:
///     Renders the generated Cargo script.
/// Why:
///     The script holds the argument adapter,
///     output choice and library call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderGeneratedProgram } from './generated_program.ts';
/// ```
mod generated_program;
/// What:
///     Checks the generated Cargo.lock against the called crate's lock.
/// Why:
///     Generated resolution may add the script root but no other version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { verifyGeneratedLockMatchesSource } from './lockfile_policy.ts';
/// ```
mod lockfile_policy;
/// What:
///     Parses cargo tree normal-dependency lines and lists the manifests the decision reads.
/// Why:
///     The normal graph gives the called build's own Tokio features and workspace roots for the cache key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseTreePackages } from './normal_dependency_tree.ts';
/// ```
mod normal_dependency_tree;
/// What:
///     Classifies the crate argument and checks for an ancestor Cargo manifest.
/// Why:
///     Path lookup and bare-name workspace lookup need those two questions separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { looksLikePath } from './package_argument.ts';
/// ```
mod package_argument;
/// What:
///     Collects public free function paths from rustdoc JSON.
/// Why:
///     `--list` follows modules and re-exports to the paths a caller writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectPublicFunctionPaths } from './public_function_paths.ts';
/// ```
mod public_function_paths;
/// What:
///     Finds a bare package name in this repository's `package/*/*/Cargo.toml` manifests.
/// Why:
///     The repository root has no Cargo workspace for Cargo metadata to search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { searchRepositoryForPackage } from './repository_crate_search.ts';
/// ```
mod repository_crate_search;
/// What:
///     Finds or reuses a registry Tokio 1.x in the called crate's resolved host dependency graph.
/// Why:
///     Futures whose crate receives Tokio through another dependency need its runtime too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolvedTokioRuntime } from './resolved_tokio_runtime.ts';
/// ```
mod resolved_tokio_runtime;
/// What:
///     Runs one call end to end.
/// Why:
///     The entry point stays short and only prints tool errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCall } from './run_call.ts';
/// ```
mod run_call;
/// What:
///     Runs `--list` end to end.
/// Why:
///     The entry point only chooses between a call and a listing and prints tool errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runList } from './run_list.ts';
/// ```
mod run_list;
/// What:
///     Names the generated binary,
///     starts it while holding its entry lock,
///     and explains build failures.
/// Why:
///     Starting the program and translating Cargo failures sit beside the call runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGeneratedBinary } from './run_program.ts';
/// ```
mod run_program;
/// What:
///     Runs cargo rustdoc on demand and reads its JSON with a format-version check.
/// Why:
///     `--list` refuses a mismatched rustdoc schema before printing any list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRustdocCrate, runRustdoc } from './rustdoc_json.ts';
/// ```
mod rustdoc_json;
/// What:
///     Reads the called crate's Cargo.lock and explains a stale lock refusal.
/// Why:
///     Calls and `--list` share the missing-lock and stale-lock messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSourceLock } from './source_lock.ts';
/// ```
mod source_lock;
/// What:
///     Stores and checks the entry cache of the called crate's Tokio runtime decision.
/// Why:
///     A repeat call reuses the decision keyed by the lock,
///     manifests and host target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readCachedTokioDecision } from './tokio_decision_cache.ts';
/// ```
mod tokio_decision_cache;
/// What:
///     Formats the graph read failure line for whether the call runs on the standard executor or is refused.
/// Why:
///     The accurate outcome is known only after the standard-executor lock attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GraphFailureInfo } from './tokio_graph_failure.ts';
/// ```
mod tokio_graph_failure;
/// What:
///     Resolves the called package's Tokio runtime and unfiltered manifests from parsed tree lines.
/// Why:
///     The root guard and manifest tree scan sit apart from the cache-resolution flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveTreePackages } from './tokio_tree_resolution.ts';
/// ```
mod tokio_tree_resolution;
/// What:
///     Escapes paths for TOML strings.
/// Why:
///     Paths enter the generated manifest and Cargo's config override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { escapeTomlString } from './toml_string.ts';
/// ```
mod toml_string;

/// What:
///     The parsed command line.
/// Why:
///     `run_call` reads the crate,
///     function,
///     words and release choice from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Cli } from './cli.ts';
/// ```
use crate::cli::Cli;
/// What:
///     `run_call` executes one call and returns the status to hand to the shell.
/// Why:
///     `main` only prints tool errors and exits with that status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCall } from './run_call.ts';
/// ```
use crate::run_call::run_call;
/// What:
///     `run_list` executes one `--list` request and returns the status to hand to the shell.
/// Why:
///     `main` only prints tool errors and exits with that status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runList } from './run_list.ts';
/// ```
use crate::run_list::run_list;
/// What:
///     `Parser` is the trait behind `Cli::parse()`.
/// Why:
///     Parsing,
///     help,
///     version and usage errors come from clap's declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// What:
///     `ExitCode` is the status a program returns to the operating system.
/// Why:
///     A called function's failure or a tool failure makes the command end nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exitCode = code
/// ```
use std::process::ExitCode;

/// What:
///     Parses the command line and runs one call or one listing.
/// Why:
///     Returning `ExitCode` keeps both the tool's and the called program's status visible to a script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): number {
///   const cli = parseCli(process.argv.slice(2));
///   return cli.list ? runList(cli.crateArgument) : runCall(cli);
/// }
/// ```
fn main() -> ExitCode {
    // `Cli::parse` prints help or usage errors and ends the program for those cases.
    let cli: Cli = Cli::parse();
    // `if` chooses the listing path only when `--list` was given.
    let result = if cli.list {
        // `&` lends the crate argument to the listing runner.
        run_list(&cli.crate_argument)
    } else {
        // A call consumes the parsed command line including its function and words.
        run_call(cli)
    };
    // `match` separates a returned status from a tool failure message.
    match result {
        Ok(code) => return code,
        Err(error) => {
            eprintln!("rust-cli-fy: {error}");
            return ExitCode::FAILURE;
        }
    }
}

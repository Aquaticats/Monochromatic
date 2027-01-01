//! What:
//! The installed version of a tool whose record is what a program prints:
//! `bin list`,
//! `pnpm list --global --depth=0 --json`,
//! `uv tool list`,
//! and the toolchain `rustup` resolves and that toolchain's own `rustc` reports.
//! Why:
//! A listing proves only what it prints on standard output:
//! a failed listing proves nothing about what is installed,
//! a diagnostic on standard error that looks like a row is not one,
//! and only the compiler of a resolved toolchain can say which release a moving channel holds now.
//! A name alone cannot tell a host triple from a channel that carries a date,
//! so the tool decides which toolchain a channel is,
//! and a channel that is not installed is never taken for one that is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function uvKey(tool: LockedTool): string
//! export function observeBinSourced(ctx: Context, tool: LockedTool): string | undefined
//! export function observePnpm(ctx: Context, tool: LockedTool): string | undefined
//! export function observeUv(ctx: Context, tool: LockedTool): string | undefined
//! export function observeRustupToolchain(ctx: Context, tool: LockedTool): string | undefined  // throws when the question ended
//! ```

/// Imports `Value` from `serde_json`.
use serde_json::Value;
/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`,
/// which carries the failure of a question this command ended at its deadline.
use super::super::error::ToolchainError;
/// Imports `the_deadline_failure` from `super::super::install_support`,
/// the sentence such a question becomes.
use super::super::install_support::the_deadline_failure;
/// Imports uv's own name rule,
/// which the listing and this lookup both use.
use super::super::manager_installs::the_uv_name;
/// Imports `LockedTool` from `super::super::model`.
use super::super::model::LockedTool;
/// Imports what this module uses from `super::super::parse_output`.
use super::super::parse_output::{
    global_pnpm_versions,
    parse_bin_list,
    parse_uv_tool_list,
    version_matches,
};
/// Imports what this module uses from `super::super::runner`.
use super::super::runner::{
    RunOutcome,
    RunRequest,
};
/// Imports `package_name` from this module's parent.
use super::package_name;
/// Imports the versions `bin`'s configuration records.
use super::the_bin_install_record::versions_in_bin_config;
/// Imports one listing per run.
use super::the_manager_listings_cached_for_one_run::{
    listing_key,
    listing_or_ask,
};

/// What:
/// The package key under `uv tool list`:
/// the name uv knows the tool by,
/// which folds every run of `-`,
/// `_` and `.` into one hyphen and lower-cases the rest.
/// Why:
/// `parse_uv_tool_list` keys its map with the same rule (`manager_installs::the_uv_name`),
/// so a lock that spells the tool another way than uv does still finds the tool it asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const key = theUvName(packageName(tool));
/// ```
fn uv_key(tool: &LockedTool) -> String {
    return the_uv_name(&package_name(tool));
}

/// `bin list`,
/// for the bin-sourced route.
pub(super) fn observe_bin_sourced(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Option<String>, ToolchainError> {
    // What:
    // the `bin` CLI's own path from the manager lookup,
    // and nothing to report when the row or the program is absent.
    // Why:
    // A lookup that found no program is one more reason this route has no version to report,
    // while a `rustup` question this command ended travels out as the failure it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cli = findBinOf(ctx, 'bin', 'bin', []); if (cli === undefined) return undefined;
    // ```
    let Some(cli): Option<PathBuf> = ctx.find_bin_of("bin", "bin", &[])? else {
        return Ok(None);
    };
    if let Ok(text) = fs::read_to_string(&ctx.scope.bin_config_file)
        && let Some(versions) = versions_in_bin_config(&text)
    {
        for name in &tool.declaration.bins {
            if let Some(version) = versions.get(name) {
                return Ok(Some(version.clone()));
            }
        }
        return Ok(None);
    }
    let versions = listing_or_ask(listing_key(ctx, "bin"), || {
        let mut env = ctx.path_env();
        env.insert(
            "BIN_CONFIG".to_string(),
            ctx.scope.bin_config_file.to_string_lossy().to_string(),
        );
        let outcome: RunOutcome =
            ctx.run(&RunRequest::new(&cli.to_string_lossy(), &["list"]).with_env(env));
        // A listing that failed proves nothing about what is installed, and only the rows `bin list` writes on
        // standard output are a listing: a diagnostic on standard error that looks like a row is not one.
        if !outcome.succeeded() {
            return Default::default();
        }
        return parse_bin_list(&outcome.stdout);
    });
    for name in &tool.declaration.bins {
        if let Some(version) = versions.get(name) {
            return Ok(Some(version.clone()));
        }
    }
    return Ok(None);
}

/// `pnpm list --global --depth=0 --json`,
/// for the pnpm route.
pub(super) fn observe_pnpm(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Option<String>, ToolchainError> {
    // What:
    // `pnpm`'s own path from the manager lookup, and nothing to report when it is absent.
    // Why:
    // A missing manager is one more reason this route has no version to report,
    // while a `rustup` question this command ended travels out as the failure it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pnpm = findBinOf(ctx, 'pnpm', 'pnpm', []); if (pnpm === undefined) return undefined;
    // ```
    let Some(pnpm): Option<PathBuf> = ctx.find_bin_of("pnpm", "pnpm", &[])? else {
        return Ok(None);
    };
    let versions = listing_or_ask(listing_key(ctx, "pnpm"), || {
        let outcome: RunOutcome = ctx.run(&ctx.pnpm_request(
            &pnpm.to_string_lossy(),
            &["list", "--global", "--depth=0", "--json"],
        ));
        let parsed: Value = match serde_json::from_str(&outcome.stdout) {
            Ok(value) => value,
            // Not JSON: pnpm failed or printed something else, so the tool is read as absent.
            Err(_) => return Default::default(),
        };
        return global_pnpm_versions(&parsed);
    });
    // What:
    // the version the listing holds for this tool,
    // wrapped as the success of a question that could be asked.
    // Why:
    // A manager's listing that did not name the tool is a real answer, not a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return globalPnpmVersions(parsed).get(packageName(tool));
    // ```
    return Ok(versions.get(&package_name(tool)).cloned());
}

/// `uv tool list`,
/// for the uv route.
pub(super) fn observe_uv(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Option<String>, ToolchainError> {
    // What:
    // `uv`'s own path from the manager lookup, and nothing to report when it is absent.
    // Why:
    // A missing manager is one more reason this route has no version to report,
    // while a `rustup` question this command ended travels out as the failure it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const uv = findBinOf(ctx, 'uv', 'uv', []); if (uv === undefined) return undefined;
    // ```
    let Some(uv): Option<PathBuf> = ctx.find_bin_of("uv", "uv", &[])? else {
        return Ok(None);
    };
    let versions = listing_or_ask(listing_key(ctx, "uv"), || {
        let outcome: RunOutcome = ctx.run(&ctx.request(&uv.to_string_lossy(), &["tool", "list"]));
        return parse_uv_tool_list(&outcome.stdout);
    });
    return Ok(versions.get(&uv_key(tool)).cloned());
}

/// What:
/// The toolchain this row names,
/// for the rustup-toolchain route:
/// the row's channel when `rustup` resolves it to an installed toolchain,
/// else `None`.
/// Why:
/// `rustup toolchain list` prints a channel followed by the host triple it was installed for,
/// and a name alone cannot tell that triple from a channel that carries a date:
/// `nightly-x86_64-unknown-linux-gnu` and `nightly-2026-10-30-x86_64-unknown-linux-gnu` both start with `nightly-`.
/// `rustup which --toolchain <channel>` is the tool deciding which installed toolchain that channel is,
/// so no name is guessed and a toolchain for another host is never taken for this one.
/// `rustup_query` keeps the question from installing a toolchain that is missing,
/// and a query that failed or printed no path proves nothing.
pub(super) fn observe_rustup_toolchain(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Option<String>, ToolchainError> {
    let channel: &str = tool.rustup_channel();
    // What:
    // the `rustc` the channel resolves to,
    // and the question this command ended reported as a failure rather than as an absent toolchain.
    // Why:
    // `None` from the question below means `rustup` said the channel is not installed,
    // which is an answer the caller acts on by installing the toolchain,
    // while a question nobody answered must stop the command instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rustc = resolvedRustc(ctx, channel);  // throws the deadline failure
    // if (rustc === undefined) return undefined;
    // ```
    let Some(rustc): Option<PathBuf> = resolved_rustc(ctx, channel)? else {
        return Ok(None);
    };
    // What: a row whose channel text differs from its version also asks that toolchain's compiler which release
    // it holds.
    // Why: `which` proves the channel is installed, not that it still holds the release the lock records;
    // a moving channel (`stable`) can hold a newer release, and a lock pinning `1.90.0` must not read `ok` then.
    // A locked text that names no release (a dated channel such as `nightly-2026-10-30`) is not compared: the
    // compiler of such a channel reports `1.9x.0-nightly`, which names no channel date, and the dated channel
    // text is the identity.
    if channel != tool.version
        && names_a_release(&tool.version)
        && !compiler_reports(ctx, &rustc, &tool.version)
    {
        return Ok(None);
    }
    // What:
    // the channel this toolchain is, wrapped as the success of the question that was answered.
    // Why:
    // The caller compares this text with the lock, and an answer that came from `rustup` is not a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return channel;
    // ```
    return Ok(Some(channel.to_string()));
}

/// What:
/// The `rustc` a channel resolves to,
/// from `rustup which --toolchain <channel> rustc`,
/// or `None` when rustup says that channel is not installed,
/// with a question this command ended at its deadline reported as a failure.
/// Why:
/// The path is what the version question runs,
/// and its absence is the answer that the channel is not installed;
/// a question nobody answered is neither of those,
/// so it travels out as the failure it is.
fn resolved_rustc(
    ctx: &Context,
    channel: &str,
) -> Result<Option<PathBuf>, ToolchainError> {
    // What:
    // the request for the first question, which carries the deadline, and its answer.
    // Why:
    // The request is kept because the failure sentence names the question a person can run themselves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = ctx.theToolchainAChannelNames(channel); const outcome = ctx.run(request);
    // ```
    let request: RunRequest = ctx.the_toolchain_a_channel_names(channel);
    let outcome: RunOutcome = ctx.run(&request);
    // What:
    // whether a deadline ended the question, which is a failure and not "that channel is not installed".
    // Why:
    // The two are the same exit code and would be the same `None` here,
    // and reading the second as the first is what makes an install act on an answer nobody gave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.end.theDeadlineEndedIt()) throw theDeadlineFailure(request, outcome.end);
    // ```
    if outcome.end.the_deadline_ended_it() {
        return Err(the_deadline_failure(&request, &outcome.end));
    }
    if !outcome.succeeded() {
        return Ok(None);
    }
    let path: &str = outcome.stdout.trim();
    if path.is_empty() {
        return Ok(None);
    }
    return Ok(Some(PathBuf::from(path)));
}

/// What:
/// Whether the compiler at `rustc` reports the release `locked` names (`rustc 1.90.0 (hash date)`).
/// Why:
/// The installed compiler is the only witness of which release a moving channel holds now.
fn compiler_reports(
    ctx: &Context,
    rustc: &Path,
    locked: &str,
) -> bool {
    let outcome: RunOutcome = ctx.run(&ctx.request(&rustc.to_string_lossy(), &["--version"]));
    if !outcome.succeeded() {
        return false;
    }
    // `rustc <release> (<hash> <date>)`: the release is the second word.
    let released: Option<&str> = outcome.stdout.split_whitespace().nth(1);
    return released.is_some_and(|reported| return version_matches(reported, locked));
}

/// What:
/// Whether `text` names a release (`1.90.0`,
/// `v1.90.0`,
/// `1.90.0-beta.1`) rather than a channel
/// (`stable`,
/// `nightly`,
/// `nightly-2026-10-30`).
/// Why:
/// Only a release text is something a compiler can confirm or contradict;
/// a channel text is the toolchain's identity,
/// which `rustup which` already resolved.
fn names_a_release(text: &str) -> bool {
    let without_prefix: &str = text
        .strip_prefix('v')
        .filter(|rest| return !rest.is_empty())
        .unwrap_or(text);
    return without_prefix.starts_with(|first: char| return first.is_ascii_digit());
}

//! What:
//! `chromapm install` (alias `i`):
//! the tools the command line names are added to the plan first,
//! then the verb either writes or checks the lock (`--lockfile-only`)
//! or installs every tool the lock names that is not at its version.
//! Why:
//! pnpm's `install` is the verb this mirrors,
//! and it is the only way a new tool is declared here (`pnpm i -g <package>`):
//! an id the plan already holds is installed as it is and the plan is not written at all.
//! A named tool selects nothing in the install that follows:
//! this verb runs the same sync a bare `install` runs,
//! so every row this host applies to is converged,
//! and a row that fails makes the command exit 1 whether or not it was named.
//! Freezing follows pnpm's rules,
//! frozen when asked or by default in CI,
//! and `--lockfile-only` never installs a tool,
//! so a frozen check writes nothing and needs no network.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function installVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number
//! ```

/// Imports the `clap` type for reading a parsed command line.
use clap::ArgMatches;
/// Imports the borrowed path type the two failed-tool options name files by.
use std::path::Path;

/// Imports the two steps that write the failed tools and put back their old lock rows.
use super::super::a_failed_tool_keeps_its_old_row::write_the_failed_tools_and_hold_back_their_rows;

/// Imports `is_ci` from `super::super::ci_detect`.
use super::super::ci_detect::is_ci;
/// Imports the name of the option that lets a run compile on this computer.
use super::super::compiling_on_this_computer::THE_OPTION_THAT_ALLOWS_COMPILING;
/// Imports what this module uses from `super::super::context`.
use super::super::context::{
    Context,
    Host,
};
/// Imports `NetworkClientBuiltAtFirstUse`,
/// `NoNetwork`
/// and `connect_or_explain` from `super::super::http`.
use super::super::http::{
    NetworkClientBuiltAtFirstUse,
    NoNetwork,
    connect_or_explain,
};
/// Imports what this module uses from `super::super::install_argument`.
use super::super::install_argument::{
    AddRefusal,
    AddReport,
    add_named_tools,
    nothing_stops_the_run,
};
/// Imports what this module uses from `super::super::lock_cmd`.
use super::super::lock_cmd::{
    LockMode,
    run_lock,
};
/// Imports `ProcessRunner` from `super::super::runner`.
use super::super::runner::ProcessRunner;
/// Imports what this module uses from `super::super::scope`.
use super::super::scope::{
    EnvMap,
    Scope,
};
/// Imports what this module uses from `super::super::sync`.
use super::super::sync::{
    FrozenReason,
    LockPolicy,
    run_lockfile_only,
    run_sync_in_the_background,
    run_sync_with_named,
};
/// Imports the lines `install` prints for a sync.
use super::super::sync_report_text::{
    format_sync_report,
    locked_line,
    rewritten_line,
};
/// Imports what this module uses from `super::what_every_verb_prints`.
use super::what_every_verb_prints::{
    print_lock_outcome,
    report,
    warn_older_locks,
};

/// Imports the copied folder relink question from `super::super::background_package_relink`.
use super::super::background_package_relink::the_folder_needs_relinking;
/// Imports the folder record writer.
use super::super::installed_folders::record_this_scope;
/// Imports the plan reader,
/// so the folder list is built from the plan the checkout holds now.
use super::super::plan::read_plan;
/// Imports the scope kind,
/// so the machine-global scope skips the checkout's folder list.
use super::super::scope::ScopeKind;
/// Imports the borrowed-allowance writer from `super::super::the_borrowed_allowance_of_a_folder`.
use super::super::the_borrowed_allowance_of_a_folder::record_same_allowance_as;
/// Imports the folder list builder and writer from `super::super::the_folders_a_checkout_adds_to_path`.
use super::super::the_folders_a_checkout_adds_to_path::{
    folders_for_plan,
    write_list_if_changed,
};
/// Imports the allowed-list writer from `super::super::the_lists_a_person_allowed`.
use super::super::the_lists_a_person_allowed::allow_list;
/// Imports the write that leaves the marker a finished install announces itself by.
use super::super::the_marker_an_install_leaves::leave_the_marker;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Writes the checkout's folder list when it changed and copies that list to this checkout's allowed copy.
/// Why:
/// `chromapm install` is a person's command on this checkout,
/// so it both writes the list the shell hooks read and copies the exact bytes it just wrote;
/// a list that came with a downloaded project never comes through here until a person runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAndAllowTheFoldersList(scope: Scope, env: EnvMap, donor: string | undefined): void {
///   if (scope.kind !== 'repo') return
///   const plan = readPlan(scope.kind, scope.planFile)
///   const folders = foldersForPlan(scope, plan)
///   const written = writeListIfChanged(scope, folders)
///   allowList(env, scope.home, scope.root, written.bytes)
///   if (donor) recordSameAllowanceAs(env, scope.home, scope.root, donor)
///   reportLine(...)
/// }
/// ```
fn write_and_allow_the_folders_list(
    scope: &Scope,
    env: &EnvMap,
    same_allowance_as: Option<&str>,
) -> Result<(), crate::toolchain::error::ToolchainError> {
    if scope.kind != ScopeKind::Repo {
        return Ok(());
    }
    let plan = read_plan(scope.kind, &scope.plan_file)?;
    let folders = folders_for_plan(scope, &plan)?;
    let written = write_list_if_changed(scope, &folders)?;
    allow_list(env, &scope.home, &scope.root, &written.bytes)?;
    record_this_scope(scope)?;
    if let Some(donor) = same_allowance_as {
        record_same_allowance_as(env, &scope.home, &scope.root, std::path::Path::new(donor))?;
    }
    if written.changed {
        crate::notices::report_line(&format!(
            "chromapm install: wrote the folders list {}",
            shown_in_a_sentence(&written.file)
        ));
    } else {
        crate::notices::report_line(&format!(
            "chromapm install: folders list {} unchanged",
            shown_in_a_sentence(&written.file)
        ));
    }
    return Ok(());
}

/// What:
/// Runs `install` with the arguments `matches` in `scope` and returns the exit code.
/// Why:
/// The plan is written before the lock,
/// so a run killed in between leaves the new entry with no lock row,
/// which is the state a plain `install` finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number
/// ```
pub(super) fn install_verb(
    matches: &ArgMatches,
    scope_of_the_command: &Scope,
    env: &EnvMap,
) -> i32 {
    let frozen_flag: bool = matches.get_flag("frozen-lockfile");
    let lockfile_only: bool = matches.get_flag("lockfile-only");
    let offline: bool = matches.get_flag("offline");
    let background: bool = matches.get_flag("background");
    // What: the two paths of the options that hold back only the tools that failed, when both were given.
    // Why: clap requires each option beside the other, and no other run writes the failed-tools file or moves a row back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldLock = matches.getOne('failed-tools-keep-their-rows-of');
    // const failedFile = matches.getOne('write-failed-tools');
    // ```
    let old_lock_for_failed: Option<&Path> = matches
        .get_one::<String>("failed-tools-keep-their-rows-of")
        .map(|word| return Path::new(word.as_str()));
    let failed_tools_file: Option<&Path> = matches
        .get_one::<String>("write-failed-tools")
        .map(|word| return Path::new(word.as_str()));
    if background && !frozen_flag {
        return report(&super::super::error::ToolchainError::config(
            "--background requires --frozen-lockfile",
        ));
    }
    // What: a copy of the scope (`.clone()`) with the person's answer about compiling set,
    //  and `&` lending that copy under the old name.
    // Why: the installers read the answer from the scope, and the caller's scope is only lent to this verb.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scope = { ...scopeOfTheCommand, compileOnThisComputer: matches.getFlag('compile-on-this-computer') };
    // ```
    let mut scope_of_this_run: Scope = scope_of_the_command.clone();
    scope_of_this_run.compile_on_this_computer = matches.get_flag(THE_OPTION_THAT_ALLOWS_COMPILING);
    let scope: &Scope = &scope_of_this_run;
    // pnpm: frozen when asked, or by default in CI; `--no-frozen-lockfile` turns it off.
    let policy: LockPolicy = if frozen_flag {
        LockPolicy::Frozen(FrozenReason::Flag)
    } else if matches.get_flag("no-frozen-lockfile") || !is_ci(env) {
        LockPolicy::Resolve
    } else {
        LockPolicy::Frozen(FrozenReason::Ci)
    };
    let arguments: Vec<String> = match matches.get_many::<String>("tool") {
        Some(given) => given.cloned().collect(),
        None => Vec::new(),
    };
    // What: a background install gets a client that refuses every request, named tools included,
    //  and any other install gets one built at its first request.
    // Why: a background install's synchronous face probes and links only, and an install whose tools all stand
    //  makes no request, so neither loads certificates for work it never does; a missing tool goes to the worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const http = background ? new NoNetwork() : new NetworkClientBuiltAtFirstUse(connectOrExplain);
    // ```
    let http: Box<dyn super::super::http::HttpGet> = if background {
        Box::new(NoNetwork)
    } else {
        Box::new(NetworkClientBuiltAtFirstUse::new(connect_or_explain))
    };
    let host: Host = Host::current();
    let mut named: Vec<String> = Vec::new();
    if !arguments.is_empty() {
        let refusal: Option<AddRefusal> =
            if lockfile_only && matches!(policy, LockPolicy::Frozen(_)) {
                Some(AddRefusal::FrozenCheck)
            } else if offline {
                Some(AddRefusal::Offline)
            } else {
                None
            };
        let context: Context = Context {
            scope,
            env,
            runner: &ProcessRunner,
            http: http.as_ref(),
            host: &host,
            tools: &[],
        };
        let additions: AddReport =
            match add_named_tools(&context, &arguments, refusal, nothing_stops_the_run) {
                Ok(report) => report,
                Err(error) => return report(&error),
            };
        for declaration in &additions.added {
            crate::notices::report_line(&format!(
                "chromapm install: added {} to {}: request {}, route {}, bins {}",
                declaration.id,
                shown_in_a_sentence(&scope.plan_file),
                declaration.request.text(),
                declaration.route.as_str(),
                declaration.bins.join(", ")
            ));
            crate::notices::report_line(&format!(
                "chromapm install: no comment says why {} is there; write one beside its entry in {}",
                declaration.id,
                shown_in_a_sentence(&scope.plan_file)
            ));
        }
        named = additions.added_ids();
    }
    if lockfile_only {
        // A frozen lock check writes nothing and needs no network.
        if matches!(policy, LockPolicy::Frozen(_)) && scope.lock_file.exists() {
            return print_lock_outcome("install", scope, run_lock(scope, LockMode::Check));
        }
        if offline {
            return print_lock_outcome("install", scope, run_lock(scope, LockMode::Write));
        }
        return match run_lockfile_only(scope, env, &ProcessRunner, http.as_ref(), &host, policy) {
            Ok(prepared) => {
                for (id, version) in &prepared.resolved {
                    crate::notices::report(&locked_line(id, version));
                }
                for description in &prepared.rewritten {
                    crate::notices::report(&rewritten_line(description));
                }
                if prepared.resolved.is_empty() && prepared.rewritten.is_empty() {
                    crate::notices::report_line(&format!(
                        "chromapm lock already current: {}",
                        shown_in_a_sentence(&scope.lock_file)
                    ));
                } else {
                    crate::notices::report_line(&format!(
                        "chromapm install: wrote {}; nothing was installed",
                        shown_in_a_sentence(&scope.lock_file)
                    ));
                }
                warn_older_locks("install", scope);
                0
            }
            Err(error) => report(&error),
        };
    }
    let same_allowance_as: Option<&str> = matches
        .get_one::<String>("same-allowance-as")
        .map(String::as_str);
    let synced: Result<(super::super::sync::SyncReport, Vec<(String, String)>), _> = if background {
        run_sync_in_the_background(scope, env, &ProcessRunner, &host)
    } else {
        match run_sync_with_named(
            scope,
            env,
            &ProcessRunner,
            http.as_ref(),
            &host,
            policy,
            &named,
        ) {
            Ok(report) => Ok((report, Vec::new())),
            Err(error) => Err(error),
        }
    };
    return match synced {
        Ok((sync_report, missing)) => {
            crate::notices::report_line(&format!(
                "chromapm install: platform {}, root {}, exposure {}",
                host.platform,
                shown_in_a_sentence(&scope.toolchain_root),
                shown_in_a_sentence(&scope.exposure_dir)
            ));
            crate::notices::report(&format_sync_report(&sync_report));
            // What: the failed tools' JSON file, and the old lock rows put back for them.
            // Why: with both options, one tool that cannot be installed leaves every other moved row new and ends the command as a success.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const heldBack = oldLock && failedFile
            //   ? writeTheFailedToolsAndHoldBackTheirRows(scope, syncReport.failed, oldLock, failedFile)
            //   : false;
            // ```
            let failed_tools_held_back: bool = match (old_lock_for_failed, failed_tools_file) {
                (Some(old_lock), Some(failed_file)) => {
                    match write_the_failed_tools_and_hold_back_their_rows(
                        scope,
                        &sync_report.failed,
                        old_lock,
                        failed_file,
                    ) {
                        Ok(held_back) => held_back,
                        Err(error) => return report(&error),
                    }
                }
                _ => false,
            };
            let relink: bool = background
                && the_folder_needs_relinking(scope.root.as_path(), scope.home.as_path(), env);
            if !missing.is_empty() || relink {
                let digest = match super::super::load::load_agreeing(scope) {
                    Ok((_plan, lock)) => super::super::lock::lock_digest(&lock),
                    Err(error) => return report(&error),
                };
                match super::super::fetch_scheduling::schedule_fetches(
                    scope, &digest, &missing, relink,
                ) {
                    Ok(()) => {
                        for (id, version) in &missing {
                            crate::notices::report_line(&format!(
                                "chromapm install: fetching {id} {version} in the background; status: chromapm fetch status --folder {}",
                                shown_in_a_sentence(&scope.root)
                            ));
                        }
                        if relink {
                            crate::notices::report_line(&format!(
                                "chromapm install: relinking packages in the background; status: chromapm fetch status --folder {}",
                                shown_in_a_sentence(&scope.root)
                            ));
                        }
                    }
                    Err(error) => {
                        crate::notices::report_line(&format!(
                            "chromapm install: warning: the background fetch could not be started: {}",
                            error.text()
                        ));
                    }
                }
            }
            // What: the checkout's folder list and the allowance of the bytes this run wrote.
            // Why: a project without tools still needs the list a shell hook reads after `cd`,
            //  and a person's `chromapm install` is what allows the list on this computer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { writeAndAllowTheFoldersList(scope, env) } catch (error) { return report(error) }
            // ```
            if let Err(error) = write_and_allow_the_folders_list(scope, env, same_allowance_as) {
                return report(&error);
            }
            // What: the marker an install leaves in its store once the install step has ended.
            // Why: the owner chose on 2026-12-04 that a path unit starts the cleanup pass when an install leaves this
            //  file, and that `install` starts nothing itself
            //  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
            //  lines 8312 to 8315), so this write is the whole of what install owes that unit;
            //  a store that cannot take the file is said in one sentence and ends the command non-zero, because a
            //  miss in silence would hide that no pass will run on that account.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { leaveTheMarker(scope) } catch (error) { return report(error) }
            // ```
            if let Err(error) = leave_the_marker(scope) {
                return report(&error);
            }
            if failed_tools_held_back {
                return 0;
            }
            return i32::from(!sync_report.failed.is_empty());
        }
        Err(error) => report(&error),
    };
}

/// The unit tests of this verb.
#[cfg(test)]
#[path = "the_install_verb_tests.rs"]
mod the_install_verb_tests;

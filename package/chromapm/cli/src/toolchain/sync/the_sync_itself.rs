//! What:
//! The install itself:
//! every selected tool of the lock,
//! in installation order,
//! with the components and targets a Rust toolchain that is already at its version still gets,
//! and then the postinstall links,
//! the exposure directory,
//! the tool environment and the postinstall commands.
//! Why:
//! This is the one place a tool is installed,
//! so the probe before installing,
//! the warning for a replaced version,
//! and the report that names every failure live together.
//! A caller imports from `sync` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function syncTools(ctx: Context, only?: string[]): SyncReport;
//! ```

/// Imports the root that holds the winning copy of a repository-published tool.
use super::super::across_roots::{
    winning_root,
    winning_version,
};
/// Imports the hidden siblings a killed install leaves,
/// what a recovery that failed answers,
/// the rule that keeps an older repository tool out of the way,
/// and the repair of them.
use super::super::archive_staging::{
    ARecoveryThatFailed,
    AnOlderVersion,
    CopyRecord,
    Recovered,
    recover_leftovers,
};
/// Imports the checks a repository-published tool's link is settled with,
/// and its older-lock warnings.
use super::super::cargo_installs::{
    is_repository_published,
    older_lock_warnings,
    point_current_at_newest_of,
};
/// Imports the bundle of seams the installers receive.
use super::super::context::Context;
/// Imports the postinstall commands that follow the locked phase.
use super::super::exposure::run_postinstall_commands;
/// Imports `install_tool` from `super::super::install`.
use super::super::install::install_tool;
/// Imports the artifact row of this host,
/// whose SHA-256 is what the repair compares a hidden copy with.
use super::super::install_support::artifact_for_host;
/// Imports `applies_to_family` from `super::super::layout`.
use super::super::layout::applies_to_family;
/// Imports the install directory of one tool version.
use super::super::layout::tool_install_dir;
/// Imports the one phase that writes the launchers and the links,
/// under the one lock on them.
use super::super::links_and_launchers::across_the_links_and_the_launchers;
/// Imports the record one successful install writes.
use super::super::manager_installs::record_an_install;
/// Imports the locked tool the sync installs,
/// and the route that is never replaced by an older version.
use super::super::model::{
    LockedTool,
    Route,
};
/// Imports the probe of what is installed now.
use super::super::observe::{
    compared_with_lock,
    observe_tool,
    satisfies_lock,
};
/// Imports the program that shows an install of a tool finished,
/// the removal of the older versions of a tool this repository publishes,
/// and the question that says whether this run is the one that publishes it.
use super::super::published_archive::{
    first_bin_of_tool,
    is_published_archive,
    program_that_finishes_the_install,
    remove_older_archives_with_kept,
};
/// Imports `write_tool_env` from `super::super::tool_env`.
use super::super::tool_env::write_tool_env;
/// Imports the text of the hidden sibling's own name from `super::super::util`.
use super::super::util::file_name_text;
/// Imports `compare_versions` from `crate::version`,
/// which says which of two version names is the newer one.
use crate::version::compare_versions;
/// Imports the ordered answer `compare_versions` gives.
use std::cmp::Ordering;
/// Imports the owned path type the version directory is built into.
use std::path::PathBuf;

/// Imports the one instant this rule's two steps are apart,
/// which a control stands in with a start of the tool and may end a run at.
use super::a_control_holds_the_instant_between_the_two_steps::reached_the_instant_between_the_two_steps;
/// Imports what the run says about a declared bin the exposure folder links nowhere.
use super::the_bins_that_did_not_resolve::the_bins_that_did_not_resolve;
/// Imports the order the tools are installed in.
use super::the_install_order::sync_order;
/// Imports the parts step of one row,
/// which asks `rustup` and adds only the parts a toolchain lacks,
/// and the step of a `rustup-components` row.
use super::the_parts_step::{
    the_components_rows_step,
    the_parts_step,
};
/// Imports the report a run answers with,
/// the warning for a replaced version,
/// the sentence for a version a killed install left unfinished,
/// and the sentence for an older version the newest-only rule removed.
use super::what_the_sync_did::{
    SyncReport,
    older_version_removed_sentence,
    recovery_sentence,
    replacement_warning,
};
/// What:
/// The rule that decides whether a recovery may keep a copy of this tool's version:
/// an older repository-published tool is never kept once a newer one is installed,
/// whichever toolchain root holds the newer one.
/// Why:
/// The recovery runs before the check that a newer version satisfies the lock,
/// so this is the only place that keeps an older locked version from appearing beside the newer one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function olderVersionRule(ctx: Context, tool: LockedTool): AnOlderVersion {
///   if (!isRepositoryPublished(tool)) return 'may-stay';
///   const newest = winningVersion(ctx.scope, tool);
///   if (newest === undefined) return 'may-stay';
///   return compareVersions(tool.version, newest) < 0 ? { neverKept: newest } : 'may-stay';
/// }
/// ```
fn older_version_rule(
    ctx: &Context,
    tool: &LockedTool,
) -> AnOlderVersion {
    if !is_repository_published(tool) {
        return AnOlderVersion::MayStay;
    }
    let Some(newest) = winning_version(ctx.scope, tool) else {
        return AnOlderVersion::MayStay;
    };
    // What: `compare_versions` returns `Less`, `Equal` or `Greater`, and `Less` says the locked version is the older one
    //  (TS: a negative number from a comparator).
    // Why: only an older locked version may not be kept; the newest one, and a lock that names it, are kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return compareVersions(tool.version, newest) === -1 ? { neverKept: newest } : 'may-stay';
    // ```
    if compare_versions(&tool.version, &newest) == Ordering::Less {
        return AnOlderVersion::NeverKept {
            newer: newest,
        };
    }
    return AnOlderVersion::MayStay;
}

/// What:
/// Finishes the publish of one tool's version that a killed install left unfinished,
/// and removes the hidden directories of installers that no longer run.
/// Why:
/// The copy a killed install left under a hidden name is complete,
/// so the version gets its name back without the archive being downloaded again,
/// which is what an offline machine needs to start that version at all
/// (`archive_staging`).
/// Only a copy whose completion marker records the lock's own tool,
/// version and archive SHA-256 is published,
/// so this path keeps the check the download makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recoverAKilledInstall(ctx: Context, tool: LockedTool, olderVersion: AnOlderVersion): Recovered
/// ```
fn recover_a_killed_install(
    ctx: &Context,
    tool: &LockedTool,
    older_version: AnOlderVersion,
) -> Result<Recovered, ARecoveryThatFailed> {
    // What: a version directory the layout refuses is a failure that read no hidden name.
    // Why: the sentence that follows it may then claim nothing about a copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const versionDir = toolInstallDir(ctx.scope.toolchainRoot, tool.declaration.id, tool.version);
    // ```
    let version_dir: PathBuf = match tool_install_dir(
        &ctx.scope.toolchain_root,
        &tool.declaration.id,
        &tool.version,
    ) {
        Ok(path) => path,
        Err(error) => return Err(ARecoveryThatFailed::nothing_read(error)),
    };
    // What: the lock's own record of the archive this version came from.
    // Why: a hidden copy is published only when its marker records the same tool, version and digest.
    let expected: Option<CopyRecord> =
        artifact_for_host(ctx.scope, ctx.tools, tool, &ctx.host.platform)
            .ok()
            .map(|artifact| {
                return CopyRecord {
                    tool: tool.declaration.id.clone(),
                    version: tool.version.clone(),
                    archive_sha256: artifact.sha256.clone(),
                };
            });
    return recover_leftovers(
        &version_dir,
        program_that_finishes_the_install(tool),
        older_version,
        expected.as_ref(),
    );
}

/// What:
/// Settles the rule that an older repository-published tool is never kept after a recovery put a copy at a version's name:
/// every version directory older than the newest finished one is removed,
/// the tool's `current` link is moved to that version before anything is removed,
/// and the report says what went.
/// Why:
/// A newer version can land between the recovery's own check and its publish,
/// and a version directory older than the newest one may already be there;
/// the removal is the same one an install makes,
/// in the same order that install keeps,
/// run at the same point of the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleTheNewestOnlyRule(ctx: Context, tool: LockedTool, recovered: Recovered, report: SyncReport): void
/// ```
fn settle_the_newest_only_rule(
    ctx: &Context,
    tool: &LockedTool,
    recovered: &Recovered,
    report: &mut SyncReport,
) {
    if !is_published_archive(tool) || !recovered.put_a_copy_at_the_version_name() {
        return;
    }
    // What: the link is moved to the newest finished version first, which is the order `install_archive` keeps.
    // Why: every start goes through `current`, so a run that removed an older version before moving the link would leave
    //  a start in between failing, and a run killed there would leave every start failing until the next `install`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pointCurrentAtNewestOf(ctx.scope.toolchainRoot, tool);
    // ```
    if let Err(error) = point_current_at_newest_of(&ctx.scope.toolchain_root, tool) {
        // What: the removal below does not run when the link could not be moved.
        // Why: a version removed under a link that still names it is the state this order exists to prevent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // report.failed.push([tool.declaration.id, error.message]); return;
        // ```
        report
            .failed
            .push((tool.declaration.id.clone(), error.text()));
        return;
    }
    // What: the one instant between this rule's two steps, which a control stands in and may end a run at.
    // Why: a start made there and a run killed there are the two facts the order of the two steps decides, and neither
    //  can be shown from the end state of a run that finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reachedTheInstantBetweenTheTwoSteps(ctx.scope);
    // ```
    reached_the_instant_between_the_two_steps(ctx.scope);
    match remove_older_archives_with_kept(
        &ctx.scope.toolchain_root,
        &tool.declaration.id,
        first_bin_of_tool(tool),
    ) {
        Ok((removed, kept)) if removed.is_empty() => {
            report.warnings.extend(kept);
        }
        Ok((removed, kept)) => {
            report.warnings.extend(kept);
            // What: `.iter().map(...)` asks each removed directory for its version name, since the report names versions
            //  and the removal answers paths (TS: `removed.forEach((directory) => ...)`).
            // Why: the sentence a person reads names the version, not the directory it sat in.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const directory of removed) { const version = basename(directory); ... }
            // ```
            for directory in &removed {
                let version: String = file_name_text(directory);
                // What: the sentence says whether this run put that version at its name.
                // Why: the rule removes a version that was installed before the run as well as the one a recovery
                //  published, and only the second one is a version this run recovered.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // report.recovered.push(olderVersionRemovedSentence(tool.declaration.id, version, version === tool.version));
                // ```
                report.recovered.push(older_version_removed_sentence(
                    &tool.declaration.id,
                    &version,
                    version == tool.version,
                ));
            }
        }
        Err(error) => report
            .failed
            .push((tool.declaration.id.clone(), error.text())),
    }
}

/// What:
/// The unavailable distribution row that blocks `tool` through a prerequisite its installer does not check.
/// Why:
/// `node` is a prerequisite of `pnpm` and of the `pnpm` route,
/// which neither installer checks itself;
/// direct `pnpm` and `uv` prerequisites stay with the installers that already refuse them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockedPrerequisite(tool: LockedTool, unavailable: string[]): string | undefined
/// ```
fn blocked_prerequisite<'a>(
    tool: &LockedTool,
    unavailable: &'a [String],
) -> Option<&'a str> {
    let needs_node: bool =
        tool.declaration.id == "pnpm" || matches!(tool.declaration.route, Route::Pnpm);
    if !needs_node {
        return None;
    }
    for id in unavailable {
        if id == "node" {
            return Some(id.as_str());
        }
    }
    return None;
}

/// What:
/// Syncs the tools of `ctx.tools` (all of them,
/// or only those whose ids are in `only`),
/// in install order.
/// Why:
/// `update` calls it with `only` set to install just the npm and PyPI tools its lookups need;
/// `install` calls it with `None`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function syncTools(ctx: Context, only?: string[]): SyncReport
/// ```
pub fn sync_tools(
    supplied: &Context,
    only: Option<&[String]>,
) -> SyncReport {
    let mut report: SyncReport = SyncReport::default();
    let mut unavailable_distribution_rows: Vec<String> = Vec::new();
    if only.is_none() {
        let missing =
            super::super::system_packages::install_missing_distribution_packages(supplied);
        for (id, message) in missing {
            unavailable_distribution_rows.push(id.clone());
            report.failed.push((id, message));
        }
    }
    // An update retry looks up its prerequisites with the original context after sync.
    // Keep those installs available there after this temporary selection goes away.
    let selected_scope = if only.is_none() {
        super::super::system_packages::for_install_or_list(supplied)
    } else {
        std::borrow::Cow::Borrowed(supplied.scope)
    };
    let ctx = &Context {
        scope: &selected_scope,
        ..*supplied
    };
    let mut entries: Vec<&LockedTool> = Vec::new();
    for tool in sync_order(ctx.tools) {
        if !applies_to_family(&tool.declaration.os, ctx.host.family) {
            continue;
        }
        let selected: bool = match only {
            Some(ids) => ids.contains(&tool.declaration.id),
            None => true,
        };
        if selected {
            if unavailable_distribution_rows.contains(&tool.declaration.id) {
                continue;
            }
            if let Some(prerequisite) = blocked_prerequisite(tool, &unavailable_distribution_rows) {
                report.failed.push((
                    tool.declaration.id.clone(),
                    format!(
                        "{} was not installed because its prerequisite {prerequisite} failed in this run",
                        tool.declaration.id
                    ),
                ));
                continue;
            }
            if ctx.scope.system_tools.contains_key(&tool.declaration.id) {
                report.system_packages.push(tool.declaration.id.clone());
            }
            entries.push(tool);
        }
    }
    for tool in &entries {
        // What:
        // the step of a `rustup-components` row, which is the parts step and nothing else.
        // Why:
        // The row installs nothing of its own: it asks that the toolchain its channel names hold some components and
        // targets, and that toolchain belongs to another row or to a person.
        // Its step therefore runs only when a declared part is missing, names each part it adds,
        // and asks `rustup` rather than reading a version directory nothing creates (issue 6789).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (tool.route === 'rustup-components') { thePartsStep(ctx, tool, Recovered.default(), report); continue; }
        // ```
        if tool.declaration.route == Route::RustupComponents {
            the_components_rows_step(ctx, tool, &mut report);
            continue;
        }
        let mut recovered: Recovered = Recovered::default();
        let mut recovery_problem: Option<ARecoveryThatFailed> = None;
        if tool.declaration.route == Route::Archive {
            match recover_a_killed_install(ctx, tool, older_version_rule(ctx, tool)) {
                Ok(outcome) => recovered = outcome,
                // The install below may still put the version in place: a recovery that failed must not cost the run the
                // download that can repair it, and a network that is there is what an offline machine does not have.
                Err(failed) => recovery_problem = Some(failed),
            }
        }
        if let Some(sentence) = recovery_sentence(&tool.declaration.id, &tool.version, &recovered) {
            report.recovered.push(sentence);
        }
        settle_the_newest_only_rule(ctx, tool, &recovered, &mut report);
        // What:
        // this tool's installed version, or the tool failed with the sentence of a `rustup` question this command ended.
        // Why:
        // An absent version below means "not installed", which is what makes the sync install a toolchain;
        // a question nobody answered must not stand for that, so the tool is reported failed and nothing is installed for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let observed: string | undefined;
        // try { observed = observeTool(ctx, tool); } catch (error) { report.failed.push([tool.id, error.message]); continue; }
        // ```
        let observed: Option<String> = match observe_tool(ctx, tool) {
            Ok(observed) => observed,
            Err(error) => {
                report
                    .failed
                    .push((tool.declaration.id.clone(), error.text()));
                continue;
            }
        };
        // A cargo-binstall install lives in a version directory of its own, so nothing shared is replaced;
        // a repository-published tool is never replaced by an older one (it keeps the newest and warns instead).
        if tool.declaration.route != Route::CargoBinstall
            && !is_repository_published(tool)
            && let Some(warning) =
                replacement_warning(&tool.declaration.id, &observed, compared_with_lock(tool))
        {
            report.warnings.push(warning);
        }
        let current: bool = match observed.as_deref() {
            Some(found) => satisfies_lock(tool, found),
            None => false,
        };
        if current {
            // The root that holds the winning copy: a `current` left stale there (a run killed between the completion marker
            // and the link) would make every scope link an older copy.
            if is_repository_published(tool)
                && let Err(error) = point_current_at_newest_of(&winning_root(ctx.scope, tool), tool)
            {
                report
                    .failed
                    .push((tool.declaration.id.clone(), error.text()));
            }
            // A toolchain another program installed is already at its version, so the install path (the only place
            // that applied the lock's component and target rows) never runs; the rows are reconciled here instead,
            // which asks `rustup` what it holds and adds nothing on a machine that already has every part.
            the_parts_step(ctx, tool, &recovered, &mut report);
            // A recovery that failed is a warning here, not a failure: the version's name holds the finished copy the
            // lock asks for, and what went wrong is a hidden sibling this run left or could not remove.
            if let Some(problem) = recovery_problem {
                // What: the recovery's own words, followed by the fact that left them without a consequence.
                // Why: this arm is reached only when the edition the lock asks for is there anyway,
                //  so what a person needs to know is that nothing failed for it.
                //  The copy's fate is not promised: a later run may publish nothing from it and remove it,
                //  and the failure this arm can carry may be one that stops that run reading it at all.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // report.warnings.push(`${problem}; this tree's lock is satisfied anyway, so the run does not fail for it`);
                // ```
                report.warnings.push(format!(
                    "{problem}; this tree's lock is satisfied anyway, so the run does not fail for it"
                ));
            }
            continue;
        }
        match install_tool(ctx, tool) {
            Ok(warnings) => {
                report.warnings.extend(warnings);
                report.installed.push(tool.declaration.id.clone());
                // What: the record of what this run installed through a manager, written while the install is known
                //  to have happened, before any later step can fail.
                // Why: the removal of a row's install rests on this record,
                //  and a record that cannot be written must be said rather than lost, because the install it
                //  describes is then never removed automatically.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // try { recordAnInstall(ctx, tool); } catch (error) { report.warnings.push(`...`); }
                // ```
                if let Err(error) = record_an_install(ctx, tool) {
                    report.warnings.push(format!(
                        "the install of {} could not be recorded, so no later run removes it on its own: {}",
                        tool.declaration.id, error.text()
                    ));
                }
                if let Some(problem) = recovery_problem {
                    // What: the recovery's own words, followed by what this run then did,
                    //  and, when that failure named a finished copy, by what a later install does with it.
                    // Why: the recovery's own sentences name the copy it kept and say where it is,
                    //  and they promise nothing about a later run, because this run cannot know what that one reads.
                    //  This one does: it put the version at its name, so a later run finds the copy a second one.
                    //  Which copy the failure named is the failure's own answer: a failed listing names none,
                    //  and a failed put-back names the copy that was there, not a finished one.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // report.warnings.push(`${problem}; the install this run went on to make put ${id} ${version} at its name, ${problem.whatALaterInstallDoes()}`);
                    // ```
                    report.warnings.push(format!(
                        "{problem}; the install this run went on to make put {} {} at its name, {}",
                        tool.declaration.id,
                        tool.version,
                        problem.what_a_later_install_does()
                    ));
                }
            }
            Err(error) => {
                // The tool failed, so both causes are one failure a person reads: the recovery's own message says what
                // disk holds, and the install's says why the version did not come back.
                let message: String = match recovery_problem {
                    Some(problem) => {
                        format!(
                            "{problem}; the install that followed it also failed: {}",
                            error.text()
                        )
                    }
                    None => error.text(),
                };
                // What: the tool whose own install this failure is, named apart from the other failures.
                // Why: the sentence about a declared bin says the install did not finish,
                //  and only this failure makes that true; a postinstall step that failed afterwards did not.
                report.install_failed.push(tool.declaration.id.clone());
                report.failed.push((tool.declaration.id.clone(), message));
            }
        }
    }
    // What: the manager installs the lock no longer asks for,
    //  which retire before the farm is rebuilt because the rebuild removes the links they are read from.
    // Why: a full sync only: `update`'s partial sync installs a few prerequisites and decides nothing about the rest.
    //  It stands before the locked phase rather than inside it,
    //  because removing a manager install runs that manager and can take minutes,
    //  and the lock on the launchers and links is held over file operations only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (only === undefined) retireTheManagerInstalls(ctx, report);
    // ```
    if only.is_none() {
        super::the_manager_installs_it_retires::retire_the_manager_installs(ctx, &mut report);
    }
    // What: the postinstall links, the exposure farm's rebuild and the retirement of a launcher, its record and
    //  its links, all under the one lock on the launchers and links.
    // Why: the three write the same names, so one lock covers them, and a run that cannot take it writes nothing
    //  and retires nothing (the owner's answer of 2026-11-15).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const phase = acrossTheLinksAndTheLaunchers(ctx, entries);
    // report.retiredLinks.push(...phase.retiredLinks);
    // report.retiredLaunchers = phase.retiredLaunchers;
    // ```
    let phase = across_the_links_and_the_launchers(ctx, &entries);
    report.retired_links.extend(phase.retired_links);
    report
        .removed_exposure_links
        .extend(phase.removed_exposure_links);
    report.exposure_links_left = phase.exposure_links_left;
    report.retired_launchers = phase.retired_launchers;
    report.warnings.extend(phase.warnings);
    report.failed.extend(phase.failed);
    // Compare the PATH the installer leaves behind, including newly created links.
    if !ctx.scope.system_tools.is_empty() {
        for tool in &entries {
            if let Some(warning) = super::super::system_packages::manager_precedence(ctx, tool) {
                report.warnings.push(warning);
            }
        }
    }
    // Only a full sync writes the tool environment: it is built from the whole lock, and `update`'s partial sync
    // (which installs just the tools its lookups need) must not rewrite it from a subset.
    if only.is_none() {
        match write_tool_env(ctx) {
            Ok(outcome) => report.exported_env = outcome.names,
            Err(error) => report
                .failed
                .push(("tool environment".to_string(), error.text())),
        }
    }
    let commands = run_postinstall_commands(ctx, &entries);
    report.failed.extend(commands.failed);
    // What: what the run says about a declared bin the exposure folder holds no link for,
    //  which moves a bin whose tool's install did not finish into that tool's own sentence and keeps every other
    //  bin in the line it always had.
    // Why: the counts and the status are what a daily run is read by,
    //  and a tool whose install did not happen must show up there;
    //  the counts were already the install's own, and this step adds a sentence and moves a name between two lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theBinsThatDidNotResolve(ctx, entries, report);
    // ```
    the_bins_that_did_not_resolve(ctx, &entries, &mut report);
    report
        .warnings
        .extend(older_lock_warnings(ctx.scope, ctx.tools, ctx.host.family));
    return report;
}

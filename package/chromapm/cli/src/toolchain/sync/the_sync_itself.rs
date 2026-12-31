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
use super::super::across_roots::winning_root;
/// Imports what a recovery that failed answers.
use super::super::archive_staging::{
    ARecoveryThatFailed,
    Recovered,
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
/// Imports the kind of failure that marks an install that would compile.
use super::super::error::ErrorKind;
/// Imports the postinstall commands that follow the locked phase.
use super::super::exposure::run_postinstall_commands;
/// Imports `install_tool` from `super::super::install`.
use super::super::install::install_tool;
/// Imports `applies_to_family` from `super::super::layout`.
use super::super::layout::applies_to_family;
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
/// Imports the settlement of the link beside the versions of a tool whose variable names its folder.
use super::super::the_current_link_beside_versions::{
    CurrentLinkOutcome,
    foreign_entry_warning,
    settle_after_install,
};
/// Imports the reuse decision for the account and the source folder.
use super::super::the_source_folders_reused_tools::reuse_before_install;
/// Imports `write_tool_env` from `super::super::tool_env`.
use super::super::tool_env::write_tool_env;
/// Imports the recovery of a killed install and the newest-only rule applied to an older repository tool.
use super::recovering_a_killed_install::{
    older_version_rule,
    recover_a_killed_install,
    settle_the_newest_only_rule,
};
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
/// Imports what stays and what is said for a tool whose install would compile.
use super::what_stays_when_a_tool_is_not_built::{
    report_a_tool_that_was_not_built,
    the_version_that_stays,
};
/// Imports the report a run answers with,
/// the warning for a replaced version,
/// and the sentence for a version a killed install left unfinished.
use super::what_the_sync_did::{
    SyncReport,
    recovery_sentence,
    replacement_warning,
};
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
    let mut selected_scope = if only.is_none() {
        super::super::system_packages::for_install_or_list(supplied)
    } else {
        std::borrow::Cow::Borrowed(supplied.scope)
    };
    let reused = reuse_before_install(supplied, &mut selected_scope, only.is_none());
    let ctx = &Context {
        scope: &selected_scope,
        ..*supplied
    };
    let mut selected_rows: Vec<&LockedTool> = Vec::new();
    for tool in sync_order(ctx.tools) {
        if !applies_to_family(&tool.declaration.os, ctx.host.family) {
            continue;
        }
        if reused
            .as_ref()
            .is_some_and(|account| return account.ids.contains(&tool.declaration.id))
        {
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
            selected_rows.push(tool);
        }
    }
    // What: copies of locked rows with the version set to the installed one, for tools this run did not build.
    //  `Vec<LockedTool>` owns its rows, where `selected_rows` only borrows them.
    // Why: the link folder is filled from a row's version, so a tool that stays behind is linked at the version it has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stayingRows: LockedTool[] = [];
    // ```
    let mut staying_rows: Vec<LockedTool> = Vec::new();
    for tool in &selected_rows {
        if ctx.scope.reused_programs.contains_key(&tool.declaration.id) {
            report.unchanged.push(tool.declaration.id.clone());
            report.reused_source.push(tool.declaration.id.clone());
            continue;
        }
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
        if tool.declaration.route == Route::Uv
            && let Err(error) =
                super::super::install_managers::recover_leftover_uv_backups(ctx, tool)
        {
            report
                .failed
                .push((tool.declaration.id.clone(), error.text()));
            continue;
        }
        let observed: Option<String> = match observe_tool(ctx, tool) {
            Ok(observed) => observed,
            Err(error) => {
                report
                    .failed
                    .push((tool.declaration.id.clone(), error.text()));
                continue;
            }
        };
        // What: how many warnings there are before this tool may add one; `usize` is the type of a list's length.
        // Why: the warning that follows says the install will replace a version, which is untrue for an install
        //  that turns out to need a compiler, so that arm cuts the list back to this length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const warningsBefore = report.warnings.length;
        // ```
        let warnings_before_this_tool: usize = report.warnings.len();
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
            // What: a tool already at its locked version still gets its `current` link settled.
            // Why: an earlier run may have installed the version before the link existed,
            //  and this run leaves the link leading to the locked version without downloading anything.
            match settle_after_install(&ctx.scope.toolchain_root, tool) {
                Ok(CurrentLinkOutcome::ForeignEntry {
                    path,
                    description,
                }) => report
                    .warnings
                    .push(foreign_entry_warning(&path, &description)),
                Ok(_) => {}
                Err(error) => report
                    .failed
                    .push((tool.declaration.id.clone(), error.text())),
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
            // What: a `match` arm with a condition, TS's `if (error.kind === 'would-compile')`.
            // Why: an install that was not tried for want of a compile is no failure while a version stays.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.kind === 'would-compile') { keepTheInstalledVersion(); continue; }
            // ```
            Err(error) if error.kind == ErrorKind::WouldCompile => {
                // `truncate` drops every item past that length, like `array.length = n`.
                report.warnings.truncate(warnings_before_this_tool);
                let stays: Option<String> = the_version_that_stays(ctx, tool, &observed);
                report_a_tool_that_was_not_built(ctx, tool, stays.as_deref(), &error, &mut report);
                // `if let Some` runs only when there is a version.
                if let Some(version) = stays {
                    // `(*tool).clone()` copies the borrowed row so its version can change.
                    let mut row: LockedTool = (*tool).clone();
                    row.version = version;
                    staying_rows.push(row);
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
    // What: the same list of rows, with each staying row in place of its locked one.
    //  `iter().find` answers "maybe the row with this id", and `unwrap_or` keeps the locked row otherwise.
    // Why: every step from here on works on what is installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = selectedRows.map((tool) => stayingRows.find((row) => row.id === tool.id) ?? tool);
    // ```
    let entries: Vec<&LockedTool> = selected_rows
        .into_iter()
        .map(|tool| {
            return staying_rows
                .iter()
                .find(|row| return row.declaration.id == tool.declaration.id)
                .unwrap_or(tool);
        })
        .collect();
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
    if let Some(account) = &reused {
        super::super::making_the_reused_links::make_the_reused_links(ctx, account, &mut report);
    }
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

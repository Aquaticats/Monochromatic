//! What:
//! Recovers the hidden sibling a killed archive install left,
//! and applies the newest-only rule to an older repository-published tool.
//! Why:
//! The recovery and its newest-only removal run before the sync's own install,
//! so the steps that decide them sit apart from the sync loop.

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
/// Imports the root that holds the winning copy of a repository-published tool,
/// and the check that a tool's link is settled by a repository release.
use super::super::across_roots::winning_version;
/// Imports the checks a repository-published tool's link is settled with.
use super::super::cargo_installs::{
    is_repository_published,
    point_current_at_newest_of,
};
/// Imports the bundle of seams the installers receive.
use super::super::context::Context;
/// Imports the artifact row of this host,
/// whose SHA-256 is what the repair compares a hidden copy with.
use super::super::install_support::artifact_for_host;
/// Imports the install directory of one tool version.
use super::super::layout::tool_install_dir;
/// Imports the locked tool the sync installs.
use super::super::model::LockedTool;
/// Imports the program that shows an install of a tool finished,
/// the removal of the older versions of a tool this repository publishes,
/// and the question that says whether this run is the one that publishes it.
use super::super::published_archive::{
    first_bin_of_tool,
    is_published_archive,
    program_that_finishes_the_install,
    remove_older_archives_with_kept,
};
/// Imports the text of the hidden sibling's own name.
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
/// Imports the report a run answers with,
/// and the sentence for an older version the newest-only rule removed.
use super::what_the_sync_did::{
    SyncReport,
    older_version_removed_sentence,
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
pub(super) fn older_version_rule(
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
pub(super) fn recover_a_killed_install(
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
pub(super) fn settle_the_newest_only_rule(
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

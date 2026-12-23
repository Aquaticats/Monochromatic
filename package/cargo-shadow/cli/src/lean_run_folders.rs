//! What:
//! What the first step of `cargo-shadow lean run` reports:
//! the fast set-aside phase,
//! the background removal job,
//! and the final collection lines.
//! Why:
//! The step sets folders aside quickly and returns so Podman and the other steps run while deletion goes on;
//! its final counts are printed when the run joins the job.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function folderReport(base: string, options: RunOptions, deadline: Deadline, env: GuardEnvironment, background: BackgroundRemovals): MechanismReport
//! export function collectionLines(collection: FolderCollection, dryRun: boolean): string[]
//! ```

/// The listing of the base and its non-tree directories.
use crate::lean_build_trees::{
    NotABuildTree,
    NotRead,
    list_trees_with_the_folders_not_listed,
};
/// The whole-folder step.
use crate::lean_build_folders::{
    BackgroundRemovals,
    FolderClaimDeleter,
    FolderCollection,
    FolderCollectionRequest,
    FolderKeepCause,
    FolderOutcome,
    FolderVerdict,
    counted_by_cause,
    start_build_folders,
};
/// The guard environment.
use crate::lean_guard::GuardEnvironment;
/// The deadline and the corrected clock.
use crate::lean_identity::Deadline;
/// The policy constants.
use crate::lean_policy::{
    FOLDER_AGE_BAR_SECONDS,
    FREE_SPACE_BOUND_BYTES,
    GIB,
    SMALL_DRIVE_BOUND_MULTIPLE,
};
/// The run's report type and options.
/// The workspaces written down before their folders go.
use crate::lean_remembered_workspaces::{
    HeldBack,
    remember_before_removal,
};
use crate::lean_run::{
    MechanismReport,
    RunOptions,
};
/// The free-space reader and figure formatting.
use crate::lean_run_report::{
    FOLDER_EXAMPLES,
    free_bytes,
    gib,
    total_bytes,
};
/// The base path type.
use std::{
    collections::HashSet,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// `fn free_text(bytes: Option<u64>) -> String` writes a free-room reading or says it was not readable.
/// Why:
/// One place names the three states a summary line can show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const freeText = (bytes: number | undefined): string => bytes === undefined ? 'not readable' : gib(bytes)
/// ```
fn free_text(bytes: Option<u64>) -> String {
    return match bytes {
        Some(value) => gib(value),
        None => String::from("not readable"),
    };
}

/// What:
/// `fn folder_note(outcome: &FolderOutcome) -> Option<String>` is one line for a skipped,
/// partly removed or left folder worth naming,
/// and for one kept because it could not be judged.
/// Why:
/// The summary counts folders,
/// and a skip,
/// partial removal or left claim names its reason in the notes below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderNote = (outcome: FolderOutcome): string | undefined => ...
/// ```
fn folder_note(outcome: &FolderOutcome) -> Option<String> {
    return match &outcome.verdict {
        FolderVerdict::Skip(why) => Some(format!(
            "  skipped {}: {why}",
            outcome.folder.display()
        )),
        FolderVerdict::PartlyRemoved {
            remaining,
            ..
        } => Some(format!(
            "  partly removed {}: {remaining}",
            outcome.folder.display()
        )),
        FolderVerdict::LeftInTrash {
            reason,
            why,
        } => Some(format!(
            "  set aside {} ({}) and left in the trash for the next run: {why}",
            outcome.folder.display(),
            reason.words()
        )),
        // What: a `Keep` whose cause is `Unreadable` or `Other` is named too.
        // Why: such a folder cannot be judged,
        // so it stays on every run,
        // and a count alone says nothing about which folder a person has to look at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kept.cause === 'unreadable' || kept.cause === 'other') return `  kept ${folder}: ${kept.why}`
        // ```
        FolderVerdict::Keep(kept)
            if kept.cause == FolderKeepCause::Unreadable || kept.cause == FolderKeepCause::Other =>
        {
            Some(format!("  kept {}: {}", outcome.folder.display(), kept.why))
        }
        FolderVerdict::Removed { .. } | FolderVerdict::Keep(_) => None,
    };
}

/// What:
/// `fn held_note(lines, held)` names the build folders that stay because their workspace was not written down.
/// Why:
/// A folder that stays for this would otherwise stay with no line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldNote(lines: string[], held: [string, string][]): void
/// ```
fn held_note(
    lines: &mut Vec<String>,
    held: &[(PathBuf, String)],
) {
    for (folder, why) in held.iter().take(FOLDER_EXAMPLES) {
        lines.push(format!("  kept {}: {why}", folder.display()));
    }
    // What: `held.len()` is the length, a `usize` as every length is.
    // Why: the folders past the examples are counted rather than named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (held.length > FOLDER_EXAMPLES) lines.push(`  and ${held.length - FOLDER_EXAMPLES} more`)
    // ```
    if held.len() > FOLDER_EXAMPLES {
        lines.push(format!(
            "  and {} more build folder(s) kept for the same kind of reason",
            held.len() - FOLDER_EXAMPLES
        ));
    }
}

/// What:
/// `fn listing_note(lines, folders_not_listed, directories_left_alone)` adds the lines for the base's unreadable and non-tree folders.
/// Why:
/// The trees behind an unlistable folder are not judged and a directory holding nothing of Cargo's is left alone and named,
/// so a reader of the count sees both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listingNote(lines: string[], foldersNotListed: NotRead[], directoriesLeftAlone: NotABuildTree[]): void { ... }
/// ```
fn listing_note(
    lines: &mut Vec<String>,
    folders_not_listed: &[NotRead],
    directories_left_alone: &[NotABuildTree],
) {
    for folder in folders_not_listed.iter().take(FOLDER_EXAMPLES) {
        lines.push(format!(
            "  a folder of the base could not be listed, so the build folders inside it were not judged: {}: {}",
            folder.folder.display(),
            folder.why
        ));
    }
    if folders_not_listed.len() > FOLDER_EXAMPLES {
        lines.push(format!(
            "  and {} more such folder(s)",
            folders_not_listed.len() - FOLDER_EXAMPLES
        ));
    }
    for left in directories_left_alone.iter().take(FOLDER_EXAMPLES) {
        lines.push(format!(
            "  a directory of the base that is not a build folder is left alone, not judged and not removed: {}: {}",
            left.folder.display(),
            left.why
        ));
    }
    if directories_left_alone.len() > FOLDER_EXAMPLES {
        lines.push(format!(
            "  and {} more such directory(ies)",
            directories_left_alone.len() - FOLDER_EXAMPLES
        ));
    }
}

/// What:
/// `pub(crate) fn collection_lines(collection: &FolderCollection, dry_run: bool) -> Vec<String>` builds the final report lines of one collection.
/// Why:
/// A dry run prints them at once,
/// and a real run prints them when it joins the background job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function collectionLines(collection: FolderCollection, dryRun: boolean): string[] { ... }
/// ```
pub(crate) fn collection_lines(
    collection: &FolderCollection,
    dry_run: bool,
) -> Vec<String> {
    let verb: &str = if dry_run {
        "would remove"
    } else {
        "removed"
    };
    let removed: usize = collection.removed_for_age + collection.removed_for_room;
    let bytes: u64 = collection.bytes_for_age + collection.bytes_for_room;
    let mut lines: Vec<String> = vec![format!(
        "build folders: {} of {} judged; {verb} {removed} ({} by disk blocks): {} older than a day and {} for room; partly removed {} ({}); kept {}; skipped {}; {} set aside left in the trash for the next run",
        collection.judged,
        collection.given,
        gib(bytes),
        collection.removed_for_age,
        collection.removed_for_room,
        collection.partly,
        gib(collection.partly_bytes),
        collection.kept,
        collection.skipped,
        collection.left_for_next_run
    )];
    let bound_gib: u64 = FREE_SPACE_BOUND_BYTES / GIB;
    let threshold_gib: u64 =
        FREE_SPACE_BOUND_BYTES.saturating_mul(SMALL_DRIVE_BOUND_MULTIPLE) / GIB;
    lines.push(format!(
        "  free room: bound {} ({} GiB, or a quarter of a drive under {} GiB; drive {}); {} before, {} after; counted {} this step deleted itself, so a file system that returns freed space late does not make the step keep removing",
        gib(collection.bound_bytes),
        bound_gib,
        threshold_gib,
        gib(collection.drive_total_bytes),
        free_text(collection.free_before),
        free_text(collection.free_after),
        gib(collection.counted_removed_bytes)
    ));
    if dry_run {
        lines.push(String::from(
            "  a dry run walks no folder's contents, so it counts no disk bytes and lists every folder it would remove while free room stays below the bound",
        ));
    }
    if collection.removed_for_age > 0 || collection.removed_for_room > 0 {
        lines.push(format!(
            "  removed for reasons: {} older than a day; {} for free room below the bound",
            collection.removed_for_age, collection.removed_for_room
        ));
    }
    let counted = counted_by_cause(&collection.outcomes);
    let mut kept_parts: Vec<String> = Vec::new();
    for (cause, count) in &counted {
        if *count > 0 {
            kept_parts.push(format!("{count} {}", cause.words()));
        }
    }
    if !kept_parts.is_empty() {
        lines.push(format!("  kept by reason: {}", kept_parts.join("; ")));
    }
    let notes: Vec<String> = collection
        .outcomes
        .iter()
        .filter_map(folder_note)
        .collect();
    lines.extend(notes.into_iter().take(FOLDER_EXAMPLES));
    if collection.cut {
        lines.push(format!(
            "  the deadline passed; {} set-aside folder(s) stay in the trash for the next run and folders not reached wait for it",
            collection.left_for_next_run
        ));
    }
    return lines;
}

/// What:
/// `pub(crate) fn folder_report(base, options, deadline, environment, background) -> MechanismReport`
/// lists the host build base,
/// runs the fast phase,
/// registers its background job,
/// and builds the early summary lines.
/// Why:
/// It is the mechanism's production entry and the one place the real free-space reader and clock meet the step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function folderReport(base, options, deadline, env, background): MechanismReport { ... }
/// ```
pub(crate) fn folder_report(
    base: &Path,
    options: &RunOptions,
    deadline: &Deadline,
    environment: &GuardEnvironment,
    background: &BackgroundRemovals,
    now: i64,
    deleter: Option<FolderClaimDeleter>,
) -> MechanismReport {
    let mut listing = match list_trees_with_the_folders_not_listed(base, deadline) {
        Some(found) => found,
        None => {
            return MechanismReport {
                lines: vec![String::from(
                    "build folders: the deadline passed while listing the host build base, so no folder was judged",
                )],
                resume_after: None,
            };
        }
    };
    // What: `held` is each listed folder the step may not take, with why, after every other folder's workspace was written
    // down; `retain` keeps the trees the closure answers true for. A dry run takes nothing, so it writes nothing.
    // Why: the ledger in a folder is the only record of a workspace that is no checkout, and its pin must outlive the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = options.dryRun ? [] : rememberBeforeRemoval(stateDirectory(), listing.trees, deadline)
    // listing.trees = listing.trees.filter((tree) => !held.some(([folder]) => folder === tree.path))
    // ```
    let held: HeldBack = if options.dry_run {
        Vec::new()
    } else {
        remember_before_removal(
            crate::lean_progress::state_directory().as_deref(),
            &listing.trees,
            deadline,
        )
    };
    let held_folders: HashSet<&Path> = held.iter().map(|(folder, _)| return folder.as_path()).collect();
    listing
        .trees
        .retain(|tree| return !held_folders.contains(tree.path.as_path()));
    let drive_total: u64 = total_bytes(base).unwrap_or(0);
    let base_for_room: std::path::PathBuf = base.to_path_buf();
    let free_reader: Box<dyn FnMut() -> Option<u64> + Send> = Box::new(move || {
        return free_bytes(&base_for_room);
    });
    let started = start_build_folders(FolderCollectionRequest {
        base,
        trees: &listing.trees,
        age_bar_seconds: FOLDER_AGE_BAR_SECONDS,
        environment,
        now,
        drive_total_bytes: drive_total,
        free_room: free_reader,
        dry_run: options.dry_run,
        deadline,
        deleter,
    });
    let mut lines: Vec<String> = if options.dry_run {
        collection_lines(&started.early, true)
    } else if started.early.cut && started.job.is_none() {
        vec![format!(
            "build folders: the deadline passed after {} of {} surveyed; {} set-aside folder(s) stay in the trash for the next run",
            started.early.judged,
            started.early.given,
            started.early.left_for_next_run
        )]
    } else {
        if let Some(job) = started.job {
            background.add(job);
        }
        vec![format!(
            "build folders set aside: {} of {} surveyed; {} folder(s) older than a day set aside in the trash; their removal runs in the background so the other steps go on",
            started.early.judged,
            started.early.given,
            started.early.set_aside
        )]
    };
    held_note(&mut lines, &held);
    listing_note(
        &mut lines,
        &listing.folders_not_listed,
        &listing.directories_left_alone,
    );
    return MechanismReport {
        lines,
        resume_after: None,
    };
}

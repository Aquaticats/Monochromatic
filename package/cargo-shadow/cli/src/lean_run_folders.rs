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
/// The listing of the base and its non-tree directories.
use crate::lean_build_trees::{
    NotABuildTree,
    NotRead,
    list_trees_with_memory,
};
/// The learning of which workspace each folder belongs to.
use crate::lean_folder_owners::{
    FolderOwners,
    LearnRequest,
    learn_folder_owners,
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
/// The workspaces written down before their folders go.
use crate::lean_remembered_workspaces::{
    NotRemembered,
    remember_before_removal,
};
/// The run's report type and options.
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
/// The listings memory read once and written only when a walk changed it.
use crate::lean_units_listings::{
    ListingsMemory,
    read_listings,
    save_listings,
};
/// The base path type.
/// The base path type.
use std::path::Path;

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
        FolderVerdict::Skip(why) => Some(format!("  skipped {}: {why}", outcome.folder.display())),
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
            if kept.cause == FolderKeepCause::Unreadable
                || kept.cause == FolderKeepCause::Other =>
        {
            Some(format!("  kept {}: {}", outcome.folder.display(), kept.why))
        }
        FolderVerdict::Removed {
            ..
        }
        | FolderVerdict::Keep(_) => None,
    };
}

/// What:
///     `unread_table_reason` is the reason a folder was kept because the process table was not read,
///     and nothing for every other verdict.
///     `Option<&str>` borrows that text from the outcome (its sibling `String` would copy it).
/// Why:
///     The report counts those folders and says their reason once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unreadTableReason = (o: FolderOutcome): string | undefined =>
///     o.verdict.keep?.cause === 'process-table-unread' ? o.verdict.keep.why : undefined
/// ```
fn unread_table_reason(outcome: &FolderOutcome) -> Option<&str> {
    // What: `let ... else` takes the reason out of a `Keep` verdict, and returns at once for any other.
    // Why: only a kept folder has a reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!('keep' in outcome.verdict)) return undefined
    // ```
    let FolderVerdict::Keep(kept) = &outcome.verdict else {
        return None;
    };
    // `then_some` answers the text when the test holds and nothing otherwise.
    return (kept.cause == FolderKeepCause::ProcessTableUnread).then_some(kept.why.as_str());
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
    let verb: &str = if dry_run { "would remove" } else { "removed" };
    let removed: usize =
        collection.removed_for_age + collection.removed_for_room + collection.removed_for_gone;
    let bytes: u64 =
        collection.bytes_for_age + collection.bytes_for_room + collection.bytes_for_gone;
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
    if removed > 0 {
        lines.push(format!(
            "  removed for reasons: {} older than a day; {} for free room below the bound; {} whose workspace no longer exists",
            collection.removed_for_age, collection.removed_for_room, collection.removed_for_gone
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
    // What: `filter_map` keeps what the function answers with `Some`.
    // Why: the folders kept because the process table was not read share one reason, which is said once with their count and
    // not once for each folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unread = outcomes.flatMap((o) => unreadTableReason(o) ?? []); if (unread.length > 0) lines.push(`  ${unread.length} build folder(s) stay: ${unread[0]}`)
    // ```
    let unread: Vec<&str> = collection
        .outcomes
        .iter()
        .filter_map(unread_table_reason)
        .collect();
    if let Some(why) = unread.first() {
        lines.push(format!("  {} build folder(s) stay: {why}", unread.len()));
    }
    let notes: Vec<String> = collection.outcomes.iter().filter_map(folder_note).collect();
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
    let state_for_listing: Option<std::path::PathBuf> = crate::lean_progress::state_directory();
    let mut listing_memory: ListingsMemory = match state_for_listing.as_deref() {
        Some(directory) => read_listings(directory).0,
        None => ListingsMemory::default(),
    };
    let listings_before = listing_memory.clone();
    let listing = match list_trees_with_memory(base, deadline, &mut listing_memory) {
        Some(found) => {
            if !options.dry_run
                && listing_memory != listings_before
                && let Some(directory) = state_for_listing.as_deref()
            {
                let _ = save_listings(directory, &listing_memory);
            }
            found
        }
        None => {
            return MechanismReport {
                lines: vec![String::from(
                    "build folders: the deadline passed while listing the host build base, so no folder was judged",
                )],
                resume_after: None,
            };
        }
    };
    // What: `(owners, owner_notes)` takes apart the pair the learning answers: which workspace each folder belongs
    // to, and lines for the report. It runs before the remembered list forgets gone workspaces, whose names it reads.
    // Why: the folder of a workspace that is gone goes first, whatever its age.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [owners, ownerNotes] = learnFolderOwners({ base, trees: listing.trees, ... })
    // ```
    let state: Option<std::path::PathBuf> = crate::lean_progress::state_directory();
    let (owners, owner_notes): (FolderOwners, Vec<String>) = learn_folder_owners(LearnRequest {
        base,
        trees: &listing.trees,
        state: state.as_deref(),
        start: &options.start,
        dry_run: options.dry_run,
        deadline,
        now,
    });
    // What: `missed` is what could not be written down of the workspaces the listed folders' ledgers name. The list is
    // lent with `&`, so it stays whole. A dry run takes nothing, so it writes nothing: `default()` is the empty answer.
    // Why: the ledger in a folder is the only record of a workspace that is no checkout, and its pin should outlive the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missed = options.dryRun ? nothing : rememberBeforeRemoval(stateDirectory(), listing.trees, deadline)
    // ```
    let missed: NotRemembered = if options.dry_run {
        NotRemembered::default()
    } else {
        remember_before_removal(state.as_deref(), &listing.trees, deadline)
    };
    let drive_total: u64 = total_bytes(base).unwrap_or(0);
    let base_for_room: std::path::PathBuf = base.to_path_buf();
    let free_reader: Box<dyn FnMut() -> Option<u64> + Send> = Box::new(move || {
        return free_bytes(&base_for_room);
    });
    let started = start_build_folders(FolderCollectionRequest {
        owners: &owners,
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
            started.early.judged, started.early.given, started.early.left_for_next_run
        )]
    } else {
        if let Some(job) = started.job {
            background.add(job);
        }
        vec![format!(
            "build folders set aside: {} of {} surveyed; {} folder(s) of a gone workspace or older than a day set aside in the trash; their removal runs in the background so the other steps go on",
            started.early.judged, started.early.given, started.early.set_aside
        )]
    };
    // What: `extend` appends every item of `missed.note()`, an `Option` holding one line or none.
    // Why: the one line, when there is one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (note !== undefined) lines.push(note)
    // ```
    lines.extend(missed.note());
    lines.extend(owner_notes);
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

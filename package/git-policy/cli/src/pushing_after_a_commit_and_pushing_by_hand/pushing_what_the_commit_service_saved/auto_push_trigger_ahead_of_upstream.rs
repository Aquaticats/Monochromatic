//! What:
//!  The checks that say whether the branch a command moved is a case the owner chose to hand over:
//!  the tip of the remote-tracking reference of the branch's push destination,
//!  the walk over the commit parents that says one tip is an ancestor of another,
//!  and the decision itself,
//!  with the step that declined when it is not that case.
//! Why:
//!  Ahead and not diverged is "the destination's tip is an ancestor of the branch tip",
//!  and a branch the command rewrote is a rebase,
//!  which the owner chose not to push.
//!  None of it reads a Git process:
//!  the refs and the objects are read from the files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function tipToPushOrWhy(watch: TipWatch): string | Declined;
//! function reaches(database, layout, from: string, target: string, budget: number): boolean | undefined;
//! ```

/// Import the rule that names the remote a push of a branch goes to,
/// the settings read from the listing,
/// and the destination those settings name.
use super::auto_push_destination_by_push_default::{
    destination_of,
    left_out_for_a_simple_push,
};
use super::auto_push_destination_settings::{
    PushSettings,
    is_the_address_of_origin,
    push_remote_of,
    push_settings_from_listed,
};
/// Import the watched branch and the decline the checks answer with.
use super::auto_push_trigger_watched_branch::{
    Declined,
    TipWatch,
    current_branch,
    declined,
};
/// Import the configuration listing the branch's upstream is read from,
/// with the scope a value is resolved in.
use crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::merged_configuration_listing::{
    ListedEntry,
    list_config,
};
use crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::configuration_scopes_scan::ScopeEnvironment;
/// Import the layout the objects and refs are found through,
/// the object kinds and object names the walk reads,
/// and the store it reads them from.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::{
    ObjectKind,
    from_hex,
};
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
/// Import the rule that turns a configured remote and merge into a tracking ref,
/// and the refs themselves.
use crate::running_the_real_git_program::answering_questions_without_starting_git::reference_and_configuration_answers::tracking_ref;
use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::refs_in_files::{
    Lookup,
    RefValue,
    Refs,
};
/// Import the reader of a commit object's parents,
/// which is what the walk follows.
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_fields_and_subject_of_a_commit::parse_commit;
/// Import the queue of object names still to walk and the set of those already walked.
use std::collections::{
    HashSet,
    VecDeque,
};

/// The most commits the walk from a tip reads before it gives up and hands nothing over:
/// a branch far ahead,
/// or a history
/// that never reaches the upstream,
/// is not worth a long walk after every merge.
/// Measured:
/// the 439 most recent merges on `main` of this repository brought in a median of 8 commits (90th percentile 50,
/// 99th percentile 317,
/// largest 6,542),
/// and only 1 exceeded this budget,
/// so 438 of 439 are walked in full.
/// Kept as the coordinator's pick under the owner's delegation,
/// open to the owner's veto (`doc/planning/cli-git-shipped-limits-audit.md`,
/// "Sizes and ages of the service's own housekeeping").
pub const WALK_BUDGET: usize = 4096;

/// Every readable value of `branch.<name>.<suffix>` in the configuration listing,
/// in order.
fn branch_values(
    listed: &[ListedEntry],
    name: &str,
    suffix: &str,
) -> Vec<String> {
    let key: String = format!("branch.{name}.{suffix}");
    let mut found: Vec<String> = Vec::new();
    for item in listed {
        if item.entry.key != key {
            continue;
        }
        if let Some(bytes) = item.entry.value.as_deref()
            && let Ok(text) = std::str::from_utf8(bytes)
        {
            found.push(text.to_owned());
        }
    }
    return found;
}

/// The last value of `key` in the configuration listing,
/// empty when it is not set.
fn last_listed(
    listed: &[ListedEntry],
    key: &str,
) -> String {
    let mut found: String = String::new();
    for item in listed {
        if item.entry.key == key {
            found = String::from_utf8_lossy(item.entry.value.as_deref().unwrap_or_default())
                .into_owned();
        }
    }
    return found;
}

/// The tip the remote-tracking reference of the branch's push destination holds,
/// nothing when that reference does not exist yet or the settings name no upstream at all,
/// or the step that found an upstream that is not a single plain one on a remote,
/// or a new branch whose tip `after` is the tip of the branch it follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function destinationTip(watch: TipWatch, refs: Refs, after: string): string | undefined | Declined;
/// ```
fn destination_tip(
    watch: &TipWatch,
    refs: &Refs,
    after: &str,
) -> Result<Option<String>, Declined> {
    let Some(name) = watch.branch_ref().strip_prefix("refs/heads/") else {
        return Err(declined(
            "upstream-no-branch-name",
            watch.branch_ref().to_owned(),
        ));
    };
    let scope: ScopeEnvironment = ScopeEnvironment::from_variables(
        watch.variables(),
        crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::system_default_for(watch.variables()),
    );
    let Some(listed) = list_config(
        watch.layout().common_dir.as_path(),
        watch.layout().git_dir.as_path(),
        &scope,
        watch.variables(),
    ) else {
        return Err(declined(
            "upstream-config-unreadable",
            "the configuration listing was declined by the reader",
        ));
    };
    let remotes: Vec<String> = branch_values(listed.as_slice(), name, "remote");
    let merges: Vec<String> = branch_values(listed.as_slice(), name, "merge");
    let mut settings: PushSettings = push_settings_from_listed(listed.as_slice(), name);
    settings.remote_default_branch = remote_default_branch_of(refs, settings.push_remote.as_str());
    // What:     No `merge` value, or no `remote` value, is a branch whose settings name no upstream.
    // Why:      The same reading the service's push plan makes (`names_an_upstream`): Git needs both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((remotes.length === 0 || merges.length === 0) && !remotes.includes('.')) return undefined;
    // ```
    if (remotes.is_empty() || merges.is_empty()) && !remotes.contains(&String::from(".")) {
        // What:     A branch with no upstream in a repository that gives it no remote is not handed over.
        // Why:      The settings answer this without Git, and the service would only skip it: the same rule the push plan
        //           reads (`push_remote_of`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pushRemoteOf(named, holdsOrigin) === '') throw declined('no-push-remote');
        // ```
        let push_remote: String = push_remote_of(
            [
                last_listed(
                    listed.as_slice(),
                    format!("branch.{name}.pushremote").as_str(),
                ),
                last_listed(listed.as_slice(), "remote.pushdefault"),
                last_listed(listed.as_slice(), format!("branch.{name}.remote").as_str()),
            ],
            listed.iter().any(is_the_address_of_origin),
        );
        if push_remote.is_empty() {
            return Err(declined(
                "no-push-remote",
                format!("{name} has no upstream and the settings name no remote to push to"),
            ));
        }
        return Ok(None);
    }
    let ([remote], [merge]) = (remotes.as_slice(), merges.as_slice()) else {
        return Err(declined(
            "upstream-not-single",
            format!(
                "branch.{name}.remote has {} values and branch.{name}.merge has {}",
                remotes.len(),
                merges.len()
            ),
        ));
    };
    if remote == "." {
        return Err(declined(
            "upstream-is-local",
            format!("branch.{name}.remote is the repository itself"),
        ));
    }
    // What:     The destination's own tracking reference, when its settings name a single destination.
    // Why:      A branch following another name is pushed under its own name, and that reference is what says whether a
    //           commit is already on the destination; a reference not created yet holds nothing of this branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const destination = destinationOf(branchRef, settings);
    // if (destination) { const of = trackingRef(listed, destination.remote, destination.mergeRef); return of ? refs.resolve(of) : undefined; }
    // ```
    if left_out_for_a_simple_push(watch.branch_ref(), &settings) {
        return Ok(None);
    }
    if let Some(destination) = destination_of(watch.branch_ref(), &settings) {
        if let Some(of) = tracking_ref(
            listed.as_slice(),
            destination.remote.as_str(),
            destination.merge_ref.as_str(),
        ) && let Some(tip) = refs.resolve(of.as_str())
        {
            return Ok(Some(tip));
        }
        // What:     A branch that stands at the tip of the branch it follows is not handed over.
        // Why:      Bringing a new branch up to date adds nothing of its own,
        //           and a push would only make an empty branch of its name at the remote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (refs.resolve(trackingRef(listed, remote, merge)) === after) throw declined('followed-branch-equals-tip');
        // ```
        if let Some(followed) = tracking_ref(listed.as_slice(), remote, merge)
            && refs.resolve(followed.as_str()).as_deref() == Some(after)
        {
            return Err(declined(
                "followed-branch-equals-tip",
                format!("{after} is the tip of {followed}, so the branch holds nothing of its own"),
            ));
        }
        return Ok(None);
    }
    let Some(tracking) = tracking_ref(listed.as_slice(), remote, merge) else {
        return Err(declined(
            "upstream-no-tracking-ref",
            format!("no remote.{remote}.fetch maps {merge}"),
        ));
    };
    let Some(tip) = refs.resolve(tracking.as_str()) else {
        return Err(declined("upstream-tracking-ref-missing", tracking));
    };
    return Ok(Some(tip));
}

/// What:
///  The short name of the remote's default branch from the repository's own `refs/remotes/<remote>/HEAD`,
///  or nothing when that ref is missing or names none.
/// Why:
///   The push rules leave out a branch named the remote's default branch that follows another branch,
///  and the trigger reads the same answer from the files without starting Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remoteDefaultBranch = (refs, remote) => refs.lookup(`refs/remotes/${remote}/HEAD`)?.target?.match(new RegExp(`^refs/remotes/${remote}/(.+)$`))?.[1];
/// ```
fn remote_default_branch_of(
    refs: &Refs,
    remote: &str,
) -> Option<String> {
    let name: String = format!("refs/remotes/{remote}/HEAD");
    let Lookup::Found(RefValue::Symbolic(target)) = refs.lookup(name.as_str()) else {
        return None;
    };
    let prefix: String = format!("refs/remotes/{remote}/");
    let short: &str = target.strip_prefix(prefix.as_str())?;
    return (!short.is_empty()).then_some(short.to_owned());
}

/// What:
///  Whether `target` is `from` or one of its ancestors,
/// within the walk budget;
/// nothing when the walk could not tell.
/// Why:
///   Ahead and not diverged is "the upstream tip is an ancestor of the branch tip";
/// the walk goes from the branch tip,
/// which reaches the upstream within the commits the branch is ahead by,
/// and stops at the budget on a history that never does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reaches(database, from: string, target: string, budget: number): boolean | undefined;
/// ```
pub fn reaches(
    database: &ObjectDatabase,
    layout: &RepoLayout,
    from: &str,
    target: &str,
    budget: usize,
) -> Option<bool> {
    let start: Vec<u8> = from_hex(from.as_bytes(), layout.object_format)?;
    let wanted: Vec<u8> = from_hex(target.as_bytes(), layout.object_format)?;
    let mut seen: HashSet<Vec<u8>> = HashSet::new();
    let mut queue: VecDeque<Vec<u8>> = VecDeque::new();
    seen.insert(start.clone());
    queue.push_back(start);
    let mut read: usize = 0;
    while let Some(name) = queue.pop_front() {
        if name == wanted {
            return Some(true);
        }
        if read >= budget {
            return None;
        }
        read += 1;
        let object = database.read(name.as_slice())?;
        if object.kind != ObjectKind::Commit {
            return None;
        }
        for parent in parse_commit(object.bytes.as_slice(), layout.object_format)?.parents {
            if seen.insert(parent.clone()) {
                queue.push_back(parent);
            }
        }
    }
    return Some(false);
}

/// What:
///  The tip to hand over after the command,
/// or the step that found the branch not a case the owner chose.
/// Why:
///   The branch must be the same one,
/// its tip must have moved forward from the old tip (a rewritten branch is a rebase),
///  and the new tip must be ahead of its push destination and not diverged:
/// the destination's tracking tip is an ancestor of it and not it.
///   The answer is the tip and the word the trigger's record names for why,
/// `ahead-of-upstream` or `no-upstream`.
///   A branch whose settings name no upstream is handed over once the tip moved forward,
/// whichever command added the commits (the owner's answers of 2026-11-02 and 2026-11-16):
/// there is no upstream to be ahead of,
/// and whether the remote already holds the tip is the service's question,
/// asked of Git there and not in front of the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tipToPushOrWhy(watch: TipWatch): [string, string] | Declined;
/// ```
pub fn tip_to_push_or_why(watch: &TipWatch) -> Result<(String, &'static str), Declined> {
    let (branch_ref, after): (String, String) = current_branch(watch.layout())?;
    if branch_ref != watch.branch_ref() {
        return Err(declined(
            "branch-changed",
            format!(
                "the command started on {} and ended on {branch_ref}",
                watch.branch_ref()
            ),
        ));
    }
    return the_moved_tip_or_why(watch, after);
}

/// What:
///  `tip_to_push_or_why` for a branch whose tip is in hand,
///  whatever `HEAD` names.
/// Why:
///   A record that owes a settled merge's push is written for the merge's branch,
///  which this worktree may no longer have checked out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMovedTipOrWhy(watch: TipWatch, after: string): [string, string] | Declined;
/// ```
pub(crate) fn the_moved_tip_or_why(
    watch: &TipWatch,
    after: String,
) -> Result<(String, &'static str), Declined> {
    let branch_ref: &str = watch.branch_ref();
    if after == watch.tip_before() {
        return Err(declined(
            "tip-unchanged",
            format!("{branch_ref} stayed at {after}"),
        ));
    }
    let refs: Refs = Refs::new(
        watch.layout().common_dir.as_path(),
        watch.layout().object_format.hex_length(),
    );
    let destination: Option<String> = destination_tip(watch, &refs, after.as_str())?;
    if destination.as_deref() == Some(after.as_str()) {
        return Err(declined(
            "upstream-equals-tip",
            format!("{after} is already the push destination's tip"),
        ));
    }
    let Some(database) =
        ObjectDatabase::open_where_the_layout_proved_the_store(watch.layout(), None)
    else {
        return Err(declined(
            "object-database-unopened",
            watch.layout().common_dir.display().to_string(),
        ));
    };
    let Some(grew) = reaches(
        &database,
        watch.layout(),
        after.as_str(),
        watch.tip_before(),
        WALK_BUDGET,
    ) else {
        return Err(declined(
            "walk-undecided-growth",
            format!("from {after} to the old tip {}", watch.tip_before()),
        ));
    };
    if !grew {
        return Err(declined(
            "not-grown",
            format!(
                "the old tip {} is not an ancestor of {after}: a rewritten branch",
                watch.tip_before()
            ),
        ));
    }
    let Some(tracked) = destination else {
        return Ok((after, "no-upstream"));
    };
    let Some(ahead) = reaches(
        &database,
        watch.layout(),
        after.as_str(),
        tracked.as_str(),
        WALK_BUDGET,
    ) else {
        return Err(declined(
            "walk-undecided-ahead",
            format!("from {after} to the destination tip {tracked}"),
        ));
    };
    if !ahead {
        return Err(declined(
            "not-ahead",
            format!("the destination tip {tracked} is not an ancestor of {after}: diverged"),
        ));
    }
    return Ok((after, "ahead-of-upstream"));
}

/// `tip_to_push_or_why` without the reason.
pub fn tip_to_push(watch: &TipWatch) -> Option<String> {
    let Ok((tip, _why)) = tip_to_push_or_why(watch) else {
        return None;
    };
    return Some(tip);
}

//! What:
//!  Where the wrapper keeps short-lived private files:
//!  the per-user scratch directory (a folder under the state directory) for work that has no repository in hand,
//!  and the repository scratch directory (a folder inside the common Git directory) for work inside one;
//!  the folder an earlier release made under its own name is swept by the same rules.
//!  Every one of those names is the program's and arrives from it (`ScratchPlaceNames`),
//!  so this file spells none of them and can stand beside another program.
//!  Both are checked as private (a real directory of this user,
//! mode `0700`) and swept of entries older than a day each time they are prepared,
//!  except for a commit's own tree:
//! a commit makes its tree and collects nothing,
//! and the resident service collects beside its landing loop
//!  (`service_repository_scratch_sweep.rs`).
//! Why:
//!  The system temporary directory is never used (issue 1809,
//! repo rule ATH):
//!  which device backs it is unknowable (a small tmpfs,
//! a per-user quota,
//! a slow disk),
//!       and a full one broke every session.
//!  A file left by a killed process must not accumulate without bound,
//!       so every preparation of a directory also collects what is stale in it.
//!  `doc/planning/cli-git-scratch-locations.md` records the choice per site.
//!
//! What a folder must be before anything is written in it,
//! and the sweep that removes its stale entries,
//! are in `a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const scratch = join(env.XDG_STATE_HOME ?? join(env.HOME, '.local/state'), names.stateFolder, 'scratch');
//! await mkdir(scratch, { recursive: true, mode: 0o700 });
//! await sweepOlderThan(scratch, 24 * 60 * 60 * 1000);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::SCRATCH_STALE_AFTER;
/// The scratch names,
/// the repository scratch preparation,
/// its sweep and the paths a later attempt may use.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::{
    ScratchPlaceNames,
    THE_TREES_A_COMMAND_MAKES_AT_MOST,
    append_only,
    prepare_repository_scratch_for_a_commit,
};
/// The tag this module's diagnostic lines carry,
/// which the sweep's file defines.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::TAG;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::assert_private_directory;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::sweep_stale;
/// The private creation primitives shared by every durable record.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::{
    create_private_directory,
    create_private_directory_all,
};
/// Debug lines for problems that never fail a command.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Removing one scratch entry within its ceiling,
/// and which commit scratch trees a later command takes for abandoned.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::{
    Removal,
    SCRATCH_REMOVAL_CEILING,
    remove_within,
};
/// The environment lookup shared by the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_value;
/// OS strings,
/// paths and time.
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};
/// The folder inside the state directory that holds short-lived private files,
///  which is the same word for every program that keeps scratch there.
pub const SCRATCH_FOLDER: &str = "scratch";
/// What:
///  The per-user state directory of the caller's program:
///  its own folder name under an absolute `XDG_STATE_HOME`,
///  or under `.local/state` in the home directory.
/// Why:
///   The injected environment decides the location,
///  never a fixed path;
///  a relative `XDG_STATE_HOME` is ignored as the XDG rules say.
///  The folder's name is the program's and arrives in `names`:
///  a library that spelled it could not stand beside another program.
///  It mirrors the cache directory of the version cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const base = isAbsolute(env.XDG_STATE_HOME ?? '') ? env.XDG_STATE_HOME : env.HOME && join(env.HOME, '.local/state');
/// ```
pub fn state_directory(
    environment: &[(OsString, OsString)],
    names: ScratchPlaceNames<'_>,
) -> Option<PathBuf> {
    if let Some(state_home) = environment_value(environment, "XDG_STATE_HOME") {
        let state_path: PathBuf = PathBuf::from(state_home);
        if state_path.is_absolute() {
            return Some(state_path.join(names.state_folder));
        }
    }
    let home: OsString = environment_value(environment, "HOME")?;
    if home.is_empty() {
        return None;
    }
    return Some(
        PathBuf::from(home)
            .join(".local")
            .join("state")
            .join(names.state_folder),
    );
}

/// What:
///  The per-user scratch directory's path,
///  or the sentence that says what the environment lacks.
///  Nothing is created.
/// Why:
///   Callers that run without a repository learn the location first and create it only when they need it,
///  so a command with nothing to write never touches the disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function userScratchPath(env): string; // throws string
/// ```
pub fn user_scratch_path(
    environment: &[(OsString, OsString)],
    names: ScratchPlaceNames<'_>,
) -> Result<PathBuf, String> {
    let Some(state) = state_directory(environment, names) else {
        return Err(format!(
            "{} keeps its temporary files in a private directory under XDG_STATE_HOME (or HOME/.local/state) and \
             never in the system temporary directory, and this command's environment has neither an absolute \
             XDG_STATE_HOME nor a non-empty HOME; set one of them",
            names.message_prefix
        ));
    };
    return Ok(state.join(SCRATCH_FOLDER));
}

/// What:
///  Create the per-user scratch directory with its missing parents,
///  check that it is private,
///  sweep its stale entries,
///  and return it.
/// Why:
///   The linter and the push probe write there;
///  the check refuses a directory another account could write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function prepareUserScratch(env): Promise<string>; // throws string
/// ```
pub fn prepare_user_scratch(
    environment: &[(OsString, OsString)],
    names: ScratchPlaceNames<'_>,
) -> Result<PathBuf, String> {
    let given: PathBuf = user_scratch_path(environment, names)?;
    // A relative home would name another place once a child changes directory.
    // A path that cannot be made absolute stays as given.
    let directory: PathBuf = match std::path::absolute(&given) {
        Ok(absolute) => absolute,
        Err(_refused) => given.clone(),
    };
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!(
            "{} could not create its private scratch directory {}: {error}",
            names.message_prefix,
            directory.display()
        ));
    }
    if let Err(error) = assert_private_directory(directory.as_path()) {
        return Err(format!(
            "{} will not use {} for temporary files: {error}",
            names.message_prefix,
            directory.display()
        ));
    }
    sweep_stale(
        directory.as_path(),
        SystemTime::now(),
        SCRATCH_STALE_AFTER,
        SCRATCH_REMOVAL_CEILING,
        names.commit_tree_prefix,
    );
    return Ok(directory);
}

/// What:
///  An anonymous file (no name in the directory) in the per-user scratch directory of `environment`,
///  open for reading and writing.
/// Why:
///   Child output goes to a file so that no reader thread can outlive a stopped child;
///  the file has no name from the start (an unnamed temporary file where the system has them,
///  otherwise a name removed at once),
///  so a killed process leaves nothing to collect,
///  and the system temporary directory is never used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handle = await open(await prepareUserScratch(env), 'wx+'); // unlinked at once
/// ```
pub fn scratch_file(
    environment: &[(OsString, OsString)],
    names: ScratchPlaceNames<'_>,
) -> std::io::Result<std::fs::File> {
    let directory: PathBuf =
        prepare_user_scratch(environment, names).map_err(std::io::Error::other)?;
    let file: std::fs::File = tempfile::tempfile_in(directory)?;
    append_only(&file)?;
    return Ok(file);
}

/// What:
///  The commit's scratch tree,
///  made in the repository scratch directory the sweep covers,
///  or in the Git directory when that directory cannot be used,
///  and returns its path.
/// Why:
///   A tree in the repository scratch directory is collected after a day even when the command that made it is killed at
///  any instruction and no service ever holds it,
///  which a tree in the Git directory is not.
///  The collection is the resident service's,
///  run beside its landing loop,
///  and never this command's:
///  the listing and the question to the file system per entry cost a commit 13,482 ms of 48 on 2026-11-11
///  (`doc/planning/cli-git-commit-latency-under-many-agents.md`,
///  "The causes,
/// ranked by the time they cost").
///  A repository whose scratch directory cannot be made private still commits,
///  into the Git directory,
///  and says so in the debug log:
///  a commit must not fail over where its scratch files go.
///  A leftover of this command's own earlier attempt is moved aside before it is removed,
///  and the removal is given only the aside's name,
///  so a slow device cannot fail a retry and a removal that outlives its ceiling cannot take the tree the retry makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = prepareCommitScratch(commonDir, gitDir, name);
/// ```
pub fn prepare_commit_scratch(
    common_dir: &Path,
    git_dir: &Path,
    name: &str,
    ceiling: Duration,
    names: ScratchPlaceNames<'_>,
) -> std::io::Result<PathBuf> {
    let (tree, _claim) = prepare_commit_scratch_holding(common_dir, git_dir, name, ceiling, names)?;
    return Ok(tree);
}

/// What:
///  `prepare_commit_scratch`,
///  with the claim on the tree it made,
///  so a caller that will keep the tree while it works can hold it.
/// Why:
///  A commit's tree is kept by its renewal's claim from the moment it is made,
///  and the same making that takes the claim is what a sweep checks before removing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [tree, claim] = prepareCommitScratchHolding(commonDir, gitDir, name, ceiling, names);
/// ```
pub(crate) fn prepare_commit_scratch_holding(
    common_dir: &Path,
    git_dir: &Path,
    name: &str,
    ceiling: Duration,
    names: ScratchPlaceNames<'_>,
) -> std::io::Result<(
    PathBuf,
    Option<
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree,
    >,
)>{
    // What: A tree is made again when a sweep had already taken the one this attempt made.
    // Why:  A command descheduled between making its tree and claiming it, or a clock that stepped past the age a sweep
    //       removes at, lets a sweep take the claim first; that tree is being emptied, and a command that built in it would
    //       lose its own files under its build (`tree_held_by_a_live_process.rs`, `claim_a_made_tree`).
    //       The tree a refused maker leaves goes with the sweep that owns it, and the next make takes another name where the
    //       removal has not finished (`make_a_commit_scratch`).
    //       The tries are bounded because a maker that could never claim a tree would wait forever; three of them are three
    //       sweeps meeting one command's own name, and the reason this stops is written in `THE_TREES_A_COMMAND_MAKES_AT_MOST`.
    let mut attempt_name: String = name.to_string();
    for attempt in 1..=THE_TREES_A_COMMAND_MAKES_AT_MOST {
        // What: A tree made after a sweep took the one before it takes a name of its own.
        // Why:  A sweep that holds the claim on a tree removes it later by the name it was given, and a maker that made its
        //       next tree under that same name would put a live tree where a removal is about to arrive. The aside's name is
        //       one no attempt makes, and so is this one (`make_a_commit_scratch`).
        let tree: PathBuf =
            make_a_commit_scratch(common_dir, git_dir, attempt_name.as_str(), ceiling, names)?;
        // What: A control may take the tree's removal claim between its making and its claim
        //       (`scratch_location_removal_targets_test_support.rs`).
        // Why:  That instant is the one race a maker meets, and nothing else lets a control place it.
        //       Nothing arms this hook in a run.
        #[cfg(test)]
        test_targets::before_claim(tree.as_path());
        // What: The tree is claimed as it is made, before this call returns it.
        // Why:  A sweep that listed a tree as stale and removes it later must find the claim of the maker that made it:
        //       a tree claimed from its first instant is one `may_go` spares and a removal's whole take refuses,
        //       so no sweep can remove a tree a command is about to work in
        //       (`a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`, `sweep_stale`).
        //       A volume that cannot answer leaves the tree to its modification time, as every tree was kept before the claim
        //       existed.
        match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::claim_a_made_tree(
            tree,
        ) {
            Ok(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree::Claimed(claimed)) => {
                let (made, claim): (
                    PathBuf,
                    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree,
                ) = claimed.into_parts();
                return Ok((made, Some(claim)));
            }
            Ok(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree::TheVolumeCannotSay(unanswered)) => {
                debug(
                    TAG,
                    format!(
                        "whether {} is held cannot be asked of the volume, so this commit's tree is kept by its modification time",
                        unanswered.display()
                    )
                    .as_str(),
                );
                return Ok((unanswered, None));
            }
            // The sweep took this tree first: it is going, and this attempt makes another rather than build in a tree a removal is emptying.
            Err(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::TreeIsGoing) => {
                debug(
                    TAG,
                    format!(
                        "a sweep had already taken the commit's scratch tree of attempt {attempt}, so this attempt makes another"
                    )
                    .as_str(),
                );
                attempt_name = format!(
                    "{name}-again-{}",
                    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid()
                        .unwrap_or_default()
                );
            }
        }
    }
    return Err(std::io::Error::other(format!(
        "every one of the {THE_TREES_A_COMMAND_MAKES_AT_MOST} scratch trees this commit made was taken by a sweep before it could be claimed, so nothing was prepared and nothing landed"
    )));
}

/// What:
///  Makes one commit scratch tree and answers where it is.
/// Why:
///  It is the making on its own,
///  which the claim above is taken on as soon as it is a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = makeACommitScratch(commonDir, gitDir, name);
/// ```
fn make_a_commit_scratch(
    common_dir: &Path,
    git_dir: &Path,
    name: &str,
    ceiling: Duration,
    names: ScratchPlaceNames<'_>,
) -> std::io::Result<PathBuf> {
    let covered: Option<PathBuf> = match prepare_repository_scratch_for_a_commit(common_dir, names)
    {
        Ok(directory) => Some(directory),
        Err(error) => {
            debug(
                TAG,
                format!(
                    "the repository scratch directory of {} cannot be used ({error}), so this commit's scratch tree goes in the Git \
                     directory, where nothing sweeps it if this command is killed; repair that directory to have the sweep cover it",
                    common_dir.display()
                )
                .as_str(),
            );
            None
        }
    };
    let directory: PathBuf = match covered {
        Some(found) => found,
        None => git_dir.to_path_buf(),
    };
    let mut tree: PathBuf = directory.join(name);
    // What:
    //  The tree this attempt makes, from the one call that also proves it.
    // Why:
    //   `mkdir` gives the new directory to this account with mode `0700` less the umask,
    //  so a metadata call after a creation of this process cannot change the answer,
    //  and it is one round trip to the device that a commit waits for before it can answer.
    //  The audit of 2026-11-12 charged 8,594 ms of one 9,892 ms commit to this preparation,
    //  and a device that stalls a metadata call is what its slowest requests met
    //  (`doc/planning/cli-git-commit-latency-under-many-agents.md`).
    //  The proof stays for a path that was there already,
    //  which is another process's until the leftover handling below has taken it away.
    match create_private_directory(tree.as_path()) {
        // A directory this call made, which no other process could have made under this name.
        Ok(()) => return Ok(tree),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    // A tree of this command's own earlier attempt is removed first, so every attempt of one command starts from an empty one:
    //  the name carries this command's identity and no other command makes it,
    //  and the creation above found it there.
    {
        // The old tree is moved aside before anything removes it, and only the aside's name is given to the removal: a removal
        //  that outlives its ceiling keeps the pathname it was given and never learns that the tree moved, so one handed this
        //  attempt's name could empty the tree this attempt makes next. The aside's name is one no attempt ever makes.
        let aside: PathBuf = directory.join(format!(
            "{name}.removing-{}",
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid().unwrap_or_default()
        ));
        match std::fs::rename(tree.as_path(), aside.as_path()) {
            Ok(()) => {
                // A control checks which name the removal below is given (`scratch_location_removal_targets_test_support.rs`).
                #[cfg(test)]
                test_targets::note(aside.as_path());
                match remove_within(aside.as_path(), ceiling) {
                    Removal::Finished => {}
                    Removal::Unfinished => debug(
                        TAG,
                        format!(
                            "the leftover {} could not be removed within {ceiling:?} and stays at {}, where the sweep of a later command collects it by age",
                            tree.display(),
                            aside.display()
                        )
                        .as_str(),
                    ),
                    Removal::Failed(error) => debug(
                        TAG,
                        format!("the leftover was moved to {} and could not be removed: {error}", aside.display()).as_str(),
                    ),
                }
            }
            Err(error) => {
                // The name cannot be moved aside, so this attempt cannot have it while a removal of the old tree may still run:
                //  the old tree is removed where it is, and an attempt that cannot wait for that takes a name of its own instead,
                //  which no removal was ever given and which the wrapper's scratch rules accept.
                debug(
                    TAG,
                    format!(
                        "the leftover {} cannot be moved aside: {error}",
                        tree.display()
                    )
                    .as_str(),
                );
                #[cfg(test)]
                test_targets::note(tree.as_path());
                if !remove_within(tree.as_path(), ceiling).finished() {
                    let fresh: PathBuf = directory.join(format!(
                        "{name}-again-{}",
                        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid().unwrap_or_default()
                    ));
                    debug(
                        TAG,
                        format!("the leftover {} is still being removed, so this attempt makes {} instead", tree.display(), fresh.display()).as_str(),
                    );
                    tree = fresh;
                }
            }
        }
    }
    // The name is this attempt's now, because the leftover that held it is gone, and the creation is its own proof.
    create_private_directory(tree.as_path())?;
    return Ok(tree);
}

/// The names a removal of a leftover was handed,
/// for the controls that prove it never names the tree an attempt makes.
#[cfg(test)]
#[path = "scratch_location_removal_targets_test_support.rs"]
pub(crate) mod test_targets;

/// The paths whose privacy a preparation proved,
/// for the control that it proves the directory it did not make and not the tree it did.
#[cfg(test)]
#[path = "scratch_location_privacy_proofs_test_support.rs"]
pub(crate) mod test_proofs;

/// Environment resolution,
/// preparation,
/// privacy checks and the sweep are controlled in the test module.
#[cfg(test)]
#[path = "private_scratch_places_tests.rs"]
mod tests;

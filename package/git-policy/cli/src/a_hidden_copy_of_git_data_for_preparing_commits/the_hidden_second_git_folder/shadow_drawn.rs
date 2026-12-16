//! What:
//!  The finished shadows the resident service draws out of the pool ahead of the commits that ask for one:
//!  where they are kept,
//!  the draw from a pool member,
//!  the sweep of the trees nobody renewed,
//!  and the value a commit holds while it uses one.
//! Why:
//!  The owner chose the service to rename a member into place ahead of a commit and to hand the commit that path
//!  (`doc/planning/git-policy-cli-shadow-pool-claim-rename-options.md`,
//!  "The design the owner's decision made").
//!  The reason is the one call a claim makes:
//!  330 measured claims put a median 0.08 ms and at most 5,606 ms in the `rename`,
//!  while the forty reads around it never passed 100 ms.
//!  A drawn tree is a member already renamed by the service and checked by the claim's own question,
//!  so a commit that is handed one writes no directory entry before it builds,
//!  and it still runs every check this record's evidence asks of a member.
//!  A tree in use is a fresh drawn tree and an abandoned one is a stale one,
//!  which is the rule a commit's scratch tree already has
//!  (`a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`):
//!  the command that holds a tree renews it while it lives,
//!  so no lock is written and none can be left held.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const drawn = await draw({ context, template }); // the service's work, never a commit's
//! using held = HandedShadow.hold(tree);            // the commit's, renewed while it runs
//! sweepDrawn(commonDir, now);                       // what nobody renewed
//! ```

/// Private directory creation and tree removal.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::{
    create_private_directory_all,
    remove_tree,
};
/// Random names for the trees.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// The call that sets an entry's modification time to now,
/// which every release before this reading reads.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_location_renewal::renew;
/// What the folder beside the pool is called.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SHADOW_DRAWN_FOLDER;
/// The reading of the clocks a renewal of a tree a command holds is judged by,
/// which cannot be stepped by a time sync.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
/// The renewal that keeps a tree a command holds from aging out.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_scratch_renewal::ScratchRenewal;
/// The facts a creation is made from.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_template::ShadowTemplate;
/// The reading a renewal writes beside a tree,
/// and the rule that judges a tree by it.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn_renewal_reading::{
    DRAWN_RENEWED_SUFFIX,
    mark_a_held_tree,
    nothing_holds_after,
    nothing_holds_the_reading,
    remove_a_renewal_reading,
    renewal_readings,
    renewed_at,
    renewed_record_of,
    the_tree_a_reading_names,
};
/// The entries a shadow of a worktree shares,
/// and whether the worktree keeps its own `info`.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_links::keeps_its_own_info;
/// The pool a member is drawn out of.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool::{
    members,
    pool_root,
};
/// What a tree must be for this invocation,
/// which is the question a claim asks and a draw asks the same way.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_member::refusal;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_sweeps::pool_key;
/// One Git start.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
};
/// Paths,
/// the moment and the ages.
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// How many drawn trees one worktree keeps ready.
/// Measured:
///  the pool's own `POOL_LIMIT` is two because the busiest ten minutes of the wrapper's records held 43 commits,
///  and one drawn tree is what one commit at a time takes:
///  a second commit that asks while the first holds one is served by the pool,
///  which is what it does today,
///  so a stock of two would keep a tree for nothing and cost the pool a member.
pub const DRAWN_LIMIT: usize = 1;

/// The prefix of a drawn tree's name.
const DRAWN_PREFIX: &str = "drawn-";

/// How many pool members one draw looks at before it leaves the stock empty.
/// Two members is the pool's whole size,
/// and a refused one is removed as it is found,
/// so a draw that finds more than this is looking at a pool another fill is repairing.
const DRAW_ATTEMPTS: usize = 4;

/// What:
///  The folder of drawn trees for one worktree.
/// Why:
///   It is named by the same key rule the pool's folder is,
///  so a draw,
///  a sweep and a removal all find the trees of the worktree they are asked about,
///  and it sits beside the pool and never inside it
///  (`SHADOW_DRAWN_FOLDER`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// drawnRoot(template) // <common-dir>/monochromatic-git-policy-cli-shadow-drawn/<worktree>
/// ```
pub fn drawn_root(template: &ShadowTemplate) -> PathBuf {
    return drawn_root_for(template.common_dir.as_path(), template.git_dir.as_path());
}

/// What:
///  The folder of drawn trees for one worktree,
///  from the two directories that name it.
/// Why:
///   The service's draw names the folder from a request,
///  and the sweep asks every folder under the root,
///  so the rule is one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// drawnRootFor(commonDir, gitDir)
/// ```
pub fn drawn_root_for(
    common_dir: &Path,
    git_dir: &Path,
) -> PathBuf {
    return common_dir
        .join(SHADOW_DRAWN_FOLDER)
        .join(pool_key(common_dir, git_dir));
}

/// What:
///  The drawn trees one worktree's folder holds now.
/// Why:
///   A control counts them,
///  and the sweep needs the names before it asks their ages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// drawnMembers(root)
/// ```
pub fn drawn_members(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // A reading stands beside its tree under a name of its own, and the reading is no tree.
        if name.starts_with(DRAWN_PREFIX) && !name.ends_with(DRAWN_RENEWED_SUFFIX) {
            found.push(entry.path());
        }
    }
    return found;
}

/// What:
///  Whether `tree` is a drawn shadow of the worktree whose two directories are given.
/// Why:
///   A request names the tree the service removes once its landing is over,
///  so the name must be one only the wrapper makes:
///  directly inside that worktree's drawn folder,
///  named as a drawn tree,
///  and with no part that could lead elsewhere.
///  A request is checked by this rule before it is queued,
///  and the removal is checked again because a request built in this process never passes the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isADrawnTree(tree, commonDir, gitDir) // tree is one of the wrapper's drawn trees of that worktree
/// ```
pub fn is_a_drawn_tree(
    tree: &Path,
    common_dir: &Path,
    git_dir: &Path,
) -> bool {
    let root: PathBuf = drawn_root_for(common_dir, git_dir);
    let Some(name) = tree.file_name().and_then(std::ffi::OsStr::to_str) else {
        return false;
    };
    let identity: &str = name.strip_prefix(DRAWN_PREFIX).unwrap_or("");
    return tree.parent() == Some(root.as_path())
        && !identity.is_empty()
        && identity
            .as_bytes()
            .iter()
            .all(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::is_identity_byte)
        && common_dir.is_absolute()
        && git_dir.is_absolute()
        && !tree.to_string_lossy().contains('\0');
}

/// What:
///  Draws one finished shadow out of the pool and answers where it now is,
///  or nothing when the pool held none this invocation could use.
/// Why:
///   The rename is the work the commit used to wait for,
///  and it happens here,
///  on the service's own thread and before any commit asks.
///  A member that is not what this invocation's creation would make is removed and the next one is tried,
///  exactly as a claim does,
///  so a drawn tree is a member a claim's own question already passed;
///  the commit asks the question again of the tree it is handed,
///  because the repository can change between the draw and the claim.
///  A reftable repository and a linked worktree that keeps its own `info` are drawn for by nothing:
///  every member of theirs would be refused,
///  so a draw makes none (`shadow_pool.rs`,
///  `fill`).
///  The draw marks the tree it drew as used now,
///  so the age a sweep goes by is the tree's own time in the drawn folder and never the age it carried out of the pool:
///  a `rename` keeps the modification time of the member,
///  a finished member is renewed by nothing,
///  so a member that stood longer than the sweep's bound would otherwise be abandoned from the moment it was drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const drawn = draw({ context, template }); // the tree's path, or undefined
/// ```
///
/// # Errors
///
/// `GitFailure` when the folder of drawn trees cannot be made,
/// or when a member cannot be renamed into it.
pub fn draw(
    _context: &GitContext,
    template: &ShadowTemplate,
) -> Result<Option<PathBuf>, GitFailure> {
    if template.ref_format == crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::RefFormat::Reftable {
        return Ok(None);
    }
    match keeps_its_own_info(template.common_dir.as_path(), template.git_dir.as_path()) {
        Ok(false) => {}
        Ok(true) => return Ok(None),
        Err(error) => {
            return Err(GitFailure(format!(
                "whether the worktree keeps its own info directory cannot be read: {error}"
            )));
        }
    }
    let root: PathBuf = drawn_root(template);
    if let Err(error) = create_private_directory_all(root.as_path()) {
        return Err(GitFailure(format!(
            "the folder of drawn shadows {} cannot be made: {error}",
            root.display()
        )));
    }
    let mut examined: usize = 0;
    for member in members(pool_root(template).as_path()) {
        if examined == DRAW_ATTEMPTS {
            break;
        }
        examined += 1;
        let drawn: PathBuf = root.join(format!(
            "{DRAWN_PREFIX}{}",
            random_uuid().unwrap_or_default()
        ));
        // Refresh the fallback before the name becomes visible to the sweep. A member can be older than the lease.
        renew(member.as_path());
        // One `rename` is the whole of the draw: a second draw of the same member fails, and nothing reads a half-drawn tree.
        if std::fs::rename(member.as_path(), drawn.as_path()).is_err() {
            continue;
        }
        // The offer can sit in the service before the client starts its own renewal.
        // Give the sweep the same boot and elapsed time evidence throughout that handoff.
        mark_a_held_tree(drawn.as_path());
        match refusal(template, drawn.as_path()) {
            Ok(None) => return Ok(Some(drawn)),
            Ok(Some(reason)) => note_refusal(drawn.as_path(), reason.as_str()),
            Err(error) => note_refusal(drawn.as_path(), error.to_string().as_str()),
        }
        if remove_tree(drawn.as_path()).is_ok() {
            remove_a_renewal_reading(renewed_record_of(drawn.as_path()).as_path());
        }
    }
    return Ok(None);
}

/// What:
///  Says in the diagnostic log why a drawn member was refused,
///  and nothing on the terminal.
/// Why:
///   The tree was the wrapper's own cache,
///  so a person can neither cause nor fix the refusal,
///  and the commit that would have taken it takes the pool or the creation instead
///  (`shadow_pool.rs`,
///  `note_refusal`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noteRefusal(path, reason); // one debug line
/// ```
fn note_refusal(
    drawn: &Path,
    reason: &str,
) {
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
        "shadowDrawn",
        format!("refused the drawn shadow {}: {reason}", drawn.display()).as_str(),
    );
}

/// What:
///  Removes every drawn tree of every worktree that nothing has renewed,
///  and a worktree's folder once nothing is in it.
/// Why:
///   A tree nothing renewed is a tree whose command stopped,
///  by an answer,
///  by a kill or by a panic,
///  and the sweep is what collects it,
///  so a repository that is not committed in is left with nothing of one.
///  The age is the scratch tree's own (`SCRATCH_TREE_ABANDONED_AFTER`),
///  because a drawn tree is held exactly as long as the tree a commit would have made in its scratch:
///  a commit that runs for two hours is the bound both rules are written against.
///  A tree is marked as used twice before the command that holds it renews it at all:
///  when it is drawn (`draw`) and when it is taken (`HandedShadow::hold`,
///  `service_scratch_renewal.rs`,
///  whose first renewal is at once and never a whole `SCRATCH_REFRESH_EVERY` later),
///  so a tree that is somebody's is at most one renewal span old whatever age it arrived with,
///  and a tree that stopped being anybody's goes a bound after its last mark.
///  The mark a tree a command holds is judged by is a reading of the clocks that a time sync cannot step
///  (`nothing_holds`,
///  `claim_time.rs`),
///  so a wall clock that jumps forward cannot make a live tree read as abandoned,
///  which is what a machine resuming from a longer suspend gives it;
///  a tree that no renewal named is judged by its own modification time,
///  as every drawn tree was before this reading existed.
///  Nothing else reaches a drawn tree:
///  no sweep of the repository scratch directory,
///  and no pool removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweepDrawn(commonDir, now) // the trees it removed
/// ```
pub fn sweep_drawn(
    common_dir: &Path,
    now: SystemTime,
) -> Vec<PathBuf> {
    let root: PathBuf = common_dir.join(SHADOW_DRAWN_FOLDER);
    let Ok(entries) = std::fs::read_dir(root.as_path()) else {
        return Vec::new();
    };
    let mut removed: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let folder: PathBuf = entry.path();
        removed.extend(sweep_drawn_folder(folder.as_path(), now));
        // An empty folder is the wrapper's own and goes with its last tree, so a worktree that is gone leaves nothing.
        let _gone: std::io::Result<()> = std::fs::remove_dir(folder.as_path());
    }
    return removed;
}

/// What:
///  Removes the drawn trees of one worktree that nothing has renewed.
/// Why:
///   A removal takes the worktree it is given and leaves a tree a live commit holds,
///  which is a fresh one:
///  the commit's own Git is reading that tree while the removal runs,
///  and it must still be there when the commit finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweepDrawnOf(commonDir, gitDir, now) // the trees it removed
/// ```
pub fn sweep_drawn_of(
    common_dir: &Path,
    git_dir: &Path,
    now: SystemTime,
) -> Vec<PathBuf> {
    return sweep_drawn_folder(drawn_root_for(common_dir, git_dir).as_path(), now);
}

/// What:
///  Removes the drawn trees of one folder that nothing has renewed,
///  and answers which it removed.
/// Why:
///  The three callers above and below differ only in which folders they ask about,
///  and the age rule is one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweepDrawnFolder(folder, now) // the trees it removed
/// ```
fn sweep_drawn_folder(
    folder: &Path,
    now: SystemTime,
) -> Vec<PathBuf> {
    let mut removed: Vec<PathBuf> = Vec::new();
    for drawn in drawn_members(folder) {
        if !nothing_holds(drawn.as_path(), now) {
            continue;
        }
        // What: A sweep removes a drawn tree only while it holds the claim on it, and it holds it until the tree is gone.
        // Why:  A forward step of the wall clock, as time synchronisation makes after a suspend and a resume, makes the age
        //       of a tree a commit is building in pass the bound; and a question asked and released before the removal would
        //       let a commit claim and write into the tree in between and lose it under its build. Holding the claim makes the
        //       question and the removal one step, and the claim a commit finds taken is one it gives up on
        //       (`tree_held_by_a_live_process.rs`, `remove_as_a_sweep`).
        match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::remove_as_a_sweep(
            drawn.as_path(),
            |path: &Path,
             claim: Option<crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree>| {
                let outcome = match remove_tree(path) {
                    Ok(()) => crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::Removal::Finished,
                    Err(error) => crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::Removal::Failed(error),
                };
                // The claim covers the removal's whole walk, which this closure runs before returning.
                drop(claim);
                return outcome;
            },
        ) {
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::SweptRemoval::Removed(
                crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::Removal::Finished,
            ) => {
                // The reading goes with the tree it names, so no record of a tree that is gone is left standing.
                remove_a_renewal_reading(renewed_record_of(drawn.as_path()).as_path());
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                    "shadowDrawn",
                    format!(
                        "removed the drawn shadow nothing renewed: {}",
                        drawn.display()
                    )
                    .as_str(),
                );
                removed.push(drawn);
            }
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::SweptRemoval::Removed(
                crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::Removal::Unfinished,
            ) => {
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
                    "shadowDrawn",
                    format!(
                        "the drawn shadow {} was still being removed, and stays for the next sweep",
                        drawn.display()
                    )
                    .as_str(),
                );
            }
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::SweptRemoval::Removed(
                crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_entry_removal::Removal::Failed(error),
            ) => {
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
                    "shadowDrawn",
                    format!(
                        "the drawn shadow {} was not removed: {error}",
                        drawn.display()
                    )
                    .as_str(),
                );
            }
            // A live process holds it, so it is no tree of this sweep's to remove.
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::SweptRemoval::HeldByALiveProcess => {}
        }
    }
    // A reading whose tree has gone is the wrapper's own and goes with it,
    // however the tree went: by the service after a landing, or by the command that held it.
    for record in renewal_readings(folder) {
        if std::fs::symlink_metadata(the_tree_a_reading_names(record.as_path()).as_path()).is_err()
        {
            remove_a_renewal_reading(record.as_path());
        }
    }
    return removed;
}

/// What:
///  Whether a drawn tree has gone longer than any commit holds one without being renewed.
/// Why:
///   This is the whole of the question a tree in use is told from an abandoned one by:
///  a tree is marked as used when it is drawn and again when it is taken,
///  a command renews what it holds,
///  and a command that stopped renews nothing,
///  so the answer needs no lock,
///  no process and no record of one.
///  A tree a renewal named is judged by that reading (`nothing_holds_the_reading`),
///  never by the wall clock,
///  because a wall clock that steps forward as a machine resumes
///  makes a tree a live command holds read as abandoned (`claim_time.rs`).
///  A tree no renewal named is judged by its own modification time as before,
///  which is the tree the service drew and no command took yet,
///  and the tree that a release before this reading drew.
///  A tree whose age cannot be told,
///  or one dated in the future,
///  is never old enough:
///  a wrong clock must not delete a live tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingHolds = (tree, now) => { const renewed = renewedAt(tree); return renewed ? nothingHoldsTheReading(renewed, ClaimTime.read()) : age(tree, now) > TWO_HOURS; };
/// ```
fn nothing_holds(
    drawn: &Path,
    now: SystemTime,
) -> bool {
    // The reading the renewal wrote is the clock this tree is judged by, whatever the wall clock says.
    if let Some(renewed) = renewed_at(drawn) {
        return nothing_holds_the_reading(&renewed, &ClaimTime::read());
    }
    let Ok(metadata) = std::fs::symlink_metadata(drawn) else {
        return false;
    };
    let Ok(modified) = metadata.modified() else {
        return false;
    };
    let Ok(age) = now.duration_since(modified) else {
        return false;
    };
    return age > nothing_holds_after();
}

/// What:
///  A drawn shadow one commit is handed,
///  renewed while that commit lives and released when it ends.
/// Why:
///   A tree's lifetime is the service's only while the commit that asked for it is alive,
///  and a killed client cannot be asked:
///  the renewal is what says a command still runs,
///  with no lock and no record of a process (`service_scratch_renewal.rs`).
///  A commit that is answered as not landed,
///  or whose request the service never took,
///  removes the tree itself in the background,
///  as it removes a scratch tree the service handed back,
///  and one whose request landed leaves the removal to the service,
///  which removes it beside the loop once that landing is over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = HandedShadow.hold(tree); held.heldByTheService(landed);
/// ```
#[derive(Debug)]
pub struct HandedShadow {
    /// Where the tree is.
    path: PathBuf,
    /// The renewal that keeps it from aging out while this command lives,
    /// and that stops when this value goes:
    /// nothing reads it,
    /// because the thread it starts ends with it.
    _renewal: ScratchRenewal,
    /// Whether the service removes it,
    /// so this process must leave it alone.
    the_service_removes_it: bool,
}

impl HandedShadow {
    /// What:
    ///  Takes hold of a tree the service handed out,
    ///  and starts renewing it.
    /// Why:
    ///   The renewal ends with this value however the command ends,
    ///  and a process killed at any instruction stops renewing at that moment,
    ///  which is the whole of what the sweep needs to tell a live tree from an abandoned one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// HandedShadow.hold(tree)
    /// ```
    pub fn hold(path: PathBuf) -> Option<Self> {
        return Self::hold_renewed_every(
            path,
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_location_renewal::SCRATCH_REFRESH_EVERY,
        );
    }

    /// What:
    ///  `hold`,
    ///  with the pace the tree is renewed at given,
    ///  so a control can watch one renewal happen without waiting five minutes for it.
    /// Why:
    ///  The pace a commit uses is `SCRATCH_REFRESH_EVERY`,
    ///  the same one its scratch tree is renewed at,
    ///  and a control that could only use that pace could not show a renewal at all.
    ///  The tree is marked as used before this call returns,
    ///  because the renewal's first beat is at once and never a whole span later (`service_scratch_renewal.rs`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// HandedShadow.holdRenewedEvery(tree, 20)
    /// ```
    pub fn hold_renewed_every(
        path: PathBuf,
        every: Duration,
    ) -> Option<Self> {
        let claim: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree =
            match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::claim_a_made_tree(path) {
                // A sweep holds the claim to remove this tree, so the commit must give it up rather than build in a tree that is going.
                Err(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::TreeIsGoing) => return None,
                Ok(claimed) => claimed,
            };
        let (where_it_is, held): (
            PathBuf,
            Option<crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::HeldTree>,
        ) = match claim {
            // A volume that cannot say whether the tree is held leaves it to its mark, as every holder did before the claim.
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree::TheVolumeCannotSay(tree) => (tree, None),
            crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree::Claimed(claimed) => {
                let (where_it_is, its_claim) = claimed.into_parts();
                (where_it_is, Some(its_claim))
            }
        };
        // Every renewal writes the reading the sweep judges this tree by, which a wall clock cannot step past.
        let renewal: ScratchRenewal = ScratchRenewal::start_marking_and_holding(
            where_it_is.as_path(),
            every,
            mark_a_held_tree,
            held,
        );
        return Some(Self {
            path: where_it_is,
            _renewal: renewal,
            the_service_removes_it: false,
        });
    }

    /// Where the tree is.
    pub fn path(&self) -> &Path {
        return self.path.as_path();
    }

    /// What:
    ///  Records that the service will remove the tree,
    ///  so this command must not.
    /// Why:
    ///   The service removes the trees a request named once that request's landing is over,
    ///  and a removal on both sides at once would report a directory that is already gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// held.theServiceRemovesIt()
    /// ```
    pub fn the_service_removes_it(&mut self) {
        self.the_service_removes_it = true;
    }
}

impl Drop for HandedShadow {
    /// Removes the tree the service did not take,
    /// beside the command and within the removal's own ceiling.
    fn drop(&mut self) {
        if self.the_service_removes_it {
            return;
        }
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_scratch_release_removal::start(self.path.clone());
    }
}

/// The draw,
/// the sweep and the value a commit holds are controlled in the test module.
#[cfg(test)]
#[path = "shadow_drawn_tests.rs"]
mod tests;

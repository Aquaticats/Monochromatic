//! Copies the ignored state of a worktree into a private stage with a journal.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_copy_ceiling.rs`:
//!   the bound one command holds when it finishes a copy it did not start,
//!   and the words a copy stopped at that bound is reported with.
//!
//! - `worktree_copy_ceiling_control_switch.rs`:
//!   the switch a control arms so one copy's last check before its installation answers that its bound has passed.
//!
//! - `worktree_copy_other_file_systems.rs`:
//!   whether one entry of a source worktree lies on the file system that worktree itself is on,
//!   so a mount point inside a checkout is left out whole.
//!
//! - `worktree_copy_private_path.rs`:
//!   the check that a path the copy acts on is canonical,
//!   this account's,
//!   private,
//!   and of the kind it claims.
//!
//! - `worktree_copy_publish_file_making_the_file.rs`:
//!   the calls that make one file in a directory held open:
//!   an unnamed file where the filesystem has one,
//!   and a file under a name this copy chose otherwise.
//!
//! - `worktree_copy_publish_file_giving_it_its_name.rs`:
//!   the calls that give the filled file its destination name in one step,
//!   and the removal of a name an interrupted fallback left.
//!
//! - `worktree_copy_publish_file.rs`:
//!   the publication of one staged regular file at its destination name in one step:
//!   unnamed while it is filled,
//!   with the entry's mode before it can be read,
//!   and linked into place only when whole.
//!
//! - `worktree_copy_publish_file_temporary_name.rs`:
//!   the stable name a fallback's temporary is filled under,
//!   computed from the stage token and the entry's path.
//!
//! - `worktree_copy_registration_naming.rs`:
//!   which of a repository's registrations names one destination,
//!   read from the administrative directories rather than from the destination's pointer.
//!
//! - `worktree_copy_repository_path.rs`:
//!   the bytes of one repository path,
//!   how its components are joined and compared,
//!   and the validation every one passes.
//!
//! - `worktree_copy_prune.rs`:
//!   what a copy from a main checkout leaves out:
//!   caches,
//!   optionally run records,
//!   and other checkouts.
//!
//! - `worktree_copy_stage_claim_owner_verdicts.rs`:
//!   which claim owners were found dead,
//!   decided before anything is removed.
//!
//! - `worktree_copy_stage_claim_record.rs`:
//!   the words one stage claim file holds:
//!   the container it names,
//!   its bytes,
//!   and the owner,
//!   and the readers that answer what a claim file says.
//!
//! - `worktree_copy_stage_entries_the_record_accounts_for.rs`:
//!   the first entry of a stage container that the record of its creation's object cannot account for.
//!
//! - `worktree_copy_stage_left_out_paths.rs`:
//!   which roots and paths a stage leaves out:
//!   the registered worktrees nested under the source,
//!   and any path through a private stage.
//!
//! - `worktree_copy_symlink_target.rs`:
//!   the target a copied symbolic link must hold at its new place,
//!   and the rule that tells two links naming one place.
//!   It is path arithmetic only,
//!   so every system that copies links compiles it.
//!
//! - `worktree_copy_vanished_entry.rs`:
//!   whether an entry a walk of a live checkout listed is still there when the walk reaches it,
//!   and that its absence is no failure.
//!
//! - `worktree_copy_manifest.rs`:
//!   the deterministic parent-first manifest of a copy,
//!   and the mode application to a staged copy.
//!
//! - `worktree_copy_compare_entry_match.rs`:
//!   the comparison of one manifest entry against the filesystem:
//!   its kind,
//!   its mode,
//!   its link target or its bytes.
//!
//! - `worktree_copy_compare_walks.rs`:
//!   the source's walk under the stage's leave-out rule,
//!   and the stage's own walk,
//!   each one job of the blocking pool.
//!
//! - `worktree_copy_compare.rs`:
//!   exact comparison of manifest entries against the filesystem,
//!   and the source stability check after staging.
//!
//! - `worktree_copy_install_entry.rs`:
//!   the exclusive creation of one destination entry from the stage,
//!   and the identity captured after it.
//!
//! - `worktree_copy_install_recorder.rs`:
//!   the durable record of an installation in progress:
//!   every batch's claims and creations,
//!   and the recorder that keeps nothing.
//!
//! - `worktree_copy_journal_names_and_shapes.rs`:
//!   the names a copy journal lives under,
//!   the folder that keeps the records nothing can read,
//!   the phase a copy reached,
//!   and the shape of one journal record.
//!
//! - `worktree_copy_atomic_write.rs`:
//!   the publication of one record of the copy whole:
//!   the name of its temporary,
//!   the write into it,
//!   and the one rename that gives it its final name.
//!
//! - `worktree_copy_journal_encoding_and_validation.rs`:
//!   the exact JSON encoding of a copy journal and the strict validation of every field recovery will act on.
//!
//! - `worktree_copy_install_log.rs`:
//!   the append-only install log of one stage:
//!   per-batch intents and creations,
//!   with resumption.
//!
//! - `worktree_copy_rollback.rs`:
//!   removal of the paths a failed installation created,
//!   only where their identity and content still prove them monochromatic-git-policy-cli's own.
//!
//! - `worktree_copy_selection.rs`:
//!   the ignored source paths a linked-worktree copy selects,
//!   and the path validation every selection passes.
//!
//! - `worktree_copy_stage_binding.rs`:
//!   the registration one staged copy is bound to,
//!   recorded beside its payload and checked before every write into a worktree.
//!
//! - `worktree_copy_stage_file_copying.rs`:
//!   creating one file in the stage:
//!   the private directories it lands in,
//!   the clone request that copies its bytes when the filesystem can,
//!   the exclusive creation that fills it,
//!   and the change time that proves a clone's bytes.
//!
//! - `worktree_copy_zfs_clone_memory_bound.rs`:
//!   the ZFS decisions that keep cloned blocks' table entries bounded per write round:
//!   which files are cloned rather than filled by bytes,
//!   how many blocks each adds,
//!   where a portion ends,
//!   and the pause that waits for its write round to commit or skips with a reason.
//!
//! - `worktree_copy_stage_entry_copying.rs`:
//!   copying one manifest entry into the stage:
//!   a file's bytes,
//!   a link's text written for its new place,
//!   or the answer that the source no longer holds it.
//!
//! - `worktree_copy_settling.rs`:
//!   settling a staged copy against its source:
//!   the passes that copy a changed entry again and leave a vanished one out.
//!
//! - `worktree_copy_stage_leaf_copying.rs`:
//!   the copying of a staged snapshot's files and links into the stage,
//!   one worker per slice of the manifest.
//!
//! - `worktree_copy_install_leaves.rs`:
//!   one batch's files and links created in slices:
//!   the entries below which one worker is faster,
//!   and the state and the runner of one slice.
//!
//! - `worktree_copy_install.rs`:
//!   installation of a validated stage into a new worktree,
//!   with preflight,
//!   batches and rollback on failure.
//!
//! - `worktree_copy_stage_snapshot.rs`:
//!   the validated private snapshot of one source,
//!   ready to install.
//!
//! - `worktree_copy_journal.rs`:
//!   the durable journal of one copy:
//!   private storage,
//!   creating a journal and reading the root.
//!
//! - `worktree_copy_journal_removal.rs`:
//!   the removal of a finished or abandoned copy transaction's stage and journal.
//!
//! - `worktree_copy_stage.rs`:
//!   the private,
//!   validated stage of one source's ignored state beside a destination worktree.
//!
//! - `worktree_copy_amount.rs`:
//!   how much a copy of one source would take,
//!   counted without writing.
//!
//! - `worktree_copy_stage_left_out.rs`:
//!   the repository paths one staged copy left out,
//!   recorded beside its payload so a copy a kill cut off says the same lines the command that staged it would have.
//!
//! - `worktree_copy_stage_maker_record.rs`:
//!   the durable record of the process that took a stage claim:
//!   its process id,
//!   and its identity in the spelling every holder of this wrapper carries.
//!
//! - `worktree_copy_stage_maker_standing.rs`:
//!   what that record says about the process now:
//!   gone,
//!   running,
//!   or nothing this command can compare.
//!
//! - `worktree_copy_stage_snapshot_origin.rs`:
//!   what the filesystem says about the snapshot a command recorded before making it:
//!   the source it is taken from,
//!   and the transaction that creation must be later than.
//!
//! - `worktree_copy_stage_made_object.rs`:
//!   the durable record of the object one stage's creation made:
//!   its identity,
//!   and the instant the wrapper last wrote into it.
//!
//! - `worktree_copy_stage_claim_swept_files.rs`:
//!   the two sweeps of the journal root that remove files rather than stages,
//!   kept beside the reaping so that file stays under the line limit.
//!
//! - `worktree_copy_stage_reaping_proof_and_words.rs`:
//!   whether that record proves the folder standing at a container's name,
//!   and the words a sweep says about a stage it keeps or removes.
//!
//! - `worktree_copy_stage_claim_held_by_a_command.rs`:
//!   the claim one command holds on a stage container's name:
//!   the marking of its add as complete,
//!   the naming of the Git it started,
//!   the binding recorded once Git returned,
//!   and the release that removes its three files.
//!
//! - `worktree_copy_registry.rs`:
//!   which linked worktrees a worktree-creating Git command registered,
//!   before and after it ran.
//!
//! - `worktree_copy_stage_claim.rs`:
//!   the durable claim on a stage container's name,
//!   and the removal of stages an interrupted copy left behind.
//!
//! - `worktree_copy_stage_claim_pointer_presence.rs`:
//!   the name of Git's pointer file in a worktree,
//!   and the answers a look at the destination's pointer holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // copying_ignored_files_into_a_stage/index.ts: one `export * from './file'` per module below.
//! ```
/// Which linked worktrees a worktree-creating Git command registered,
/// before and after it ran.
pub mod worktree_copy_registry;

/// The bytes of one repository path,
/// how its components are joined and compared,
/// and the validation every one passes.
pub mod worktree_copy_repository_path;

/// Whether an entry a walk of a live checkout listed is still there when the walk reaches it,
/// and that its absence is no failure.
pub mod worktree_copy_vanished_entry;

/// Whether one entry of a source worktree lies on the file system that worktree itself is on,
/// so a mount point inside a checkout is left out whole.
pub mod worktree_copy_other_file_systems;

/// The ignored source paths a linked-worktree copy selects,
/// and the path validation every selection passes.
pub mod worktree_copy_selection;

/// What a copy from a main checkout leaves out:
/// caches,
/// optionally run records,
/// and other checkouts.
pub mod worktree_copy_prune;

/// The deterministic parent-first manifest of a copy,
/// and the mode application to a staged copy.
pub mod worktree_copy_manifest;

/// The validated private snapshot of one source,
/// ready to install.
pub mod worktree_copy_stage_snapshot;

/// The comparison of one manifest entry against the filesystem:
/// its kind,
/// its mode,
/// its link target or its bytes.
pub mod worktree_copy_compare_entry_match;

/// The source's walk under the stage's leave-out rule,
/// and the stage's own walk,
/// each one job of the blocking pool.
pub mod worktree_copy_compare_walks;

/// Exact comparison of manifest entries against the filesystem,
/// and the source stability check after staging.
pub mod worktree_copy_compare;

/// Which roots and paths a stage leaves out.
pub mod worktree_copy_stage_left_out_paths;

/// The private,
/// validated stage of one source's ignored state beside a destination worktree.
pub mod worktree_copy_stage;

/// How much a copy of one source would take,
/// counted without writing.
pub(crate) mod worktree_copy_amount;

/// Creating one file in the stage:
/// the private directories it lands in,
/// the clone request that copies its bytes when the filesystem can,
/// the exclusive creation that fills it,
/// and the change time that proves a clone's bytes.
#[cfg(unix)]
pub mod worktree_copy_stage_file_copying;

/// The ZFS clone decisions that keep a portion's new table entries at or below the bound,
/// and the pause that waits for its write round to commit or skips with a reason.
/// Untested on Windows as the ZFS copy lane is Unix-only;
/// this module itself is pure arithmetic and a record read.
pub mod worktree_copy_zfs_clone_memory_bound;

/// Copying one manifest entry into the stage:
/// a file's bytes,
/// a link's text written for its new place,
/// or the answer that the source no longer holds it.
#[cfg(unix)]
pub mod worktree_copy_stage_entry_copying;

/// The copying of a staged snapshot's files and links into the stage,
/// one worker per slice of the manifest.
#[cfg(unix)]
pub mod worktree_copy_stage_leaf_copying;

/// Settling a staged copy against its source:
/// the passes that copy a changed entry again and leave a vanished one out.
#[cfg(unix)]
pub mod worktree_copy_settling;

/// The exclusive creation of one destination entry from the stage,
/// and the identity captured after it.
#[cfg(unix)]
pub mod worktree_copy_install_entry;

/// The stable name a fallback's temporary is filled under.
#[cfg(unix)]
pub mod worktree_copy_publish_file_temporary_name;

/// The calls that make one file in a directory this module holds open.
#[cfg(unix)]
pub mod worktree_copy_publish_file_making_the_file;

/// The calls that give a filled file its destination name in one step.
#[cfg(unix)]
pub mod worktree_copy_publish_file_giving_it_its_name;

/// The publication of one staged regular file at its destination name in one step:
/// unnamed while it is filled,
/// with the entry's mode before it can be read,
/// and linked into place only when whole.
#[cfg(unix)]
pub mod worktree_copy_publish_file;

/// The durable record of an installation in progress:
/// every batch's claims reported before a path is created,
/// every proven creation reported after,
/// and the recorder that keeps nothing.
#[cfg(unix)]
pub mod worktree_copy_install_recorder;

/// One batch's files and links created in slices:
/// the entries below which one worker is faster,
/// one entry created when nothing is already at its destination,
/// and the slices that run side by side.
#[cfg(unix)]
pub mod worktree_copy_install_leaves;

/// Installation of a validated stage into a new worktree,
/// with preflight,
/// batches and rollback on failure.
#[cfg(unix)]
pub mod worktree_copy_install;

/// Removal of the paths a failed installation created,
/// only where their identity and content still prove them monochromatic-git-policy-cli's own.
#[cfg(unix)]
pub mod worktree_copy_rollback;

/// The check that a path the copy acts on is canonical,
/// this account's,
/// private,
/// and of the kind it claims.
#[cfg(unix)]
pub mod worktree_copy_private_path;

/// The publication of one record of the copy whole:
/// the name of its temporary,
/// the write into it,
/// and the one rename that gives it its final name.
#[cfg(unix)]
pub mod worktree_copy_atomic_write;

/// The durable journal of one copy:
/// private storage,
/// creating a journal and reading the root.
#[cfg(unix)]
pub mod worktree_copy_journal;

/// The names a copy journal lives under,
/// the folder that keeps the records nothing can read,
/// and the shapes it is written as.
#[cfg(unix)]
pub mod worktree_copy_journal_names_and_shapes;

/// The exact JSON encoding of a copy journal and the strict validation of every field recovery will act on.
#[cfg(unix)]
pub mod worktree_copy_journal_encoding_and_validation;

/// The removal of a finished or abandoned copy transaction's stage and journal.
#[cfg(unix)]
pub mod worktree_copy_journal_removal;

/// The words one stage claim file holds,
/// and the readers that answer what it says.
#[cfg(unix)]
pub mod worktree_copy_stage_claim_record;

/// The claim one command holds on a stage container's name:
/// the marking of its add as complete,
/// the naming of the Git it started,
/// the binding recorded once Git returned,
/// and the release that removes its three files.
#[cfg(unix)]
pub mod worktree_copy_stage_claim_held_by_a_command;

/// The durable claim on a stage container's name,
/// and the removal of stages an interrupted copy left behind.
#[cfg(unix)]
pub mod worktree_copy_stage_claim;

/// Which claim owners were found dead,
/// decided before anything is removed.
#[cfg(unix)]
pub mod worktree_copy_stage_claim_owner_verdicts;

/// The two sweeps of the journal root that remove files rather than stages,
/// kept beside the reaping so that file stays under the line limit.
#[cfg(unix)]
pub mod worktree_copy_stage_claim_swept_files;

/// The durable record of the object one stage's creation made:
/// its identity,
/// and the instant the wrapper last wrote into it.
#[cfg(unix)]
pub mod worktree_copy_stage_made_object;

/// The first entry of a stage container that the record of its creation's object cannot account for.
#[cfg(target_os = "linux")]
pub mod worktree_copy_stage_entries_the_record_accounts_for;

/// The durable record of the process that took a stage claim:
/// its process id,
/// and its identity in the spelling every holder of this wrapper carries.
#[cfg(unix)]
pub mod worktree_copy_stage_maker_record;

/// What that record says about the process now:
/// gone,
/// running,
/// or nothing this command can compare.
#[cfg(unix)]
pub mod worktree_copy_stage_maker_standing;

/// What the filesystem says about the snapshot a command recorded before making it:
/// the source it is taken from,
/// and the transaction that creation must be later than.
#[cfg(unix)]
pub mod worktree_copy_stage_snapshot_origin;

/// Whether that record proves the folder standing at a container's name,
/// and the words a sweep says about a stage it keeps or removes.
#[cfg(unix)]
pub mod worktree_copy_stage_reaping_proof_and_words;

/// The registration one staged copy is bound to,
/// recorded beside its payload and checked before every write into a worktree.
#[cfg(unix)]
pub mod worktree_copy_stage_binding;

/// The repository paths one staged copy left out,
/// recorded beside its payload so the command that finishes a copy a kill cut off prints them too.
#[cfg(unix)]
pub mod worktree_copy_stage_left_out;

/// The target a copied symbolic link must hold at its new place,
/// and the rule that tells two links naming one place.
/// It is path arithmetic only,
/// so every system that copies links compiles it.
pub mod worktree_copy_symlink_target;

/// The append-only install log of one stage:
/// per-batch intents and creations,
/// with resumption.
#[cfg(unix)]
pub mod worktree_copy_install_log;

/// Which of a repository's registrations names one destination,
/// read from the administrative directories rather than from the destination's pointer.
#[cfg(unix)]
pub mod worktree_copy_registration_naming;

/// The bound one command holds when it finishes a copy it did not start,
/// and the words a copy stopped at that bound is reported with.
#[cfg(unix)]
pub mod worktree_copy_ceiling;

/// The switch a control arms so one copy's last check before its installation answers that its bound has passed.
#[cfg(unix)]
pub mod worktree_copy_ceiling_control_switch;

/// The pending journal a control writes so a folder at a freed name is shown to be a copy's leftovers;
///  never part of the release executable.
#[cfg(test)]
#[cfg(unix)]
#[path = "a_copy_journal_a_control_writes.rs"]
pub(crate) mod a_copy_journal_a_control_writes;

/// The owner of a process that really started and was then killed,
/// a fixture of the controls beside `test_support.rs`.
#[cfg(test)]
pub(crate) mod the_copy_owner_of_a_process_that_was_killed;

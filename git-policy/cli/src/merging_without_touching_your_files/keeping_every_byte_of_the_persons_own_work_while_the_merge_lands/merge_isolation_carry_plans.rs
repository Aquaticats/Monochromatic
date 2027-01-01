//! What:
//!  What one captured path's writes are,
//! once the merge's change is known:
//!  the worktree side,
//! through the word-level pass when the two sides differ,
//!  and the index side,
//!  which is a layer of its own.
//! Why:
//!   The carry decides each path from the person's two layers and the merge's side,
//!  and the report says of it what the decision came to;
//!  the step that lands these writes is `merge_isolation_carry_writes.rs`
//!  and the judgements that call them are `merge_isolation_carry_apply.rs`,
//!  which is at its code-line limit.
//!  Both plans are awaited,
//!  because the word-level pass awaits every Git start it makes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [write, note, target] = await planWorktreeAwaiting(places, change, entry);
//! ```

use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_layer_sides::{
    Layer,
    Side,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_layers::{
    Decision,
    MODIFY_DELETE,
    Outcome,
    decide,
    write_layer_bytes,
};
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::{
    CapturedFile,
    CapturedIndex,
    CapturedPath,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_reads::{
    file_form_awaiting,
    raw_bytes_awaiting,
};
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_failures::CarryFailure;
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_write_forms::{
    FileWrite,
    IndexWrite,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::Change;
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_git_runner::GitRunner;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::Path;

/// The mode a plain file is written with when neither side names one.
const PLAIN_FILE_MODE: &str = "100644";

/// What one carried path adds to the report.
pub(crate) enum Note {
    /// Nothing worth a line.
    None,
    /// The word pass merged it.
    Merged,
    /// Both sides stand in the file between markers.
    Conflict,
    /// The person's bytes stand whole,
    /// for this reason.
    Kept(&'static str),
    /// The person's bytes stand whole because they are an earlier commit's content,
    /// named by its short commit.
    KeptStale(&'static str, String),
}

/// The side of the change at one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const side = (change, after) => after ? (change.existsAfter ? { mode: change.newMode, oid: change.newOid } : null) : (change.existed ? { mode: change.oldMode, oid: change.oldOid } : null);
/// ```
pub(crate) fn side(
    change: &Change,
    after: bool,
) -> Option<Side> {
    let (held, mode, oid): (bool, &String, &String) = if after {
        (change.exists_after(), &change.new_mode, &change.new_oid)
    } else {
        (change.existed(), &change.old_mode, &change.old_oid)
    };
    if !held {
        return None;
    }
    return Some(Side {
        mode: mode.clone(),
        oid: oid.clone(),
    });
}

/// What:
///  The permission bits the capture read for one worktree entry.
/// Why:
///   A record an older release wrote holds none,
/// and a link has none of its own,
///  so a write takes Git's mode alone where this answers nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePermissionsOf = (file) => file.permissions;
/// ```
fn the_permissions_of(file: &CapturedFile) -> Option<u32> {
    return file.permissions;
}

/// The mode a written path carries when neither side names one.
pub(crate) fn plain_file_mode() -> String {
    return String::from(PLAIN_FILE_MODE);
}

/// What:
///  The worktree side of one captured path.
/// Why:
///  The layer's decision and what the report says of it are one answer,
///  and the decision is awaited
///  because the pass behind it awaits every Git start it makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function planWorktreeAwaiting(places, change, entry, state): Promise<[FileWrite, Note]>;
/// ```
pub(crate) async fn plan_worktree_awaiting(
    places: (&dyn GitRunner, &GitContext, &Path),
    change: &Change,
    entry: &CapturedPath,
    stale_short: Option<&str>,
) -> Result<(FileWrite, Note, Option<String>), CarryFailure> {
    let (runner, context, root) = places;
    if let Some(short) = stale_short {
        let why: &'static str = "it holds the content of an earlier commit";
        let mode: String = entry
            .worktree
            .as_ref()
            .map(|file| return file.mode.clone())
            .unwrap_or_else(plain_file_mode);
        let bits: Option<u32> = if change.exists_after() {
            None
        } else {
            entry.worktree.as_ref().and_then(the_permissions_of)
        };
        return match &entry.worktree {
            Some(file) => Ok((
                FileWrite::Bytes {
                    bytes: raw_bytes_awaiting(context, root, file.raw.as_str())
                        .await
                        .map_err(CarryFailure::Failed)?,
                    mode,
                    the_persons_bits: bits,
                },
                Note::KeptStale(why, String::from(short)),
                Some(file.blob.clone()),
            )),
            None => Ok((
                FileWrite::Remove,
                Note::KeptStale(why, String::from(short)),
                None,
            )),
        };
    }
    let layer: Layer = Layer {
        base: side(change, false),
        ours: entry.worktree.as_ref().map(side_of_file),
        theirs: side(change, true),
    };
    let decision: Decision = decide(runner, entry.path.as_slice(), &layer)
        .await
        .map_err(CarryFailure::Failed)?;
    // A write lands where Git's own update left the merge's entry,
    //  so the mode of the file there is the one Git's checkout gave it:
    //  the file system narrows a fresh `0666` or `0777` by the process's umask,
    //  exactly as it did for Git,
    //  and only the executable bits come from the mode the two layers end with
    //  (`SPEC.md`,
    //  "Carry edits forward").
    //  A path the merge deletes has nothing of Git's standing where the person's entry goes back,
    //  so their own permission bits are the only ones left to write.
    let mode: String = decision.mode.clone().unwrap_or_else(plain_file_mode);
    let the_persons_bits: Option<u32> = if change.exists_after() {
        None
    } else {
        entry.worktree.as_ref().and_then(the_permissions_of)
    };
    // What:
    //  Whether the person's index holds an entry of their own that the merge's side does not have.
    // Why:
    //  A staged entry is their work as their unsaved bytes are,
    //  and where the merge deletes the path the file that entry names must stand,
    //  or the index would hold a file the checkout does not have.
    //  The mode of a staged entry is part of it:
    //  `git add` writes the executable bit into the index,
    //  and the merge's own tree update removes the whole entry
    //  (`plan_index_awaiting`).
    let staged_of_their_own: bool = matches!(
        (&entry.index, side(change, false)),
        (Some(staged), Some(base)) if staged.mode != base.mode || staged.oid != base.oid
    );
    if !change.exists_after()
        && staged_of_their_own
        && let Some(file) = &entry.worktree
    {
        let bytes: Vec<u8> = raw_bytes_awaiting(context, root, file.raw.as_str())
            .await
            .map_err(CarryFailure::Failed)?;
        return Ok((
            FileWrite::Bytes {
                bytes,
                mode,
                the_persons_bits,
            },
            Note::Kept(MODIFY_DELETE),
            Some(file.blob.clone()),
        ));
    }
    return match decision.outcome {
        // Nothing of the person's is in this layer, so what Git's own update wrote at the path is what the path ends at,
        //  with the mode Git wrote it in. A permission bit a person set that Git does not record is theirs to see gone:
        //  real Git writes the merge's content over it, so this command writes nothing at all
        //  (`SPEC.md`, "Carry edits forward").
        Outcome::Merges => Ok((FileWrite::Leave, Note::None, None)),
        Outcome::Ours => match &entry.worktree {
            Some(file) => Ok((
                FileWrite::Bytes {
                    bytes: raw_bytes_awaiting(context, root, file.raw.as_str())
                        .await
                        .map_err(CarryFailure::Failed)?,
                    mode,
                    the_persons_bits,
                },
                Note::None,
                Some(file.blob.clone()),
            )),
            None => Ok((FileWrite::Remove, Note::None, None)),
        },
        Outcome::Merged {
            bytes,
            conflict,
            ..
        } => {
            let oid: String = write_layer_bytes(runner, bytes.as_slice())
                .await
                .map_err(CarryFailure::Failed)?;
            let form: Vec<u8> =
                file_form_awaiting(context, root, entry.path.as_slice(), oid.as_str())
                    .await
                    .map_err(CarryFailure::Failed)?;
            return Ok((
                FileWrite::Bytes {
                    bytes: form,
                    mode,
                    the_persons_bits,
                },
                if conflict {
                    Note::Conflict
                } else {
                    Note::Merged
                },
                Some(oid),
            ));
        }
        Outcome::Kept(why) => match &entry.worktree {
            Some(file) => Ok((
                FileWrite::Bytes {
                    bytes: raw_bytes_awaiting(context, root, file.raw.as_str())
                        .await
                        .map_err(CarryFailure::Failed)?,
                    mode,
                    the_persons_bits,
                },
                Note::Kept(why),
                Some(file.blob.clone()),
            )),
            None => Ok((FileWrite::Remove, Note::Kept(why), None)),
        },
        Outcome::Gone(why) => Ok((FileWrite::Remove, Note::Kept(why), None)),
    };
}

/// What:
///  The index side of one captured path.
/// Why:
///   A staged edit is a layer of its own:
/// it stays staged over the merged file when it merges,
/// and holds both sides when it does not.
///  The decision is awaited,
///  because the pass behind it awaits every Git start it makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function planIndexAwaiting(runner, context, root, change, entry): Promise<IndexWrite>;
/// ```
pub(crate) async fn plan_index_awaiting(
    runner: &dyn GitRunner,
    change: &Change,
    entry: &CapturedPath,
    stale: bool,
) -> Result<IndexWrite, CarryFailure> {
    let base: Option<Side> = side(change, false);
    let ours: Option<Side> = entry.index.as_ref().map(side_of_index);
    if let (Some(found), Some(person)) = (&base, &ours)
        && found.oid == person.oid
        && found.mode == person.mode
    {
        return Ok(IndexWrite::Leave);
    }
    if stale {
        return match &entry.index {
            Some(staged) => Ok(IndexWrite::Entry(staged.mode.clone(), staged.oid.clone())),
            None => Ok(IndexWrite::Leave),
        };
    }
    // Nothing of the person's is in this layer, so the merge's entry is the layer's own.
    if base.is_none() && ours.is_none() {
        return Ok(IndexWrite::Leave);
    }
    // What:
    //  A staged entry whose blob is the branch's own and whose mode is not stays staged.
    // Why:
    //  A mode is a record of Git's index,
    //  not the permission bits a person set on a worktree file:
    //  `git add` writes the executable bit into the entry,
    //  and the entry is a piece of their work as their staged bytes are.
    //  The merge's own tree update writes the entries of the paths it changes,
    //  so this layer gives theirs back:
    //  over the merge's object where the merge writes the path,
    //  and on their own entry where the merge deletes it
    //  (`SPEC.md`,
    //  "Carry edits forward").
    if let (Some(found), Some(person)) = (&base, &ours)
        && found.oid == person.oid
        && found.mode != person.mode
        && side(change, true).is_none()
    {
        return Ok(IndexWrite::Entry(person.mode.clone(), person.oid.clone()));
    }
    let layer: Layer = Layer {
        base,
        ours: ours.clone(),
        theirs: side(change, true),
    };
    let decision: Decision = decide(runner, entry.path.as_slice(), &layer)
        .await
        .map_err(CarryFailure::Failed)?;
    let mode: String = decision.mode.clone().unwrap_or_else(plain_file_mode);
    return match decision.outcome {
        // A staged mode of the person's stays staged over the merge's own object, as their staged bytes do.
        Outcome::Merges => match side(change, true) {
            Some(merge) if merge.mode != mode => Ok(IndexWrite::Entry(mode, merge.oid.clone())),
            _ => Ok(IndexWrite::Leave),
        },
        Outcome::Ours | Outcome::Kept(_) => match &entry.index {
            Some(staged) => Ok(IndexWrite::Entry(staged.mode.clone(), staged.oid.clone())),
            None => Ok(IndexWrite::Remove),
        },
        Outcome::Merged {
            bytes,
            ..
        } => {
            let oid: String = write_layer_bytes(runner, bytes.as_slice())
                .await
                .map_err(CarryFailure::Failed)?;
            Ok(IndexWrite::Entry(mode, oid))
        }
        Outcome::Gone(_) => Ok(IndexWrite::Remove),
    };
}

/// The side a captured worktree file is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sideOfFile = (file: CapturedFile): Side => ({ mode: file.mode, oid: file.blob });
/// ```
pub(crate) fn side_of_file(file: &CapturedFile) -> Side {
    return Side {
        mode: file.mode.clone(),
        oid: file.blob.clone(),
    };
}

/// The side a captured index entry is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sideOfIndex = (staged: CapturedIndex): Side => ({ mode: staged.mode, oid: staged.oid });
/// ```
pub(crate) fn side_of_index(staged: &CapturedIndex) -> Side {
    return Side {
        mode: staged.mode.clone(),
        oid: staged.oid.clone(),
    };
}

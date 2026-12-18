//! What:
//!  The arm a two-force removal is answered by before its plan:
//!  every refusal this command's own reads can prove,
//!  the holders of the command's own mount namespace that keep the clone from unmounting,
//!  the ones force may end in place,
//!  and the ones this command may not end,
//!  named with the line a person runs again.
//! Why:
//!  A shell standing in a clone keeps that clone's unmount refused with `EBUSY`,
//!  and the owner's answer of 2026-11-30 puts the ending of such a holder before the plan:
//!  "the removal ends a process that holds the clone through its working directory,
//!  an open file,
//!  its executable or a mapped file,
//!  so that the unmount can succeed"
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "The order of a two-force removal (issue 6793)").
//!  The same answer's "Refuse first" puts every refusal that a read can prove before the first ending,
//!  and the session's two placements of it put the read before a person's lock is answered
//!  and the endings after the last refusal the removal can make from a read,
//!  so this file answers twice:
//!  `the_read_and_its_refusals_before_the_locks_answer` weighs every holder and refuses the ones this command
//!  may not end,
//!  and `the_endings_after_the_last_refusal` weighs the same rows again and ends what they pass,
//!  and a removal with one holder it may end and one it may not ends nothing.
//!  The owner's answer of 2026-12-02 replaces the hand-over this place would have made:
//!  a holder that is this command's own session leader,
//!  one of its ancestors,
//!  or a task of the unit that asked is refused by name,
//!  with the line a person runs again from outside the worktree,
//!  and nothing is handed to another program at this place
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "A two-force removal stops and names its own shell").
//!  Nothing here writes a file,
//!  unmounts anything or starts a child:
//!  every signal travels through the stage's own pin,
//!  the state every refusal names is the one it leaves,
//!  and a removal that nothing holds pays the read and goes on.
//!  A read of the holder scan this account could not finish refuses nothing here:
//!  by the owner's answer of 2026-12-01,
//!  no unfinished read of the scan stops a two-force removal,
//!  which ends the holders it saw and goes on,
//!  and the report prints how many reads were unfinished.
//!  A process this command could not look into is not that answer either:
//!  it is named in a line of its own,
//!  because a process nobody could look into is no process proved to hold nothing
//!  (the shape issue 6821 gave a task the act could not weigh).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! theReadAndItsRefusalsBeforeTheLocksAnswer({ slot, dataset, holders, ownNamespace, ownMounts, recordsRoot, nonce, line, window, namespaces });   // throws
//! const made = theEndingsAfterTheLastRefusal({ slot, dataset, holders, ownNamespace, ownMounts, recordsRoot, nonce, line, window, namespaces }, sleep);   // throws
//! made.lines;   // the lines of the reads it could not make and of the endings it made
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    AHolderTheScanNamed,
    TheEndingsItMade,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_chain_walk::{
    ABorrowedProcessRecordRead,
    AProcessRecordRead,
    AProcessRecordReader,
    CallerChain,
    ChainRefusal,
    walk_the_caller_chain_checked,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::{
    CallerIdentity,
    the_requester_of_this_process,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::TimeoutWindow;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::TheNeverEndSet;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_in_the_commands_namespace::the_path_holders_the_commands_namespace_has;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_the_command_ends::{
    TheHoldersTheCommandEndsBeforeThePlan,
    TheWeighingThisReadMade,
    the_endings_of_the_weighed_holders,
    the_holders_this_command_may_end,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_the_commands_namespace_has::{
    APathHolderTheCommandsNamespaceHas,
    TheCommandsOwnNamespace,
    ThePathHoldersTheCommandSees,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::WhatTheRemovalHasChanged;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusals_before_the_clone_leaves_its_slot::{
    TheCommandOwnRead,
    TheReadBeforeTheUnmount,
    the_refusals_of_one_read,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_sentences_of_a_stop_before_the_plan::a_holder_could_not_be_weighed;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::AHolderNamespacesTasks;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_unit_a_two_force_removal_reads::TheCommandOwnLine;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  Everything the arm is asked before the plan:
///  the slot and the clone its sentences name,
///  the rows the removal's own scan named,
///  the mounts of the clone in this command's own namespace,
///  the request the lines of its endings carry,
///  the two answers of the command's own control-group file,
///  the tree the kernel's records are read under,
///  and the wait its signal stage keeps.
/// Why:
///  The scan's rows and its own mounts come from one scan of one clone,
///  and the command's own control-group answers are read once,
///  so no sentence of this arm can describe another clone or another command;
///  the request and the records root are stated by a caller,
///  because the plan's own nonce does not exist before the plan and a control reads a fixture tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheQuestionTheArmIsAsked = { slot; dataset; holders; ownNamespace; ownMounts; changed; recordsRoot; nonce; line; window; namespaces };
/// ```
pub(crate) struct TheQuestionTheArmIsAsked<'a> {
    /// The slot the removal is about,
    /// which every refusal and every line names.
    pub(crate) slot: &'a str,
    /// The clone's dataset name,
    /// which the `blocker-ended` line repeats.
    pub(crate) dataset: &'a str,
    /// One entry per holder namespace the removal's own scan found.
    pub(crate) holders: &'a [AHolderTheScanNamed],
    /// The mount namespace this command runs in,
    /// as that scan read it,
    /// or nothing when that read could not be made.
    pub(crate) own_namespace: Option<&'a str>,
    /// Every mount of the clone in that namespace.
    pub(crate) own_mounts: &'a [AHeldMount],
    /// What the removal had already changed when it asked this position,
    /// which every refusal it makes names.
    pub(crate) changed: WhatTheRemovalHasChanged,
    /// The tree the kernel's process records are read under,
    /// which a release names as `/proc` and a control states.
    pub(crate) records_root: &'a Path,
    /// The request the lines of these endings carry,
    /// which this act makes for itself because the plan's own does not exist yet.
    pub(crate) nonce: &'a RequestNonce,
    /// The two answers of the command's own control-group file,
    /// which the refusals and the never-end set are both measured from.
    pub(crate) line: &'a TheCommandOwnLine,
    /// The wait the signal stage keeps between a signal and its look.
    pub(crate) window: TimeoutWindow,
    /// The reads of a holder namespace's tasks,
    /// which a release answers from the kernel and a control states.
    pub(crate) namespaces: &'a dyn AHolderNamespacesTasks,
}

/// What:
///  What one read of this command's own mount namespace answered:
///  nothing to read at all,
///  nothing of that namespace holding the clone,
///  or the holders with the reads and the set that decide what may be done with each.
/// Why:
///  The two positions of one removal read the same rows,
///  and three answers keep them apart:
///  a removal whose clone stands in no mount of its own pays no pass over the process table,
///  a read that found no holder answers only the lines of the processes it could not look into,
///  and a read that found one answers everything the weighing needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheReadOfTheCommandsOwnHolders = { kind: 'nothing-to-read' } | { kind: 'nothing-holds'; blind: string[] } | { kind: 'holds'; seen };
/// ```
pub(super) enum TheReadOfTheCommandsOwnHolders<'a> {
    ///  No mount of the clone stands in this command's own namespace,
    ///  or the command cannot name that namespace,
    ///  so no process of it can reach the clone by a path.
    NothingToRead,
    ///  The namespace holds the clone and no task of it does,
    ///  with the lines of the tasks this account could not look into.
    NothingHolds(Vec<String>),
    ///  The holders of the namespace,
    ///  with the reads and the set that decide what may be done with each,
    ///  and the lines of the tasks this account could not look into.
    Holds {
        ///  The lines of the tasks this account could not look into,
        ///  which no holder's ending speaks for.
        blind: Vec<String>,
        ///  The holders and the reads that decide what may be done with each.
        ///  The field is a `Box<TheHoldersThisReadSees<'a>>` rather than a bare value.
        ///  Its siblings an `Rc` and an `Arc` would share it,
        ///  and this read shares it with nobody;
        ///  the value is larger than the enum's other two variants,
        ///  and it is moved once from this answer to its caller,
        ///  so one heap move keeps the enum small.
        seen: Box<TheHoldersThisReadSees<'a>>,
    },
}

/// What:
///  The holders of the command's own mount namespace,
///  the process that asked,
///  the walk from it to the first process,
///  and the two halves of the processes a removal never ends.
/// Why:
///  The weighing refuses a holder the set spares and refuses one the command may not end,
///  so these five values are what its two answers are made of,
///  and one value keeps a caller from pairing one read's holders with another command's set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersThisReadSees = { namespace; mounts; holders; requester; chain; set };
/// ```
pub(super) struct TheHoldersThisReadSees<'a> {
    ///  The mount namespace's kernel identity,
    ///  such as `mnt:[4026532001]`,
    ///  which every line about an ending names.
    pub(super) namespace: &'a str,
    ///  Every mount the command's own namespace keeps the clone at.
    pub(super) mounts: &'a [AHeldMount],
    ///  One row per holder round C1's read answered for this clone.
    pub(super) holders: Vec<APathHolderTheCommandsNamespaceHas>,
    ///  The process that asks,
    ///  whose pin is the authority of every signal.
    pub(super) requester: CallerIdentity,
    ///  The walk from the command to the first process.
    pub(super) chain: CallerChain,
    ///  The two halves of the processes a removal spares.
    pub(super) set: TheNeverEndSet,
}

/// What:
///  Read the holders of this command's own mount namespace,
///  and answer which of the three states the read found.
/// Why:
///  The refusals a read of the command's own file and unit can make are made by the caller first,
///  because a way in that stops there pays no pass over the process table;
///  this read is the one the two positions share,
///  so a removal reads the process table and the walk once per position and no more.
///
/// # Throws The arm's own sentence for a walk or a requester this command could not prove
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = theHoldersTheReadSees({ question, own, read });   // throws AHolderItCannotEnd
/// ```
pub(super) fn the_holders_the_read_sees<'a>(
    question: &TheQuestionTheArmIsAsked<'a>,
    own: &TheCommandOwnRead,
    read: &dyn AProcessRecordRead,
) -> Result<TheReadOfTheCommandsOwnHolders<'a>, AHolderItCannotEnd> {
    // What: nothing to read at all, for a removal whose clone is not mounted in this command's own namespace.
    // Why:  a path holder is a process whose path lies under one of those mounts, so a namespace with none holds no
    //  such holder, and a removal that resumed after the clone left its slot pays no pass over the process table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ownMounts.length === 0) return { kind: 'nothing-to-read' };
    // ```
    if question.own_mounts.is_empty() {
        return Ok(TheReadOfTheCommandsOwnHolders::NothingToRead);
    }
    // What: the mount namespace this command runs in, which the scan named, or nothing to read.
    // Why:  a holder of the command's own namespace is a process of that namespace, so a command that cannot name its
    //  own namespace proves nothing about one and ends none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownNamespace = question.ownNamespace; if (ownNamespace === undefined) return { kind: 'nothing-to-read' };
    // ```
    let Some(namespace) = question.own_namespace else {
        return Ok(TheReadOfTheCommandsOwnHolders::NothingToRead);
    };
    // What: the clone's mount points in this command's own namespace, which a holder of it reaches.
    // Why:  a path holder is found by a path under one of these, and a namespace's identity alone would name no folder
    //  a person recognizes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mountPoints = ownMounts.map((mount) => mount.mountPoint);
    // ```
    let mut mount_points: Vec<PathBuf> = Vec::with_capacity(question.own_mounts.len());
    for mount in question.own_mounts {
        mount_points.push(mount.mount_point.clone());
    }
    // What: the holders of the command's own mount namespace, and the reads of them this account could not make.
    // Why:  these are the processes that keep this clone's unmount refused with `EBUSY`, and no read of the other
    //  namespaces names them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = thePathHoldersTheCommandsNamespaceHas({ recordsRoot, namespace, mountPoints });
    // ```
    let seen: ThePathHoldersTheCommandSees =
        the_path_holders_the_commands_namespace_has(&TheCommandsOwnNamespace {
            records_root: question.records_root,
            namespace,
            mount_points: mount_points.as_slice(),
        });
    // What: the read's own rows, held where the answered rows can borrow them.
    // Why:  the rows a read answered travel to the caller while this stack frame ends, so the value that holds them
    //  stands in the caller's own call and the answered rows borrow it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = seen.holders;
    // ```
    if seen.holders.is_empty() {
        // What: nothing of this command's own namespace holds the clone, so nothing is signalled and the answer is the
        //       lines of the processes this read could not look into.
        // Why:  a removal that nothing holds starts no child and ends nothing, and a line for an ending it never made
        //  would claim one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'nothing-holds', blind: seen.blind };
        // ```
        return Ok(TheReadOfTheCommandsOwnHolders::NothingHolds(seen.blind));
    }
    // SAFETY: `getpid` takes no argument and reads one number.
    let mine: i32 = unsafe { libc::getpid() };
    // What: the request this act answers in its own lines, and the walk from this command to the first process.
    // Why:  the pin of the requester is the authority of every signal, and the walk names the session leader and every
    //  ancestor by number and start time, which is what tells a holder this command may not end from one it may.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const requester = theRequesterOfThisProcess(nonce, recordsRoot, getpid());   // throws
    // const chain = walkTheCallerChain(read, requester);   // throws
    // ```
    let requester =
        match the_requester_of_this_process(question.nonce.clone(), question.records_root, mine) {
            Ok(requester) => requester,
            Err(refusal) => {
                return Err(AHolderItCannotEnd {
                    said: a_holder_could_not_be_weighed(
                        question.slot,
                        refusal.to_string().as_str(),
                        question.changed,
                    ),
                });
            }
        };
    let chain: CallerChain = match walk_the_caller_chain_checked(
        ABorrowedProcessRecordRead {
            read,
        },
        &requester,
    ) {
        Ok(chain) => chain,
        Err(refusal) => {
            return Err(AHolderItCannotEnd {
                said: a_holder_could_not_be_weighed(
                    question.slot,
                    the_words_of_a_chain_refusal(&refusal).as_str(),
                    question.changed,
                ),
            });
        }
    };
    // What: the two halves of the processes a removal never ends, read from the command's own record and unit.
    // Why:  the walk's own record of this command is the set's first half, and the unit and control group this read of
    //  the command's own file answered are its other two, so no read is made twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const set = TheNeverEndSet.of(chain.caller, own.unit, own.ownGroup);
    // ```
    let set: TheNeverEndSet = TheNeverEndSet::of(
        chain.caller.clone(),
        own.unit.clone(),
        own.own_group.clone(),
    );
    // What: the answered rows as the one heap value the caller reads, so the enum that carries them stays small.
    // Why:  the value is moved once from this answer to its caller and shared with nobody.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = { namespace, mounts, holders, requester, chain, set };
    // ```
    let held: Box<TheHoldersThisReadSees<'_>> = Box::new(TheHoldersThisReadSees {
        namespace,
        mounts: question.own_mounts,
        holders: seen.holders,
        requester,
        chain,
        set,
    });
    return Ok(TheReadOfTheCommandsOwnHolders::Holds {
        blind: seen.blind,
        seen: held,
    });
}

/// What:
///  The weighing's own question over the holders this read found:
///  the slot and the clone its sentences name,
///  the rows,
///  the request and the process that asks,
///  the walk and the set,
///  the tree the records are read under,
///  and the two reads the weighing makes.
/// Why:
///  Both positions weigh over one question,
///  so a refusal either of them makes is the same sentence over the same state,
///  and the request built here is a borrow of the read the caller already made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = theRequestOver({ question, read, seen });
/// ```
pub(super) fn the_request_over<'a>(
    question: &TheQuestionTheArmIsAsked<'a>,
    read: &'a dyn AProcessRecordRead,
    seen: &'a TheHoldersThisReadSees<'a>,
) -> TheHoldersTheCommandEndsBeforeThePlan<'a> {
    return TheHoldersTheCommandEndsBeforeThePlan {
        slot: question.slot,
        dataset: question.dataset,
        namespace: seen.namespace,
        mounts: seen.mounts,
        holders: seen.holders.as_slice(),
        requester: &seen.requester,
        records_root: question.records_root,
        window: question.window,
        read,
        namespaces: question.namespaces,
        chain: &seen.chain,
        set: &seen.set,
        changed: question.changed,
    };
}

/// What:
///  Make every refusal this command's own reads can prove,
///  and end nothing.
/// Why:
///  This is the first of the two positions a two-force removal asks the arm at:
///  it stands before the deletion of a person's lock,
///  so a refusal here leaves that lock where the person wrote it,
///  and it signals nothing because the state a person walks away from is every process alive.
///  It weighs the holders the read found with the same function the endings position weighs them with,
///  so a holder either position refuses is refused at both.
///
/// # Throws
/// The arm's own sentence for a read that refuses,
/// and the sentence of a holder this command may not end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theReadAndItsRefusalsBeforeTheLocksAnswer(question);   // throws AHolderItCannotEnd
/// ```
pub(crate) fn the_read_and_its_refusals_before_the_locks_answer(
    question: &TheQuestionTheArmIsAsked<'_>
) -> Result<(), AHolderItCannotEnd> {
    // What: one reader of the machine's process records, which every read below asks by number.
    // Why:  one reader serves the refusals, the walk to the first process and the weighing of the holders,
    //  so a control plants one and the release reads the kernel's own tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = (pid: number) => readProcessRecord(recordsRoot, pid);
    // ```
    let read: AProcessRecordReader<'_> = AProcessRecordReader {
        records_root: question.records_root,
    };
    // What: every refusal this command's own reads can prove, and the two halves of the never-end set they left.
    // Why:  these refusals come before any holder is weighed, so a command the manager started with no unit in its
    //  line stops here with nothing ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = theRefusalsOfOneRead({ slot, holders, recordsRoot }, read, namespaces, line);
    // ```
    let own: TheCommandOwnRead = the_refusals_of_one_read(
        &TheReadBeforeTheUnmount {
            slot: question.slot,
            holders: question.holders,
            records_root: question.records_root,
            changed: question.changed,
        },
        &read,
        question.namespaces,
        question.line,
    )?;
    let read_of: TheReadOfTheCommandsOwnHolders<'_> =
        the_holders_the_read_sees(question, &own, &read)?;
    let TheReadOfTheCommandsOwnHolders::Holds {
        seen: the_holders,
        ..
    } = read_of
    else {
        return Ok(());
    };
    let request: TheHoldersTheCommandEndsBeforeThePlan<'_> =
        the_request_over(question, &read, &the_holders);
    // What: the weighing alone, whose refusals are the whole answer of this position.
    // Why:  this position signals nothing, so the rows it weighed travel nowhere;
    //  the position that ends weighs the same rows again from their own records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theHoldersThisCommandMayEnd(request);   // throws
    // ```
    let _weighed: TheWeighingThisReadMade = the_holders_this_command_may_end(&request)?;
    return Ok(());
}

/// What:
///  Make every refusal this command's own reads can prove,
///  read the holders of its own mount namespace,
///  and end in place the ones force may end,
///  answering the lines the removal's report prints.
/// Why:
///  This is the second of the two positions a two-force removal asks the arm at:
///  it stands after the last refusal the removal can make from a read and before the unmount,
///  and the signals come after its own weighing of the same rows the first position read.
///  It weighs them again from their own records,
///  so a holder the first position refused by name is refused here too and never ended,
///  a holder that went in between is no holder now and leaves no line,
///  and a holder whose record or control-group line this account may not read now is named and not signalled.
///  A holder that command may not end is refused by name with the line to run again,
///  because the owner's answer of 2026-12-02 hands nothing to another program at this place.
///
/// # Throws
/// The arm's own sentence for a read that refuses,
/// and the sentence of a holder this command may not end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = theEndingsAfterTheLastRefusal(question, sleep);   // throws AHolderItCannotEnd
/// ```
pub(crate) fn the_endings_after_the_last_refusal(
    question: &TheQuestionTheArmIsAsked<'_>,
    wait: &mut dyn FnMut(Duration),
) -> Result<TheEndingsItMade, AHolderItCannotEnd> {
    // What: one reader of the machine's process records, which every read below asks by number.
    // Why:  this position is the one that signals, so the requester's own record and every holder's are read from the
    //  same tree a control plants and the release answers with the kernel's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = (pid: number) => readProcessRecord(recordsRoot, pid);
    // ```
    let read: AProcessRecordReader<'_> = AProcessRecordReader {
        records_root: question.records_root,
    };
    // What: every refusal this command's own reads can prove, made again at this position.
    // Why:  a command's own control-group line or a holder's record can change between the two positions, and the
    //  state the signals are made in has to be the state this read answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = theRefusalsOfOneRead({ slot, holders, recordsRoot }, read, namespaces, line);
    // ```
    let own: TheCommandOwnRead = the_refusals_of_one_read(
        &TheReadBeforeTheUnmount {
            slot: question.slot,
            holders: question.holders,
            records_root: question.records_root,
            changed: question.changed,
        },
        &read,
        question.namespaces,
        question.line,
    )?;
    let read_of: TheReadOfTheCommandsOwnHolders<'_> =
        the_holders_the_read_sees(question, &own, &read)?;
    // What: the lines of the processes this read could not look into, which stand before the lines of the endings.
    // Why:  a process nobody could look into may be the one that still holds the clone, so a person reads what was
    //  passed over before what was done, which is the order the act after the plan prints the same two lists in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blind = seen.kind === 'nothing-holds' ? seen.blind : [];
    // ```
    let (blind, the_holders) = match read_of {
        TheReadOfTheCommandsOwnHolders::NothingToRead => return Ok(TheEndingsItMade::default()),
        TheReadOfTheCommandsOwnHolders::NothingHolds(blind) => {
            return Ok(TheEndingsItMade {
                lines: blind,
            });
        }
        TheReadOfTheCommandsOwnHolders::Holds {
            blind,
            seen,
        } => (blind, seen),
    };
    let request: TheHoldersTheCommandEndsBeforeThePlan<'_> =
        the_request_over(question, &read, &the_holders);
    let made: Result<TheEndingsItMade, AHolderItCannotEnd> =
        match the_holders_this_command_may_end(&request) {
            Ok(weighing) => the_endings_of_the_weighed_holders(&request, weighing, wait),
            Err(refusal) => Err(refusal),
        };
    return match made {
        Ok(ended) => Ok(TheEndingsItMade {
            lines: the_reads_it_could_not_make_and_then_the_endings(blind, ended.lines),
        }),
        Err(refusal) => Err(the_refusal_with_the_reads_it_could_not_make(blind, refusal)),
    };
}

/// What:
///  The words a person reads for the walk from this command to the first process that could not be proved.
/// Why:
///  The refusal the walk answers is an enum of this crate's own,
///  and its debug form names a variant and its fields,
///  which is no word a person can act on:
///  the sentence has to say which process or which step could not be proved,
///  and every cause is a different next act.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = { 'caller-gone': '...', 'blind': `the record of process ${refusal.pid} could not be read`, ... }[refusal.kind];
/// ```
fn the_words_of_a_chain_refusal(refusal: &ChainRefusal) -> String {
    return match refusal {
        ChainRefusal::CallerGone => String::from(
            "the process that asked for this removal has gone, or its number now names another process",
        ),
        ChainRefusal::ParentGone => String::from(
            "a process the one that asked was started from has gone, or its number now names another process",
        ),
        ChainRefusal::ParentChanged {
            recorded,
            found,
        } => format!(
            "the process {found} is recorded as the one that asked, where the walk first read {recorded}"
        ),
        ChainRefusal::StartOrder {
            child,
            child_started,
            parent_started,
        } => format!(
            "process {child}, which the walk read at {child_started}, records a parent it cannot have been started before, at {parent_started}"
        ),
        ChainRefusal::Blind {
            pid,
        } => format!("the record of process {pid} could not be read"),
        ChainRefusal::TooDeep => String::from(
            "the line of parents this command was started from is longer than this removal can walk",
        ),
    };
}

/// What:
///  The lines of the processes this arm could not look into,
///  and then the lines of the endings it made.
/// Why:
///  A process nobody could look into is no process proved to hold nothing,
///  so a person reads what was passed over before what was done,
///  which is the order the act after the plan prints the same two lists in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = [...blind, ...endings];
/// ```
fn the_reads_it_could_not_make_and_then_the_endings(
    blind: Vec<String>,
    endings: Vec<String>,
) -> Vec<String> {
    let mut lines: Vec<String> = blind;
    lines.extend(endings);
    return lines;
}

/// What:
///  One refusal of this arm,
///  with the lines of the processes it could not look into in front of it.
/// Why:
///  A refusal says nothing was ended,
///  and a process nobody could look into may be the one that still holds the clone,
///  so its line stands before the sentence rather than being dropped with the endings the arm did not make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return blind.length === 0 ? refusal : { said: [...blind, refusal.said].join('\n') };
/// ```
fn the_refusal_with_the_reads_it_could_not_make(
    blind: Vec<String>,
    refusal: AHolderItCannotEnd,
) -> AHolderItCannotEnd {
    if blind.is_empty() {
        return refusal;
    }
    let mut lines: Vec<String> = blind;
    lines.push(refusal.said);
    return AHolderItCannotEnd {
        said: lines.join("\n"),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_holders_the_arm_ends_before_the_plan_tests.rs"]
mod tests;

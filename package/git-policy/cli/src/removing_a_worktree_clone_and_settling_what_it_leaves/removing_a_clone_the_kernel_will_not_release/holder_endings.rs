//! What:
//!  What this build may do to each kind of holder,
//!  the round that showed the ending works,
//!  and the arm still owed where no round shows it.
//! Why:
//!  Plan step 17 builds the ending "once the owed measurement shows it works",
//!  so a kind whose ending the probe rounds and this round's guest arm do not
//!  show carries the ending the accepted answer gives it,
//!  with the row saying no round shows it and naming the arm still owed
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  "Step 17",
//!  and `doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "Who ends each kind of holder").
//!  The waits the act needs have values
//!  (`forced_arm_numbers.rs`),
//!  and the table has one caller of its own,
//!  which asks it for each holder a two-force removal met
//!  (`the_holders_a_force_ends.rs`).
//!  A person's two-force command reaches that caller,
//!  so the table is asked for real,
//!  and a kind whose ending is the blockers' end is ended through `blocker_end.rs`:
//!  this build ends a holder of every kind the act's own weighing names,
//!  which is the same-account kind,
//!  another account's,
//!  and the locked kind,
//!  and it reads the lock to tell the third
//!  (`namespace_owner.rs`,
//!  which `the_tasks_the_act_weighs.rs` asks through `is_locked`).
//!  Every answer here names its evidence in one constant beside it,
//!  so a reader can see which sentence of which log the ending rests on,
//!  and a row whose evidence is a stand-in says so rather than calling it the thing itself.
//!  The two kinds only another account's privilege reaches,
//!  a task of another account and a task of a unit,
//!  take one mechanism in `blocker_end.rs`:
//!  the request names each holder by its number,
//!  its start time and its kind,
//!  the pin is taken before any signal,
//!  and `SIGTERM`,
//!  the wait and `SIGKILL` follow through the descriptor alone.
//!  Two host controls show that mechanism,
//!  over children this account started in place of such tasks,
//!  and a command reaches it:
//!  the act's own caller asks this stage for every holder the table ends by ending its blockers,
//!  so what its rows record is what those controls showed and what a two-force removal does.
//!  The table is data rather than prose so that the wrap-level code has one
//!  place to ask,
//!  and a round that measures a new kind changes one row.
//!  A locked holder takes one of two routes,
//!  and the owner's answers give each its own:
//!  a service unit of the account's own user manager is stopped through that
//!  manager and the removal goes on
//!  (`a_locked_holders_own_unit.rs` is the read that tells the two apart),
//!  and every other locked holder has its tasks ended by the signal stage,
//!  which frees the copy with the namespace
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  the question headed "a locked mount namespace holds the copy").
//!  The two are two rows rather than one,
//!  because a person's next step differs:
//!  one is a stop the manager makes,
//!  and the other is every task that holds a copy no unmount reaches.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ending = endingOf('path-holder'); ending.kind; ending.evidence;
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;

/// What:
///  One kind of holder this machine produces.
/// Why:
///  The design names five kinds and a sixth,
///  and each is told by what holds the clone rather than by which account owns
///  it,
///  because the ending is the same for two kinds that hold it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HolderKind = 'session-task' | 'other-account-task' | 'unit-task' | 'taskless-namespace' | 'path-holder' | 'locked-holder';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HolderKind {
    /// The same account,
    /// in another session:
    /// a leftover agent shell or a build job.
    SessionTask,
    /// Another account's process.
    OtherAccountTask,
    /// A task of a unit the caller cannot signal itself.
    UnitTask,
    /// A mount namespace whose tasks are gone,
    /// which only a namespace handle or `listns` reaches.
    TasklessNamespace,
    /// A task with a working directory,
    /// open descriptor,
    /// executable,
    /// mapping or root inside the clone,
    /// which holds the clone without mounting it.
    PathHolder,
    /// A holder whose mount namespace is owned by a user namespace of its own,
    /// so the kernel locked its copy,
    /// and which is no service unit of this account's own user manager,
    /// so no manager can stop it and its tasks are what frees the copy.
    LockedHolder,
    /// A locked holder whose tasks are a service unit of this account's own user manager,
    /// which that manager's stop ends.
    LockedUnitHolder,
}

impl HolderKind {
    /// The word a report names the kind by.
    pub fn word(self) -> &'static str {
        return match self {
            HolderKind::SessionTask => "session-task",
            HolderKind::OtherAccountTask => "other-account-task",
            HolderKind::UnitTask => "unit-task",
            HolderKind::TasklessNamespace => "taskless-namespace",
            HolderKind::PathHolder => "path-holder",
            HolderKind::LockedHolder => "locked-holder",
            HolderKind::LockedUnitHolder => "locked-unit-holder",
        };
    }
}

/// What:
///  What the act does with one kind of holder.
/// Why:
///  The endings are the design's,
///  and a refusal is the answer where an accepted rule names one for a kind.
///  No row here refuses a kind for want of an arm:
///  the ending the decision gives a kind stays on its row while the arm that shows it is owed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ending = { kind: 'end-blockers' | 'unmount-in-place' | 'move-then-unmount' } | { kind: 'refuse'; word };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Ending {
    /// `SIGTERM`,
    /// a wait,
    /// then `SIGKILL` to every blocker,
    /// and the host's own unmount afterwards.
    EndBlockersThenUnmount,
    /// Way 8:
    /// unmount the copy in place by the recorded handle,
    /// changing no sharing.
    UnmountInPlaceByHandle,
    /// Way 7:
    /// make the copy's parent a slave,
    /// move the copy onto a short-lived directory and unmount it there.
    MakeTheParentASlaveThenMoveAndUnmount,
    /// Stop the service unit of this account's own user manager whose tasks hold
    /// the copy,
    /// wait for its control group and namespace to go,
    /// and then take the copy out of the namespaces that are left.
    /// Where the stop was refused,
    /// a task is still in the unit's control group at `T_stop`,
    /// or the unit is active again,
    /// its tasks are ended through the signal stage before the copy is taken
    /// out
    /// (`the_units_tasks_ended_where_the_stop_did_not.rs`).
    StopTheAccountsOwnUnitThenGoOn,
    /// Enter the namespace and take its copy out,
    /// with no signal sent at all,
    /// because this kind of holder has no task to signal.
    EnterAndTakeTheCopyOut,
    /// Refuse,
    /// naming the reason,
    /// which is the answer where an accepted rule names one for the kind.
    /// No row of this table answers with it:
    /// a kind whose ending no round shows keeps that ending and names the arm still owed.
    Refuse(RefusalWord),
}

/// What:
///  One row of the table:
///  the kind,
///  what the act does,
///  the round that showed it,
///  and the arm still owed for it.
/// Why:
///  A reader of a report asks "measured where",
///  and a later round that runs the
///  owed arm replaces one row rather than rewriting the prose around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KindEvidence = { kind; ending; shownBy: string; owedArm: string };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KindEvidence {
    /// The kind.
    pub kind: HolderKind,
    /// What the act does with it.
    pub ending: Ending,
    /// The round and the lines that showed it,
    /// or the reason no round shows it.
    pub shown_by: &'static str,
    /// The arm that would settle what is still open,
    /// or an empty text where nothing is.
    pub owed_arm: &'static str,
}

/// The evidence this round's guest arm recorded for a path holder:
/// the control refused `dataset is busy` with the holder alive,
/// the end sent `SIGTERM` to the holder's group and it exited,
/// the host's unmount was accepted,
/// and the head destroy answered `gone`,
/// with the caller's session's other job alive throughout.
pub const PATH_HOLDER_SHOWN_BY: &str = "this round's guest arm, phases path-holder-terminated and path-holder-killed: the control refused, the end emptied the slot and the head destroy answered gone, with the caller's session's other job alive";

/// The evidence for a same-account task of another session that holds the clone,
/// and the two shapes it does not cover.
pub const OTHER_SESSION_SHOWN_BY: &str = "this round's guest arm, phases path-holder-terminated and path-holder-killed: a working directory inside the mounted clone, in a session of its own, was asked out and killed, and the host's unmount and the head destroy then answered gone";

/// The evidence a task of another account's own kind has:
/// the two-forces design's fourth round ran the request that ends such a task,
/// against one holder of this kind.
/// What it rests on:
///  the control named `a_request_ends_a_task_of_another_account` in `blocker_end_tests.rs`,
///  over a child this account started,
///  because no control may signal a task it did not start.
///  The task is a stand-in for another account's,
///  and the row's owed arm says what would settle the kind itself.
pub const OTHER_ACCOUNT_SHOWN_BY: &str = "this round's host control `a_request_ends_a_task_of_another_account`: the request named one holder of this kind, the pin was taken before any signal, and the `SIGTERM` through the descriptor ended the task after the ask; the task was a child this account started in place of another account's, because no control may signal a task it did not start";

/// The evidence a unit's task has:
/// the same round ran the same request against one holder of this kind,
/// and the holder ignored the ask,
/// so the row records the wait's other end.
/// What it rests on:
///  the control named `a_request_kills_a_task_of_a_unit_that_ignores_the_ask` in `blocker_end_tests.rs`,
///  over a child this account started,
///  with no manager asked for anything.
pub const UNIT_TASK_SHOWN_BY: &str = "this round's host control `a_request_kills_a_task_of_a_unit_that_ignores_the_ask`: the request named one holder of this kind, its pinned `SIGTERM` was ignored, and the wait ended with the `SIGKILL` that ended it; the task was a child this account started in place of a unit's, and no manager was asked for anything";

/// The evidence a real task of either kind is still owed:
/// every control of this round ends a child of this account,
/// so neither kind has been ended where its own privilege is what the pin needs.
pub const OTHER_ACCOUNT_OWED: &str = "the arm that runs the request against a real task of another account and a real task of a system unit in a guest, which round 10 runs: this round's controls stand a child of this account in for each, and no command reaches the request yet";

/// The evidence for way 8:
/// the unmount by the recorded handle inside the holder's namespace left the
/// host's own copy standing and the destroy answered `gone`,
/// across the probe rounds' handle arms and this round's guest arm.
pub const IN_PLACE_SHOWN_BY: &str = "this round's guest arm, phase namespace-way8-repaired: the holder's copy went, the host's copy stayed and the head destroy answered gone; the probe rounds' T0-5a, T0-5c and Z1-1 show the same unmount by the handle on 6.8 and on 7.3 over ZFS";

/// The evidence for way 7:
/// the parent made a slave,
/// the copy moved onto a directory in the checkout,
/// unmounted at the destination and the directory removed,
/// with the host's copy standing and the destroy answering `gone`.
pub const MOVE_SHOWN_BY: &str = "this round's guest arm, phases namespace-way7-repaired and namespace-way7-shared: the move and the unmount at the destination were accepted, the host's copy stayed and the head destroy answered gone; the probe rounds' T0-3 and T0-7 show the slave change and the move";

/// Why the locked holder's ending is the one the owner's answer chose:
/// a locked holder that is a service unit of the account's own user manager is
/// stopped through that manager and the removal goes on,
/// and this round's guest arm watched that stop:
/// the unit,
///  its control group and its namespace went,
/// the host's copy stayed,
/// and the host's unmount and the head destroy followed.
pub const LOCKED_UNIT_SHOWN_BY: &str = "this round's guest arm, phase locked-holder-stopped-through-its-unit: the holder's task was a service unit of the guest account's own user manager and its mount namespace was owned by a user namespace of its own, so way 8's and way 7's unmount both answered holder-locked; the manager's stop ended the unit, its control group and its namespace, the host's copy stayed, and the host's unmount and the head destroy answered gone; the arm's locked-holder-refused phase still shows a holder made by hand refused with holder-locked; the stop's fallback is shown by the arm's phase locked-unit-fallback, where a unit the manager refused to stop, a unit whose task stayed past the stop and a unit that came back each had its tasks ended through the signal stage, and by the host controls over children this account started, one for each of the three";

/// Why a locked holder that is no service unit of this account's own user manager has its tasks ended:
/// no unmount reaches a copy the kernel locked,
/// so the namespace's tasks are what frees it,
/// and a host control ended a child of this account in a user namespace and a
/// mount namespace of its own through the one mechanism the signal stage runs.
/// What it rests on:
///  the control named `a_request_ends_a_locked_namespaces_tasks` in `blocker_end_tests.rs`,
///  over a child this account started,
///  because no control may signal a process it did not start.
///  The guest phase that watches the act end a real sandbox's tasks,
///  and then unmount the slot and destroy the clone,
///  is what round 10 runs.
pub const LOCKED_NO_UNITS_TASKS_SHOWN_BY: &str = "this round's host control `a_request_ends_a_locked_namespaces_tasks`: the holder was a child of this account started in a user namespace and a mount namespace of its own, so the read of its namespace's owner answered a user namespace other than this one and the control-group read answered that no service unit of this account's own user manager holds it; the request named it with this kind, its pinned `SIGTERM` ended it after the ask, and the task was a stand-in for a sandbox's, because no control may signal a task it did not start";

/// Why the rest of a locked namespace's end is still owed:
/// a host control ends a child of this account and can read no copy on this machine's pool,
/// so what frees the copy is what a guest shows.
pub const LOCKED_NO_UNITS_TASKS_OWED: &str = "the guest arm's phase `locked-holder-refused`, which round 10 runs: the act's own stage ends a real sandbox's tasks inside a mount namespace the kernel locked, the holder's copy goes with the namespace, and the act's own unmount and the head destroy then answer accepted and gone";

/// Why the taskless namespace's ending is built where the kernel lists namespaces,
/// and refused where it does not:
/// this round's guest arm on `7.3.5-1-cachyos` found a namespace no task held
/// by `listns`,
/// entered it through the descriptor its id became,
/// and took the copy out of it,
/// while the same arm on the Ubuntu `6.8` guest answered `ENOSYS` and refused
/// `holder-unendable`.
pub const TASKLESS_SHOWN_BY: &str = "this round's guest arm, phase taskless-namespace on 7.3.5-1-cachyos: listns listed the namespace no task held, its id became a descriptor, the copy went by way 8 and the head destroy answered gone; on the Ubuntu 6.8 guest the same phase answered ENOSYS to listns and refused holder-unendable";

/// Why the taskless namespace's ending was not built before this round:
/// nothing in this build listed a namespace whose tasks are gone,
/// every guest the arms ran on answered `ENOSYS` to `listns`,
/// and no arm unmounted a copy inside one.
pub const TASKLESS_NOT_BUILT: &str = "a taskless namespace was refused until this round: this build listed no namespace whose tasks are gone, the guests' kernels answered ENOSYS to listns, and no arm unmounted a copy inside one";

/// What:
///  The one table,
///  in the design's order of kinds.
/// Why:
///  One list is what a report prints and what the act reads,
///  so no kind can be handled by code without a row that says what it may do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TABLE: readonly KindEvidence[] = [ ... ];
/// ```
pub const THE_KINDS: &[KindEvidence] = &[
    KindEvidence {
        kind: HolderKind::SessionTask,
        ending: Ending::EndBlockersThenUnmount,
        shown_by: OTHER_SESSION_SHOWN_BY,
        owed_arm: "a holder of another session that keeps the clone mounted in the host's namespace, ended in the full act (M1)",
    },
    KindEvidence {
        kind: HolderKind::OtherAccountTask,
        ending: Ending::EndBlockersThenUnmount,
        shown_by: OTHER_ACCOUNT_SHOWN_BY,
        owed_arm: OTHER_ACCOUNT_OWED,
    },
    KindEvidence {
        kind: HolderKind::UnitTask,
        ending: Ending::EndBlockersThenUnmount,
        shown_by: UNIT_TASK_SHOWN_BY,
        owed_arm: OTHER_ACCOUNT_OWED,
    },
    KindEvidence {
        kind: HolderKind::TasklessNamespace,
        ending: Ending::EnterAndTakeTheCopyOut,
        shown_by: TASKLESS_SHOWN_BY,
        owed_arm: "a taskless namespace that holds the copy on a kernel the shipped handler runs, with the id it was found by reused after the namespace died and the act refusing to act on the stale one",
    },
    KindEvidence {
        kind: HolderKind::PathHolder,
        ending: Ending::EndBlockersThenUnmount,
        shown_by: PATH_HOLDER_SHOWN_BY,
        owed_arm: "the same holder inside the full act, with the write that lands in the copy during the wait (M7)",
    },
    KindEvidence {
        kind: HolderKind::LockedHolder,
        ending: Ending::EndBlockersThenUnmount,
        shown_by: LOCKED_NO_UNITS_TASKS_SHOWN_BY,
        owed_arm: LOCKED_NO_UNITS_TASKS_OWED,
    },
    KindEvidence {
        kind: HolderKind::LockedUnitHolder,
        ending: Ending::StopTheAccountsOwnUnitThenGoOn,
        shown_by: LOCKED_UNIT_SHOWN_BY,
        owed_arm: "the stop's fallback where the manager's stop was refused, left a task at the end of its wait, or let the unit come back, ending the unit's tasks through the signal stage and reading the unit once after the last signal: round 6 built it and its guest phase makes each of the three real; and no arm yet watches this removal meet a unit of another account or of the system manager",
    },
];

/// What:
///  What the act does with one kind of holder.
/// Why:
///  A caller that asks about a kind gets the row's own answer,
///  and a kind with no row is a programming error rather than a default,
///  because a default ending would be an ending no evidence covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ending = endingOf(kind);   // throws when the table lacks the kind
/// ```
pub fn ending_of(kind: HolderKind) -> Result<KindEvidence, MissingKind> {
    for &row in THE_KINDS {
        if row.kind == kind {
            return Ok(row);
        }
    }
    return Err(MissingKind {
        kind,
    });
}

impl Ending {
    /// What:
    ///  The word a report or a sentence names this ending by.
    /// Why:
    ///  A person reads an ending rather than its variant,
    ///  and the sentence a removal prints about a holder names the ending the table gives that holder's kind,
    ///  so the spelling is written once beside the variants.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const word = endingWord(row.ending);
    /// ```
    pub(crate) fn word(self) -> &'static str {
        return match self {
            Ending::EndBlockersThenUnmount => "end-the-blockers-and-then-unmount",
            Ending::UnmountInPlaceByHandle => "unmount-in-place-by-the-handle",
            Ending::MakeTheParentASlaveThenMoveAndUnmount => {
                "slave-the-parent-and-move-and-unmount"
            }
            Ending::StopTheAccountsOwnUnitThenGoOn => "stop-the-accounts-own-unit-and-go-on",
            Ending::EnterAndTakeTheCopyOut => "enter-and-take-the-copy-out",
            Ending::Refuse(word) => word.word(),
        };
    }
}

/// What:
///  A kind the table does not answer for.
/// Why:
///  The refusal names the kind,
///  because the act must not guess an ending for a holder nothing measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MissingKind extends Error { constructor(readonly kind: HolderKind) {} }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MissingKind {
    /// The kind no row answers for.
    pub kind: HolderKind,
}

impl std::fmt::Display for MissingKind {
    /// One sentence naming the kind and the rule it breaks.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(
            formatter,
            "the forced removal has no measured ending for a holder of kind {}: no round shows one, so this build would have to refuse it, and the table's own rule is that every kind has a row",
            self.kind.word()
        );
    }
}

/// What:
///  Whether a kind's ending needs the block of `SIGTERM`,
///  wait and `SIGKILL`.
/// Why:
///  A refusal ends nothing,
///  and an act that asked a blocker for its end would be ending a job in a
///  namespace this build does not enter.
///  A locked holder that is a service unit of the account's own manager takes
///  a stop through that manager rather than this block,
///  and a taskless namespace has no task to ask,
///  so a request naming either refuses whole.
///  Every other kind,
///  a locked namespace's tasks included,
///  is ended by the block.
///  The account's own manager's ending does end that unit's tasks,
///  but only where the manager's own stop did not end them,
///  and through the stage's own entry point below the request's:
///  a request names no stop,
///  so it cannot prove one was tried,
///  and this answer keeps a request from ending such a task without it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ending.kind === 'end-blockers' || ending.kind === 'move-then-unmount'
/// ```
pub fn ends_blockers(ending: Ending) -> bool {
    return match ending {
        Ending::EndBlockersThenUnmount => true,
        // Way 7 and way 8 end the blockers that make the unmount refuse, which the matcher names.
        Ending::UnmountInPlaceByHandle | Ending::MakeTheParentASlaveThenMoveAndUnmount => true,
        // The manager stops the unit its own way first, and only a stop that failed reaches the stage, through the
        // fallback's own entry point rather than a request's.
        Ending::StopTheAccountsOwnUnitThenGoOn => false,
        // A namespace with no task in it is entered and its copy taken out, and no signal is sent to anything.
        Ending::EnterAndTakeTheCopyOut => false,
        Ending::Refuse(_word) => false,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "holder_endings_tests.rs"]
mod tests;

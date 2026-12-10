//! What:
//!  The reads a forced removal makes before it ends anything,
//!  the refusal each unusable answer is,
//!  and the route the reads leave.
//! Why:
//!  "No forced removal may end a process or change a mount before it knows it can
//!  finish with every holder namespace it will meet"
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The preflight").
//!  The preflight is read-only and runs over every holder namespace before the
//!  first structural act,
//!  the first signal and the first unmount,
//!  and its order is fixed:
//!  the caller's protected set first,
//!  a blind read next,
//!  a locked holder before any signal,
//!  and the structural and route reads after them.
//!  This module holds the decision,
//!  not the reads:
//!  a control hands it what the reads answered,
//!  which is how each refusal is shown to be red without its guard.
//!  One read is the endability of a task rather than of a namespace:
//!  the holders the endability read proved endable travel through this decision,
//!  with the kind each was named by,
//!  and with the start time the kernel wrote in the same record,
//!  because that pair is what the act's request names a task by,
//!  and a signal by number after a proof is a signal to a number
//!  (`blocker_end.rs`,
//!  `end_the_holders_the_request_names`).
//!  A locked holder that is no service unit of this account's own user manager is read here the same way:
//!  no unmount reaches a copy the kernel locked,
//!  so the tasks of its namespace are what frees it,
//!  and the read hands the act each of them with the kind they were proved by
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  the question headed "a locked mount namespace holds the copy").
//!  A locked namespace whose tasks the endability read proved none of is still a refusal,
//!  because nothing else frees that copy.
//!  The route is a value rather than an act:
//!  way 8 where the parent shares with a group of its own and no kept receiver
//!  lies outside the act's namespaces,
//!  way 7 otherwise,
//!  and a refusal where neither fits.
//!  One half of this list is a route instead under two forces:
//!  a holder the set spares by the requester's own unit,
//!  or by the control group the command's own line printed,
//!  is refused by the read the command itself makes,
//!  because a command cannot end the job it prints into,
//!  and it is handed to the act by the read the detached child makes
//!  (`the_detached_child.rs`),
//!  because that child is in neither the recorded session nor the recorded ancestry.
//!  Every other refusal here stays a refusal in both reads:
//!  the child is the way past that half and no other state.
//!  The protected set is this file's own,
//!  and the sixth decision replaced the session and the ancestors with the tasks of the requester's own unit
//!  (`the_never_end_set.rs`,
//!  `TheNeverEndSet`):
//!  a removal started in a scope spares that scope's tasks and not the shell that launched it,
//!  and the manager,
//!  the first process and anything above the requester's own unit are never ended by any count.
//!  The refusal is this file's,
//!  and the set it names is that file's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const plan = planTheForcedRemoval(reads);   // throws a ForcedRefusal
//! plan.route; plan.receivers;
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_locked_holders_own_unit::ALockedHoldersUnit;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::receiver_closure::{
    MountRow,
    NamespaceTable,
    ReceiverSet,
    plan_the_receivers,
};
// What: the half of the never-end set a refusal names, which the set's own module decides.
// Why:  a refusal that named a half this build no longer keeps would send a person to a process the removal may
//       end, so the enum travels from the module that spares.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SparedBy } from './the_never_end_set.js';
// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::SparedBy;

/// What:
///  Why a forced removal may not go on,
///  in the design's own words.
/// Why:
///  Each cause is separate because each names a different thing to a person,
///  and every one of them refuses before anything is ended or changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForcedRefusal = { kind: 'protected-holds'; holder; sparedBy } | { kind: 'blind'; reads } | ...;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForcedRefusal {
    /// A holder is the command,
    /// a task of the requester's own unit,
    /// a process above that unit,
    /// or the first process.
    ProtectedHolds {
        /// The process number of the holder.
        holder: i32,
        /// Which half of the protected set holds it.
        spared_by: SparedBy,
    },
    /// A read the preflight could not make,
    /// or a scan that did not read every namespace it meant to.
    Blind {
        /// The reads that were refused or missing,
        /// one sentence each.
        reads: Vec<String>,
    },
    /// A mount namespace the act cannot enter.
    Unenterable {
        /// The namespace's identity.
        namespace: String,
    },
    /// A mount namespace whose owner is a user namespace of its own,
    /// so the kernel locked its copy,
    /// whose tasks are no service unit of this account's own user manager,
    /// so this removal has no manager to stop it through,
    /// and no task of which the endability read proved this act may end,
    /// so nothing frees the copy.
    Locked {
        /// The namespace's identity.
        namespace: String,
        /// The process or unit the report names.
        holder: String,
    },
    /// A copy whose parent mount is not the checkout's own,
    /// so the act cannot tell what an unmount there would reach.
    ParentIsNotTheCheckout {
        /// The namespace's identity.
        namespace: String,
    },
    /// A structure the design refuses before any act.
    Structure {
        /// The namespace's identity.
        namespace: String,
        /// Which structural read refused,
        /// in the design's own words.
        because: &'static str,
    },
    /// A holder the preflight proved cannot be ended.
    Unendable {
        /// The process number.
        holder: i32,
        /// What the proof found.
        because: String,
    },
    /// Way 7's destination cannot be made:
    /// the parent is read-only,
    /// or the dataset has no room for one directory.
    NoDestination {
        /// The namespace's identity.
        namespace: String,
        /// Which read refused.
        because: &'static str,
    },
}

impl ForcedRefusal {
    /// The word the receipt's failed step and the report's first line carry.
    /// Why:
    ///  A person and `doctor` read the word,
    ///  and the design fixes which word each cause answers.
    pub fn word(&self) -> RefusalWord {
        return match self {
            ForcedRefusal::ProtectedHolds {
                ..
            } => RefusalWord::CallerProtectedHolds,
            ForcedRefusal::Blind {
                ..
            } => RefusalWord::HolderBlind,
            ForcedRefusal::Unenterable {
                ..
            } => RefusalWord::HolderUnendable,
            ForcedRefusal::Locked {
                ..
            } => RefusalWord::HolderLocked,
            ForcedRefusal::ParentIsNotTheCheckout {
                ..
            } => RefusalWord::HolderUnendable,
            ForcedRefusal::Structure {
                ..
            } => RefusalWord::HolderUnendable,
            ForcedRefusal::Unendable {
                ..
            } => RefusalWord::HolderUnendable,
            ForcedRefusal::NoDestination {
                ..
            } => RefusalWord::HolderUnendable,
        };
    }
}

/// What:
///  Which way the act takes for one holder namespace.
/// Why:
///  The route decides what the act changes:
///  way 8 changes nothing and way 7 stops the parent propagating and writes one
///  short-lived directory,
///  and the report has to say which it took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Route = 'in-place-by-the-handle' | 'slave-move-and-unmount';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Route {
    /// Way 8:
    /// unmount the copy in place by the add's recorded handle.
    InPlaceByTheHandle,
    /// Way 7:
    /// make the parent a slave,
    /// move the copy onto a directory in the checkout and unmount it there.
    SlaveMoveAndUnmount,
}

impl Route {
    /// The word a report names the route by.
    pub fn word(self) -> &'static str {
        return match self {
            Route::InPlaceByTheHandle => "in-place-by-the-handle",
            Route::SlaveMoveAndUnmount => "slave-move-and-unmount",
        };
    }
}

/// What:
///  One holder the endability read proved endable:
///  the kind it was named by,
///  its task's number,
///  and the start time the kernel wrote for that task in the same record.
/// Why:
///  The kind is what the table answers for,
///  and the pair is what the act's request names a task by,
///  so one value carries both,
///  from the read that proved it to the signal that may end it.
///  A number alone is a number another process can take between the proof
///  and the signal,
///  which is why no shape here holds one without the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderProvedEndable = { kind: HolderKind; pid: number; started: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AHolderProvedEndable {
    /// The kind the endability read named it by.
    pub kind: HolderKind,
    /// The task's number,
    /// which the start time below proves later.
    pub pid: i32,
    /// The start time the kernel recorded for that task,
    /// in clock ticks since boot
    /// (`proc_pid_stat(5)`,
    /// field 22).
    pub started: u64,
}

/// What:
///  One locked mount namespace that is no service unit of this account's own user manager,
///  with the tasks of it the endability read proved this act may end.
/// Why:
///  The kernel locked every mount such a namespace received,
///  so neither way out of it takes the copy
///  and its tasks are the one thing that frees it.
///  A namespace with no such task is a refusal rather than a route,
///  which is why the tasks travel with the namespace they were read in:
///  one list of tasks and one list of namespaces could be paired wrongly,
///  and the act would then end a task of one namespace for a copy in another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ALockedNamespaceTheActEnds = { namespace: string; holder: string; tasks: AHolderProvedEndable[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ALockedNamespaceTheActEnds {
    /// The mount namespace's kernel identity,
    /// such as `mnt:[4026532001]`.
    pub namespace: String,
    /// The process or unit the report names it by.
    pub holder: String,
    /// The tasks of that namespace the endability read proved this act may end,
    /// each with the kind it was named by and the pair that proves its number.
    pub tasks: Vec<AHolderProvedEndable>,
}

/// What:
///  What the reads answered,
///  one value per read the preflight makes.
/// Why:
///  The reads belong to the handler,
///  which has root and may enter namespaces,
///  and the decision belongs here,
///  so a control shows every refusal without root and without a mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreflightReads = { dataset; tables; acting; copy; handled; protected?; ... };
/// ```
pub struct PreflightReads<'a> {
    /// The clone's dataset name,
    /// which a mount of the clone matches exactly.
    pub dataset: &'a str,
    /// Every reachable namespace's table,
    /// the holder's own included.
    pub tables: &'a [NamespaceTable],
    /// The holder namespace whose copy the act is about to take out.
    pub acting: &'a str,
    /// The copy in that namespace.
    pub copy: &'a MountRow,
    /// The namespaces the act handles,
    /// which is every holder namespace the preflight accepted.
    pub handled: &'a [String],
    /// The protected holder the matcher found,
    /// if any,
    /// with which half of the set holds it,
    /// which `the_never_end_set.rs`'s `the_holder_the_set_spares` answers.
    pub protected: Option<(i32, SparedBy)>,
    /// Whether these reads are the detached child's own,
    /// which sits in neither the recorded session nor the recorded ancestry of the command that
    /// asked.
    /// Why:
    ///  The child is the process the project's fifth answer makes the requester,
    ///  and it is beneath none of the processes the command's own protected set names,
    ///  so the half those reads spare by the requester's own unit is the one half this read may end.
    ///  A command's own read refuses that half.
    pub detached: bool,
    /// Every read the preflight could not make,
    /// and every namespace the scan could not read,
    /// one sentence each.
    pub blind: &'a [String],
    /// The namespaces the act cannot enter.
    pub unenterable: &'a [String],
    /// The locked mount namespaces that are no service unit of this account's own user manager,
    /// each with the tasks of it the endability read proved this act may end.
    /// Why:
    ///  A copy the kernel locked is freed by the tasks of its namespace and by nothing else,
    ///  so the namespace and its proved tasks are read together.
    pub locked: &'a [ALockedNamespaceTheActEnds],
    /// The locked holders that are service units of this account's own user
    /// manager,
    /// which the act stops through that manager before it changes anything else.
    pub locked_units: &'a [ALockedHoldersUnit],
    /// The namespaces whose copy's parent is not the checkout's own mount.
    pub parents_not_the_checkout: &'a [String],
    /// The structural refusals,
    /// each a namespace and the design's own reason.
    pub structural: &'a [(String, &'static str)],
    /// The holders the endability read proved cannot be ended.
    pub unendable: &'a [(i32, String)],
    /// The holders this read proved endable,
    /// each with the kind it was named by,
    /// and the start time the kernel wrote in the same record,
    /// which is what the act's request names a task by.
    /// Why the kind travels with the pair:
    ///  the act may end a holder of another account and a task of a unit,
    ///  and neither read knows which of the two it looked at.
    pub proved_endable: &'a [AHolderProvedEndable],
    /// The namespaces with no room for way 7's directory,
    /// or a read-only parent,
    /// each named by the namespace whose way 7 it stops.
    pub no_destination: &'a [(String, &'static str)],
    /// Whether the preflight proved the handle resolves to the copy at the top of the
    /// slot in this namespace,
    /// which way 8 needs and the add's own record alone does not show.
    pub handle_proved: bool,
}

/// What:
///  What the preflight left:
///  the route for this namespace and the receivers the unmount reaches.
/// Why:
///  A route is per namespace,
///  because one holder's parent may share and another's may not,
///  and the receivers are the report's own list of what the act changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForcedPlan = { route; receivers; unitsToStop };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForcedPlan {
    /// The way the act takes here.
    pub route: Route,
    /// The namespaces the unmount reaches and what each holds at the slot.
    pub receivers: ReceiverSet,
    /// The locked holders' own units the act stops first,
    /// in the order they were recorded.
    pub units_to_stop: Vec<ALockedHoldersUnit>,
    /// The locked namespaces whose tasks this act ends,
    /// each by its kernel identity,
    /// so a report names the sandbox or the container whose copy went with its tasks.
    pub locked_namespaces_the_act_ends: Vec<String>,
    /// The holders the act may end,
    /// each with the kind it was named by,
    /// and the start time that proves its number later,
    /// which is what the act's own request names them by.
    pub holders_the_act_ends: Vec<AHolderProvedEndable>,
    /// The holder the command's own unit,
    /// the first process or a control group above that unit put in the way,
    /// which the act ends where the set is the unit's tasks and which every read refuses otherwise.
    /// Why:
    ///  The act must say which holder it ends for this reason,
    ///  and the value is the refusal's own two fields,
    ///  so a report that names the half of the set cannot disagree with what was decided.
    ///  Only a task of the requester's own unit is ever this value:
    ///  a holder the first process or a group above the unit put in the way is refused in both reads,
    ///  because no force count ends the manager,
    ///  the first process or anything above the requester's own unit.
    pub protected_holder: Option<(i32, SparedBy)>,
}

/// What:
///  Decide whether the act may go on for one holder namespace,
///  and by which route.
/// Why:
///  The order is the design's and is checked in this order,
///  so a holder that is the caller's own is named as that rather than as a
///  blind or locked read,
///  and a locked namespace whose tasks nothing may end is refused before any signal.
///  A locked namespace whose tasks were proved endable is a route instead:
///  its tasks travel to the signal stage,
///  and the copy goes with the namespace they were in.
///  A route is chosen only after every refusal has passed,
///  because a structural change made before a refusal deeper in the list would
///  be a change the removal cannot justify.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (reads.protected) throw protectedHolds; if (reads.blind.length) throw blind;
/// if (reads.unenterable.length) throw unenterable;
/// for (const locked of reads.locked) { if (locked.tasks.length === 0) throw lockedRefused(locked); }
/// ...
/// const plan = planTheReceivers(acting, copy, tables, dataset, handled);
/// const route = plan.wayEight && reads.handleRecorded ? 'in-place-by-the-handle' : 'slave-move-and-unmount';
/// ```
pub fn plan_the_forced_removal(reads: &PreflightReads<'_>) -> Result<ForcedPlan, ForcedRefusal> {
    // What: the protected set is the one refusal two forces turn into a route, and only for the read the detached child
    //       makes of a holder that is a task of the requester's own unit.
    // Why:  a command that ends the session it prints into has no reader for its own answer, so the child that is in
    //       neither that session nor that ancestry is what makes the ending lawful; every other read still refuses,
    //       and a holder that is the first process or a process above the unit is refused by both reads, because no
    //       force count ends the machine or the manager that runs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let endsTheProtected = undefined;
    // if (reads.protected) {
    //   const [holder, sparedBy] = reads.protected;
    //   if (!reads.detached || sparedBy !== SparedBy.RequesterUnit) throw protectedHolds(holder, sparedBy);
    //   endsTheProtected = reads.protected;
    // }
    // ```
    let mut protected_holder: Option<(i32, SparedBy)> = None;
    if let Some((holder, spared_by)) = reads.protected {
        if !reads.detached || spared_by != SparedBy::RequesterUnit {
            return Err(ForcedRefusal::ProtectedHolds {
                holder,
                spared_by,
            });
        }
        protected_holder = Some((holder, spared_by));
    }
    if !reads.blind.is_empty() {
        return Err(ForcedRefusal::Blind {
            reads: reads.blind.to_vec(),
        });
    }
    if let Some(namespace) = reads.unenterable.first() {
        return Err(ForcedRefusal::Unenterable {
            namespace: namespace.clone(),
        });
    }
    if let Some(locked) = reads
        .locked
        .iter()
        .find(|locked| return locked.tasks.is_empty())
    {
        // What: a locked namespace whose tasks the endability read proved none of refuses, at the place the design
        //       gives the locked read.
        // Why: no unmount reaches a copy the kernel locked, so a namespace whose tasks this act may not end has no way
        //       out and a plan for it would be a plan for an unmount the kernel refuses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (locked.tasks.length === 0) throw lockedRefused(locked.namespace, locked.holder);
        // ```
        return Err(ForcedRefusal::Locked {
            namespace: locked.namespace.clone(),
            holder: locked.holder.clone(),
        });
    }
    if let Some(namespace) = reads.parents_not_the_checkout.first() {
        return Err(ForcedRefusal::ParentIsNotTheCheckout {
            namespace: namespace.clone(),
        });
    }
    if let Some((namespace, because)) = reads.structural.first() {
        return Err(ForcedRefusal::Structure {
            namespace: namespace.clone(),
            because,
        });
    }
    if let Some((holder, because)) = reads.unendable.first() {
        return Err(ForcedRefusal::Unendable {
            holder: *holder,
            because: because.clone(),
        });
    }
    let Some(acting) = reads
        .tables
        .iter()
        .find(|table| return table.namespace == reads.acting)
    else {
        return Err(ForcedRefusal::Unenterable {
            namespace: String::from(reads.acting),
        });
    };
    let receivers: ReceiverSet = plan_the_receivers(
        acting,
        reads.copy,
        reads.tables,
        reads.dataset,
        reads.handled,
    );
    let in_place: bool = receivers.way_eight && reads.handle_proved;
    if !in_place {
        // Way 7 needs one directory on the parent mount's root, so its reads are the route's own precondition, and
        // only the namespace that takes way 7 is judged by them.
        if let Some((_namespace, because)) = reads
            .no_destination
            .iter()
            .find(|(namespace, _because)| return *namespace == reads.acting)
        {
            return Err(ForcedRefusal::NoDestination {
                namespace: String::from(reads.acting),
                because,
            });
        }
    }
    let route: Route = if in_place {
        Route::InPlaceByTheHandle
    } else {
        Route::SlaveMoveAndUnmount
    };
    return Ok(ForcedPlan {
        route,
        receivers,
        // What: the locked holders' own units, carried to the structural stage, which stops them first.
        // Why:  the owner's answer stops each through the account's own manager before any other namespace is changed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // unitsToStop: reads.lockedUnits,
        // ```
        units_to_stop: reads.locked_units.to_vec(),
        // What: the locked namespaces whose tasks the act ends, by their kernel identity, for the report's own line.
        // Why: the copy goes with the namespace those tasks were in, so a report that named only the tasks would leave the
        //       person unable to tell which sandbox or container lost its view of the clone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lockedNamespacesTheActEnds: reads.locked.map((locked) => locked.namespace),
        // ```
        locked_namespaces_the_act_ends: reads
            .locked
            .iter()
            .map(|locked| return locked.namespace.clone())
            .collect(),
        // What: the holders the act may end, with the kind each was named by and the start time the record proved.
        // Why:  the signal stage's request names a task by more than its number, and the read that proved it is this
        //       one, so the pair travels from the proof to the signal instead of being read again; the tasks of a locked
        //       namespace travel with the others, because the stage ends both the same way and the namespace's copy goes
        //       when its own last task does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // holdersTheActEnds: [...reads.provedEndable, ...reads.locked.flatMap((locked) => locked.tasks)],
        // ```
        holders_the_act_ends: reads
            .proved_endable
            .iter()
            .chain(
                reads
                    .locked
                    .iter()
                    .flat_map(|locked| return locked.tasks.iter()),
            )
            .copied()
            .collect(),
        protected_holder,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "holder_preflight_tests.rs"]
mod tests;

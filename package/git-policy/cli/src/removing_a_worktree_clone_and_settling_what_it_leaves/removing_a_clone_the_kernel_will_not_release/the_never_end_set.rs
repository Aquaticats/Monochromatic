//! What:
//!  The processes a forced removal never ends,
//!  and the sparing comparison that names which half of the set holds a holder.
//! Why:
//!  The project's answer puts a forced removal's limits on the requester itself:
//!  a removal the service manager started is accepted when its control group names its unit,
//!  the never-end set is that unit and the tasks in its control group,
//!  and a line whose last component names no unit refuses
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "What the question stated as taken from \"Two force does everything.\"",
//!  and the design's sixth decision,
//!  "Under the service manager",
//!  `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`).
//!  The set is the requester's own unit and not the command's session or its ancestors:
//!  a removal started in a scope spares the scope's own tasks,
//!  and the shell that launched that scope is outside the set and is ended like any other task if it holds the clone,
//!  which is the correction "A scope,
//!  and the shell that launched it" makes to the earlier revision.
//!  This module names the two halves a holder can fall in,
//!  and what a removal does with each differs:
//!  three reads answer `SparedBy::RequesterUnit`,
//!  a task of the requester's own unit,
//!  a task of a control group below that unit's,
//!  and a task of the control group the command's own line prints.
//!  which the command does not end in place and hands to the child it detaches,
//!  and that child ends where a read shows the task holds the clone
//!  (`the_acts_shapes_and_endings.rs`,
//!  `end_here`,
//!  which ends that half only where the read is the child's own).
//!  The ancestors are still walked,
//!  for the set the request records of the processes the detached child may end
//!  (`caller_chain_walk.rs`,
//!  `the_recorded_set_a_forced_act_may_end.rs`),
//!  and that set is the act's and not this one's.
//!  One rule holds whatever else changes:
//!  neither the command itself,
//!  nor the machine's first process,
//!  nor anything above the requester's own unit is ended by any count,
//!  and that half refuses in the child as well as in the command.
//!  The design states it
//!  ("The two rules the gate read found contradicting each other"),
//!  the answers record keeps the machine's first process in the never-end set
//!  and refuses it by name
//!  ("The two-forces design's five open states"),
//!  and once the ancestors leave the set these halves are the code that keeps it:
//!  `runs_above_the_unit` reads the two unified control-group paths,
//!  and `FIRST_PROCESS_NUMBER` names the process the kernel never reaps.
//!  A holder of that half refuses the removal in both arms,
//!  and the report names which half of the set held it,
//!  because "leave the folder" answers a working directory and does not release a mount namespace's copy
//!  (the design's two refusal texts).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const set = TheNeverEndSet.of(callerRecord, readTheRequestersUnit());
//! set.whySpared(holderRecord, thePathItsOwnCgroupLinePrinted);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::ProcessRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::TheRequestersUnit;

/// What:
///  The number the kernel keeps for the machine's first process.
/// Why:
///  The first process is never reaped,
///  so the kernel never hands its number to another process in the life of a boot,
///  which is why this one process is named by its number where every other
///  process this folder compares is a number and a start time.
///  The answers record keeps it in the never-end set and refuses it by name
///  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
///  "The two-forces design's five open states").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_PROCESS_NUMBER = 1;
/// ```
pub const FIRST_PROCESS_NUMBER: i32 = 1;

/// What:
///  The start of the component systemd names an account's slice by.
/// Why:
///  `user-<number>.slice` is the slice of everything one account's manager runs,
///  so its prefix is what picks that component out of a control-group path
///  (`systemd.special(7)`,
///  "user-UID.slice").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCOUNT_SLICE_START = 'user-';
/// ```
const ACCOUNT_SLICE_START: &str = "user-";

/// What:
///  The suffix of a slice's own name,
///  and the suffix of a service's.
/// Why:
///  The number between the two suffixes of `user-<number>.slice` names the account,
///  and `user@<number>.service` is the manager that runs it,
///  so the two suffixes are what turn one name into the other.
///  They agree with the two unit endings the requester's own read accepts
///  (`the_requesters_unit.rs`,
///  `THE_UNIT_ENDINGS`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLICE_SUFFIX = '.slice';
/// const SERVICE_SUFFIX = '.service';
/// ```
const SLICE_SUFFIX: &str = ".slice";
const SERVICE_SUFFIX: &str = ".service";

/// What:
///  The start of the component systemd names an account's user manager by.
/// Why:
///  `user@<number>.service` is the manager that runs every unit of that account,
///  and the number is the one its slice names,
///  so this prefix and `SERVICE_SUFFIX` build the manager's own group from the requester's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCOUNT_MANAGER_START = 'user@';
/// ```
const ACCOUNT_MANAGER_START: &str = "user@";

/// What:
///  The control group inside an account's manager unit that the manager's own processes stand in.
/// Why:
///  Measured on this machine on 2026-11-29:
///  `/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/cgroup.procs` was empty,
///  and the same file inside `init.scope` beside it named the manager's processes,
///  so a rule that spared only the unit's own group would leave the manager endable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MANAGERS_OWN_GROUP = 'init.scope';
/// ```
const THE_MANAGERS_OWN_GROUP: &str = "init.scope";

/// What:
///  Which half of the never-end set holds a holder,
///  and so what a removal does with it.
/// Why:
///  The two refusal sentences differ:
///  a holder of the requester's own unit is told to leave the folder,
///  and a namespace's copy is not released by leaving it,
///  so the half that spared a holder travels with the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SparedBy = 'caller' | 'requester-unit' | 'above-the-requester-unit' | 'the-first-process';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SparedBy {
    /// The command's own process.
    Caller,
    /// A task the kernel lists in the requester's own unit's control group,
    /// a process in a control group below that unit's,
    /// or a process of the control group the command's own line prints when
    /// that line names no unit.
    RequesterUnit,
    /// A process of the manager,
    /// of an enclosing unit,
    /// or of a control group above the requester's own unit,
    /// including a group the command's own control-group namespace does not hold at all.
    AboveTheRequesterUnit,
    /// The machine's first process.
    TheFirstProcess,
}

/// What:
///  The processes one forced removal's set holds,
///  under the sixth decision:
///  the command itself,
///  the first process,
///  the tasks of the requester's own unit,
///  the command's own control group,
///  and every process above that unit.
/// Why:
///  The design gives the never-end set as the tasks in the requester's unit's
///  control group and refuses a line that names no unit
///  (`the_requesters_unit.rs`),
///  so the unit and its tasks are one value here and no caller can spare a name without the set.
///  What a removal does with a holder of this set differs by the half,
///  which is `why_spared`'s answer:
///  a task of the unit,
///  a task of a group below it,
///  and a task of the command's own group are handed to the child the act detaches,
///  and the command itself,
///  the first process and everything above the unit are ended by no count.
///  The half the sixth decision replaced is the caller's session and the ancestors of the command:
///  a removal started in a scope spares that scope's own tasks and not the shell
///  that launched it,
///  which is the correction the design's "A scope,
///  and the shell that launched it" makes.
///  The ancestors are still walked,
///  for the set the request records of the processes the detached child may end
///  (`caller_chain_walk.rs`).
///  A command whose line names no unit is answered by the record's narrowing:
///  it keeps its removal and spares no unit,
///  and this set spares the control group that line printed all the same,
///  because that group is the one this machine's own harness gives every command of one Bash tool
///  (`.../app.slice/claude-code-bash`),
///  and a removal that ended a task of its own group would end the job that asked it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheNeverEndSet = { caller: ProcessRecord; unit?: TheRequestersUnit; ownCgroup?: string };
/// ```
pub(crate) struct TheNeverEndSet {
    /// The command's own record,
    /// which the walk read and the caller property proved.
    pub(crate) caller: ProcessRecord,
    /// The requester's unit and the tasks the kernel lists in it,
    /// when its own line names one.
    pub(crate) unit: Option<TheRequestersUnit>,
    /// The control-group path the command's own line printed,
    /// whether or not that line names a unit.
    pub(crate) own_cgroup: Option<String>,
}

impl TheNeverEndSet {
    /// What:
    ///  The set one command's own walk and one read of its unit make.
    /// Why:
    ///  Both halves are read before any holder is judged,
    ///  so the sparing below never compares a holder with a set that was only half read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const set = TheNeverEndSet.of(caller, readTheRequestersUnit(), readTheCommandOwnCgroupPath());
    /// ```
    pub(crate) fn of(
        caller: ProcessRecord,
        unit: Option<TheRequestersUnit>,
        own_cgroup: Option<String>,
    ) -> TheNeverEndSet {
        return TheNeverEndSet {
            caller,
            unit,
            own_cgroup,
        };
    }

    /// What:
    ///  The name a refusal gives for the group this set spares.
    /// Why:
    ///  A sentence that names no group sends a person to nothing,
    ///  and the unit's own name is what a manager and a person call the group,
    ///  so it is used where the line names one and the group's own path otherwise;
    ///  the sentence's word "unit" covers both,
    ///  which its own module says.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const named = set.unit?.unit ?? set.ownCgroup ?? '';
    /// ```
    pub(crate) fn the_group_a_sentence_names(&self) -> &str {
        if let Some(unit) = &self.unit {
            return unit.unit.as_str();
        }
        return self.own_cgroup.as_deref().unwrap_or("");
    }

    /// What:
    ///  Which half of the set holds this holder,
    ///  or nothing when no half does.
    /// Why:
    ///  `where_it_runs` is the path the holder's own unified control-group line printed,
    ///  which is the only read that says a process sits above the requester's own unit,
    ///  and a holder outside the set is one the act may end.
    ///  The caller is compared by number and start time,
    ///  because the kernel gives a gone process's number to another,
    ///  and a task of the unit is compared by the number the kernel lists in
    ///  that unit,
    ///  because the kernel's own list is the answer to which processes are its tasks,
    ///  and by the control-group path the holder's own line printed,
    ///  because a task that moved into a group of its own under the unit is still one the unit holds.
    ///  A number that left the unit and came back is named here,
    ///  which refuses the act in place and hands the holder to the child the act detaches,
    ///  and never an ending by the command,
    ///  because every holder the act ends is proved again by number and start
    ///  time before its signal (`blocker_end.rs`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (holder.pid === caller.pid && holder.started === caller.started) return 'caller';
    /// if (holder.pid === FIRST_PROCESS_NUMBER) return 'the-first-process';
    /// if (unit?.tasks.includes(holder.pid)) return 'requester-unit';
    /// if (ownCgroup && runsIn(whereItRuns, ownCgroup)) return 'requester-unit';
    /// if (unit && runsIn(whereItRuns, unit.cgroup)) return 'requester-unit';
    /// if (reference && runsAbove(whereItRuns, reference)) return 'above-the-requester-unit';
    /// return undefined;
    /// ```
    pub(crate) fn why_spared(
        &self,
        holder: &ProcessRecord,
        where_it_runs: &str,
    ) -> Option<SparedBy> {
        // What: the caller's own process, by the number the kernel gave it and the start time it recorded beside it.
        // Why:  a number the kernel gave another process after the caller ended is not the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (holder.pid === self.caller.pid && holder.started === self.caller.started) return SparedBy.Caller;
        // ```
        if holder.pid == self.caller.pid && holder.started == self.caller.started {
            return Some(SparedBy::Caller);
        }
        // What: the machine's first process, by its number.
        // Why:  no force count ends the machine, and the kernel never reuses this number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (holder.pid === FIRST_PROCESS_NUMBER) return SparedBy.TheFirstProcess;
        // ```
        if holder.pid == FIRST_PROCESS_NUMBER {
            return Some(SparedBy::TheFirstProcess);
        }
        // What: a task the kernel lists in the requester's own unit.
        // Why:  that list is the set the sixth decision gives, so a holder in it is never ended in place, and the
        //  child the act detaches is what ends it where a read shows it holds the clone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.unit?.tasks.includes(holder.pid)) return SparedBy.RequesterUnit;
        // ```
        if let Some(unit) = self.unit.as_ref() {
            let mut in_unit: bool = false;
            for task in &unit.tasks {
                if *task == holder.pid {
                    in_unit = true;
                    break;
                }
            }
            if in_unit {
                return Some(SparedBy::RequesterUnit);
            }
        }
        // What: a process in the command's own control group, or in one below it.
        // Why:  a command whose line names no unit still sits in a group, and that group is the one the removal must
        //       spare: this machine's own harness gives every command of one Bash tool `.../app.slice/claude-code-bash`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.ownCgroup && runsInTheUnitsCgroup(whereItRuns, self.ownCgroup)) return SparedBy.RequesterUnit;
        // ```
        if let Some(own) = self.own_cgroup.as_deref() {
            if runs_in_the_units_cgroup(where_it_runs, own) {
                return Some(SparedBy::RequesterUnit);
            }
        }
        // What: a process in the requester's unit's own control group or in one below it.
        // Why:  a holder that stands in the unit is one of its tasks, whether or not the kernel listed its number
        //       when the tasks were read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.unit && runsInTheUnitsCgroup(whereItRuns, self.unit.cgroup)) return SparedBy.RequesterUnit;
        // ```
        if let Some(unit) = self.unit.as_ref() {
            if runs_in_the_units_cgroup(where_it_runs, unit.cgroup.as_str()) {
                return Some(SparedBy::RequesterUnit);
            }
        }
        // What: the path a comparison with a control group above the requester reads, which is the unit's own where one
        //       is named and the command's own group otherwise.
        // Why:  the manager and the slices above the group are never ended by any count, and the group is the one fact
        //       that says which of them is above this command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reference = self.unit?.cgroup ?? self.ownCgroup;
        // ```
        let reference: Option<&str> = match &self.unit {
            Some(unit) => Some(unit.cgroup.as_str()),
            None => self.own_cgroup.as_deref(),
        };
        // What: a process above the requester's own unit, or in a control group below it.
        // Why:  the manager and the slices above the unit are never ended by any count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (reference && runsAboveTheUnit(whereItRuns, reference)) return SparedBy.AboveTheRequesterUnit;
        // ```
        if let Some(above) = reference {
            if runs_above_the_unit(where_it_runs, above) {
                return Some(SparedBy::AboveTheRequesterUnit);
            }
        }
        // What: nothing, which is the answer a holder outside the set gets.
        // Why:  a holder outside the set is one the act may end, by decisions 1 to 4.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
}

/// What:
///  The two control-group paths one comparison reads,
///  split into their components,
///  with the empty parts a leading or doubled `/` leaves out.
/// Why:
///  A control-group name is one component and holds no `/`,
///  so splitting on `/` compares whole names and can never cut one in two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const components = (path: string): string[] => path.split('/').filter((part) => part !== '');
/// ```
fn components_of(path: &str) -> Vec<&str> {
    let mut components: Vec<&str> = Vec::new();
    for component in path.split('/') {
        if !component.is_empty() {
            components.push(component);
        }
    }
    return components;
}

/// What:
///  Whether a control-group path is the root of the hierarchy that printed it.
/// Why:
///  A process whose control-group namespace makes its own group the root prints `0::/` and no component at all,
///  which is every task of a container that has such a namespace:
///  measured 2026-11-30 in a container started as the gate starts its own,
///  the command,
///  its child and the container's first process each printed `0::/`.
///  The root holds every process of that hierarchy,
///  and an empty text is no path and is not the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheRootOfItsHierarchy = (path: string): boolean => path.startsWith('/') && components(path).length === 0;
/// ```
fn is_the_root_of_its_hierarchy(path: &str) -> bool {
    return path.starts_with('/') && components_of(path).is_empty();
}

/// What:
///  Whether a control-group path holds a `..` part,
///  which is the part the kernel writes for each ancestor level outside the root of the namespace that printed it.
/// Why:
///  A group outside the reading process's root is printed as a climb and never as a path below that root.
///  `cgroup_namespaces(7)` states the rule:
///  the path shows `../` entries,
///  one for each ancestor level in the cgroup hierarchy.
///  No other reading of the text tells the two apart:
///  `/..` and `/a` both begin at a slash and hold no empty part,
///  so a rule that asked only for the first byte spared a group outside the namespace as one inside it,
///  and handed it to the child that ends a task of the removal's own group (issue 6825).
///  One part is enough,
///  because the kernel writes the climb first and a path holding a `..` anywhere names no group below the root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const climbsOutOfTheRoot = (path: string): boolean => components(path).includes('..');
/// ```
fn climbs_out_of_the_root(path: &str) -> bool {
    // What: the path's own components, taken through the same split the two comparisons use.
    // Why:  the question is asked of whole names, so a group whose own name holds two dots is no climb.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = components(path);
    // ```
    let parts: Vec<&str> = components_of(path);
    // What: whether one of them is the kernel's own name for the level above the root.
    // Why:  the kernel writes that name and nothing else for a climb, so the test is its own text and not a guess.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parts.includes('..');
    // ```
    return parts.contains(&"..");
}

/// What:
///  Whether a process runs in the requester's unit's own control group,
///  or in a control group below it,
///  or anywhere in that group's hierarchy where the group is the root of its namespace.
/// Why:
///  The kernel's own tasks file names the processes of one control group and not of the groups below it,
///  and a process that moved into a group of its own under the unit is still one the unit holds,
///  so the two are spared as one half.
///  The requester's group is the root of its hierarchy when its namespace makes it one,
///  which is the group a container that has such a namespace prints of every task,
///  so a holder of that container is spared:
///  the design hands such a holder to the child the command detaches,
///  and a rule that answered no group there ended a holder that stood exactly where the removal itself stood,
///  which the gate's container showed on 2026-11-30.
///  Every group of that container that descends from the root sits below it,
///  which is why the root's answer is every path of its hierarchy that holds no climb:
///  the unit half above already spares a group below the unit,
///  and a root answers its own groups the same way.
///  A path that climbs out of the root is no group of that hierarchy,
///  so it takes the answer above and not this one (`climbs_out_of_the_root`).
///  Whether a group below a command's own group is the command's own group is the one reading this rests on,
///  and the design's sentence names only the group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runsInTheUnitsCgroup = (where: string, unit: string): boolean => {
///   if (isTheRootOfItsHierarchy(unit)) return !climbsOutOfTheRoot(where) && where.startsWith('/');
///   const held = components(where); const mine = components(unit);
///   return held.length >= mine.length && mine.every((part, at) => held[at] === part);
/// };
/// ```
pub(crate) fn runs_in_the_units_cgroup(
    where_it_runs: &str,
    the_requesters_cgroup: &str,
) -> bool {
    // What: the root of the hierarchy spares every path of it that holds no climb, as the unit's own group spares
    //       every group below it.
    // Why:  a component-wise prefix cannot place a path of no component at all, and dropping the test there answered no
    //  group for the one group a container's command stands in; sparing every path of that hierarchy is what the
    //  unit half answers, applied to a group every other group of the container sits under.
    //  A path that climbs out of the root names a group outside that hierarchy, and the kernel prints it with the same
    //  leading slash, so the climb is the one thing this answer must not spare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isTheRootOfItsHierarchy(theRequestersCgroup)) return !climbsOutOfTheRoot(whereItRuns) && whereItRuns.startsWith('/');
    // ```
    if is_the_root_of_its_hierarchy(the_requesters_cgroup) {
        return !climbs_out_of_the_root(where_it_runs) && where_it_runs.starts_with('/');
    }
    let holder: Vec<&str> = components_of(where_it_runs);
    let requester: Vec<&str> = components_of(the_requesters_cgroup);
    // What: whether every component of the requester's path begins the holder's, in the same order.
    // Why:  that is what "the same control group, or one below it" means to the kernel's own paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return holder.length >= requester.length && requester.every((part, at) => holder[at] === part);
    // ```
    return !requester.is_empty()
        && holder.len() >= requester.len()
        && holder[..requester.len()] == requester[..];
}

/// What:
///  Whether a process sits above the requester's own unit,
///  judged by the two unified control-group paths alone.
/// Why:
///  The manager's own processes live in `init.scope` inside its unit,
///  which is beside the requester's unit rather than inside its path,
///  so a prefix test alone would leave the manager endable.
///  Three facts answer it:
///  the holder's path climbs out of the root of the command's own control-group namespace,
///  which is a group that namespace does not hold at all,
///  the holder's control group is one the requester's own sits inside,
///  which is what a component-wise prefix says,
///  and the holder's group is the account's own manager's unit or the group
///  inside it the manager's own processes stand in,
///  which is worked out from the `user-<number>.slice` the requester's path names.
///  A unit beside the requester's,
///  under the same manager and the same slices,
///  is none of the three,
///  so the rule does not spare the account's own units and the act still has something to end.
///  A climb is above whatever the requester is:
///  the manager's `init.scope` reaches a reader rooted below it as a climb that then names a group,
///  and that path holds no `user-<number>.slice` component to work the manager out from
///  (the design's accepted cost,
///  "a container's removal has no manager clause"),
///  so refusing every climb is the one reading under which the README's promise that no count ends the manager stays true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const above = (where: string, requester: string): boolean => {
///   if (climbsOutOfTheRoot(where)) return true;
///   if (isAProperPrefixOf(where, requester)) return true;
///   const manager = theAccountsManagersGroup(requester);
///   return manager !== undefined && (where === manager || where === `${manager}/${THE_MANAGERS_OWN_GROUP}`);
/// };
/// ```
pub(crate) fn runs_above_the_unit(
    where_it_runs: &str,
    the_requesters_cgroup: &str,
) -> bool {
    // What: whether the holder's printed path climbs out of the root of the namespace the two paths were read in.
    // Why:  such a path names a group that namespace does not hold,
    //  which lies above the requester by the only reading of the text there is,
    //  and it is the whole cost this rule takes: a task of a unit beside the requester's own,
    //  seen through a namespace rooted below it, is refused and not ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (climbsOutOfTheRoot(whereItRuns)) return true;
    // ```
    if climbs_out_of_the_root(where_it_runs) {
        return true;
    }
    let holder: Vec<&str> = components_of(where_it_runs);
    let requester: Vec<&str> = components_of(the_requesters_cgroup);
    // What: whether the holder's whole path is a proper part of the requester's, which is a control group the
    //       requester's own sits inside.
    // Why:  a process left directly in an enclosing slice or unit has no deeper group of its own to name, and its path
    //       is the only thing that shows it sits above the requester.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holder.length > 0 && holder.length < requester.length && holder.every((part, at) => part === requester[at])) return true;
    // ```
    if !holder.is_empty()
        && holder.len() < requester.len()
        && holder[..] == requester[..holder.len()]
    {
        return true;
    }
    // What: the account's own manager's unit, worked out from the requester's path, or nothing where its path names no
    //       account's slice.
    // Why:  the manager runs the requester's unit and is never ended by any count, and its own group is a sibling of
    //       the requester's when that unit is a session scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manager = theAccountsManagersGroup(theRequestersCgroup);
    // if (manager === undefined) return false;
    // ```
    let Some(manager) = the_accounts_managers_group(the_requesters_cgroup) else {
        return false;
    };
    let managers_unit: Vec<&str> = components_of(manager.as_str());
    // What: whether the holder's group is that unit's own group.
    // Why:  a task the manager itself runs in sits in the unit's group and not in a scope of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sameComponents(holder, managersUnit)) return true;
    // ```
    if holder == managers_unit {
        return true;
    }
    // What: the group the manager's own processes stand in, one step inside its unit.
    // Why:  on this machine that group held the manager's tasks while the unit's own group held none, so a rule that
    //       spared only the unit's group would leave the manager endable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const managersOwn = [...managersUnit, THE_MANAGERS_OWN_GROUP];
    // return sameComponents(holder, managersOwn);
    // ```
    let mut the_managers_own: Vec<&str> = managers_unit;
    the_managers_own.push(THE_MANAGERS_OWN_GROUP);
    return holder == the_managers_own;
}

/// What:
///  The account's own user manager's unit,
///  worked out from a control-group path that sits in the account's slice.
/// Why:
///  `user.slice/user-1000.slice` names the account,
///  and the manager that runs everything the account starts is `user@1000.service` inside it,
///  so one path is enough to name the manager without asking it anything.
///  A path that names no `user-<number>.slice` answers nothing:
///  a container and a system unit have no such manager above them,
///  and pid 1 is spared by its own half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theAccountsManagersGroup = (requester: string): string | undefined => {
///   const parts = components(requester);
///   for (let at = parts.length - 1; at >= 0; at -= 1) {
///     const number = numberInAnAccountSlice(parts[at]);
///     if (number === undefined) continue;
///     return [...parts.slice(0, at + 1), `user@${number}.service`].join('/');
///   }
///   return undefined;
/// };
/// ```
fn the_accounts_managers_group(the_requesters_cgroup: &str) -> Option<String> {
    let components: Vec<&str> = components_of(the_requesters_cgroup);
    // What: the deepest component that names an account's slice, taken from the innermost outward.
    // Why:  a container's own paths may name several, and the innermost one is the account whose manager runs the
    //       requester.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let at = components.length - 1; at >= 0; at -= 1) { ... }
    // ```
    for at in (0..components.len()).rev() {
        // What: the number this component names an account by, when it is a `user-<number>.slice`.
        // Why:  any other component names another slice or a unit, and neither says which manager runs the requester.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = accountSliceNumber(components[at]);
        // if (number === undefined) continue;
        // ```
        let Some(number) = account_slice_number(components[at]) else {
            continue;
        };
        // What: the account's slice and its manager's unit, joined the way the kernel writes both.
        // Why:  the two paths a comparison reads are spelled exactly as `/proc/<pid>/cgroup` spells them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `/${[...components.slice(0, at + 1), `user@${number}.service`].join('/')}`;
        // ```
        let mut kept: Vec<&str> = components[..=at].to_vec();
        let manager: String = format!("{ACCOUNT_MANAGER_START}{number}{SERVICE_SUFFIX}");
        kept.push(manager.as_str());
        return Some(format!("/{}", kept.join("/")));
    }
    // What: nothing, which is the answer a path inside no account's slice gets.
    // Why:  no manager of an account runs such a process, so the set has no manager of its own to spare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  The number a component names an account's slice by,
///  when it is one.
/// Why:
///  systemd names the slice of an account's units `user-<number>.slice`,
///  and the manager of that account `user@<number>.service`,
///  so the number is what turns one into the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountSliceNumber = (component: string): string | undefined => {
///   if (!component.startsWith('user-') || !component.endsWith('.slice')) return undefined;
///   const middle = component.slice('user-'.length, component.length - '.slice'.length);
///   return /^[0-9]+$/.test(middle) ? middle : undefined;
/// };
/// ```
fn account_slice_number(component: &str) -> Option<String> {
    // What: what sits between the slice's own prefix and suffix, when both are there.
    // Why:  `user.slice` and a unit's name each fail one of the two, and neither names an account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const middle = component.startsWith('user-') && component.endsWith('.slice') ? component.slice(4, -6) : undefined;
    // ```
    let Some(rest) = component.strip_prefix(ACCOUNT_SLICE_START) else {
        return None;
    };
    let Some(middle) = rest.strip_suffix(SLICE_SUFFIX) else {
        return None;
    };
    // What: whether what sits between them is a number, which every account's slice holds.
    // Why:  a slice named `user-mail.slice` names no account, so it names no manager either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (middle === '' || ![...middle].every((character) => character >= '0' && character <= '9')) return undefined;
    // ```
    if middle.is_empty() {
        return None;
    }
    for character in middle.chars() {
        if !character.is_ascii_digit() {
            return None;
        }
    }
    // What: the number as the kernel spells it, which is the text the manager's own name repeats.
    // Why:  the manager's name is built from this text and never from a number this program reformats.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return middle;
    // ```
    return Some(String::from(middle));
}

/// What:
///  The holder a matcher hands the preflight,
///  or nothing when no half of the never-end set holds it.
/// Why:
///  `PreflightReads::protected` is this pair and nothing else,
///  so the reading that decides it is here rather than in a matcher the round
///  that asks the request will build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const protectedHolder = theHolderTheSetSpares(set, holder, whereItRuns);
/// ```
pub(crate) fn the_holder_the_set_spares(
    set: &TheNeverEndSet,
    holder: &ProcessRecord,
    where_it_runs: &str,
) -> Option<(i32, SparedBy)> {
    // What: the half that spares this holder, if any, paired with its number, which is the refusal's own shape.
    // Why:  a refusal names the holder a person has to release and the reason the removal would not end it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sparedBy = set.whySpared(holder, whereItRuns);
    // return sparedBy === undefined ? undefined : [holder.pid, sparedBy];
    // ```
    let spared_by: SparedBy = set.why_spared(holder, where_it_runs)?;
    return Some((holder.pid, spared_by));
}

/// What:
///  The half a spare names once its process number is set aside.
/// Why:
///  Selecting it through a named function keeps a caller free of a closure.
pub(super) fn the_half_of_a_spared_holder(spared: (i32, SparedBy)) -> Option<SparedBy> {
    return Some(spared.1);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_never_end_set_tests.rs"]
mod tests;

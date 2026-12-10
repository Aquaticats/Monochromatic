//! What:
//!  The sentences this act's stop prints:
//!  the sentence for a unit it stopped,
//!  the sentence for a unit whose tasks it ended where the stop did not end it,
//!  and the sentence of each refusal the stop can make.
//! Why:
//!  A person reads these,
//!  so each names the unit,
//!  where its namespace kept the clone,
//!  and the one command that starts the unit again,
//!  which is what the owner's answer asks the report to carry:
//!  the report names the unit it stopped so the person can start it again
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  the section of 2026-12-02T05:07:20-05:00).
//!  Every refusal also says what stands after it:
//!  the act runs after the clone left its slot and its plan was written,
//!  so nothing further of this act was stopped,
//!  and the act's own sentence names the command that puts the clone back.
//!  The slot and the unit are shell words a person pastes,
//!  so each is quoted for a shell where the sentence builds a command,
//!  through the crate's one quoter.
//!  The `systemctl` command that starts a unit again ends its options with `--`,
//!  which makes a unit whose name begins with a dash the operand it is,
//!  and not another option.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sentence = theSentenceOfAStoppedUnit(slot, holder, stopped);
//! const refusal = theLineThatCannotBeRead(slot, holder, file, answer);
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHolderItCannotEnd;
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_service_unit_stopped_through_the_accounts_manager::StoppedUnit;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::EndResult;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_acts_journal_lines::AUnitsTasksEnded;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_weighing_the_act_makes::AHolderTheActWeighed;
use std::path::Path;

/// What:
///  The words this act's stop uses for the unit it stopped,
///  which the sentence it prints and the guest arm that reads that sentence both spell the same way.
/// Why:
///  The arm judges the report by these words rather than by a copy of them,
///  so a change to the sentence reaches the arm instead of leaving it judging words the stop no longer writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WORDS_OF_A_STOPPED_UNIT = 'stopped the service unit';
/// ```
pub(crate) const THE_WORDS_OF_A_STOPPED_UNIT: &str = "stopped the service unit";

/// What:
///  The sentence a person reads about one unit this removal stopped.
/// Why:
///  It names the unit,
///  where its namespace kept the clone,
///  and the one command that starts the unit again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(`two forces were given, so this removal of the slot ${slot} stopped the service unit ${unit} ...`);
/// ```
pub(super) fn the_sentence_of_a_stopped_unit(
    slot: &str,
    holder: &AHolderTheActWeighed,
    stopped: &StoppedUnit,
) -> String {
    // What: the command that starts the unit again, with the mark that ends `systemctl`'s options before the unit.
    // Why:  a unit is a name a person reads back from the manager and may be one that begins with a dash, and
    //       `systemctl --user start -- --foo.service` reads such a name as the unit, where
    //       `systemctl --user start --foo.service` answers `unrecognized option '--foo.service'` (measured on
    //       systemd 262 here with a name no unit holds, so nothing was started).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `... start the unit again with `systemctl --user start -- ${shellQuote(Path.from(stopped.unit))}`.`;
    // ```
    return format!(
        "two forces were given, so this removal of the slot {} {words} {} of this account's own user manager, which kept the clone at {} in mount namespace {}, and that copy went with the unit's namespace; start the unit again with `systemctl --user start -- {}`.",
        shell_quote(Path::new(slot)),
        shell_quote(Path::new(stopped.unit.as_str())),
        the_points_of(holder),
        holder.namespace,
        shell_quote(Path::new(stopped.unit.as_str())),
        words = THE_WORDS_OF_A_STOPPED_UNIT
    );
}

/// What:
///  The sentence a person reads about one unit the manager did not stop,
///  whose tasks this removal ended itself.
/// Why:
///  The person has to know which of the three states the stop met,
///  what became of each task,
///  and what one read of the unit answered afterwards,
///  because a unit that stayed or came back may hold the next clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(`two forces were given, so this removal of the slot ${slot} asked this account's own user manager to stop ${unit} ...`);
/// ```
pub(super) fn the_sentence_of_a_units_tasks_ended(
    slot: &str,
    holder: &AHolderTheActWeighed,
    ended: &AUnitsTasksEnded<'_>,
) -> String {
    // What: each task and what became of it, as one run a person reads.
    // Why:  a sentence that said only that the tasks were ended would not say
    //       which process went and which did not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tasks = ended.ended.map(([pid, result]) => `${pid}:${result.word()}`).join(', ');
    // ```
    let mut tasks: String = String::new();
    for (pid, result) in ended.ended {
        if !tasks.is_empty() {
            tasks.push_str(", ");
        }
        tasks.push_str(pid.to_string().as_str());
        tasks.push(':');
        tasks.push_str(result.word());
    }
    // What: the same command, with the mark that ends `systemctl`'s options before the unit it names.
    // Why:  every command of this file that starts a unit takes the mark, so a reader meets one spelling of it
    //       wherever a stop says how to put its unit back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `... Start the unit again with `systemctl --user start -- ${unit}`.`;
    // ```
    return format!(
        "two forces were given, so this removal of the slot {slot} asked this account's own user manager to stop the service unit {unit}, which kept the clone at {points} in mount namespace {namespace}.\nThe manager did not end it ({why}, {said}): the unit's tasks were ended through this removal's own signal stage, and what became of each is {tasks}.\nOne read of the unit after the last signal answered {after}: {after_said}.\nStart the unit again with `systemctl --user start -- {unit}`.",
        slot = shell_quote(Path::new(slot)),
        unit = shell_quote(Path::new(ended.unit)),
        points = the_points_of(holder),
        namespace = holder.namespace,
        why = ended.why,
        said = ended.said,
        tasks = tasks,
        after = ended.after,
        after_said = ended.said,
    );
}

/// What:
///  Where one holder namespace keeps the clone,
///  as that namespace spells it.
/// Why:
///  A person reads where the copy stands rather than a namespace's number alone,
///  and the act's own sentence for an ending joins the same paths the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const points = holder.mounts.map((mount) => mount.mountPoint).join(', ');
/// ```
fn the_points_of(holder: &AHolderTheActWeighed) -> String {
    let mut points: Vec<String> = Vec::with_capacity(holder.mounts.len());
    for mount in &holder.mounts {
        points.push(mount.mount_point.display().to_string());
    }
    return points.join(", ");
}

/// What:
///  The one clause every refusal of this act ends with:
///  what stands where the stop could not go on.
/// Why:
///  The act runs after the clone left its slot and its plan was written,
///  so a person reads that nothing further of this act was stopped or ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clause = `Nothing further was stopped after that point, and the removal of the slot ${slot} ended no further holder.`;
/// ```
pub(super) fn the_stop_that_could_not_be_followed(slot: &str) -> String {
    return format!(
        "Nothing further was stopped after that point, and the removal of the slot {} ended no further holder.",
        shell_quote(Path::new(slot))
    );
}

/// What:
///  The sentence a person reads when a locked unit's own control-group line could
///  not be read where the stop names the unit.
/// Why:
///  The stop names the unit from that line,
///  so a line this account cannot read stops the removal before it stops
///  anything,
///  and the sentence names the file,
///  the answer and the state it leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = `two forces were given, and this removal of the slot ${slot} could not name ...`;
/// ```
pub(super) fn the_line_that_cannot_be_read(
    slot: &str,
    holder: &AHolderTheActWeighed,
    file: &str,
    answer: &str,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "two forces were given, and this removal of the slot {} could not name the service unit of this account's own user manager that holds the clone: the control-group line of task {} at {} answered {}, so nothing was stopped and nothing was ended.\n{}",
            shell_quote(Path::new(slot)),
            holder.proved.pid,
            shell_quote(Path::new(file)),
            answer,
            the_stop_that_could_not_be_followed(slot)
        ),
    };
}

/// What:
///  The sentence a person reads when a locked holder's line no longer names a unit
///  of this account's own user manager.
/// Why:
///  The act stops a unit of that manager and no other,
///  so a task that has left one is a state the removal refuses rather than
///  guesses at,
///  and the sentence names the read's own reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = `two forces were given, and this removal of the slot ${slot} found that the unit is no longer one ...`;
/// ```
pub(super) fn the_unit_that_is_no_longer_ours(
    slot: &str,
    holder: &AHolderTheActWeighed,
    word: &str,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "two forces were given, and this removal of the slot {} found that the service unit holding the clone in mount namespace {} is no longer one of this account's own user manager's ({word}), so nothing was stopped and nothing was ended.\n{}",
            shell_quote(Path::new(slot)),
            holder.namespace,
            the_stop_that_could_not_be_followed(slot)
        ),
    };
}

/// What:
///  The sentence a person reads when no session bus of this account answered.
/// Why:
///  The stop is made through the person's own manager and through nothing else,
///  so a session with no bus is a refusal that says what stands rather than a
///  signal this act would send instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = `two forces were given, and this session has no bus of its own ...`;
/// ```
pub(super) fn the_bus_that_is_not_there(slot: &str) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "two forces were given, and this removal of the slot {} met a locked holder that is a service unit of this account's own user manager, and this session has no bus of its own to ask that manager on, so nothing was stopped and nothing was ended.\n{}",
            shell_quote(Path::new(slot)),
            the_stop_that_could_not_be_followed(slot)
        ),
    };
}

/// What:
///  The sentence a person reads when a unit's tasks outlived the stage that ended
///  them.
/// Why:
///  The unit still holds the clone,
///  so the removal stops rather than destroying the clone's history behind a
///  holder it could not end,
///  and the sentence names each task and what the stage found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = `two forces were given, and these tasks of the unit ${unit} did not end: ...`;
/// ```
pub(super) fn the_units_tasks_that_would_not_end(
    slot: &str,
    unit: &str,
    left: &[(i32, EndResult)],
) -> AHolderItCannotEnd {
    let mut tasks: String = String::new();
    for (pid, result) in left {
        if !tasks.is_empty() {
            tasks.push_str(", ");
        }
        tasks.push_str(pid.to_string().as_str());
        tasks.push(':');
        tasks.push_str(result.word());
    }
    return AHolderItCannotEnd {
        said: format!(
            "two forces were given, and this removal of the slot {} stopped the service unit {} of this account's own user manager, whose tasks it then ended through its own signal stage, and these did not end: {tasks}.\n{}",
            shell_quote(Path::new(slot)),
            shell_quote(Path::new(unit)),
            the_stop_that_could_not_be_followed(slot)
        ),
    };
}

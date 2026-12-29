//! What:
//!  The sentences the settling command says:
//!  the way on when a hold stops it,
//!  the program behind that hold,
//!  the condition it is safe under,
//!  and one line for each batch it dealt with.
//! Why:
//!  Every refusal of the settling changes nothing and says what to do,
//!  so its words are the larger half of it;
//!  they stand in a file of their own,
//!  and the file that runs the settling names them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // heldBack(open, instance, because); lineOf(batch); unansweredLine(batch); sayCondition(out)
//! ```

/// Import a name another program chose,
///  shown so no byte of it can act on the line it lands in,
///  and the backticks that line puts around it.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
/// Import the action a refusal ends in.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::Action;
/// Import the batches the recovery settled and the ones it could not examine.
use crate::the_background_commit_helper::settling_the_batches_an_earlier_service_left_open::earlier_service_journal_adopted::{
    SettledBatch,
    UnansweredBatch,
};
/// Import the cause of a hold,
///  and the program a hold rests on.
use crate::names_kept_from_the_earlier_release::reading_one_process_command_line_to_find_the_earlier_service::earlier_service_process_look_answers::{
    Hold,
    Holding,
};
/// Import the program a hold cannot rule out.
use crate::names_kept_from_the_earlier_release::telling_whether_an_earlier_commit_service_still_runs::earlier_service_unsure_program::UnsureProgram;
/// Import what became of one batch.
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::service_land_finish::Handled;
/// Import the unit names of this worktree's earlier service,
///  which a person stops.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::{
    earlier_service_unit_instance,
    earlier_socket_unit_instance,
};

/// The command as a person types it,
/// named in every message about it.
pub(super) const COMMAND: &str = "git monochromatic-git-policy-cli service settle-earlier-batches";

/// The noun that agrees with a count:
/// "batch" for one,
/// "batches" for any other number.
fn batch_noun(count: usize) -> &'static str {
    return if count == 1 { "batch" } else { "batches" };
}

/// The count with its noun,
/// as "1 batch" or "3 batches".
pub(super) fn batches(count: usize) -> String {
    return format!("{count} {}", batch_noun(count));
}

/// The past-tense verb that agrees with a count,
/// as "was" for one and "were" for any other number.
fn was_or_were(count: usize) -> &'static str {
    return if count == 1 { "was" } else { "were" };
}

/// What:
///  What to do about the cause of a hold,
/// in plain words,
/// with the units that are the cause and no others.
/// Why:
///   The look tells this worktree's own socket and helper from the single service of the first releases,
/// which serves every worktree;
/// the units to stop differ,
/// and stopping the wrong ones would leave the command refusing again.
/// A listening socket does not stop by waiting,
/// so the wait for an idle exit is offered only for a helper that runs with no socket listening,
///  which the look reports after the sockets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wayOn = (holding: Holding, instance: string): string => ...
/// ```
fn way_on(
    holding: &Holding,
    instance: &str,
) -> String {
    let because: Hold = holding.because;
    let own_units: String = format!(
        "`systemctl --user stop {} {}`",
        earlier_socket_unit_instance(instance),
        earlier_service_unit_instance(instance)
    );
    let shared_units: String =
        format!("`systemctl --user stop {SHARED_SOCKET_UNIT} {SHARED_SERVICE_UNIT}`");
    let again: String = format!("Then run `{COMMAND}` again.");
    return match because {
        Hold::InstanceSocketListens => format!(
            "To go on, stop this worktree's earlier units with {own_units} when no commit by the earlier release is running here (the next commit made with this release stops the socket by itself unless its service is running). {again}"
        ),
        Hold::InstanceHelperRuns => format!(
            "To go on, either stop it with {own_units} when no commit by the earlier release is running here, or wait: nothing listens that could start it again, and it exits by itself when idle, three hours after its last client. {again}"
        ),
        Hold::SharedSocketListens => format!(
            "That service serves every worktree of this account, so stopping it ends it for all of them. The next commit made with this release, in any worktree, retires it by itself: it asks the service to finish its batch and exit, then stops its units (if the service is still working after ten seconds, that commit stops and says so). Or stop it now with {shared_units} when no commit by the earlier release is running in any worktree. {again}"
        ),
        Hold::SharedHelperRuns => format!(
            "That service serves every worktree of this account. The next commit made with this release, in any worktree, retires it by itself: it asks the service to finish its batch and exit, then stops its units (if the service is still working after ten seconds, that commit stops and says so). Or stop it now with {shared_units} when no commit by the earlier release is running in any worktree, or wait: nothing listens that could start it again, and it exits by itself when idle, three hours after its last client. {again}"
        ),
        Hold::HelperUnsure => match holding.program.as_ref() {
            Some(program) => unsure_way_on(
                program,
                own_units.as_str(),
                shared_units.as_str(),
                again.as_str(),
            ),
            None => format!(
                "It is not known which one, so to go on, stop this worktree's earlier units with {own_units} and the single service of the first releases with {shared_units} (that one serves every worktree), when no commit by the earlier release is running. {again}"
            ),
        },
        Hold::CannotLook => format!(
            "To go on, try again in a moment. If it keeps happening, this program cannot read the list of running programs and sockets on this machine, and the batches stay open. {again}"
        ),
    };
}

/// What:
///  What to do when a program that cannot be ruled out holds the command back:
/// wait for it,
/// stop it,
/// or stop the earlier units
///  when it is one,
/// then run the command again.
/// Why:
///   The program may be an earlier commit service or an unrelated tool that happens to take a `--journal` option,
/// and this check cannot tell which.
/// Stopping the earlier units ends the first kind and leaves the second running,
/// so the text says which way clears which case;
/// only waiting for the program or stopping it clears both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unsureWayOn = (program: UnsureProgram, ownUnits: string, sharedUnits: string, again: string): string => ...
/// ```
fn unsure_way_on(
    program: &UnsureProgram,
    own_units: &str,
    shared_units: &str,
    again: &str,
) -> String {
    let pid: u32 = program.pid;
    return format!(
        "To go on, do one of these: wait for process {pid} to end; stop it yourself if it is yours to stop (for example by closing the program that started it); or, if it is an earlier commit service, stop this worktree's earlier units with {own_units} and the single service of the first releases with {shared_units} (that one serves every worktree), when no commit by the earlier release is running. Stopping those units does not end an unrelated program, so for such a program only waiting for it or stopping it clears this. {again}"
    );
}

/// What:
///  The sentences that name the program behind a hold that rests on a folder this check could not resolve,
/// or nothing for any other hold.
/// Why:
///   The person must be able to tell what blocks the command:
/// the process ID and the program it runs,
/// the folder that did not resolve and the system's answer,
/// and why that is not enough to rule the program out.
/// The look stops at the first such program,
/// so the text says another may be named once this one is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programSentences = (holding: Holding): string => holding.program ? `That program is process ...` : ''
/// ```
fn program_sentences(holding: &Holding) -> String {
    return format!(
        "{}{}",
        unsure_program_sentences(holding),
        unreadable_process_sentences(holding)
    );
}

/// What:
///  The sentences that name the program behind a hold whose folder this check could not resolve,
/// or nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unsureProgramSentences = (holding: Holding): string => holding.program ? `That program is process ...` : ''
/// ```
pub(super) fn unsure_program_sentences(holding: &Holding) -> String {
    let Some(program) = holding.program.as_ref() else {
        return String::new();
    };
    let pid: u32 = program.pid;
    let folder: String = shown_so_it_cannot_rewrite_the_line(
        program.journal_word.as_str(),
        TheWrappingAroundTheName::Backticks,
    );
    let relative: String = if program.journal_word_is_relative {
        format!(" (a relative path, looked up in the working directory of process {pid})")
    } else {
        String::new()
    };
    return format!(
        " That program is process {pid}, running `{}` (its other arguments are not shown, because any of them can be a secret). This check looked up the folder its `--journal` option names, `{folder}`{relative}, and the system answered: {}. A folder that cannot be looked up cannot be compared with this worktree's earlier journals, so process {pid} cannot be ruled out as the earlier commit service of this worktree, and an unrelated program that takes a `--journal` option looks the same. It is the first such program this check found; another may be named once it is gone.",
        shown_so_it_cannot_rewrite_the_line(
            program.program.as_str(),
            TheWrappingAroundTheName::Backticks
        ),
        program.reason
    );
}

/// What:
///  The sentences that name the process whose command line this check could not read,
/// its name as the kernel keeps it,
/// what the kernel answered,
/// and the two ways past it,
/// or nothing when no such process stopped the look.
/// Why:
///   A process nobody may read cannot be ruled out as the earlier commit service,
/// so the command refuses;
/// its reason otherwise says only that a look ran out of time,
/// which no one can clear.
/// The name is the kernel's own (`/proc/<pid>/comm`),
/// never a word of its command line,
///  because any of those can be a secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unreadableProcessSentences = (holding: Holding): string => holding.unreadable ? `This check could not read ...` : ''
/// ```
pub(super) fn unreadable_process_sentences(holding: &Holding) -> String {
    let Some(unreadable) = holding.unreadable.as_ref() else {
        return String::new();
    };
    let pid: u32 = unreadable.pid;
    return format!(
        " This check could not read the command line of process {pid}, which the kernel calls `{}`, and the system answered: {}. A process whose arguments cannot be read cannot be compared with this worktree's earlier journals, so process {pid} cannot be ruled out as the earlier commit service of this worktree. To go on, wait for process {pid} to end, or stop it yourself if it is yours to stop, and run `{COMMAND}` again. It is the first such process this check found; another may be named once it is gone.",
        shown_so_it_cannot_rewrite_the_line(
            unreadable.program.as_str(),
            TheWrappingAroundTheName::Backticks
        ),
        unreadable.reason
    );
}

/// The socket unit of the single service of the first releases,
/// which served every worktree.
const SHARED_SOCKET_UNIT: &str = "cli-git.socket";

/// The service unit of the single service of the first releases.
const SHARED_SERVICE_UNIT: &str = "cli-git.service";

/// What is said before the command acts:
/// the condition it is safe under.
const CONDITION: &str = "Settling is safe only when no wrapper of the earlier release is in use in this worktree at this moment: such a wrapper sets its commit service up again and can start the earlier helper while this runs, and two services could then settle one batch. No earlier socket listens and no earlier helper runs now, so the command goes on.\n";

/// The exit for a settling that a hold stopped:
/// how many batches stay open,
/// the cause with the program behind it and the way on.
pub(super) fn held_back(
    open: usize,
    instance: &str,
    because: Holding,
) -> Action {
    return Action::Exit {
        code: 1,
        stdout: String::new(),
        stderr: format!(
            "{} the earlier release's commit service left open for this worktree {} not settled, because {}.{} Nothing was changed. {}\n",
            batches(open),
            was_or_were(open),
            because.because.words(),
            program_sentences(&because),
            way_on(&because, instance)
        ),
    };
}

/// Say the safety condition on `out` and flush it,
/// so it reaches the person before anything is changed.
pub(super) fn say_condition(out: &mut dyn std::io::Write) -> std::io::Result<()> {
    out.write_all(CONDITION.as_bytes())?;
    return out.flush();
}

/// Whether the settling left a batch open.
pub(super) fn is_still_open(batch: &SettledBatch) -> bool {
    return batch.report.handled == Handled::StillOpen;
}

/// A line about one batch the settling dealt with.
pub(super) fn line_of(batch: &SettledBatch) -> String {
    let seq: u64 = batch.report.seq;
    let journal = batch.journal.display();
    return match batch.report.handled {
        Handled::Finished => format!("finished batch {seq} in {journal}\n"),
        Handled::StillOpen => format!(
            "left open batch {seq} in {journal}: the index lock is held or a record cannot be read; run the command again\n"
        ),
        Handled::Left => format!(
            "left on disk batch {seq} in {journal}: its branch does not show it as landed, and a landing in progress writes its intent first, so the earlier helper settles it at its own start\n"
        ),
        Handled::Dropped => format!("dropped the intent of batch {seq} in {journal}\n"),
        Handled::Held => format!(
            "left batch {seq} in {journal} held: a reference lock on its branch stands, or a Git process that moves the branch still runs, and the next command or landing that finds neither decides it\n"
        ),
    };
}

/// A line about a batch the recovery could not examine,
/// naming it and its journal.
pub(super) fn unanswered_line(batch: &UnansweredBatch) -> String {
    return format!(
        "batch {} in {} could not be examined: Git gave no answer about its branch (its repository may be unavailable); it stays on disk, nothing was discarded\n",
        batch.seq,
        batch.journal.display()
    );
}

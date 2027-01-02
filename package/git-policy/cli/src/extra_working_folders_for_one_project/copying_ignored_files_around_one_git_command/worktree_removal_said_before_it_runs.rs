//! What:
//!  The opening lines one bound slot's removal says,
//!  and the order of saying one before the removal runs.
//! Why:
//!  A whole clone's removal destroys a dataset and every snapshot of it,
//!  which takes as long as the pool takes,
//!  and a person waiting at a terminal cannot tell a removal that runs from
//!  one that hung unless the line that says a removal runs here is out before the work starts.
//!  A kill in the middle leaves the plan it wrote and,
//!  with this line out,
//!  a terminal that says a removal was running.
//!  The line is said first and the removal runs second,
//!  in this order and in one call,
//!  so no caller can run the one without the other and no caller can put the line after the work.
//!  A terminal that refuses the line is not a reason to keep the removal from running:
//!  the line is the wrapper's own notice and the removal is what the person asked for,
//!  so a refused write is dropped and the removal runs all the same
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 16).
//!  Nor is a terminal that stopped reading:
//!  a write into a pipe nobody drains waits in the kernel until a reader resumes,
//!  so the release hands this call the crate's own stream of standard error,
//!  which writes each line on a thread of its own,
//!  waits for it no longer than the notice ceiling of `foundation`'s queue,
//!  and answers an error when the reader took none of it
//!  (`waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/standard_error_off_the_calling_thread.rs`,
//!  issue 6421).
//!  A line the reader took is out before the removal starts,
//!  and both a refused line and one a stopped reader took nothing of are dropped.
//!  That stream writes this process's standard error descriptor and never `std::io::stderr()`,
//!  whose one lock a write left behind at the ceiling would hold for every later line of the process
//!  (`waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/standard_error_descriptor.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = theOpeningLine({ target, resuming, forces, arm: 'live' });
//! const answer = sayThenRunTheRemoval({ said, saidTo: stderr, theRemoval: () => remove() });
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::THE_REMOVALS_WORDS;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::TheRemovalAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::THE_FORCES_THAT_PASS_WHAT_A_PERSON_PUT_THERE;
use std::io::Write;
use std::path::Path;

/// Which of the two opening lines a removal says.
/// Why:
///  A live removal says that it runs,
///  and a reading that answers for the pool instead of removing anything says
///  that it is refused and what the lines after it hold,
///  so the arm decides which sentence a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheOpeningLinesArm = 'live' | 'refused';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TheOpeningLinesArm {
    /// The removal this machine's own device runs.
    Live,
    /// The reading a control answers for the pool,
    /// which removes nothing.
    Refused,
}

/// What:
///  What one removal's opening line is made of:
///  the slot the command named,
///  the sentence about a plan a run resumes,
///  the force count,
///  and which of the two lines is said.
/// Why:
///  The slot's state and the plan are what the line has to name to be worth reading,
///  and the force count is what tells a person which spellings this removal answers,
///  so they travel together and no caller can print a line about another slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRemovalsOpeningLine = { target: string; plan?: string; forces: number; arm: 'live' | 'refused' };
/// ```
pub(crate) struct TheRemovalsOpeningLine<'a> {
    /// The slot's path,
    /// as the command named it.
    pub target: &'a Path,
    /// The destruction plan that stands for this clone,
    /// and nothing when no plan stands.
    pub plan: Option<&'a Path>,
    /// How many forces the command carried.
    pub forces: usize,
    /// Which of the two lines is said.
    pub arm: TheOpeningLinesArm,
}

/// What:
///  The line a removal says before it runs,
///  for the arm the caller names.
/// Why:
///  The two sentences differ in what they promise a person:
///  one says the removal runs here and that Git does not,
///  and the other says the pool is the caller's own answer,
///  so nothing was removed,
///  and that the lines after it say what a removal would prove and lose.
///  The live line also says what the force count a person typed does with the holders the removal meets,
///  because that count is the only thing the person decides about them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theOpeningLine({ target, resuming, forces, arm });
/// ```
pub(crate) fn the_reported_opening_line(line: &TheRemovalsOpeningLine<'_>) -> String {
    // A plan that stands is the record of what an earlier run destroyed, so the line says that this run resumes it
    //  rather than writing a second plan beside it.
    let resuming: String = match line.plan {
        Some(plan) => format!(
            " A removal's destruction plan at {} stands, so this run resumes it: it reads the plan, proves every name the plan records again, sends no request for a name the plan records as destroyed, carries the loss forward and ends the plan with the removal's own records.",
            plan.display()
        ),
        None => String::new(),
    };
    // What: what this command's force count does with a holder the removal meets.
    // Why:  one force and no force end no holder, and two forces ask the forced act to end the holders a fresh
    //       scan saw, through each holder's own pin, before the removal's first destroy; the line also says which
    //       process a scan names and which holder no read of this release names, because this is the one place a
    //       person is warned before anything is ended (the alpha.58 read's Finding 10).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holders = forces >= THE_FORCES_THAT_PASS_WHAT_A_PERSON_PUT_THERE ? handsItToTheForcedArm : endsNoHolder;
    // ```
    let holders: &'static str = if line.forces >= THE_FORCES_THAT_PASS_WHAT_A_PERSON_PUT_THERE {
        "Two forces ask the forced removal to end the holders a fresh all-namespace scan saw, through each holder's own pin; a scan names one task per mount namespace that keeps a copy, the lowest-numbered task of that namespace this account may read, which can be any task of the account and not the one using the clone, so what that task had not saved is lost. A holder that is this command's own session leader or one of its ancestors is ended by a child of the command's own session, and a holder that takes the clone after that act stops the destroy. A process of this command's own mount namespace that holds the clone through its working directory or an open file is named by no read of this release and is ended by no count: leaving that folder is what frees it."
    } else {
        "This removal ends no holder, because fewer than two forces were given: a holder a fresh all-namespace scan sees stops the removal."
    };
    return match line.arm {
        TheOpeningLinesArm::Live => format!(
            "the removal of `{}` runs here: a whole managed clone is bound to this slot, and {}.{} Git does not run. {} `{}` force(s) were counted in the words, and `README.md`'s force passage, in this crate's records, says which refusals this release's count passes and which issues still stand open against the rest.\n",
            line.target.display(),
            THE_REMOVALS_WORDS,
            resuming,
            holders,
            line.forces
        ),
        TheOpeningLinesArm::Refused => format!(
            "the removal of `{}` is refused: a whole managed clone is bound to this slot, and {}.{} The pool here is the caller's own answer and not this machine's device, which the whole removal needs, so nothing was removed and Git did not run; the lines after this one say what a removal would prove and lose.\n",
            line.target.display(),
            THE_REMOVALS_WORDS,
            resuming
        ),
    };
}

/// What:
///  The one plain line a running removal says on the terminal,
///  or the one plain line the refused arm says,
///  in words of `git commit` and `git push`.
/// Why:
///  a person removing a worktree needs only to know what runs and that commits stay,
///  while the full proof and every record word go to the removal log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = arm === 'live' ? `Removing the worktree at ${target}; its branch and commits stay in the repository.\n` : `The removal of ${target} did not run here; nothing was removed and Git did not run.\n`;
/// ```
pub(crate) fn the_opening_line(line: &TheRemovalsOpeningLine<'_>) -> String {
    return match line.arm {
        TheOpeningLinesArm::Live => format!(
            "Removing the worktree at `{}`; its branch and commits stay in the repository.\n",
            line.target.display()
        ),
        TheOpeningLinesArm::Refused => format!(
            "The removal of `{}` did not run here; nothing was removed and Git did not run.\n",
            line.target.display()
        ),
    };
}

/// What:
///  One line a person reads before a removal runs,
///  where it goes,
///  and the removal it announces.
/// Why:
///  The three travel together so the order is this file's rather than each caller's,
///  and a control hands in a stream and a removal of its own to read the order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SaidBeforeItRuns = { said: string; saidTo: Writer; theRemoval: () => Answer };
/// ```
pub(crate) struct TheRemovalSaidBeforeItRuns<'a> {
    /// The line or lines the person reads:
    /// what runs,
    /// and the slot's own report.
    pub said: &'a str,
    /// Where the line goes,
    /// which is the crate's own stream of this process's standard error in the release.
    pub said_to: &'a mut dyn Write,
    /// The removal the line announces.
    pub the_removal: &'a dyn TheRemovalToRun,
}

/// What:
///  The removal one opening line announces.
/// Why:
///   A removal with state carries it in a named type rather than a closure this crate cannot keep,
///  and a plain closure still implements this trait when it carries nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheRemovalToRun { run(): TheRemovalAnswer }
/// ```
pub(crate) trait TheRemovalToRun {
    /// Run the removal and answer what it came to.
    fn run(&self) -> TheRemovalAnswer;
}

impl<Run> TheRemovalToRun for Run
where
    Run: Fn() -> TheRemovalAnswer,
{
    fn run(&self) -> TheRemovalAnswer {
        return self();
    }
}

/// What:
///  Say the line,
///  then run the removal,
///  and answer what the removal answered.
/// Why:
///  The removal's own answer is what the command ends with,
///  and the line is said before it starts rather than after it ends,
///  so this is the one place the two are ordered.
///  The stream this crate says a notice through answers once its reader has the line,
///  and gives up at its own ceiling,
///  so a reader that stopped draining the terminal costs the person that line and never the removal,
///  and a reader that takes it has it out before the removal starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { saidTo.write(said); saidTo.flush(); } catch { debug(...) } return theRemoval();
/// ```
pub(crate) fn say_then_run_the_removal(said: TheRemovalSaidBeforeItRuns<'_>) -> TheRemovalAnswer {
    // A closed terminal, and a terminal this process's own notice queue gave up on, are not reasons to keep a removal
    //  the person asked for from running: the line is a notice and the removal is the work.
    let written = said.said_to.write_all(said.said.as_bytes());
    if let Err(error) = written {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "sayThenRunTheRemoval",
            format!("the line before the removal was not written: {error}").as_str(),
        );
    }
    let flushed = said.said_to.flush();
    if let Err(error) = flushed {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "sayThenRunTheRemoval",
            format!("the line before the removal was not flushed: {error}").as_str(),
        );
    }
    return said.the_removal.run();
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_said_before_it_runs_tests.rs"]
mod tests;

//! What:
//!  The signal stage the act ends its weighed holders through,
//!  and the two lines each ending leaves:
//!  one a person reads on the terminal,
//!  and one the journal holds.
//! Why:
//!  The weighing names every task something shows to hold the clone
//!  (`the_weighing_the_act_makes.rs`),
//!  and this file is what happens to them:
//!  a holder the removal never ends refuses the whole act in the command's read
//!  and is ended by the child the command detaches,
//!  and every other holder is asked out through its own pin,
//!  waited for and killed.
//!  The design makes the journal the record of who a forced removal ended
//!  (`the_acts_journal_lines.rs`),
//!  so each ending is written twice:
//!  once as the sentence a person reads,
//!  which names the process by its number and its command word,
//!  the namespace it stood in and the read that showed it held the clone,
//!  and once as the journal's own `blocker-ended` line,
//!  which names the same facts in the record's fields.
//!  A holder that went before its signal is reported as gone rather than as a
//!  failure:
//!  the act ended nothing of it,
//!  so a removal it would otherwise stop for nothing goes on.
//!  Nothing here decides whom to end:
//!  the weighing did,
//!  and every pair this file signals is the one that read proved.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = endHere(request, weighed, requester, detached);
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    WhereTheActWasMade,
};
use crate::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use crate::worktree_clone_forced_removal::blocker_end::{
    Blocker,
    EndResult,
    SignalStage,
    TheRequestThatEndsHolders,
    TheRequestThisCannotServe,
    end_the_holders_the_request_names,
};
use crate::worktree_clone_forced_removal::caller_property::CallerIdentity;
use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use crate::worktree_clone_forced_removal::the_acts_journal_lines::{
    ABlockersEnd,
    TheActsJournal,
};
use crate::worktree_clone_forced_removal::the_never_end_set::SparedBy;
use crate::worktree_clone_forced_removal::the_refusal_sentences::why_no_count_ends_it;
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::HowItHolds;
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};

/// The signals one holder was sent,
/// in the order it was sent them.
pub const THE_ASK_ALONE: &[&str] = &["TERM"];

/// The signals one holder that ignored the ask was sent.
pub const THE_ASK_AND_THE_KILL: &[&str] = &["TERM", "KILL"];

/// What:
///  End the holders this command may end,
///  and answer the lines its report prints.
/// Why:
///  The request is served whole or not at all,
///  the pin of the requester is the authority of every signal,
///  and a holder that outlasted `SIGKILL` or could not be proved stops the act
///  with the word the design gives it rather than going on.
///  A holder the never-end set spared refuses the whole act,
///  and the one half that is a route is the requester's own unit read by the
///  child the command detached:
///  the child sits in neither the recorded session nor the recorded ancestry,
///  so it may end the task the command could not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = endHere(request, weighed, requester, detached);
/// ```
pub(super) fn end_here(
    request: &TheActTheArmMakes<'_>,
    weighed: &[AHolderTheActWeighed],
    requester: &CallerIdentity,
    detached: bool,
) -> Result<WhereTheActWasMade, AHolderItCannotEnd> {
    for holder in weighed {
        if let Some(half) = holder.spared {
            // What: the one half of the set the detached child may end is the requester's own unit, and only there.
            // Why:  the command cannot end the session it prints into, so the child the fifth answer describes is what
            //  ends a task of the unit that asked; the manager, the first process and every group above the unit are
            //  refused by both reads, because no force count ends them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (holder.spared && !(detached && holder.spared === 'requester-unit')) throw refusal(holder);
            // ```
            if detached && half == SparedBy::RequesterUnit {
                continue;
            }
            return Err(AHolderItCannotEnd {
                said: format!(
                    "two forces were given, and process {} ({}) in mount namespace {} holds the clone at {} through {}, and {}: nothing was ended and nothing else was changed",
                    holder.proved.pid,
                    shown_so_it_cannot_rewrite_the_line(
                        holder.command.as_str(),
                        TheWrappingAroundTheName::Parentheses,
                    ),
                    holder.namespace,
                    the_points(holder),
                    holder.how.said(),
                    why_no_count_ends_it(half, holder.spared_by_group.as_str())
                ),
            });
        }
        if holder.protected && !detached {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "two forces were given, and process {} ({}) in mount namespace {} holds the clone at {} through {}, and that process is this command's own session leader or one of its ancestors, so this command may not end it: nothing was ended",
                    holder.proved.pid,
                    shown_so_it_cannot_rewrite_the_line(
                        holder.command.as_str(),
                        TheWrappingAroundTheName::Parentheses,
                    ),
                    holder.namespace,
                    the_points(holder),
                    holder.how.said()
                ),
            });
        }
    }
    if weighed.is_empty() {
        return Ok(WhereTheActWasMade::InThisCommand {
            lines: Vec::new(),
        });
    }
    let window: TimeoutWindow = TimeoutWindow::of_the_constants().map_err(|refusal| {
        return AHolderItCannotEnd {
            said: refusal.to_string(),
        };
    })?;
    let endable: Vec<AHolderProvedEndable> = weighed
        .iter()
        .map(|holder| return holder.proved)
        .collect();
    let stage: SignalStage = end_the_holders_the_request_names(
        &TheRequestThatEndsHolders {
            requester: Blocker {
                pid: requester.pid,
                started: requester.started,
            },
            holders: endable.as_slice(),
        },
        window,
        std::thread::sleep,
    )
    .map_err(|refusal| return the_request_it_could_not_serve(refusal))?;
    if stage.caller_gone {
        return Err(AHolderItCannotEnd {
            said: format!(
                "the process that asked for the removal of {} went before the act ended its holders, so no further signal was sent and nothing else was changed",
                request.slot
            ),
        });
    }
    return the_lines_of_the_endings(request, weighed, requester, &stage);
}

/// What:
///  One line a person reads and one journal line for each holder the stage
///  ended,
///  or the refusal naming the holder it could not end.
/// Why:
///  A person reads what was ended and why,
///  and the journal is the record of who a forced removal ended,
///  so both are written from the one answer the stage gave.
///  A holder the kernel reported gone is no failure:
///  the act ended nothing of it,
///  and a removal that stopped for it would stop for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = theLinesOfTheEndings(request, weighed, requester, stage);
/// ```
fn the_lines_of_the_endings(
    request: &TheActTheArmMakes<'_>,
    weighed: &[AHolderTheActWeighed],
    requester: &CallerIdentity,
    stage: &SignalStage,
) -> Result<WhereTheActWasMade, AHolderItCannotEnd> {
    let journal: TheActsJournal<'_> = TheActsJournal {
        dataset: request.dataset,
        nonce: &requester.nonce,
    };
    let mut lines: Vec<String> = Vec::with_capacity(stage.endings.len() * 2);
    let mut ended: Vec<String> = Vec::new();
    for (blocker, result) in &stage.endings {
        let Some(holder) = weighed
            .iter()
            .find(|holder| return holder.proved.pid == blocker.pid)
        else {
            continue;
        };
        if !matches!(
            result,
            EndResult::ExitedAfterTheAsk | EndResult::Killed | EndResult::Gone
        ) {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "two forces were given, and process {} ({}) in mount namespace {} was not ended ({}): {}",
                    holder.proved.pid,
                    shown_so_it_cannot_rewrite_the_line(
                        holder.command.as_str(),
                        TheWrappingAroundTheName::Parentheses,
                    ),
                    holder.namespace,
                    result.word(),
                    what_the_others_came_to(ended.as_slice())
                ),
            });
        }
        let line: String = the_line_of_one_ending(holder, *result);
        ended.push(line.clone());
        lines.push(line);
        lines.push(journal.a_blocker_ended(&ABlockersEnd {
            namespace: holder.namespace.as_str(),
            mount_id: holder.mounts.first().map(|mount| return mount.mount_id),
            pid: holder.proved.pid,
            started: holder.proved.started,
            session: holder.session,
            found_by: holder.how.word(),
            signals: the_signals_of(*result),
            result: *result,
        }));
    }
    return Ok(WhereTheActWasMade::InThisCommand {
        lines,
    });
}

/// What:
///  The sentence a person reads about one holder this removal ended.
/// Why:
///  It names the process by its number and its command word,
///  the namespace it stood in,
///  where that namespace kept the clone,
///  the read that showed it held the clone,
///  and what became of it,
///  which is what the design says the record of an ending carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = `two forces were given, so this removal ended process ${pid} (${command}) in mount namespace ${ns} ...`;
/// ```
fn the_line_of_one_ending(
    holder: &AHolderTheActWeighed,
    result: EndResult,
) -> String {
    // What: the command word as a sentence may show it: one parenthesis wrapping, escaped.
    // Why:  the name is another program's text, and it lands in a line a person reads to find that program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown = shownSoItCannotRewriteTheLine(holder.command, TheWrappingAroundTheName.Parentheses);
    // ```
    let shown_command: String = shown_so_it_cannot_rewrite_the_line(
        holder.command.as_str(),
        TheWrappingAroundTheName::Parentheses,
    );
    // What: the clause that says why this process was a holder of the clone.
    // Why:  a locked namespace's copy is freed by its tasks rather than by anything the task itself holds, and a
    //  sentence that said the task held it in a directory would be false of that row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = holder.how === 'locked-namespace' ? `because the kernel locked that namespace's copy at ${points} and its tasks are what free it` : `which held the clone at ${points} through ${holder.how.said()}`;
    // ```
    let why: String = match holder.how {
        HowItHolds::LockedNamespace => format!(
            "because the kernel locked that namespace's copy of the clone at {}, so its tasks are what free it",
            the_points(holder)
        ),
        other => format!(
            "which held the clone at {} through {}",
            the_points(holder),
            other.said()
        ),
    };
    return format!(
        "two forces were given, so this removal ended process {} ({shown_command}) in mount namespace {}, {why} ({})",
        holder.proved.pid,
        holder.namespace,
        result.word()
    );
}

/// What:
///  The signals one ending answers.
/// Why:
///  The journal's `signals` field is what says whether the holder left on the
///  ask or had to be killed,
///  and a holder the kernel reported gone was sent none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signals = result === 'killed' ? ['TERM','KILL'] : result === 'gone' ? [] : ['TERM'];
/// ```
fn the_signals_of(result: EndResult) -> &'static [&'static str] {
    return match result {
        EndResult::Killed => THE_ASK_AND_THE_KILL,
        EndResult::Gone => &[],
        EndResult::ExitedAfterTheAsk | EndResult::Survived | EndResult::Unproven => {
            THE_ASK_ALONE
        }
    };
}

/// What:
///  Where one holder namespace keeps the clone,
///  as that namespace spells it.
/// Why:
///  A sentence that named only the namespace's number would not say which
///  folder the clone stood in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const points = holder.mounts.map((m) => m.mountPoint).join(', ');
/// ```
fn the_points(holder: &AHolderTheActWeighed) -> String {
    let mut points: Vec<String> = Vec::with_capacity(holder.mounts.len());
    for mount in &holder.mounts {
        points.push(mount.mount_point.display().to_string());
    }
    return points.join(", ");
}

/// What:
///  What the holders this act already ended came to,
///  for the sentence of the one it could not.
/// Why:
///  A refusal that said only which holder survived would leave a person not
///  knowing what the removal had already done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = ended.length === 0 ? 'no other holder was ended' : `this removal ended ${ended.join('; ')} first`;
/// ```
fn what_the_others_came_to(ended: &[String]) -> String {
    if ended.is_empty() {
        return String::from("no other holder was ended");
    }
    return format!("this removal ended {} first", ended.join("; "));
}

/// What:
///  One refusal the signal stage answered,
///  in the sentence the act files.
/// Why:
///  The stage refuses a request whole,
///  so nothing was sent and the sentence says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = { said: stageRefusal.said };
/// ```
fn the_request_it_could_not_serve(refusal: TheRequestThisCannotServe) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: refusal.said,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_acts_shapes_and_endings_tests.rs"]
mod tests;

//! What:
//!  A finish of a stopped operation as a step:
//!  the commit it hands the top level first,
//!  and the rest of the sequence afterwards.
//! Why:
//!  The owner decided on 2026-11-03 ("Finish like a clean merge"):
//! when every conflicted file resolves,
//! make the merge
//!  commit with Git's prepared message,
//! or continue the rebase or cherry-pick,
//! and honour `--no-commit`,
//! `--squash`,
//! `--edit`
//!  and similar,
//! which stop as Git would.
//!  The commands a finish makes are commands of the wrapper's own command path,
//!  so the commit policies and hooks apply to them and a later pick of a rebase that conflicts gets the second pass again;
//!  and only the top level runs a command,
//!  so this file hands each of them up and is entered again with its status
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let state = { answering: 'nothing', plan, prefix, word, environment };
//! while (true) {
//!   const answer = finishingStep(state, lastCode);
//!   if ('done' in answer) return answer.done;
//!   lastCode = await runTheCommand(answer.command);
//!   state = answer.resume;
//! }
//! ```

/// The command a step hands the top level to run next.
use crate::a_command_to_run_next::NextCommand;
/// The environment variable prefix a command of the finish sets its own child's variables under.
use crate::child_environment::CHILD_SET_PREFIX;
/// What a stopped operation is,
/// which options stop it,
/// and how to end it.
use crate::merge_second_pass_finish::{
    Finish,
    without_conflicts_hint,
};
use crate::merge_second_pass_finish_stops::Operation;
/// The block a merge commit's message carries for every part the pass settled,
/// added once the conflict hint Git appended is cut from the prepared message.
use crate::merge_second_pass_message::add_the_block_to_the_message;
/// Owned OS strings for Git arguments.
use std::ffi::OsString;
/// Standard error as a writable stream.
use std::io::Write;
/// The file operations that clean Git's prepared message.
use std::path::Path;

/// A command of this invocation run through the wrapper's own path,
/// nested one level deeper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answering = 'nothing' | 'the commit' | 'the continuation';
/// ```
#[derive(Debug)]
enum Answering {
    /// Nothing has been handed up yet.
    Nothing,
    /// The commit that ends a stopped merge or pick.
    TheCommit,
    /// The rest of a rebase or a sequence of picks.
    TheContinuation,
}

/// What:
///  The finish of one stopped operation,
///  carried from one step to the next.
/// Why:
///   A finish makes up to two commands,
///   and each needs its own way back:
///   the commit's status decides whether the sequence continues,
///   and the continuation's status is the finish's own.
///  The state keeps what the next command repeats:
///  the plan,
///  the arguments before the command's word,
///  the word itself,
///  and the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Finishing = { plan: Finish; prefix: string[]; word: string; environment: [string, string][]; answering: Answering };
/// ```
pub(crate) struct Finishing {
    /// What the operation is and which options stop it.
    pub(super) plan: Finish,
    /// The block of lines the word-level pass settled, which the merge's commit message carries,
    /// or nothing when the pass merged nothing.
    pub(super) part_lines: Option<String>,
    /// The arguments before the command's own word,
    /// which every command of the finish repeats.
    pub(super) prefix_arguments: Vec<OsString>,
    /// The word the person typed,
    /// which decides how the rest of the sequence is named.
    pub(super) word: Vec<u8>,
    /// The environment every command of the finish runs with.
    pub(super) environment: Vec<(OsString, OsString)>,
    /// Where the finish stands.
    answering: Answering,
}

/// What:
///  What the finish answers the top level with.
/// Why:
///   A `Done` is the status a clean run would have ended with,
///  and a `RunThis` is the next command,
///  with the state to resume from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FinishAnswer = { done: number } | { runThis: { command: NextCommand; resume: Finishing } };
/// ```
pub(crate) enum FinishAnswer {
    /// The finish ended with this status.
    Done(i32),
    /// Run this command,
    /// then enter the finish again with its status.
    RunThis {
        /// The command to run.
        command: NextCommand,
        /// What the finish goes on with once that command answered.
        resume: Box<Finishing>,
    },
}

/// What:
///  The steps that end a stopped operation,
///  from the plan of it.
/// Why:
///   The second pass has decided the operation can be ended like a clean run,
///  and what it needs from the top level is the commands of that ending;
///  the lines it settled travel with those commands,
///  because the message they belong in is written in the first step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishStep(plan, prefix, word, environment, partLines): Finishing
/// ```
pub(crate) fn finishing(
    plan: Finish,
    prefix_arguments: Vec<OsString>,
    word: Vec<u8>,
    environment: Vec<(OsString, OsString)>,
    part_lines: Option<String>,
) -> Finishing {
    return Finishing {
        plan,
        part_lines,
        prefix_arguments,
        word,
        environment,
        answering: Answering::Nothing,
    };
}

/// The invocation's global options followed by `words`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arguments = [...prefix, ...words];
/// ```
fn with(
    prefix_arguments: &[OsString],
    words: &[&str],
) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = prefix_arguments.to_vec();
    arguments.extend(words.iter().map(OsString::from));
    return arguments;
}

/// What:
///  Write the message the commit that ends the operation reads:
///  Git's prepared message without the conflict hint,
///  and for a merge,
///  after it,
///  the block of lines the word-level pass settled.
/// Why:
///   The hint names the conflicted files,
///  which the second pass has just resolved,
///  so a prepared message that keeps it tells the person to resolve what is already resolved.
///  The block goes after the cut and never before it,
///  because the cut finds the hint as the last block of the file and would not find it behind these lines.
///  The block is added to a merge's message alone:
///  a cherry-pick's or a revert's message is the picked commit's,
///  and the owner's decision is about a merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareTheMessage(plan: Finish, partLines: string | undefined): void {
///   cleanThePreparedMessage(plan.gitDir);
///   if (plan.operation !== 'merge' || partLines === undefined) return;
///   addTheBlockToTheMessage(plan.gitDir, partLines);
/// }
/// ```
fn prepare_the_message(
    plan: &Finish,
    part_lines: Option<&str>,
) {
    clean_the_prepared_message(plan.git_dir.as_path());
    let Some(block) = part_lines else {
        return;
    };
    if plan.operation != Operation::Merge {
        return;
    }
    if let Err(reason) = add_the_block_to_the_message(plan.git_dir.as_path(), block) {
        crate::diagnostic_log::warn("wordMergeFinish", reason.as_str());
    }
}

/// What:
///  Cut Git's conflict hint from the message a merge kept,
///  as a clean run leaves it.
/// Why:
///   The hint names the conflicted files,
///  which the second pass has just resolved,
///  so a prepared message that keeps it tells the person to resolve what is already resolved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutTheConflictHint(gitDir): void
/// ```
fn clean_the_prepared_message(git_dir: &Path) {
    let message_file = git_dir.join("MERGE_MSG");
    let Ok(message) = std::fs::read(&message_file) else {
        return;
    };
    let cleaned: Vec<u8> = without_conflicts_hint(message.as_slice());
    if cleaned == message {
        return;
    }
    let result = if cleaned.is_empty() {
        std::fs::remove_file(&message_file)
    } else {
        std::fs::write(&message_file, cleaned)
    };
    if let Err(error) = result {
        crate::diagnostic_log::warn(
            "wordMergeFinish",
            format!(
                "the conflict hint could not be cut from {}: {error}",
                message_file.display()
            )
            .as_str(),
        );
    }
}

/// What:
///  The words of the commit that ends a stopped merge or pick,
///  after `commit`.
/// Why:
///   A pick passes the same two options Git's own `--continue` does
///   (`continue_single_pick`,
///   `sequencer.c` line 5371);
/// a merge keeps its prepared message as it is,
/// comment lines included,
///  as a clean merge without an editor does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commitWords(plan: Finish): string[]
/// ```
fn commit_words(plan: &Finish) -> Vec<&'static str> {
    let mut words: Vec<&'static str> = vec!["commit"];
    if plan.stops.edit != Some(true) {
        words.extend([
            "--no-edit",
            if plan.operation == Operation::Merge {
                "--cleanup=whitespace"
            } else {
                "--cleanup=strip"
            },
        ]);
    }
    return words;
}

/// What:
///  The command that continues a rebase,
///  whose editor is switched off,
///  because Git's prepared message is used.
/// Why:
///   A rebase's continuing step edits the message of the commit it makes after a conflict,
///  which a clean pick does not;
///   it is run with the editor switched off (`:`),
///   which is what this environment adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quiet = { ...environment, GIT_CHILD_SET_EDITOR: ':' };
/// ```
fn quiet_environment(environment: &[(OsString, OsString)]) -> Vec<(OsString, OsString)> {
    let mut quiet: Vec<(OsString, OsString)> = environment.to_vec();
    quiet.push((
        OsString::from(format!("{CHILD_SET_PREFIX}GIT_EDITOR")),
        OsString::from(":"),
    ));
    return quiet;
}

/// What:
///  Ask the finish for what it does next:
///  the command that ends the operation,
///  or the status it ended with.
/// Why:
///   The first call cleans the prepared message and decides which command the operation needs;
///  a commit's status decides whether the rest of a sequence follows;
///  and the continuation's status is the finish's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishingStep(state: Finishing, answered?: number): FinishAnswer
/// ```
pub(crate) fn finishing_step(
    state: Finishing,
    answered: Option<i32>,
) -> FinishAnswer {
    // What: the state this step goes on from, kept as the answer hands it back.
    // Why:  The finish changes one field of it and hands the rest back unchanged, so one value serves both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let resume = state;
    // ```
    let mut resume: Finishing = state;
    return match (resume.answering, answered) {
        (Answering::Nothing, _) => {
            if resume.plan.operation != Operation::Rebase {
                prepare_the_message(&resume.plan, resume.part_lines.as_deref());
            }
            match resume.plan.operation {
                Operation::Rebase => {
                    let quiet: Vec<(OsString, OsString)> =
                        quiet_environment(resume.environment.as_slice());
                    resume.answering = Answering::TheContinuation;
                    FinishAnswer::RunThis {
                        command: NextCommand {
                            arguments: with(
                                resume.prefix_arguments.as_slice(),
                                &["rebase", "--continue"],
                            ),
                            environment: quiet,
                        },
                        resume: Box::new(resume),
                    }
                }
                Operation::Merge if resume.plan.stops.no_commit || resume.plan.stops.squash => {
                    // Terminal output error: the status carries the result, and the line is Git's own.
                    let _said = std::io::stderr().write_all(
                        b"Automatic merge went well; stopped before committing as requested\n",
                    );
                    FinishAnswer::Done(0)
                }
                Operation::Pick if resume.plan.stops.no_commit => FinishAnswer::Done(0),
                _ => {
                    let mut arguments: Vec<OsString> = with(
                        resume.prefix_arguments.as_slice(),
                        commit_words(&resume.plan).as_slice(),
                    );
                    arguments.extend(resume.plan.stops.passed_on.iter().cloned());
                    resume.answering = Answering::TheCommit;
                    FinishAnswer::RunThis {
                        command: NextCommand {
                            arguments,
                            environment: resume.environment.clone(),
                        },
                        resume: Box::new(resume),
                    }
                }
            }
        }
        (Answering::TheCommit, Some(committed)) => {
            if committed != 0
                || resume.plan.operation != Operation::Pick
                || !resume.plan.git_dir.join("sequencer/todo").exists()
            {
                return FinishAnswer::Done(committed);
            }
            // The rest of the sequence, which also ends it (`sequencer_continue`, `sequencer.c` lines 5617 to 5630).
            let continuation_word: &str =
                if resume.word == b"revert" || resume.plan.git_dir.join("REVERT_HEAD").exists() {
                    "revert"
                } else {
                    "cherry-pick"
                };
            resume.answering = Answering::TheContinuation;
            FinishAnswer::RunThis {
                command: NextCommand {
                    arguments: with(
                        resume.prefix_arguments.as_slice(),
                        &[continuation_word, "--continue"],
                    ),
                    environment: resume.environment.clone(),
                },
                resume: Box::new(resume),
            }
        }
        (Answering::TheContinuation, Some(ended)) => FinishAnswer::Done(ended),
        (asked_for, status) => {
            // What: the states a finish cannot be in, which would otherwise end it with a silent status.
            // Why:  A finish asked for a status it never asked a command for is a defect of the loop, not an ending.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`no finish step for ${askedFor} with ${status}`);
            // ```
            std::unreachable!(
                "a finish was asked for a status it never handed a command up for: answering {asked_for:?}, answered {status:?}"
            )
        }
    };
}

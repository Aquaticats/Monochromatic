//! What:
//!  What a step of the program answers the top level with,
//!  and how the command it hands up is run.
//! Why:
//!  Two parts of the program used to plan and run another invocation themselves:
//!  the push of an integrated race,
//!  and the finish of a stopped operation.
//!  Both now answer with the command they need run,
//!  and this file is the vocabulary of that answer:
//!  a step,
//!  what it is asked,
//!  and the two ways a command is run
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Run this next").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Answer = { done: number } | { runThis: { command: NextCommand; resume: Pending; how: HowItRuns } };
//! ```

/// The command a step hands the top level to run next.
use crate::a_command_to_run_next::NextCommand;
/// The state and step of the push that lost a race,
/// and of the coordinated run.
use crate::index_writer_forward_step::{
    CoordinatedForwardStep,
    CoordinatedStep,
    coordinated_step,
};
/// How many finishes are entered and have not answered.
use crate::merge_second_pass_finish_nesting::FinishingDepth;
/// The state and step of an explicit push that lost a race.
use crate::the_stacking_of_a_failed_push::{
    StackingState,
    StackingStep,
    stacking_step,
};

/// What:
///  How the top level runs a command a step handed up.
/// Why:
///   The merge push must keep the wrapper alive around Git,
///  because the step that handed it up reads its status,
///  and it must not repeat the work a command's start does;
///   a command of a finish is the command path a person's own command takes,
///   including its start and its process replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HowItRuns = 'as the person typed' | 'keeping the wrapper alive';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HowItRuns {
    /// As this process runs the command a person typed:
    /// the start's own work first,
    /// and a plain forward replaces this process.
    AsThePersonTyped,
    /// Keeping the wrapper alive:
    /// the command is planned as a person's would be,
    /// its plain forward runs as a child,
    /// and its status comes back to the step that handed it up.
    KeepingTheWrapperAlive,
}

/// What:
///  What one invocation did:
///  end with a status,
///  or hand its work to a step.
/// Why:
///   A coordinated run and a push that may stack are not finished when their command starts,
///  so the action they planned hands back the step that carries them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ending = { done: number } | { handed: Pending };
/// ```
pub(crate) enum Ending {
    /// The invocation ended with this status.
    Done(i32),
    /// The action handed its work to a step.
    Handed(Pending),
}

/// What:
///  The step the loop is driving.
/// Why:
///   Each part of the program that hands commands up has its own state and its own step,
///  and the loop holds one of them at a time,
///  so the answer to all of them is one vocabulary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pending = { stacking: StackingState } | { coordinated: CoordinatedForwardStep };
/// ```
pub(crate) enum Pending {
    /// The push of an explicit push that lost a race.
    Stacking(Box<StackingState>),
    /// A coordinated forwarded index writer and what follows it.
    Coordinated(Box<CoordinatedForwardStep>),
}

/// What:
///  What a step answers when it is asked what to do next.
/// Why:
///   A `Done` ends that step with a status the step below it reads,
///  and a `RunThis` hands up a command with the state to resume from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { done: number } | { runThis: { command: NextCommand; resume: Pending; how: HowItRuns } };
/// ```
pub(crate) enum Answer {
    /// The step ended with this status.
    Done(i32),
    /// Run this command,
    /// then ask the step again with its status.
    RunThis {
        /// The command to run.
        command: NextCommand,
        /// What to go on with once that command answered.
        resume: Box<Pending>,
        /// How the command is run.
        how: HowItRuns,
    },
}

/// What:
///  What the loop holds while it drives one run.
/// Why:
///   A step is asked for its next thing with the status of the command it handed up,
///  and a finish is entered and left on the loop's own stack,
///  so the depth every finish is held to is a value here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Driving = { answered?: number; finishes: FinishingDepth };
/// ```
pub(crate) struct Driving {
    /// The status of the command the step about to be asked handed up,
    /// and nothing when that step has not handed one up.
    answered: Option<i32>,
    /// How many finishes are entered and have not answered.
    finishes: FinishingDepth,
}

impl Driving {
    /// What:
    ///  A loop about to ask its first step,
    ///  with no command answered yet and no finish entered.
    /// Why:
    ///   Every run starts there,
    ///  and a finish's depth is counted from the moment it is entered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static nothing(): Driving { return { finishes: FinishingDepth.nothing() }; }
    /// ```
    pub(crate) fn nothing() -> Driving {
        return Driving {
            answered: None,
            finishes: FinishingDepth::nothing(),
        };
    }

    /// What:
    ///  The status the command this step handed up answered with,
    ///  taken out so one answer serves one question.
    /// Why:
    ///   A status read twice would be read by a step that never asked for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeTheAnsweredStatus(): number | undefined { const held = this.answered; this.answered = undefined; return held; }
    /// ```
    fn take_the_answered_status(&mut self) -> Option<i32> {
        let held: Option<i32> = self.answered;
        self.answered = None;
        return held;
    }

    /// What:
    ///  The status the step below reads,
    ///  once the step now being asked has answered.
    /// Why:
    ///   The loop hands each step the status of the command it handed up,
    ///  and keeps it until that step is asked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answeredWith(code): void { this.answered = code; }
    /// ```
    pub(crate) fn answered_with(
        &mut self,
        code: i32,
    ) {
        self.answered = Some(code);
    }
}

/// What:
///  Ask `pending` what the loop does next.
/// Why:
///   Each part of the program hands up what only it knows how to build,
///  and this is the one place that says what that answer means to the loop:
///  the merge push keeps the wrapper alive,
///  and a finish's commands are the command path a person's own command takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ask(pending: Pending, driving: Driving): Answer
/// ```
pub(crate) fn ask(
    pending: Pending,
    driving: &mut Driving,
) -> Answer {
    let answered: Option<i32> = driving.take_the_answered_status();
    return match pending {
        Pending::Stacking(state) => match stacking_step(*state, answered) {
            StackingStep::Done(code) => Answer::Done(code),
            StackingStep::RunThis {
                command,
                resume,
            } => Answer::RunThis {
                command,
                resume: Box::new(Pending::Stacking(resume)),
                how: HowItRuns::KeepingTheWrapperAlive,
            },
        },
        Pending::Coordinated(state) => {
            match coordinated_step(state, answered, &mut driving.finishes) {
                CoordinatedStep::Done(code) => Answer::Done(code),
                CoordinatedStep::RunThis {
                    command,
                    resume,
                } => Answer::RunThis {
                    command,
                    resume: Box::new(Pending::Coordinated(resume)),
                    how: HowItRuns::AsThePersonTyped,
                },
            }
        }
    };
}

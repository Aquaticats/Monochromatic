//! The records one gate's TypeScript checks leave beside its log.
//!
//! A `started.json` names the gate,
//! unit,
//! commit,
//! worktree and checks;
//! each check writes one `<label>.json` answer;
//! an `ended.json` says how the run ended.

/// Import `BTreeMap` to index answers by task name.
///
/// What:
///     `BTreeMap` is an ordered map keyed by strings;
///     `HashMap` would not keep a stable iteration order for callers.
/// Why:
///     answers are looked up by task and tests serialize them in start-record check order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map<string, CheckAnswer>()
/// ```
use std::collections::BTreeMap;

/// One check a run starts:
/// the task as written and the label its answer file carries.
///
/// What:
///     `NamedCheck` owns two strings.
///     Its siblings a tuple would lose field names and a borrowed struct would need lifetimes.
/// Why:
///     the start record writes both and the reader looks up the answer file by the label while reporting by the task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedCheck = { task: string; label: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedCheck {
    /// The task as the command line named it.
    pub task: String,
    /// The label its answer file carries,
    /// unique among the checks of one run.
    pub label: String,
}

/// One check's answer:
/// whether it passed and the lines it printed.
///
/// What:
///     `CheckAnswer` owns the task,
///     scope,
///     pass flag and printed lines.
///     Its sibling a borrowed struct would tie answers to one parse buffer.
/// Why:
///     the reader returns answers after the file's text is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckAnswer = { task: string; scope: string; passed: boolean; lines: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckAnswer {
    /// The task as the run named it.
    pub task: String,
    /// The scope the check ran in,
    /// naming the unit whose bound might stop it.
    pub scope: String,
    /// Whether the run counts the check as passed.
    pub passed: bool,
    /// The lines the check's result prints.
    pub lines: Vec<String>,
}

/// How a run of a gate's checks ended,
/// or that it has not ended yet.
///
/// What:
///     `AnswersEnd` is `Running` or `Ended` with a whole-number status.
///     Its sibling an option would collapse the running case into absence.
/// Why:
///     a missing answer with an ended run is told from one still working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswersEnd = { kind: 'running' } | { kind: 'ended'; status: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswersEnd {
    /// The run has not written its end record yet.
    Running,
    /// The run wrote its end record with this status.
    Ended {
        /// The status `native:ts-checks` ended with.
        status: i64,
    },
}

/// What one gate's checks left behind beside its log.
///
/// What:
///     `GateCheckAnswers` is `NotStarted` or `Started` with the gate fields,
///     the checks,
///     the end state and the answers by task.
///     Its sibling a struct with optional fields would allow shapes the reader never returns.
/// Why:
///     the verdict prints the started run's status lines and never treats a missing start record as green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCheckAnswers =
///   | { kind: 'not-started' }
///   | { kind: 'started'; gate: string; unit: string; commit: string; worktree: string;
///       checks: NamedCheck[]; end: AnswersEnd; answers: Map<string, CheckAnswer> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateCheckAnswers {
    /// Nothing started checks beside this gate.
    NotStarted,
    /// A run started and left these answers so far.
    Started {
        /// The gate unit the answers belong to.
        gate: String,
        /// The unit the checks run as.
        unit: String,
        /// The commit the gate was moved to.
        commit: String,
        /// The worktree the checks ran in.
        worktree: String,
        /// The checks the run started,
        /// in start-record order.
        checks: Vec<NamedCheck>,
        /// How the run ended,
        /// or that it still works.
        end: AnswersEnd,
        /// The answers written so far,
        /// by task name.
        answers: BTreeMap<String, CheckAnswer>,
    },
}

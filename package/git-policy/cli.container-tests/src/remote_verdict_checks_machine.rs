//! What:
//!  The words,
//!  records and verdict of the package checks that run on a machine of their own,
//!  beside the gate machine's container stages.
//! Why:
//!  The checks and the containers took turns for one machine's processors.
//!  On two machines a green gate is green only when both ended well for one commit,
//!  and this file holds the sentences that say when they did not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { checksBesideAnswerOf } from './remote_verdict_checks_machine';
//! ```

/// Import the reader of each check's own answer line.
/// What:
///  `checks_answer_lines_of` reads the status each check marked in a checks log.
/// Why:
///  a check on its own machine is judged by the same sentences as one beside the containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checksAnswerLinesOf } from './remote_verdict_verdict';
/// ```
use crate::remote_verdict_verdict::{
    ChecksAnswerLines,
    checks_answer_lines_of,
};
/// Import the refusal type the rented machine words are refused with.
/// What:
///  `RentedMachineError` is the error whose message a caller reads;
///  its sibling `String` would carry no kind.
/// Why:
///  a wrong word on this route is refused the way every other wrong word of the call is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RentedMachineError } from './rented_options_rented_machine_error';
/// ```
use crate::rented_options_rented_machine_error::RentedMachineError;

/// The word that tells a checks call which gate machine it runs beside.
pub const BESIDE_GATE_WORD: &str = "--beside-gate";
/// The word that tells a checks call which commit the gate machine runs.
pub const COMMIT_WORD: &str = "--commit";
/// The word that tells a checks call where that commit is fetched from.
pub const REMOTE_URL_WORD: &str = "--remote-url";
/// The mark the checks script writes the commit of its own checkout behind.
pub const CHECKS_COMMIT_MARK: &str = "CHECKS-COMMIT:";

/// The gate a checks call runs beside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BesideGate {
    /// The gate machine's name,
    /// which is allowed to stand while the checks machine is made.
    pub gate_machine: String,
    /// The full commit the gate machine checks out.
    pub commit: String,
    /// The anonymous public remote that commit is fetched from.
    pub remote_url: String,
}

/// What:
///  `checks_machine_name_of` names the second machine after the gate machine.
/// Why:
///  it keeps the round's prefix,
///  so the round's `destroy` step ends it too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checksMachineNameOf = (gate: string) => `${gate}-checks`;
/// ```
pub fn checks_machine_name_of(gate_machine: &str) -> String {
    // `format!` builds an owned `String` as a TS template string does;
    // no trailing `;` makes it the returned value.
    return format!("{gate_machine}-checks");
}

/// What:
///  `take_beside_gate_words` removes the three words a gate adds to its own checks call
///  and returns the other words with what the three said.
///  `Option<BesideGate>` is Rust's `BesideGate | undefined`;
///  `Result` is the alternative to throwing.
/// Why:
///  the step's own word reader knows nothing of them.
///  All three come together or not at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeBesideGateWords(argv: string[]): { rest: string[]; beside?: BesideGate }
/// ```
pub fn take_beside_gate_words(
    argv: &[String]
) -> Result<(Vec<String>, Option<BesideGate>), RentedMachineError> {
    // Three empty slots,
    // one for each word's value; `mut` lets the loop fill them.
    let mut gate_machine: Option<String> = None;
    let mut commit: Option<String> = None;
    let mut remote_url: Option<String> = None;
    let mut rest: Vec<String> = Vec::new();
    // `iter()` lends each word in turn without moving it out of the list.
    let mut words = argv.iter();
    // `while let` runs as long as another word comes.
    while let Some(word) = words.next() {
        // `match` picks the slot the word fills;
        // `&mut` lends that slot to be written.
        let slot: &mut Option<String> = match word.as_str() {
            BESIDE_GATE_WORD => &mut gate_machine,
            COMMIT_WORD => &mut commit,
            REMOTE_URL_WORD => &mut remote_url,
            _other => {
                // `clone` copies the borrowed word into the owned list.
                rest.push(word.clone());
                continue;
            }
        };
        // `cloned()` turns the lent next word,
        // when there is one,
        // into an owned one.
        *slot = words.next().cloned();
    }
    // `match` on a tuple reads the three slots together.
    return match (gate_machine, commit, remote_url) {
        (None, None, None) => Ok((rest, None)),
        (Some(machine), Some(sha), Some(url)) => Ok((
            rest,
            Some(BesideGate {
                gate_machine: machine,
                commit: sha,
                remote_url: url,
            }),
        )),
        _partly => Err(RentedMachineError::new(format!(
            "{BESIDE_GATE_WORD}, {COMMIT_WORD} and {REMOTE_URL_WORD} are the three words a gate gives its own checks call, each with a value, and this call gave only some of them"
        ))),
    };
}

/// What a gate asks a second machine for.
#[derive(Debug, Clone, PartialEq)]
pub struct ChecksMachineRequest {
    /// The second machine's name.
    pub name: String,
    /// The folder of this call's own host logs.
    pub log_dir: String,
    /// The words of the `checks` call that runs on it.
    pub words: Vec<String>,
}

/// Whether the second machine is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChecksMachineHad {
    /// The provider made it and lists it.
    Had,
    /// It cannot be had,
    /// for the reason told.
    NotHad {
        /// Why it cannot be had.
        reason: String,
    },
}

/// How a checks call on the second machine ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecksCallEnd {
    /// The call's exit status,
    /// or nothing when it was ended by force.
    pub status: Option<i32>,
    /// Everything the call printed,
    /// the checks' own output with it.
    pub output: String,
    /// The checks log the call copied off its machine,
    /// or nothing when it never got that far.
    pub answer: Option<String>,
}

/// What:
///  `RunningChecks` is Rust's interface for a checks call that runs beside the gate.
///  `&mut self` means the method may change the record it is called on.
/// Why:
///  production runs a child process and a test runs a stand-in behind the same three calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RunningChecks { waitUntilTheMachineIsHad(): Had; waitUntilEnded(): ChecksCallEnd; stop(): void }
/// ```
pub trait RunningChecks {
    /// Wait,
    /// under a bound,
    /// until the second machine is made or cannot be.
    fn wait_until_the_machine_is_had(&mut self) -> ChecksMachineHad;
    /// Wait,
    /// under a bound,
    /// until the call ends.
    fn wait_until_ended(&mut self) -> ChecksCallEnd;
    /// End the call now and give it the time to destroy its own machine.
    fn stop(&mut self);
    /// The process group of the call,
    /// which an interrupt of the gate signals.
    fn process_group(&self) -> Option<i32>;
}

/// What:
///  `commit_ran_of` returns the commit the checks machine says it checked out.
///  `Option<&str>` borrows a slice of the log instead of copying it.
/// Why:
///  the gate compares it with its own commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commitRanOf(checksText: string): string | undefined
/// ```
pub fn commit_ran_of(checks_text: &str) -> Option<&str> {
    // Each line of the log in turn.
    for line in checks_text.lines() {
        // `split_once` cuts at the mark and gives both sides,
        // or nothing without the mark.
        if let Some((_before, after)) = line.split_once(CHECKS_COMMIT_MARK) {
            // `Some(...)` is the present value of an optional.
            return Some(after.trim());
        }
    }
    // `None` is the absent one.
    return None;
}

/// What:
///  `checks_beside_answer_of` turns how the second machine's call ended into the check lines of the verdict.
/// Why:
///  a check that never ran,
///  ran on another commit,
///  or whose machine went away has to leave the gate red with a sentence that says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checksBesideAnswerOf(end: ChecksCallEnd, name: string, commit: string, deadline: number): ChecksAnswerLines
/// ```
pub fn checks_beside_answer_of(
    end: &ChecksCallEnd,
    checks_machine: &str,
    commit: &str,
    checks_deadline_seconds: f64,
) -> ChecksAnswerLines {
    // `map` runs on a present value only;
    // `unwrap_or_else` supplies the text for an absent one.
    let status: String = end
        .status
        .map(|code| return format!("status {code}"))
        .unwrap_or_else(|| return String::from("no status"));
    // `let ... else` unwraps the answer or takes the branch that returns.
    // `as_deref` lends the owned text as a slice.
    let Some(answer) = end.answer.as_deref() else {
        return ChecksAnswerLines {
            // `vec!` builds a list from its items.
            lines: vec![format!(
                "checks: never ran to an answer: the call on '{checks_machine}' ended with {status} and copied no checks log off, so no check is known to have run and this gate is not green; the machine may have gone away, and the call's own output says why"
            )],
            every_check_passed: false,
        };
    };
    // `mut` because a wrong commit or status turns the answer red below.
    let mut answered: ChecksAnswerLines = checks_answer_lines_of(answer, checks_deadline_seconds);
    match commit_ran_of(answer) {
        Some(ran) if ran == commit => {}
        Some(ran) => {
            answered.lines.push(format!(
                "checks: ran on commit {ran} on '{checks_machine}' while this gate ran commit {commit}, so this gate is not green"
            ));
            answered.every_check_passed = false;
        }
        None => {
            answered.lines.push(format!(
                "checks: the checks log of '{checks_machine}' names no commit, so nothing says the checks ran commit {commit} and this gate is not green"
            ));
            answered.every_check_passed = false;
        }
    }
    // A call that ended non-zero although every mark reads zero still fails the gate.
    if answered.every_check_passed && end.status != Some(0) {
        answered.lines.push(format!(
            "checks: the call on '{checks_machine}' ended with {status}, so this gate is not green"
        ));
        answered.every_check_passed = false;
    }
    return answered;
}

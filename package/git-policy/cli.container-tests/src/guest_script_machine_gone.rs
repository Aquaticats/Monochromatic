//! What:
//!  Recognizing `mvm`'s answer that no machine of a name stands,
//!  asking a second time before believing it,
//!  and writing the one sentence a wait ends with.
//! Why:
//!  A provider can take a rented machine back at any time,
//!  and a wait that reads the missing-machine failure as an empty log never ends.
//!  `mvm` promises only the words,
//!  not a status of its own:
//!  its entry point prints `mvm: <message>` and sets status 1 for every thrown refusal.

/// Import the guest host command outcome so its timeout and start problem are told from a missing machine.
use crate::guest_execution_program_runner::GuestHostCommandOutcome;
/// Import the refusal type the two-look helper answers on a failed ask.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;
/// Import the UTC calendar formatter so the sentence can say since when no answer came.
use crate::installation_journal_since::journal_since;
/// Import the one reading of the machine's command outcome the rented log follower uses.
use crate::release_smoke_running_a_command::CommandOutcome;

/// The words `mvm` writes when its Google Cloud backend finds no machine of the asked name.
///
/// The producer is `package/mvm/cli/src/backend/gcloud/find-machine.ts`:
/// `no Google Cloud machine is named ${fullName} in the selected zones (...)...`.
/// A test beside this constant reads that sentence out of the producer's source.
pub const MVM_NO_GOOGLE_CLOUD_MACHINE_WORDS: &str = "no Google Cloud machine is named ";

/// How many looks at the backend a missing-machine answer gets before the wait believes it.
///
/// The brief asks for a second look because one missing answer can be wrong for a moment.
const MISSING_MACHINE_LOOKS: usize = 2;

/// What the backend said after a missing-machine answer was checked a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MachineAnswer<T> = { kind: 'answer'; value: T } | { kind: 'gone'; sinceUnixMilliseconds: number; mvmWords: string };
/// ```
#[derive(Debug)]
pub enum MachineAnswer<Answer> {
    /// The backend answered with something other than "no machine of that name stands".
    Answered(
        /// The last answer the backend gave.
        Answer,
    ),
    /// Two looks in a row said no machine of that name stands.
    Gone {
        /// When the first of the two looks got its answer,
        /// in Unix milliseconds.
        since_unix_milliseconds: i64,
        /// What `mvm` wrote on standard error for the second look.
        mvm_words: String,
    },
}

/// The missing-machine words in one nonzero `mvm` stderr answer,
/// if that is what it said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// status !== 0 && stderr.includes(MVM_NO_GOOGLE_CLOUD_MACHINE_WORDS);
/// ```
pub fn mvm_no_machine_words(
    status: i32,
    stderr: &str,
) -> Option<String> {
    if status == 0 || !stderr.contains(MVM_NO_GOOGLE_CLOUD_MACHINE_WORDS) {
        return None;
    }
    return Some(stderr.trim().to_owned());
}

/// The missing-machine words of one guest host command answer,
/// or absent for another failure.
///
/// A slow or unstartable command keeps its timeout or start problem and is never taken for a missing machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outcome.timedOut || outcome.problem ? undefined : mvmNoMachineWords(outcome.status, outcome.stderr);
/// ```
pub fn guest_host_no_machine_words(outcome: &GuestHostCommandOutcome) -> Option<String> {
    if outcome.timed_out || outcome.problem.is_some() {
        return None;
    }
    return mvm_no_machine_words(outcome.status, outcome.stderr.as_str());
}

/// The missing-machine words of one rented-machine command outcome,
/// or absent for another failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// outcome.timedOut || outcome.problem ? undefined : mvmNoMachineWords(outcome.status, outcome.stderr);
/// ```
pub fn machine_command_no_machine_words(outcome: &CommandOutcome) -> Option<String> {
    if outcome.timed_out || outcome.problem.is_some() {
        return None;
    }
    return mvm_no_machine_words(outcome.status, outcome.stderr.as_str());
}

/// Ask the backend once,
/// and when it says no machine stands ask once more before believing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = await ask();
/// const firstWords = missing(first);
/// if (firstWords === undefined) return { kind: 'answer', value: first };
/// const since = now();
/// const second = await ask();
/// const secondWords = missing(second);
/// if (secondWords === undefined) return { kind: 'answer', value: second };
/// return { kind: 'gone', sinceUnixMilliseconds: since, mvmWords: secondWords };
/// ```
pub fn ask_machine_twice<Answer, Ask, Missing>(
    mut ask: Ask,
    now: &mut dyn FnMut() -> i64,
    missing: Missing,
) -> Result<MachineAnswer<Answer>, GuestScriptRefusal>
where
    Ask: FnMut() -> Result<Answer, GuestScriptRefusal>,
    Missing: Fn(&Answer) -> Option<String>,
{
    let mut looked: usize = 0;
    let mut since_unix_milliseconds: i64 = 0;
    while looked < MISSING_MACHINE_LOOKS {
        let answer: Answer = ask()?;
        let Some(mvm_words) = missing(&answer) else {
            return Ok(MachineAnswer::Answered(answer));
        };
        if looked == 0 {
            since_unix_milliseconds = now();
        }
        looked = looked.saturating_add(1);
        if looked == MISSING_MACHINE_LOOKS {
            return Ok(MachineAnswer::Gone {
                since_unix_milliseconds,
                mvm_words,
            });
        }
    }
    return Err(GuestScriptRefusal::guest_driver(String::from(
        "the missing-machine look ended without an answer or a missing machine",
    )));
}

/// The one sentence a wait ends with when two looks said the machine is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `machine '${machine}' stopped answering for step '${step}' since ${since}: mvm said ${words}; the provider probably took the machine back, and starting the run again is the way on`
/// ```
pub fn machine_gone_sentence(
    machine: &str,
    step: &str,
    since_unix_milliseconds: i64,
    mvm_words: &str,
) -> String {
    let since: String = match journal_since(since_unix_milliseconds) {
        Ok(text) => text,
        Err(error) => format!(
            "{} ms after the Unix epoch ({})",
            since_unix_milliseconds,
            error.message()
        ),
    };
    return format!(
        "machine '{machine}' stopped answering for step '{step}' since {since}: mvm said {mvm_words}; the provider probably took the machine back, and starting the run again is the way on"
    );
}

/// Sidecar tests for the missing-machine words and the two-look helper.
#[cfg(test)]
#[path = "guest_script_machine_gone_tests.rs"]
mod tests;

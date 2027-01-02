//! What:
//!  Runs the check or the Clippy action in one rented container.
//! Why:
//!  Both actions only compile,
//!  so they need neither a kernel nor a disk of their own,
//!  and a container is the smaller thing to rent for that.
//!  The container fetches the pushed commit itself,
//!  because a Cloud Run job takes one command line and no files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const status = await runTheActionInAContainer({ action: 'check', backend, fetched, root });
//! ```

/// The backend a call resolved,
/// whose kind says whether a container may be rented at all.
use git_policy_rented_try::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
};
/// Quotes the remote's address and the commit for the container's shell.
use git_policy_rented_try::guest_script_script_text::shell_quote;
/// The command as a person would type it,
/// for a refusal that names it.
use git_policy_rented_try::guest_script_step_ending::step_text_of;
/// What one run of `mvm` answered.
use crate::release_smoke_running_a_command::CommandOutcome;
/// The same Cargo words the rented virtual machine runs,
/// so both places check the same thing.
use crate::remote_machine_action_words::{
    RentedAction,
    SIDECAR_CHECK_WORDS,
    action_words_line_of,
    cargo_words_of,
};
/// The failures a rented call ends with.
use crate::remote_machine_error::{
    RemoteMachineFailure,
    RentedMachineError,
};
/// The Rust release this checkout pins.
use crate::remote_machine_pins::rented_machine_pins;
/// Starts `mvm`,
/// or a test's stand-in for it.
use git_policy_rented_try::remote_machine_program_runner::RemoteMachineProgramRunner;
/// The pushed commit the container fetches.
use crate::rented_commit_source::RentedFetchedCommit;

/// What:
///  The image the container starts from.
/// Why:
///  It holds Git,
///  a C compiler and `rustup`,
///  and `rustup` then installs the release this checkout pins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTAINER_IMAGE = 'docker.io/library/rust:latest';
/// ```
pub const CONTAINER_IMAGE: &str = "docker.io/library/rust:latest";

/// What:
///  How many virtual processors the container is given.
/// Why:
///  The runs measured on 2026-12-22 had this many:
///  the check took 648 s and Clippy 436 s,
///  each from the call to its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTAINER_VCPUS = '4';
/// ```
pub const CONTAINER_VCPUS: &str = "4";

/// What:
///  How much memory the container is given,
///  in gibibytes.
/// Why:
///  With 8 the compiler was killed on 2026-12-22,
///  and with 16 both actions passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTAINER_MEMORY_GIB = '16';
/// ```
pub const CONTAINER_MEMORY_GIB: &str = "16";

/// What:
///  How long one whole call to `mvm` may take.
/// Why:
///  `mvm` itself stops a Cloud Run command after an hour (`EXEC_TIMEOUT_MS` in `package/mvm/cli`),
///  and then removes the container,
///  so this bound only ends a call `mvm` did not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTAINER_CALL_TIMEOUT_MILLISECONDS = 3_900_000;
/// ```
pub const CONTAINER_CALL_TIMEOUT_MILLISECONDS: i64 = 3_900_000;

/// What:
///  Whether an action of this call rents a container.
/// Why:
///  The test actions mount a btrfs disk and stay on a virtual machine.
///  A call that names one provider's virtual machines keeps them,
///  because only `auto` offers both kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runsInAContainer = (action, backend) => !isTestAction(action) && backend.kind === 'auto';
/// ```
pub fn runs_in_a_container(
    action: RentedAction,
    backend: &GuestBackend,
) -> bool {
    return !action.is_test_action() && backend.kind == GuestBackendKind::AsksEachPlaceInTurn;
}

/// What:
///  The one shell line the container runs:
///  fetch the commit,
///  install the pinned Rust release,
///  and run the action.
/// Why:
///  `mvm` hands a Cloud Run job one line,
///  so every step is in it,
///  and `set -eu` ends it at the first step that fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerLineOf(action: RentedAction, fetched: FetchedCommit, toolchain: string, filterWords: string[]): string
/// ```
pub fn container_line_of(
    action: RentedAction,
    fetched: &RentedFetchedCommit,
    toolchain: &str,
    filter_words: &[String],
) -> String {
    let toolchain_word: String = shell_quote(toolchain);
    // What: the checkout stands in `/work`.
    // Why:  `auto` may pick this workstation's Podman, where the container's Git runs under the host's
    //  AppArmor profile for Git. That profile lets Git write in `/work`, the folder this package's other containers use,
    //  and refused it `/checkout` on 2026-12-22.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const steps = ['set -eu', 'mkdir /work', 'cd /work'];
    // ```
    let mut steps: Vec<String> = vec![
        String::from("set -eu"),
        String::from("mkdir /work"),
        String::from("cd /work"),
        String::from("git init --quiet"),
        format!(
            "git remote add origin {}",
            shell_quote(fetched.remote_url.as_str())
        ),
        format!(
            "git fetch --quiet --depth 1 origin {}",
            shell_quote(fetched.commit.as_str())
        ),
        String::from("git checkout --quiet FETCH_HEAD"),
        format!("rustup toolchain install {toolchain_word} --profile minimal --component clippy"),
        format!("export RUSTUP_TOOLCHAIN={toolchain_word}"),
        String::from("cd package/git-policy/cli"),
        String::from("cargo fetch --locked"),
        action_words_line_of(cargo_words_of(action, filter_words).as_slice()),
    ];
    if action == RentedAction::Check {
        // What: the fuzz package's own compile, after the wrapper's.
        // Why:  it uses the wrapper's source, so a change here can break it, and a check has to say so.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // steps.push('cd ../cli.fuzz', 'cargo fetch --locked', actionWordsLineOf(SIDECAR_CHECK_WORDS));
        // ```
        let sidecar_words: Vec<String> = SIDECAR_CHECK_WORDS
            .iter()
            .map(|word| return String::from(*word))
            .collect();
        steps.push(String::from("cd ../cli.fuzz"));
        steps.push(String::from("cargo fetch --locked"));
        steps.push(action_words_line_of(sidecar_words.as_slice()));
    }
    return steps.join("; ");
}

/// What:
///  Rents a container,
///  runs the action in it and answers the action's exit status.
/// Why:
///  `mvm run` makes the container,
///  runs one line and removes the container again,
///  so nothing is left to delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runTheActionInAContainer(call): Promise<number>
/// ```
#[allow(clippy::too_many_arguments)]
pub fn run_the_action_in_a_container<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    action: RentedAction,
    backend: &GuestBackend,
    fetched: &RentedFetchedCommit,
    root: &str,
    filter_words: &[String],
    report: &mut dyn FnMut(&str),
    write: &mut dyn FnMut(&str),
) -> Result<i32, RemoteMachineFailure> {
    let lock_path: String = format!("{root}/chromapm.lock.json");
    let pins = rented_machine_pins(Some(lock_path.as_str())).map_err(|failure| {
        return RemoteMachineFailure::Refusal(RentedMachineError::new(
            failure.message().to_owned(),
        ));
    })?;
    let line: String = container_line_of(action, fetched, pins.rust.as_str(), filter_words);
    let mut words: Vec<String> = backend.mvm_argument_words.clone();
    for word in [
        "run",
        "--image",
        CONTAINER_IMAGE,
        "--vcpus",
        CONTAINER_VCPUS,
        "--memory",
        CONTAINER_MEMORY_GIB,
        line.as_str(),
    ] {
        words.push(String::from(word));
    }
    report(
        format!(
            "git-policy rented machine: running {} on commit {} in a rented container, which needs no virtual machine; its output follows when it ends",
            action.as_str(),
            fetched.commit
        )
        .as_str(),
    );
    let outcome: CommandOutcome =
        runner.run_command("mvm", words.as_slice(), CONTAINER_CALL_TIMEOUT_MILLISECONDS);
    write(outcome.stdout.as_str());
    if !outcome.stderr.is_empty() {
        report(outcome.stderr.trim_end());
    }
    if outcome.timed_out || outcome.problem.is_some() {
        let cause: String = match outcome.problem {
            Some(problem) => problem,
            None => format!("it did not end in {CONTAINER_CALL_TIMEOUT_MILLISECONDS} ms"),
        };
        return Err(RemoteMachineFailure::Refusal(RentedMachineError::new(
            format!(
                "{} gave no answer: {cause}. List what it may have left with: mvm {} list",
                step_text_of("mvm", words.as_slice()),
                backend.mvm_argument_words.join(" ")
            ),
        )));
    }
    return Ok(outcome.status);
}

/// The controls of this route,
/// run against a stand-in for `mvm`.
#[cfg(test)]
#[path = "remote_machine_container_action_tests.rs"]
mod tests;

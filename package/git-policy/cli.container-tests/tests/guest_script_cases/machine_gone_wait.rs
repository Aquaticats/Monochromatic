//! What:
//!  The detached wait's answer when the rented machine is gone,
//!  and when a dropped connection is asked again.
//! Why:
//!  A missing machine must end the wait soon with one sentence,
//!  while a dropped connection keeps being asked as before.
//!  Tests pass their clock and wait as closures,
//!  so none really waits.

use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::execution_backend_words_of;
use git_policy_cli_container_tests::guest_execution_program_runner::GuestHostCommandOutcome;
use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_detached_await::await_detached_guest_script;
use git_policy_cli_container_tests::guest_script_detached_log_files::last_line_from_the_guest;
use git_policy_cli_container_tests::guest_script_machine_gone::MVM_NO_GOOGLE_CLOUD_MACHINE_WORDS;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::GuestHostCommandRequest;
use git_policy_cli_container_tests::guest_script_time_bounds::POLL_INTERVAL_MS;
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;

/// Build one scripted answer of the stand-in `mvm`.
fn outcome(
    status: i32,
    stdout: &str,
    stderr: &str,
) -> GuestHostCommandOutcome {
    return GuestHostCommandOutcome {
        status,
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
        timed_out: false,
        problem: None,
    };
}

/// Run the detached wait over a scripted stand-in `mvm`,
/// a fake clock and a recorded wait.
fn detached_wait_against(
    answers: Vec<GuestHostCommandOutcome>,
    pull_text: &str,
) -> (Result<String, GuestScriptRefusal>, usize, Vec<i64>) {
    let backend = guest_backend_of(kind_of("gcloud").expect("gcloud backend kind"));
    let words = execution_backend_words_of(&backend);
    let chosen: GuestChosen = GuestChosen {
        name: String::from("mvm-rk-add-suite-147"),
        log_dir: String::from("/logs"),
    };
    let queue: RefCell<VecDeque<GuestHostCommandOutcome>> = RefCell::new(answers.into());
    let asked: Cell<usize> = Cell::new(0);
    let clock: Cell<i64> = Cell::new(1_700_000_000_000);
    let waits: RefCell<Vec<i64>> = RefCell::new(Vec::new());
    let mut last_line = |call_chosen: &GuestChosen, file: &str| {
        let mut now = || return clock.get();
        return last_line_from_the_guest(
            call_chosen,
            file,
            &words,
            |_request: &GuestHostCommandRequest| {
                asked.set(asked.get().saturating_add(1));
                let next: Option<GuestHostCommandOutcome> = queue.borrow_mut().pop_front();
                let scripted: GuestHostCommandOutcome = match next {
                    Some(answer) => answer,
                    None => {
                        return Err(GuestScriptRefusal::guest_driver(String::from(
                            "the stand-in mvm ran out of answers",
                        )));
                    }
                };
                return Ok(scripted);
            },
            &mut now,
        );
    };
    let mut pull = |_call_chosen: &GuestChosen, _file: &str, _pull_log: &str| {
        return Ok(pull_text.to_owned());
    };
    let mut now = || return clock.get();
    let mut wait = |milliseconds: i64| {
        waits.borrow_mut().push(milliseconds);
        clock.set(clock.get() + milliseconds);
    };
    let result: Result<String, GuestScriptRefusal> = await_detached_guest_script(
        &chosen,
        "step10-wrapper-build.log",
        1_000_000_000,
        &mut last_line,
        &mut pull,
        &mut now,
        &mut wait,
    );
    return (result, asked.get(), waits.into_inner());
}

#[test]
fn the_no_machine_words_match_the_sentence_mvm_writes() {
    let source: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../mvm/cli/src/backend/gcloud/find-machine.ts");
    let text: String = fs::read_to_string(source.as_path()).expect("mvm find-machine source reads");
    let sentence: String = format!("{MVM_NO_GOOGLE_CLOUD_MACHINE_WORDS}${{fullName}}");
    assert!(
        text.contains(sentence.as_str()),
        "mvm's own source no longer writes {sentence:?}"
    );
}

#[test]
fn two_running_answers_then_a_missing_machine_end_the_wait_at_the_second_look() {
    let missing: String = String::from(
        "mvm: no Google Cloud machine is named mvm-rk-add-suite-147 in the selected zones (us-central1-a): list the machines with `mvm --backend gcloud list`",
    );
    let answers: Vec<GuestHostCommandOutcome> = vec![
        outcome(0, "running\n", ""),
        outcome(0, "running\n", ""),
        outcome(1, "", missing.as_str()),
        outcome(1, "", missing.as_str()),
    ];
    let (result, asks, waits) = detached_wait_against(answers, "running\n");
    let refusal: GuestScriptRefusal = result.expect_err("the wait ends with a refusal");
    assert_eq!(asks, 4, "two running looks and two missing-machine looks");
    assert_eq!(waits, vec![POLL_INTERVAL_MS, POLL_INTERVAL_MS]);
    let sentence: &str = refusal.message();
    assert!(sentence.contains("mvm-rk-add-suite-147"), "{sentence}");
    assert!(sentence.contains("step10-wrapper-build.log"), "{sentence}");
    assert!(
        sentence.contains("since 2023-11-14 22:13:50 UTC"),
        "{sentence}"
    );
    assert!(
        sentence.contains("provider probably took the machine back"),
        "{sentence}"
    );
    assert!(
        sentence.contains("starting the run again is the way on"),
        "{sentence}"
    );
}

#[test]
fn two_dropped_connections_are_asked_again_and_the_step_then_ends_well() {
    let answers: Vec<GuestHostCommandOutcome> = vec![
        outcome(
            1,
            "",
            "ssh: connect to host 10.0.0.1 port 22: Connection timed out",
        ),
        outcome(
            1,
            "",
            "ssh: connect to host 10.0.0.1 port 22: Connection timed out",
        ),
        outcome(0, "DONE=0\n", ""),
    ];
    let (result, asks, waits) = detached_wait_against(answers, "DONE=0\n");
    assert_eq!(
        result.expect("the step ends green after the connection comes back"),
        "DONE=0\n"
    );
    assert_eq!(asks, 3, "each dropped connection is asked again");
    assert_eq!(waits, vec![POLL_INTERVAL_MS, POLL_INTERVAL_MS]);
}

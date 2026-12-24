//! Completion through the runner and the clap option hooks over existing models.

use crate::support;
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::{
    execution_backend_words_of,
    guest_cli_backend_from_command,
    guest_cli_chosen_of,
    guest_cli_options_from_command,
};
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    ProgramRunner,
};
use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
    kind_word,
};
use git_policy_cli_container_tests::guest_options_clap::parse_guest_driver_command;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use std::path::Path;

/// A fake runner that answers the two detached readers and records requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { runStep: ..., runQuiet: ..., runHost: ... };
/// ```
#[derive(Default)]
struct ReaderRunner {
    /// Recorded step requests' programs and first argument words.
    steps: Vec<Vec<String>>,
    /// Recorded quiet requests' argument words.
    quiet: Vec<Vec<String>>,
    /// Recorded host requests' args.
    host: Vec<Vec<String>>,
}

impl ProgramRunner for ReaderRunner {
    /// Answer one pull step and record its words.
    fn run_step(
        &mut self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Record the step's words and simulate a successful pull.
        // Why: Completion then reads the pulled file the step wrote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.steps.push(request.argumentWords); return 0;
        // ```
        self.steps.push(request.argument_words.clone());
        if request
            .argument_words
            .iter()
            .any(|word| return word == "pull")
            && let Some(pulled_path) = request.argument_words.last()
        {
            let _written = std::fs::write(pulled_path.as_str(), "DONE=0\n");
        }
        return Ok(0);
    }
    /// Answer one quiet probe and record its words.
    fn run_quiet(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Record the quiet probe and answer success.
        // Why: No pull failure needs the file-hold probe in this check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.quiet.push(request.argumentWords); return 0;
        // ```
        self.quiet.push(request.argument_words.clone());
        return Ok(0);
    }
    /// Answer one visible step,
    /// unused here.
    fn run_visible(
        &mut self,
        _request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Answer zero for completeness of the runner trait.
        // Why: This check only uses the logged and quiet paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        return Ok(0);
    }
    /// Answer one host last-line query and record its args.
    fn run_host(
        &mut self,
        request: &GuestHostCommandRequest,
    ) -> Result<GuestHostCommandOutcome, GuestScriptRefusal> {
        // Record the host query and answer the finished status line.
        // Why: Completion reads DONE=0 and then pulls the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.host.push(request.args); return { status: 0, stdout: 'DONE=0\n', stderr: '', timedOut: false };
        // ```
        self.host.push(request.args.clone());
        return Ok(GuestHostCommandOutcome {
            status: 0,
            stdout: String::from("DONE=0\n"),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        });
    }
}

#[test]
fn clap_hooks_and_runner_completion_use_existing_models() {
    // Parse a clap command line through the existing parser and hooks.
    // Why: The production Rust guest CLI receives its flags as a typed command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = parse(['run', '--name', 'guest-a', '--log-dir', '/logs', '--keep-guest', '--backend', 'ovh']);
    // ```
    let argv: Vec<String> = [
        "run",
        "--name",
        "guest-a",
        "--log-dir",
        "/logs",
        "--keep-guest",
        "--backend",
        "ovh",
    ]
    .iter()
    .map(|word| return (*word).to_owned())
    .collect();
    let command = parse_guest_driver_command(argv.as_slice()).expect("clap command parses");
    let options: GuestDriverOptions =
        guest_cli_options_from_command(&command, "default", "/default");
    assert_eq!(options.step, "run");
    assert_eq!(options.name, "guest-a");
    assert_eq!(options.log_dir, "/logs");
    assert!(options.keep_guest);
    let backend = guest_cli_backend_from_command(&command, None).expect("ovh backend resolves");
    assert_eq!(kind_word(backend.kind), "ovh");
    let chosen: GuestChosen = guest_cli_chosen_of(&options);
    assert_eq!(chosen.name, "guest-a");
    let words = execution_backend_words_of(&guest_backend_of(kind_of("ovh").expect("ovh kind")));
    assert_eq!(words.mvm_argument_words, vec!["--backend", "ovh"]);

    // Complete one detached script through the runner's last-line and pull readers.
    // Why: The production completion hook must call both readers through the runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = await completeDetachedWithRunner({ runner, backendWords, chosen, log, finishTimeoutMilliseconds });
    // ```
    let scratch: tempfile::TempDir = support::fresh_case("runner-completion");
    let case_dir: &Path = scratch.path();
    let completion_chosen: GuestChosen = GuestChosen {
        name: String::from("guest-a"),
        log_dir: case_dir.join("logs").to_string_lossy().into_owned(),
    };
    let mut runner = ReaderRunner::default();
    let pulled: String =
        complete_detached_with_runner(&mut runner, &words, &completion_chosen, "build.log", 60_000)
            .expect("detached completion succeeds");
    assert_eq!(pulled, "DONE=0\n");
    assert_eq!(runner.host.len(), 1);
    assert!(runner.host[0].contains(&String::from("tail")));
    assert_eq!(runner.steps.len(), 1);
    assert!(runner.steps[0].contains(&String::from("pull")));
    assert_eq!(runner.quiet.len(), 0);
}

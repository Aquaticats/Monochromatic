//! The create words of `native.rented.check` and its siblings:
//! on Google Cloud they say when the machine is deleted,
//! on every other backend they are what they were.

use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_bounds::RECIPE_STEP_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use git_policy_cli_container_tests::remote_machine_create::make_the_machine_when_none_is_listed;
use git_policy_cli_container_tests::remote_machine_options::ACTION_TIMEOUT_MS;
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
use git_policy_cli_container_tests::remote_machine_steps::{
    FOLLOW_FINISH_MARGIN_MS,
    PREPARE_TIMEOUT_MS,
};
use git_policy_cli_container_tests::rented_commit_git_query::GIT_DEADLINE_MILLISECONDS;
use git_policy_cli_container_tests::rented_machine_delete_after::{
    RENTED_ACTION_BOUNDS,
    RentedActionBounds,
    rented_action_delete_after_milliseconds_of,
};

/// Lists no machine,
/// answers every other command with success,
/// and keeps the recipe's words.
struct CreateRunner {
    recipe_words: Vec<Vec<String>>,
}

impl RemoteMachineProgramRunner for CreateRunner {
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        _timeout_milliseconds: i64,
    ) -> CommandOutcome {
        if program == "node" {
            self.recipe_words.push(args.to_vec());
        }
        return CommandOutcome {
            status: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        };
    }
}

/// The words the guest recipe's create step got,
/// with the words a caller gave or the default ones.
fn recipe_words_of(
    backend_word: &str,
    create_words: Option<&[String]>,
) -> Vec<String> {
    let backend = guest_backend_of(kind_of(backend_word).expect("known backend"));
    let chosen: GuestFacts = GuestFacts {
        name: String::from("zq-r1"),
        log_dir: String::from("/nonexistent-log-folder"),
    };
    let mut runner: CreateRunner = CreateRunner {
        recipe_words: Vec::new(),
    };
    let made: bool = make_the_machine_when_none_is_listed(
        &mut runner,
        &chosen,
        &backend,
        create_words,
        &mut |_line: &str| {},
    )
    .expect("create succeeds");
    assert!(made, "{backend_word}: a machine was made");
    assert_eq!(
        runner.recipe_words.len(),
        1,
        "{backend_word}: one recipe step"
    );
    return runner.recipe_words.remove(0);
}

fn owned(words: &[&str]) -> Vec<String> {
    return words
        .iter()
        .map(|word| return (*word).to_string())
        .collect();
}

/// Four actions,
/// each prepared,
/// fetched,
/// run and followed,
/// then one removal,
/// added up here from each constant rather than through the module's own sum.
#[test]
fn google_cloud_create_words_say_when_the_machine_is_deleted() {
    let fetch: i64 = i64::try_from(GIT_DEADLINE_MILLISECONDS).expect("bound fits");
    let call: i64 = PREPARE_TIMEOUT_MS
        + FOLLOW_FINISH_MARGIN_MS
        + fetch
        + FOLLOW_FINISH_MARGIN_MS
        + ACTION_TIMEOUT_MS
        + FOLLOW_FINISH_MARGIN_MS;
    let seconds: i64 = (call + call + call + call + RECIPE_STEP_TIMEOUT_MS) / 1_000;
    let delete_after: String = format!("{seconds}s");
    let expected: Vec<String> = owned(&[
        "--vcpus",
        "8",
        "--memory",
        "32",
        "--delete-after",
        delete_after.as_str(),
    ]);
    assert_eq!(
        recipe_words_of("gcloud", None),
        recipe_words_of("gcloud", Some(expected.as_slice()))
    );
}

#[test]
fn every_other_backend_keeps_its_create_words() {
    for (backend_word, before) in [
        ("beam", owned(&["--vcpus", "4", "--memory", "16"])),
        ("libvirt", owned(&["--vcpus", "8", "--memory", "16"])),
        (
            "local-beam-gcloud",
            owned(&["--vcpus", "8", "--memory", "32"]),
        ),
        ("ovh", Vec::new()),
    ] {
        assert_eq!(
            recipe_words_of(backend_word, None),
            recipe_words_of(backend_word, Some(before.as_slice())),
            "{backend_word}"
        );
    }
}

/// Lengthening any one bound lengthens the time,
/// by that much for each action that runs under it.
#[test]
fn a_longer_bound_gives_a_longer_time() {
    let base: i64 = rented_action_delete_after_milliseconds_of(RENTED_ACTION_BOUNDS);
    let longer = |bounds: RentedActionBounds| {
        return rented_action_delete_after_milliseconds_of(bounds) - base;
    };
    let mut bounds: RentedActionBounds = RENTED_ACTION_BOUNDS;
    bounds.prepare += 1_000;
    assert_eq!(longer(bounds), 4_000, "preparation");
    bounds = RENTED_ACTION_BOUNDS;
    bounds.fetch += 1_000;
    assert_eq!(longer(bounds), 4_000, "fetch");
    bounds = RENTED_ACTION_BOUNDS;
    bounds.action += 1_000;
    assert_eq!(longer(bounds), 4_000, "action");
    bounds = RENTED_ACTION_BOUNDS;
    bounds.follow_margin += 1_000;
    assert_eq!(longer(bounds), 12_000, "log following");
    bounds = RENTED_ACTION_BOUNDS;
    bounds.removal += 1_000;
    assert_eq!(longer(bounds), 1_000, "removal");
}

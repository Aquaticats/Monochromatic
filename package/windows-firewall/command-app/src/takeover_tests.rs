//! Controls for offering to take the place of an older wfwc.

use wfwc_rule_core::screen::{
    OlderTakeover,
    SetupStep,
};

use crate::environment::ReadAnswer;
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};
use crate::setup_plan::SetupState;
use crate::takeover_plan::TakeoverPlan;

fn older_state() -> SetupState {
    return SetupState {
        older_version: true,
        programs_present: false,
        service_installed: false,
        service_running: false,
        recording: true,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,
    };
}

fn sample_plan() -> TakeoverPlan {
    return TakeoverPlan {
        trusted: true,
        older: true,
        unfinished: false,
        problems: Vec::new(),
        unreadable: Vec::new(),
        put_aside: Vec::new(),
        folders: 49,
        folder_answers: 46,
        folders_kept: 3,
        single_programs: 6,
        programs: 1856,
        answers: 52,
        old_rules: 2009,
        new_rules: 1906,
        rules_to_remove: 1856,
        rules_kept: 153,
    };
}

fn collapse(text: &str) -> String {
    return text.split_whitespace().collect::<Vec<&str>>().join(" ");
}

fn older_env(plan: TakeoverPlan) -> FakeEnvironment {
    let mut env = FakeEnvironment::new();
    env.setup_state = Ok(older_state());
    env.takeover_plan = Ok(plan);
    return env;
}

fn assert_plain_takeover_words(output: &str) {
    let lower: String = output.to_lowercase();
    for forbidden in ["answer", "journal", "phase", "reconcile", "orphan"] {
        assert!(
            !lower.contains(forbidden),
            "forbidden word {forbidden} in output: {output}"
        );
    }
}

#[test]
fn every_command_offers_once_with_the_plan_numbers() {
    for words in [
        Vec::<&str>::new(),
        vec!["allow", "cargo"],
        vec!["block", "cargo"],
        vec!["open", "25565"],
        vec!["rules"],
        vec!["rules", "file"],
        vec!["undo"],
    ] {
        let mut env = older_env(sample_plan()).with_input("");
        let (code, output) = run_words(&mut env, words.as_slice());
        assert_eq!(code, 1, "words {words:?}: {output}");
        assert!(
            collapse(&output)
                .contains("An older version of wfwc is on this PC. This one can take its place."),
            "words {words:?}: {output}"
        );
        assert!(output.contains("46 folders and 6 programs"), "{output}");
        assert!(output.contains("153 rules"), "{output}");
        assert!(
            collapse(&output).contains("Your programs stay connected meanwhile."),
            "{output}"
        );
        assert!(
            collapse(&output).contains("If something goes wrong, the older version comes back."),
            "{output}"
        );
        assert!(
            collapse(&output).contains("about two minutes for the 2009 rules"),
            "{output}"
        );
        assert!(
            collapse(&output).contains("An administrator is needed to take its place."),
            "{output}"
        );
        assert_eq!(
            output.matches("Type y to").count(),
            1,
            "one question only for {words:?}: {output}"
        );
        assert!(env.setup_steps_seen.is_empty(), "decline changes nothing");
        assert_plain_takeover_words(output.as_str());
    }
}

#[test]
fn doctor_never_offers_the_takeover() {
    let mut env = older_env(sample_plan());
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_ne!(code, 2, "doctor ran: {output}");
    assert!(!output.contains("take its place"), "output: {output}");
    assert!(!output.contains("Type y"));
}

#[test]
fn no_changes_nothing_says_older_goes_on_and_asks_again() {
    let mut env = older_env(sample_plan()).with_input("");
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1);
    assert!(output.contains("Nothing was changed."), "output: {output}");
    assert!(
        output.contains("The older wfwc goes on working."),
        "output: {output}"
    );
    assert!(
        output.contains("wfwc will ask again next time."),
        "output: {output}"
    );
    assert!(env.setup_steps_seen.is_empty());
}

#[test]
fn yes_records_the_seen_plan_and_says_this_build_cannot_yet() {
    let mut env = older_env(sample_plan()).with_inputs(&["y"]);
    env.terminal = true;
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1, "output: {output}");
    assert!(
        collapse(&output).contains("This build cannot take the older wfwc's place yet."),
        "output: {output}"
    );
    assert!(output.contains("Nothing was changed."), "output: {output}");
    assert!(
        output.contains("The older wfwc goes on working."),
        "output: {output}"
    );
    assert_plain_takeover_words(output.as_str());
    assert!(env.setup_steps_seen.is_empty());
    assert_eq!(env.permission_windows, 0);
}

#[test]
fn setup_plan_for_older_holds_the_step_the_person_saw() {
    let offer: OlderTakeover = OlderTakeover {
        trusted: true,
        older: true,
        half_done: false,
        problems: Vec::new(),
        unreadable: Vec::new(),
        folders: 49,
        folder_answers: 46,
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,
    };
    let mut state: SetupState = older_state();
    state.recording = false;
    let folder = wfwc_rule_core::WindowsPath::new(r"C:\Program Files\wfwc");
    let plan = crate::setup_plan::plan_takeover_setup(&state, &folder, offer.clone());
    assert_eq!(
        plan.steps[0],
        SetupStep::TakeOverOlder {
            plan: offer
        }
    );
    assert!(plan.steps.contains(&SetupStep::SwitchOnRecording));
}

#[test]
fn offer_shows_the_other_setup_steps_in_the_same_screen() {
    let mut state: SetupState = older_state();
    state.on_path = false;
    state.recording = false;
    let mut env = FakeEnvironment::new();
    env.setup_state = Ok(state);
    env.takeover_plan = Ok(sample_plan());
    env.inputs.push_back("".to_string());
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1);
    assert!(output.contains("wfwc will also:"), "output: {output}");
    assert!(
        output.contains("remember what Windows stops"),
        "output: {output}"
    );
    assert!(
        output.contains("make the word wfwc work in every terminal"),
        "output: {output}"
    );
    assert_eq!(
        output.matches("Type y to").count(),
        1,
        "one question: {output}"
    );
}

#[test]
fn without_a_terminal_it_tells_what_yes_would_do_and_changes_nothing() {
    let mut env = older_env(sample_plan());
    env.terminal = false;
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("46 folders and 6 programs"),
        "output: {output}"
    );
    assert!(output.contains("Nothing was asked because this is not a terminal."));
    assert!(output.contains("wfwc --yes takes the older version's place"));
    assert!(output.contains("Nothing was changed."));
    assert!(env.setup_steps_seen.is_empty());
}

#[test]
fn without_a_terminal_yes_goes_ahead_but_this_build_says_it_cannot_yet() {
    let mut env = older_env(sample_plan());
    env.terminal = false;
    let (code, output) = run_words(&mut env, &["rules", "--yes"]);
    assert_eq!(code, 1, "output: {output}");
    assert!(collapse(&output).contains("This build cannot take the older wfwc's place yet."));
    assert!(env.setup_steps_seen.is_empty());
    assert_eq!(env.permission_windows, 0);
}

#[test]
fn refused_plans_are_plain_with_what_to_do_and_no_question() {
    let cases: Vec<(Vec<String>, &str, &str)> = Vec::from([
        (
            Vec::from(["an ordinary account can write the older watch list".to_string()]),
            "An ordinary account on this PC can change the older wfwc's watch list.",
            "Ask an administrator to give the older wfwc's folder and watch list back to administrators only",
        ),
        (
            Vec::from(["the takeover record is owned by an untrusted account".to_string()]),
            "The record of an earlier take-over belongs to an account other than Windows or administrators.",
            "Remove the record and the folder used by wfwc by hand, or ask an administrator to, then try again.",
        ),
        (
            Vec::from([
                "the installed wfwc service runs C:\\OldWfwc\\other-app.exe, which is not this program"
                    .to_string(),
            ]),
            "The Windows service called wfwc runs a different program, not wfwc.",
            "That program is C:\\OldWfwc\\other-app.exe.",
        ),
    ]);
    for (problems, expected, action) in cases {
        let mut plan: TakeoverPlan = sample_plan();
        plan.trusted = false;
        plan.problems = problems;
        let mut env = older_env(plan).with_input("y");
        let (code, output) = run_words(&mut env, &["rules"]);
        assert_eq!(code, 1, "output: {output}");
        assert!(collapse(&output).contains(expected), "output: {output}");
        assert!(collapse(&output).contains(action), "output: {output}");
        assert!(!output.contains("Type y"), "no question: {output}");
        assert!(env.setup_steps_seen.is_empty());
        assert_plain_takeover_words(output.as_str());
    }
}

#[test]
fn unreadable_plan_is_plain_with_administrator_and_no_question() {
    let mut plan: TakeoverPlan = sample_plan();
    plan.older = false;
    plan.unreadable = Vec::from([
        "cannot inspect C:\\ProgramData\\wfwc\\watches.json: access denied".to_string(),
    ]);
    for elevated in [false, true] {
        let mut env = older_env(plan.clone());
        env.elevated = elevated;
        env.inputs.push_back("y".to_string());
        let (code, output) = run_words(&mut env, &["rules"]);
        assert_eq!(code, 1, "output: {output}");
        assert!(output.contains("could not read"), "output: {output}");
        assert!(output.contains("administrator"), "output: {output}");
        assert!(
            output.contains("C:\\ProgramData\\wfwc\\watches.json"),
            "output: {output}"
        );
        assert!(output.contains("Nothing was changed."), "output: {output}");
        assert!(!output.contains("Type y"), "no question: {output}");
        assert_plain_takeover_words(output.as_str());
    }
}

#[test]
fn half_done_plan_says_so_and_asks_to_go_on() {
    let mut plan: TakeoverPlan = sample_plan();
    plan.unfinished = true;
    let mut env = older_env(plan).with_input("");
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1);
    assert!(collapse(&output).contains("half done"), "output: {output}");
    assert!(output.contains("Type y to go on now"), "output: {output}");
    assert!(
        output.contains("46 folders and 6 programs"),
        "output: {output}"
    );
}

#[test]
fn doctor_says_half_done_and_names_the_mending_command() {
    let mut plan: TakeoverPlan = sample_plan();
    plan.unfinished = true;
    let mut env = older_env(plan);
    env.service_state_answer = ReadAnswer::Value(FakeEnvironment::state(true, 1_000_000));
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 1, "output: {output}");
    assert!(
        output.contains("Older wfwc: a take-over was begun and is half done"),
        "output: {output}"
    );
    assert!(output.contains("Type: wfwc"), "output: {output}");
    assert!(output.contains("Run wfwc to go on"), "output: {output}");
}

#[test]
fn plan_json_parses_problems_unfinished_and_counts() {
    let text: &str = r#"{
        "trusted": false,
        "problems": ["an ordinary account can write the older watch list"],
        "unreadable": ["cannot inspect C:\\ProgramData\\wfwc: access denied"],
        "put_aside": [],
        "older": true,
        "unfinished": true,
        "folders": 49,
        "folder_answers": 46,
        "folders_kept": 3,
        "single_programs": 6,
        "programs": 1856,
        "answers": 52,
        "old_rules": 2009,
        "new_rules": 1906,
        "rules_to_remove": 1856,
        "rules_kept": 153
    }"#;
    let plan: TakeoverPlan = crate::takeover_plan::parse_takeover_plan(text).expect("parsed plan");
    assert!(!plan.trusted);
    assert!(plan.unfinished);
    assert_eq!(plan.folder_answers, 46);
    assert_eq!(plan.problems.len(), 1);
}

#[test]
fn raised_setup_accepts_and_checks_the_takeover_plan() {
    let folder = wfwc_rule_core::WindowsPath::new(r"C:\Program Files\wfwc");
    let offer: OlderTakeover = OlderTakeover {
        trusted: true,
        older: true,
        half_done: false,
        problems: Vec::new(),
        unreadable: Vec::new(),
        folders: 49,
        folder_answers: 46,
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,
    };
    let good: crate::confirmed_check::ElevatedAction =
        crate::confirmed_check::ElevatedAction::Setup {
            steps: Vec::from([
                SetupStep::TakeOverOlder {
                    plan: offer.clone(),
                },
                SetupStep::PutOnPath {
                    folder: folder.clone(),
                },
            ]),
        };
    assert_eq!(
        crate::confirmed_check::validate_elevated_action(&good, &folder),
        None
    );
    let text: String = crate::confirmed_check::encode_elevated_action(&good).expect("encodes");
    assert_eq!(
        crate::confirmed_check::decode_elevated_action(text.as_str()),
        Some(good)
    );
    let untrusted: crate::confirmed_check::ElevatedAction =
        crate::confirmed_check::ElevatedAction::Setup {
            steps: Vec::from([SetupStep::TakeOverOlder {
                plan: OlderTakeover {
                    trusted: false,
                    ..offer
                },
            }]),
        };
    assert!(crate::confirmed_check::validate_elevated_action(&untrusted, &folder).is_some());
}

/// Switching on Windows Firewall keeps its own question when an older wfwc is taken over.
/// The yes to the take-over is not a yes to the firewall.
#[test]
fn the_firewall_is_asked_about_on_its_own_during_a_takeover() {
    let mut env = older_env(sample_plan()).with_inputs(&["y", ""]);
    let mut state: SetupState = older_state();
    state.firewall_off = true;
    env.setup_state = Ok(state);
    let (_, output) = run_words(&mut env, &["rules"]);
    let questions: String = collapse(&output);
    let place_at: usize = questions
        .find("Type y to take its place now")
        .expect("the take-over is asked about");
    let firewall_at: usize = questions
        .rfind("Windows Firewall")
        .expect("the firewall is asked about");
    assert!(place_at < firewall_at, "output: {output}");
}

/// Without a terminal nobody can be asked about the firewall.
/// `--yes` says so and never claims that nothing was changed before it goes on.
#[test]
fn yes_without_a_terminal_leaves_the_firewall_and_makes_no_false_claim() {
    let mut env = older_env(sample_plan());
    env.terminal = false;
    let mut state: SetupState = older_state();
    state.firewall_off = true;
    env.setup_state = Ok(state);
    let (_, output) = run_words(&mut env, &["rules", "--yes"]);
    let words: String = collapse(&output);
    assert!(
        words.contains("--yes does not switch Windows Firewall on."),
        "output: {output}"
    );
    assert!(
        !words.contains("Nothing was asked because this is not a terminal."),
        "output: {output}"
    );
}

/// The offer names the entry in Installed apps when it is missing,
/// so that a taken over wfwc can be found and removed there.
#[test]
fn the_offer_adds_the_missing_entry_in_installed_apps() {
    let mut env = older_env(sample_plan()).with_input("");
    let mut state: SetupState = older_state();
    state.install_entry_present = false;
    env.setup_state = Ok(state);
    let (_, output) = run_words(&mut env, &["rules"]);
    assert!(
        collapse(&output).contains("put wfwc in Installed apps in Windows settings"),
        "output: {output}"
    );
}

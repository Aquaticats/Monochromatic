//! Controls for offering to take the place of an older wfwc.

/// What:
///     `wfwc_rule_core::screen::{ OlderTakeover, OlderVersionState, SetupStep, TakeoverFailureReport }`
///     are the seen take-over plan,
///     the older install's state,
///     one setup step and a take-over failure report.
/// Why:
///     The controls build take-over offers,
///     setup replies and failure screens from these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderTakeover, OlderVersionState, SetupStep, TakeoverFailureReport } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OlderTakeover,
    OlderVersionState,
    SetupStep,
    TakeoverFailureReport,
};

/// What:
///     `crate::environment::{ ReadAnswer, SetupOutcome }` are the service's three-way read reply
///     and what running setup returned.
/// Why:
///     The controls script the plan and setup replies and the take-over ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReadAnswer, SetupOutcome } from './environment.ts';
/// ```
use crate::environment::{
    ReadAnswer,
    SetupOutcome,
};
/// What:
///     `crate::fake_environment_tests::{ FakeEnvironment, run_words }` are the scripted host and
///     the helper that runs one word list through the real command line.
/// Why:
///     These controls run the take-over offer through the command line on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FakeEnvironment, runWords } from './fake_environment_tests.ts';
/// ```
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};
/// What:
///     `crate::setup_plan::SetupState` is what setup found on this PC.
/// Why:
///     Each control scripts the inspected state that decides whether an older wfwc is offered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupState } from './setup_plan.ts';
/// ```
use crate::setup_plan::SetupState;
/// What:
///     `crate::takeover_plan::TakeoverPlan` is the report of what an older wfwc's take-over would do.
/// Why:
///     The controls script this report with its counts and endings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from './takeover_plan.ts';
/// ```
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

        marker_taking_over: false,
    };
}

fn sample_plan() -> TakeoverPlan {
    return TakeoverPlan {
        trusted: true,
        older: true,
        unfinished: false,
        rolling_back: false,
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
    assert_eq!(code, 1, "doctor ran: {output}");
    assert!(
        output.contains("Older wfwc: an older wfwc is still installed"),
        "output: {output}"
    );
    assert!(
        output.contains("Run C:\\wfwc-new\\wfwc.exe to take its place."),
        "output: {output}"
    );
    assert!(!output.contains("wfwc will:"), "output: {output}");
    assert!(!output.contains("Type y"), "output: {output}");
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
        output.contains("C:\\wfwc-new\\wfwc.exe will ask again next time."),
        "output: {output}"
    );
    assert!(env.setup_steps_seen.is_empty());
}

#[test]
fn yes_records_the_seen_plan_and_continues_with_what_was_typed() {
    let mut env = older_env(sample_plan()).with_inputs(&["y"]);
    env.terminal = true;
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0, "output: {output}");
    assert_eq!(env.permission_windows, 1, "one permission window");
    assert_eq!(env.setup_steps_seen.len(), 1);
    let steps: &Vec<SetupStep> = &env.setup_steps_seen[0];
    assert_eq!(
        steps[0],
        SetupStep::TakeOverOlder {
            plan: OlderTakeover {
                trusted: true,
                older: true,
                half_done: false,
                rolling_back: false,
                problems: Vec::new(),
                unreadable: Vec::new(),
                folders: 49,
                folder_answers: 46,
                folders_kept: 3,
                single_programs: 6,
                programs: 1856,
                old_rules: 2009,
                rules_kept: 153,

                plan_unknown: false,
            },
            service_fingerprint: wfwc_rule_core::FileFingerprint {
                length: 3,
                hash: [9u8; 32],
            },
        }
    );
    // The end begins with the big step, and not with one of the small ones that followed it.
    assert!(
        collapse(&output).contains("wfwc is set up."),
        "output: {output}"
    );
    assert!(
        collapse(&output).contains("The older wfwc has been taken over."),
        "output: {output}"
    );
    assert!(
        collapse(&output).contains("Kept what you decided: 46 folders and 6 programs."),
        "output: {output}"
    );
    assert!(
        collapse(&output)
            .contains("Left alone: 3 folders and 153 rules it cannot take over, as they were."),
        "output: {output}"
    );
    assert!(
        collapse(&output).contains("Type wfwc to see what was stopped today."),
        "output: {output}"
    );
    assert!(
        collapse(&output).contains("Type wfwc doctor to check everything works."),
        "output: {output}"
    );
    assert!(
        output.contains("You have not decided anything yet."),
        "the typed command goes on: {output}"
    );
    assert_plain_takeover_words(output.as_str());
}

#[test]
fn setup_plan_for_older_holds_the_step_the_person_saw() {
    let offer: OlderTakeover = OlderTakeover {
        trusted: true,
        older: true,
        half_done: false,
        rolling_back: false,
        problems: Vec::new(),
        unreadable: Vec::new(),
        folders: 49,
        folder_answers: 46,
        folders_kept: 3,
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,

        plan_unknown: false,
    };
    let mut state: SetupState = older_state();
    state.recording = false;
    let folder = wfwc_rule_core::WindowsPath::new(r"C:\Program Files\\wfwc");
    let plan = crate::setup_plan::plan_takeover_setup(
        &state,
        &folder,
        offer.clone(),
        wfwc_rule_core::FileFingerprint {
            length: 3,
            hash: [9u8; 32],
        },
    );
    assert_eq!(
        plan.steps[0],
        SetupStep::TakeOverOlder {
            plan: offer,
            service_fingerprint: wfwc_rule_core::FileFingerprint {
                length: 3,
                hash: [9u8; 32],
            },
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
    assert!(output.contains("C:\\wfwc-new\\wfwc.exe --yes takes the older version's place"));
    assert!(output.contains("Nothing was changed."));
    assert!(env.setup_steps_seen.is_empty());
}

#[test]
fn without_a_terminal_yes_takes_over_with_plain_lines_and_no_question() {
    let mut env = older_env(sample_plan());
    env.terminal = false;
    let (code, output) = run_words(&mut env, &["rules", "--yes"]);
    assert_eq!(code, 0, "output: {output}");
    assert!(!output.contains("Type y to"), "no question: {output}");
    assert!(
        collapse(&output).contains("The older wfwc has been taken over."),
        "output: {output}"
    );
    assert_eq!(env.setup_steps_seen.len(), 1);
    assert_eq!(env.permission_windows, 1);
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
    assert!(
        output.contains("Type: C:\\wfwc-new\\wfwc.exe"),
        "output: {output}"
    );
    assert!(
        output.contains("Run C:\\wfwc-new\\wfwc.exe to go on"),
        "output: {output}"
    );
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
        "rolling_back": true,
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
    assert!(plan.rolling_back);
    assert_eq!(plan.folder_answers, 46);
    assert_eq!(plan.problems.len(), 1);
}

#[test]
fn raised_setup_accepts_and_checks_the_takeover_plan() {
    let folder = wfwc_rule_core::WindowsPath::new(r"C:\Program Files\\wfwc");
    let offer: OlderTakeover = OlderTakeover {
        trusted: true,
        older: true,
        half_done: false,
        rolling_back: false,
        problems: Vec::new(),
        unreadable: Vec::new(),
        folders: 49,
        folder_answers: 46,
        folders_kept: 3,
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,

        plan_unknown: false,
    };
    let good: crate::confirmed_check::ElevatedAction =
        crate::confirmed_check::ElevatedAction::Setup {
            steps: Vec::from([
                SetupStep::TakeOverOlder {
                    plan: offer.clone(),
                    service_fingerprint: wfwc_rule_core::FileFingerprint {
                        length: 3,
                        hash: [9u8; 32],
                    },
                },
                SetupStep::PutOnPath {
                    folder: folder.clone(),
                },
            ]),
            resources: Vec::from([
                crate::confirmed_check::SetupResource::TakeoverPlan,
                crate::confirmed_check::SetupResource::TakeoverService {
                    fingerprint: wfwc_rule_core::FileFingerprint {
                        length: 3,
                        hash: [9u8; 32],
                    },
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
                    plan_unknown: false,
                    ..offer
                },
                service_fingerprint: wfwc_rule_core::FileFingerprint {
                    length: 3,
                    hash: [9u8; 32],
                },
            }]),
            resources: Vec::from([
                crate::confirmed_check::SetupResource::TakeoverPlan,
                crate::confirmed_check::SetupResource::TakeoverService {
                    fingerprint: wfwc_rule_core::FileFingerprint {
                        length: 3,
                        hash: [9u8; 32],
                    },
                },
            ]),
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

/// The raised part starts only the service program whose fingerprint the console read.
#[test]
fn unreadable_service_fingerprint_stops_before_the_question() {
    let mut env = older_env(sample_plan());
    env.takeover_service_fingerprint =
        Err("cannot read the service program C:\\Program Files\\wfwc\\wfwc-svc.exe".to_string());
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1, "output: {output}");
    assert!(
        collapse(&output).contains("wfwc could not read what the older version has."),
        "output: {output}"
    );
    assert!(!output.contains("Type y to"), "no question: {output}");
    assert!(env.setup_steps_seen.is_empty());
}

/// A failed take-over says what failed and how the older version was looked up.
#[test]
fn failed_takeover_screens_name_what_failed_and_the_legacy_state() {
    let cases: Vec<(TakeoverFailureReport, &str, &str)> = Vec::from([
        (
            TakeoverFailureReport {
                detail: "moving your rules".to_string(),
                reason: None,
                going_back_failed: false,
                older: OlderVersionState::RunningAgain,

                going_back_reason: None,
            },
            "The older version is running again.",
            "Type C:\\wfwc-new\\wfwc.exe to try again.",
        ),
        (
            TakeoverFailureReport {
                detail: "starting the new background service".to_string(),
                reason: None,
                going_back_failed: false,
                older: OlderVersionState::NotRunning,

                going_back_reason: None,
            },
            "The older version is not running again.",
            "Type C:\\wfwc-new\\wfwc.exe again to finish putting it back.",
        ),
        (
            TakeoverFailureReport {
                detail: "moving your rules".to_string(),
                reason: None,
                going_back_failed: true,
                older: OlderVersionState::NotRunning,

                going_back_reason: None,
            },
            "Putting the older version back failed too.",
            "Type C:\\wfwc-new\\wfwc.exe again to finish putting it back.",
        ),
    ]);
    for (report, state_line, action) in cases {
        let mut env = older_env(sample_plan()).with_inputs(&["y"]);
        env.terminal = true;
        env.setup_outcome = SetupOutcome::TakeoverFailed {
            report,
        };
        let (code, output) = run_words(&mut env, &["rules"]);
        assert_eq!(code, 1, "output: {output}");
        assert!(
            output.contains("Taking over the older wfwc failed."),
            "{output}"
        );
        assert!(output.contains("What failed:"), "{output}");
        assert!(collapse(&output).contains(state_line), "{output}");
        assert!(collapse(&output).contains(action), "{output}");
        assert!(
            !output.contains("You have not decided anything yet."),
            "no typed command continues: {output}"
        );
    }
}

/// Refusals from the raised part show their own plain screens and change nothing more.
#[test]
fn refused_or_interrupted_takeover_ends_on_its_own_screen() {
    let cases: Vec<(SetupOutcome, &str)> = Vec::from([
        (
            SetupOutcome::TakeoverPlanChanged,
            "The older wfwc has changed since you saw it. Run C:\\wfwc-new\\wfwc.exe again.",
        ),
        (
            SetupOutcome::TakeoverServiceChanged,
            "The wfwc-svc.exe beside wfwc changed after you saw it. Run C:\\wfwc-new\\wfwc.exe again.",
        ),
        (
            SetupOutcome::TakeoverInterrupted,
            "Taking the older version's place stopped before wfwc heard how it ended.",
        ),
        (
            SetupOutcome::TakeoverDeclined,
            "The older wfwc goes on working.",
        ),
        (
            SetupOutcome::TakeoverUnknownEnding {
                older: OlderVersionState::CouldNotCheck,
            },
            "wfwc could not tell how taking over ended.",
        ),
    ]);
    for (outcome, expected) in cases {
        let mut env = older_env(sample_plan()).with_inputs(&["y"]);
        env.terminal = true;
        env.setup_outcome = outcome;
        let (code, output) = run_words(&mut env, &["rules"]);
        assert_eq!(code, 1, "output: {output}");
        assert!(collapse(&output).contains(expected), "output: {output}");
        assert!(
            !output.contains("You have not decided anything yet."),
            "typed command stops: {output}"
        );
    }
}

/// The take-over runs first so every other step sees the new service,
/// and a failure in the take-over leaves the older version restored.
#[test]
fn confirmed_takeover_runs_first_before_the_other_setup_steps() {
    let mut env = older_env(sample_plan()).with_inputs(&["y"]);
    env.terminal = true;
    let mut state: SetupState = older_state();
    state.recording = false;
    state.on_path = false;
    state.install_entry_present = false;
    env.setup_state = Ok(state);
    env.setup_outcome = SetupOutcome::TakeoverFailed {
        report: TakeoverFailureReport {
            detail: "moving your rules".to_string(),
            reason: None,
            going_back_failed: false,
            older: OlderVersionState::RunningAgain,

            going_back_reason: None,
        },
    };
    let (code, _output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1);
    assert_eq!(env.setup_steps_seen.len(), 1);
    let steps: &Vec<SetupStep> = &env.setup_steps_seen[0];
    assert!(matches!(steps[0], SetupStep::TakeOverOlder { .. }));
    assert!(steps.contains(&SetupStep::SwitchOnRecording));
    assert!(
        steps
            .iter()
            .any(|step| return matches!(step, SetupStep::PutOnPath { .. }))
    );
    assert!(steps.contains(&SetupStep::RegisterInstalledApp));
}

/// The raised part compares every plan fact the person saw before starting.
#[test]
fn plan_matches_seen_only_when_every_kept_number_is_the_same() {
    let offer = OlderTakeover {
        trusted: true,
        older: true,
        half_done: false,
        rolling_back: false,
        problems: Vec::new(),
        unreadable: Vec::new(),
        folders: 49,
        folder_answers: 46,
        folders_kept: 3,
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,

        plan_unknown: false,
    };
    assert!(crate::takeover_plan::plan_matches_seen(&offer, &offer));
    let mut changed = offer.clone();
    changed.folder_answers = 45;
    assert!(!crate::takeover_plan::plan_matches_seen(&offer, &changed));
    let mut kept_folders_changed = offer.clone();
    kept_folders_changed.folders_kept = 2;
    assert!(!crate::takeover_plan::plan_matches_seen(
        &offer,
        &kept_folders_changed
    ));
    let mut half = offer.clone();
    half.half_done = true;
    assert!(!crate::takeover_plan::plan_matches_seen(&offer, &half));
    let mut putting_back = offer.clone();
    putting_back.rolling_back = true;
    assert!(!crate::takeover_plan::plan_matches_seen(
        &offer,
        &putting_back
    ));
    let mut untrusted = offer.clone();
    untrusted.trusted = false;
    assert!(!crate::takeover_plan::plan_matches_seen(&offer, &untrusted));
}

/// Every plan flag state shows its own one question and never sends to service rollback.
#[test]
fn every_plan_flag_state_shows_one_question() {
    for rolling_back in [false, true] {
        for unfinished in [false, true] {
            let mut plan: TakeoverPlan = sample_plan();
            plan.rolling_back = rolling_back;
            plan.unfinished = unfinished;
            let mut env = older_env(plan).with_input("");
            env.elevated = true;
            let (code, output) = run_words(&mut env, &["rules"]);
            assert_eq!(code, 1, "output: {output}");
            assert_eq!(
                output.matches("Type y to").count(),
                1,
                "one question for rolling_back {rolling_back}, unfinished {unfinished}: {output}"
            );
            assert!(
                !output.contains("takeover-rollback"),
                "no service rollback command in screen: {output}"
            );
            if rolling_back {
                assert!(
                    collapse(&output).contains("Putting the older version back did not finish."),
                    "output: {output}"
                );
                assert!(
                    output.contains("Type y to finish putting the older version back"),
                    "output: {output}"
                );
                assert!(
                    !output.contains("This one can take its place."),
                    "output: {output}"
                );
            } else if unfinished {
                assert!(collapse(&output).contains("half done"), "output: {output}");
                assert!(output.contains("Type y to go on now"), "output: {output}");
            } else {
                assert!(
                    collapse(&output).contains("This one can take its place."),
                    "output: {output}"
                );
                assert!(
                    output.contains("Type y to take its place now"),
                    "output: {output}"
                );
            }
        }
    }
}

/// The cut-off take-over screen reaches every command that would offer takeover.
#[test]
fn cut_off_takeover_asks_the_same_question_from_every_command() {
    let words: Vec<Vec<&str>> = Vec::from([
        Vec::new(),
        vec!["allow", "cargo"],
        vec!["block", "cargo"],
        vec!["open", "25565"],
        vec!["rules"],
        vec!["rules", "file"],
        vec!["undo"],
    ]);
    for command in words {
        let mut plan: TakeoverPlan = sample_plan();
        plan.rolling_back = true;
        let mut env = older_env(plan).with_input("");
        env.elevated = true;
        let (code, output) = run_words(&mut env, command.as_slice());
        assert_eq!(code, 1, "words {command:?}: {output}");
        assert!(
            collapse(&output).contains("Putting the older version back did not finish."),
            "words {command:?}: {output}"
        );
        assert_eq!(
            output.matches("Type y to").count(),
            1,
            "words {command:?}: {output}"
        );
        assert!(
            !output.contains("takeover-rollback"),
            "words {command:?}: {output}"
        );
        assert!(env.setup_steps_seen.is_empty());
    }
}

/// An ordinary person sees that an administrator is needed to finish putting the older version back.
#[test]
fn ordinary_person_put_back_screen_names_administrator() {
    let mut plan: TakeoverPlan = sample_plan();
    plan.rolling_back = true;
    let mut env = older_env(plan).with_input("");
    assert!(!env.elevated);
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1, "output: {output}");
    assert!(
        collapse(&output).contains(
            "An administrator is needed to put it back. Windows asks for permission next."
        ),
        "output: {output}"
    );
    assert!(output.contains("Type y to finish putting the older version back"));
}

/// Yes finishes putting the older version back with one window and success,
/// then makes the ordinary offer.
#[test]
fn put_back_yes_finishes_then_makes_the_ordinary_offer() {
    let mut plan: TakeoverPlan = sample_plan();
    plan.rolling_back = true;
    let mut env = older_env(plan).with_inputs(&["y", ""]);
    env.setup_outcomes.push_back(SetupOutcome::TakeoverPutBack {
        older: OlderVersionState::RunningAgain,
    });
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1, "output: {output}");
    assert_eq!(env.permission_windows, 1, "one window for the put-back");
    assert_eq!(env.setup_steps_seen.len(), 1);
    let steps: &Vec<SetupStep> = &env.setup_steps_seen[0];
    assert!(matches!(
        &steps[0],
        SetupStep::PutOlderBack {
            plan: OlderTakeover {
                rolling_back: true,
                plan_unknown: false,
                ..
            },
            ..
        }
    ));
    let collapsed: String = collapse(&output);
    assert!(
        collapsed.contains("Putting the older version back finished."),
        "output: {output}"
    );
    assert!(
        collapsed.contains("The older version is running again."),
        "output: {output}"
    );
    assert!(
        collapsed.contains("wfwc now asks about taking its place."),
        "output: {output}"
    );
    assert!(
        collapsed.contains("An older version of wfwc is on this PC. This one can take its place."),
        "the ordinary offer follows: {output}"
    );
    assert!(
        output.contains("Type y to take its place now"),
        "ordinary offer asks: {output}"
    );
    assert!(
        !collapsed.contains("Taking over the older wfwc failed."),
        "put-back is no failure: {output}"
    );
    assert!(!output.contains("takeover-rollback"), "output: {output}");
}

/// A put-back success when the old service was stopped names it stopped as before.
#[test]
fn put_back_success_screen_names_a_stopped_older_version() {
    let mut plan: TakeoverPlan = sample_plan();
    plan.rolling_back = true;
    let mut env = older_env(plan).with_inputs(&["y", ""]);
    env.setup_outcomes.push_back(SetupOutcome::TakeoverPutBack {
        older: OlderVersionState::NotRunning,
    });
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1, "output: {output}");
    let collapsed: String = collapse(&output);
    assert!(
        collapsed.contains("Putting the older version back finished."),
        "output: {output}"
    );
    assert!(
        collapsed.contains("The older version is stopped, as it was before the take-over."),
        "output: {output}"
    );
    assert!(
        !collapsed.to_lowercase().contains("failed"),
        "no failure: {output}"
    );
}

/// A put-back that leaves the older version unlike before is a failure screen.
#[test]
fn put_back_failure_screen_says_what_is_so_and_what_to_do() {
    let mut plan: TakeoverPlan = sample_plan();
    plan.rolling_back = true;
    let mut env = older_env(plan).with_inputs(&["y"]);
    env.setup_outcome = SetupOutcome::TakeoverPutBackFailed {
        older: OlderVersionState::RunningAgain,
        old_was_running: false,
    };
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1, "output: {output}");
    let collapsed: String = collapse(&output);
    assert!(
        collapsed.contains("Putting the older version back failed."),
        "output: {output}"
    );
    assert!(
        collapsed.contains(
            "The older version is running again, but it was stopped before the take-over."
        ),
        "output: {output}"
    );
    assert!(
        collapsed.contains("Type C:\\wfwc-new\\wfwc.exe again to check what is left and go on."),
        "output: {output}"
    );
    assert!(!collapsed.contains("wfwc now asks"), "output: {output}");
}

/// Declining the put-back leaves the older version still being put back.
#[test]
fn declined_put_back_says_the_older_version_is_still_being_put_back() {
    let mut plan: TakeoverPlan = sample_plan();
    plan.rolling_back = true;
    let mut env = older_env(plan).with_input("");
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1, "output: {output}");
    let collapsed: String = collapse(&output);
    assert!(
        collapsed.contains("Nothing was changed."),
        "output: {output}"
    );
    assert!(
        collapsed.contains("The older version is still being put back."),
        "output: {output}"
    );
    assert!(
        collapsed.contains("C:\\wfwc-new\\wfwc.exe will ask again next time."),
        "output: {output}"
    );
    assert!(env.setup_steps_seen.is_empty());
}

/// Without a terminal the put-back says what yes would do and asks nothing.
#[test]
fn put_back_without_terminal_says_what_yes_would_do() {
    let mut plan: TakeoverPlan = sample_plan();
    plan.rolling_back = true;
    let mut env = older_env(plan);
    env.terminal = false;
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1, "output: {output}");
    let collapsed: String = collapse(&output);
    assert!(
        collapsed.contains("Nothing was asked because this is not a terminal."),
        "output: {output}"
    );
    assert!(
        collapsed.contains("C:\\wfwc-new\\wfwc.exe --yes finishes putting the older version back."),
        "output: {output}"
    );
    assert!(
        collapsed.contains("Nothing was changed."),
        "output: {output}"
    );
    assert!(!output.contains("Type y to"), "no question: {output}");
    assert!(env.setup_steps_seen.is_empty());
}

/// Without a terminal yes finishes the put-back and then takes over with no question.
#[test]
fn put_back_without_terminal_yes_finishes_then_takes_over() {
    let mut plan: TakeoverPlan = sample_plan();
    plan.rolling_back = true;
    let mut env = older_env(plan);
    env.terminal = false;
    env.setup_outcomes.push_back(SetupOutcome::TakeoverPutBack {
        older: OlderVersionState::RunningAgain,
    });
    let (code, output) = run_words(&mut env, &["rules", "--yes"]);
    assert_eq!(code, 0, "output: {output}");
    assert!(!output.contains("Type y to"), "no question: {output}");
    let collapsed: String = collapse(&output);
    assert!(
        collapsed.contains("Putting the older version back finished."),
        "output: {output}"
    );
    assert!(
        collapsed.contains("The older wfwc has been taken over."),
        "ordinary takeover follows: {output}"
    );
    assert_eq!(env.setup_steps_seen.len(), 2);
    assert!(matches!(
        env.setup_steps_seen[0][0],
        SetupStep::PutOlderBack { .. }
    ));
    assert!(matches!(
        env.setup_steps_seen[1][0],
        SetupStep::TakeOverOlder { .. }
    ));
}

/// Doctor names the putting-back state and types wfwc to ask about finishing it.
#[test]
fn doctor_says_the_older_version_is_being_put_back() {
    let mut plan: TakeoverPlan = sample_plan();
    plan.rolling_back = true;
    let mut env = older_env(plan);
    env.service_state_answer = ReadAnswer::Value(FakeEnvironment::state(true, 1_000_000));
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 1, "output: {output}");
    assert!(
        output.contains("Older wfwc: the older version is still being put back"),
        "output: {output}"
    );
    let folded: String = output.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(
        folded.contains(
            "Run C:\\wfwc-new\\wfwc.exe to ask about finishing putting the older version back."
        ),
        "output: {output}"
    );
    assert!(
        output.contains("Type: C:\\wfwc-new\\wfwc.exe"),
        "output: {output}"
    );
}

/// A take-over marker with an unreadable plan offers the half-done take-over without numbers.
#[test]
fn unreadable_plan_with_take_over_marker_offers_half_done() {
    let mut env: FakeEnvironment = FakeEnvironment::new().with_input("y");
    env.setup_state = Ok(SetupState {
        older_version: true,
        marker_taking_over: true,
        programs_present: false,
        service_installed: false,
        service_running: false,
        recording: true,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,
    });
    env.takeover_plan = Err("cannot read the owner and ACL of C:\\ProgramData\\wfwc".to_string());
    let real: OlderTakeover = crate::takeover_plan::to_older_takeover(&sample_plan());
    env.setup_outcome = SetupOutcome::TakeoverDone {
        holds: wfwc_rule_core::screen::SetupHolds {
            folder: wfwc_rule_core::WindowsPath::new(r"C:\Program Files\wfwc"),
            programs_present: true,
            service_installed: true,
            service_running: true,
            recording: true,
            on_path: true,
            firewall_on: true,
            firewall_kept_off_by_policy: false,
            firewall_on_networks: String::new(),
            firewall_kept_off_networks: String::new(),
            adopted_decisions: 0,
        },
        plan: real,
    };
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0, "output: {output}");
    let folded: String = collapse(&output);
    assert!(
        folded.contains("Taking its place was begun and is half done."),
        "{output}"
    );
    assert!(!folded.contains("It keeps what you decided"), "{output}");
    assert!(!folded.contains("This takes"), "{output}");
    assert!(folded.contains("Type y to go on now"), "{output}");
    assert_eq!(env.setup_steps_seen.len(), 1);
    let step = &env.setup_steps_seen[0][0];
    match step {
        SetupStep::TakeOverOlder {
            plan,
            ..
        } => {
            assert!(plan.plan_unknown, "plan should be unknown");
            assert!(plan.half_done, "plan should be half done");
        }
        other => panic!("expected take-over step, got {other:?}"),
    }
    assert!(
        output.contains("The older wfwc has been taken over."),
        "{output}"
    );
    assert!(output.contains("46 folders and 6 programs."), "{output}");
}

/// Without a readable plan the service decides put-back,
/// and the ordinary offer follows.
#[test]
fn unreadable_plan_put_back_decided_by_raised_part_shows_the_offer_again() {
    let mut env: FakeEnvironment = FakeEnvironment::new().with_inputs(&["y", ""]);
    env.setup_state = Ok(SetupState {
        older_version: true,
        marker_taking_over: true,
        programs_present: false,
        service_installed: false,
        service_running: false,
        recording: true,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,
    });
    env.takeover_plans
        .push_back(Err("cannot read the owner and ACL".to_string()));
    env.takeover_plans.push_back(Ok(sample_plan()));
    env.setup_outcomes.push_back(SetupOutcome::TakeoverPutBack {
        older: OlderVersionState::RunningAgain,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 1, "output: {output}");
    assert!(
        output.contains("Putting the older version back finished."),
        "{output}"
    );
    assert!(output.contains("This one can take its place."), "{output}");
    assert!(output.contains("Nothing was changed."), "{output}");
}

/// Finished-screen numbers come from the done journal and never from an empty-PC plan.
#[test]
fn done_plan_from_journal_uses_true_numbers_only() {
    let plan: TakeoverPlan = sample_plan();
    let plan_text: String = serde_json::to_string(&plan).expect("plan JSON");
    let journal: String = format!("{{\"version\":2,\"phase\":\"done\",\"plan\":{plan_text}}}");
    let done = crate::takeover_plan::done_plan_from_journal_text(journal.as_str())
        .expect("done journal gives numbers");
    assert_eq!(done.folder_answers, 46);
    assert_eq!(done.old_rules, 2009);
    assert!(!done.plan_unknown);

    let mut empty: TakeoverPlan = sample_plan();
    empty.older = false;
    empty.folders = 0;
    empty.folder_answers = 0;
    empty.single_programs = 0;
    empty.old_rules = 0;
    let empty_text: String = serde_json::to_string(&empty).expect("empty plan JSON");
    let empty_journal: String = format!("{{\"phase\":\"done\",\"plan\":{empty_text}}}");
    assert!(crate::takeover_plan::done_plan_from_journal_text(empty_journal.as_str()).is_none());
    let unfinished: String = format!("{{\"phase\":\"files_kept\",\"plan\":{plan_text}}}");
    assert!(crate::takeover_plan::done_plan_from_journal_text(unfinished.as_str()).is_none());
}

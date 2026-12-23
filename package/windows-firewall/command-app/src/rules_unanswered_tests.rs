//! Controls for `wfwc rules` with the person's own answers before the ones nobody gave.

/// What:
///     `wfwc_rule_core::{ Action, Expiry, Rule, Target, WindowsPath }` are the rule action,
///     expiry,
///     stored rule,
///     target and Windows path values.
/// Why:
///     The helper builds stored answers with each expiry kind and program target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Rule, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Rule,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ AnswerView, AnswersView, DecidedBy, Remaining, StoppedView }`
///     are stored answers,
///     who decided them,
///     remaining time and the stopped list.
/// Why:
///     The controls mark answers as the person's or nobody's and check the shown grouping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerView, AnswersView, DecidedBy, Remaining, StoppedView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    DecidedBy,
    Remaining,
    StoppedView,
};

/// What:
///     `crate::environment::{ ChangeAnswer, ReadAnswer }` are a change outcome and the service's
///     three-way read reply.
/// Why:
///     The controls script the replies and change answers the rules list receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ReadAnswer,
};
/// What:
///     `crate::fake_environment_tests::{ FakeEnvironment, run_words }` are the scripted host and
///     the helper that runs one word list through the real command line.
/// Why:
///     These controls run `wfwc rules` with unanswered answers end to end on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FakeEnvironment, runWords } from './fake_environment_tests.ts';
/// ```
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};

/// Builds one stored answer view with its decision maker.
fn view(
    id: &str,
    action: Action,
    path_text: &str,
    expiry: Expiry,
    decided_by: DecidedBy,
) -> AnswerView {
    return AnswerView {
        rule: Rule::new(
            id,
            action,
            Target::Program {
                path: WindowsPath::new(path_text),
                signer: None,
                limit: None,
            },
            expiry,
        ),
        remaining: match expiry {
            Expiry::Forever => Remaining::Forever,
            Expiry::UntilRestart {
                ..
            } => Remaining::UntilRestart,
            Expiry::At {
                ..
            } => Remaining::Seconds {
                seconds: 60,
            },
        },
        folder_program_count: None,
        folder_new_today: 0,
        decided_by,
    };
}

/// Builds one own decision that lasts forever.
fn own(
    id: &str,
    path_text: &str,
) -> AnswerView {
    return view(
        id,
        Action::Allow,
        path_text,
        Expiry::Forever,
        DecidedBy::Person,
    );
}

/// Builds one blocked answer nobody gave until the PC restarts.
fn unanswered(
    id: &str,
    path_text: &str,
) -> AnswerView {
    return view(
        id,
        Action::Block,
        path_text,
        Expiry::UntilRestart {
            boot_id: 7,
        },
        DecidedBy::Countdown,
    );
}

/// Wraps answer views for the fake service reply.
fn answers(views: Vec<AnswerView>) -> AnswersView {
    return AnswersView {
        now_unix_seconds: 1_000_000,
        current_boot_id: 7,
        answers: views,
    };
}

/// Builds a fake that accepts the change a chosen rule asks for.
fn fake_with_change(inputs: &[&str]) -> FakeEnvironment {
    let mut env = FakeEnvironment::new().with_inputs(inputs);
    env.change_answers.push_back(ChangeAnswer::Changed {
        undo_remaining_seconds: 60,
        conflicts: Vec::new(),
    });
    return env;
}

/// Own answers come first,
/// unanswered follow,
/// and the saved number picks the shown line.
#[test]
fn rules_list_groups_own_first_and_a_chosen_number_deletes_the_shown_unanswered_rule() {
    let mut env = fake_with_change(&["4", "d", "y"]);
    env.service_answers_answer = ReadAnswer::Value(answers(vec![
        unanswered("un1", r"C:\wfwc-build8\app8.exe"),
        own("own1", r"C:\Games\cargo.exe"),
        unanswered("un2", r"C:\wfwc-build8\app9.exe"),
        own("own2", r"C:\Program Files\ShareX\ShareX.exe"),
    ]));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0, "output: {output}");
    let own_at: usize = output.find("cargo.exe").expect("own answer shown");
    let group_at: usize = output
        .find("Nobody answered the pop-up about these")
        .expect("unanswered group sentence shown");
    assert!(
        own_at < group_at,
        "own answer comes before the group: {output}"
    );
    assert!(
        output.contains("    3  C:\\wfwc-build8\\app9.exe"),
        "unanswered uses compact numbered rows: {output}"
    );
    assert!(
        output.contains("    4  C:\\wfwc-build8\\app8.exe"),
        "numbered row continues after own answers: {output}"
    );
    assert!(
        !output.contains("until the PC restarts, nobody answered"),
        "the per-entry phrase is gone: {output}"
    );
    let saved = env.rules_list.as_ref().expect("rules list saved");
    let saved_paths: Vec<&str> = saved
        .own_rules
        .iter()
        .map(|rule| match &rule.target {
            Target::Program {
                path,
                ..
            } => return path.as_str(),
            _ => return "",
        })
        .collect();
    assert_eq!(
        saved_paths,
        vec![
            r"C:\Games\cargo.exe",
            r"C:\Program Files\ShareX\ShareX.exe",
            r"C:\wfwc-build8\app9.exe",
            r"C:\wfwc-build8\app8.exe",
        ]
    );
    let deleted: bool = env.change_requests.iter().any(|change| {
        return matches!(
            change,
            crate::environment::ConfirmedChange::DeleteAnswer {
                seen,
            } if seen.id == "un1"
        );
    });
    assert!(deleted, "number 4 deleted the fourth shown rule");
}

/// Forty unanswered answers show five,
/// report the rest,
/// and save only the shown lines.
#[test]
fn rules_list_with_forty_unanswered_keeps_own_visible_and_saves_shown_lines() {
    let mut views: Vec<AnswerView> = vec![
        own("own1", r"C:\Games\cargo.exe"),
        own("own2", r"C:\Program Files\ShareX\ShareX.exe"),
    ];
    for index in 1..=40usize {
        let path_text: String = format!(r"C:\wfwc-build8\app{index}.exe");
        let id: String = format!("un{index}");
        views.push(unanswered(id.as_str(), path_text.as_str()));
    }
    let mut env = FakeEnvironment::new().with_input("");
    env.service_answers_answer = ReadAnswer::Value(answers(views));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0, "output: {output}");
    assert!(
        output.contains("C:\\Games\\cargo.exe"),
        "own answer stays visible"
    );
    assert!(
        output.contains("35 older ones are blocked the same way."),
        "rest named: {output}"
    );
    assert!(output.contains("To find one of them:  wfwc rules <words from its path>"));
    assert!(
        !output.contains("app35.exe"),
        "hidden answer stays off the screen"
    );
    assert!(
        output.contains("Type a number to change or delete one, or press Enter to leave:"),
        "the question stays on the screen: {output}"
    );
    let saved = env.rules_list.as_ref().expect("rules list saved");
    assert_eq!(
        saved.own_rules.len(),
        7,
        "two own and five unanswered lines saved"
    );
    assert_eq!(
        saved.own_rules.last().map(|rule| return rule.id.as_str()),
        Some("un36")
    );
}

/// Searching by words finds own and unanswered answers and numbers both in the shown order.
#[test]
fn rules_words_find_both_kinds_and_delete_the_shown_unanswered_line() {
    let mut env = fake_with_change(&["2", "d", "y"]);
    env.service_answers_answer = ReadAnswer::Value(answers(vec![
        unanswered("un1", r"C:\wfwc-build8\app8.exe"),
        own("own1", r"C:\wfwc-build8\mine.exe"),
    ]));
    let (code, output) = run_words(&mut env, &["rules", "wfwc-build8"]);
    assert_eq!(code, 0, "output: {output}");
    assert!(
        output.contains("C:\\wfwc-build8\\mine.exe"),
        "own match shown: {output}"
    );
    assert!(
        output.contains("C:\\wfwc-build8\\app8.exe"),
        "unanswered match shown: {output}"
    );
    assert!(output.contains("Nobody answered the pop-up about these"));
    assert!(
        output.find("mine.exe").expect("own shown")
            < output.find("app8.exe").expect("unanswered shown"),
        "own match comes first"
    );
    let saved = env.rules_list.as_ref().expect("search list saved");
    assert_eq!(
        saved
            .own_rules
            .iter()
            .map(|rule| return rule.id.as_str())
            .collect::<Vec<&str>>(),
        vec!["own1", "un1"]
    );
    let deleted: bool = env.change_requests.iter().any(|change| {
        return matches!(
            change,
            crate::environment::ConfirmedChange::DeleteAnswer {
                seen,
            } if seen.id == "un1"
        );
    });
    assert!(deleted, "number 2 deleted the unanswered match");
}

/// With no unanswered answer the rules list keeps its old words and grouping.
#[test]
fn rules_list_with_no_unanswered_keeps_todays_screen() {
    let mut env = FakeEnvironment::new().with_input("");
    env.service_answers_answer =
        ReadAnswer::Value(answers(vec![own("own1", r"C:\Games\cargo.exe")]));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0);
    assert!(output.contains("What you decided:"));
    assert!(!output.contains("Nobody answered the pop-up"));
    assert!(!output.contains("blocked the same way"));
    assert!(output.contains("    1  allowed   cargo.exe"));
    assert_eq!(
        env.rules_list
            .as_ref()
            .map(|list| return list.own_rules.len()),
        Some(1)
    );
}

/// A stopped-list number for `wfwc allow <number>` keeps pointing at the stopped line last seen.
#[test]
fn allow_number_keeps_the_stopped_list_line_lasted_shown() {
    let stopped = StoppedView {
        recording: true,
        today: "2026-12-22".to_string(),
        entries: vec![
            FakeEnvironment::stopped_row(r"C:\Games\first.exe", 2, "2026-12-22T18:15:00Z"),
            FakeEnvironment::stopped_row(r"C:\Games\second.exe", 1, "2026-12-22T18:16:00Z"),
        ],
        left_out_count: 0,
    };
    let mut env = FakeEnvironment::new();
    env.service_stopped_answer = ReadAnswer::Value(stopped);
    env.service_answers_answer =
        ReadAnswer::Value(answers(vec![own("own1", r"C:\Games\second.exe")]));
    let (code, _output) = run_words(&mut env, &[]);
    assert_eq!(code, 0);
    let stopped_line_count: usize = env.last_shown.len();
    assert_eq!(stopped_line_count, 2);
    let (rules_code, _rules_output) = run_words(&mut env, &["rules"]);
    assert_eq!(rules_code, 0);
    assert_eq!(
        env.last_shown.len(),
        stopped_line_count,
        "rules does not replace stopped lines"
    );
    let (allow_code, _allow_output) = run_words(&mut env, &["allow", "1"]);
    assert_eq!(allow_code, 1, "leaving the confirmation changes nothing");
    assert_eq!(
        env.resolved_last_shown.len(),
        stopped_line_count,
        "allow 1 resolves from the stopped list last shown"
    );
    assert_eq!(
        env.resolved_last_shown
            .first()
            .map(|line| return line.path.as_str()),
        Some(r"C:\Games\first.exe")
    );
}

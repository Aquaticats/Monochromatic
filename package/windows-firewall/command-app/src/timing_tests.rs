//! Timing measurement of commands with 2000 stored rules.

use std::time::Instant;
use wfwc_rule_core::{
    Action,
    Expiry,
    Target,
    WindowsPath,
};
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    Remaining,
    StoppedView,
};

use crate::environment::ReadAnswer;
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};

fn two_thousand_answers() -> AnswersView {
    let mut views: Vec<AnswerView> = Vec::new();
    for index in 0..2000usize {
        views.push(AnswerView {
            rule: wfwc_rule_core::Rule::new(
                format!("id{index}").as_str(),
                Action::Allow,
                Target::Program {
                    path: WindowsPath::new(format!(r"C:\Games\program{index}.exe").as_str()),
                    signer: None,
                    limit: None,
                },
                Expiry::Forever,
            ),
            remaining: Remaining::Forever,
            folder_program_count: None,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        });
    }
    return AnswersView {
        now_unix_seconds: 1_000_000,
        current_boot_id: 7,
        answers: views,
    };
}

fn two_thousand_stopped() -> StoppedView {
    let mut entries: Vec<wfwc_service_messages::StoppedEntry> = Vec::new();
    for index in 0..2000usize {
        entries.push(FakeEnvironment::stopped_row(
            format!(r"C:\Games\program{index}.exe").as_str(),
            3,
            "2026-12-22T18:15:00Z",
        ));
    }
    return StoppedView {
        recording: true,
        today: "2026-12-22".to_string(),
        entries,
        left_out_count: 0,
    };
}

#[test]
fn commands_answer_within_a_second_with_two_thousand_rules() {
    let mut env = FakeEnvironment::new();
    env.service_answers_answer = ReadAnswer::Value(two_thousand_answers());
    env.service_stopped_answer = ReadAnswer::Value(two_thousand_stopped());
    let mut others = Vec::new();
    for index in 0..2000usize {
        others.push(FakeEnvironment::other_rule(
            format!("File sharing {index}").as_str(),
            Action::Allow,
            "445",
        ));
    }
    env.all_other_rules = Ok(others);
    for command in [vec!["rules"], vec![], vec!["rules", "file"]] {
        let started = Instant::now();
        let (code, output) = run_words(&mut env, command.as_slice());
        let elapsed = started.elapsed();
        assert!(
            code == 0 || command.len() == 2,
            "command {command:?} answered with {code}"
        );
        assert!(
            elapsed.as_secs_f64() < 1.0,
            "command {command:?} took {elapsed:?}"
        );
        println!(
            "command {command:?}: {:.3} ms, {} bytes",
            elapsed.as_secs_f64() * 1000.0,
            output.len()
        );
    }
}

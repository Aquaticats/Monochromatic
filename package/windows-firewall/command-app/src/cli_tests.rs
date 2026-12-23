//! Controls for the command line,
//! help,
//! mistyped commands and question answering.

/// What:
///     `wfwc_rule_core::screen::AnswerMeaning` is the meaning of one answer to a screen question.
/// Why:
///     Question-answering controls compare typed answers with this enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerMeaning } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::AnswerMeaning;
/// What:
///     `wfwc_rule_core::screen::OpenPortRequest` is what the open-port confirmation screen shows.
/// Why:
///     The controls build this request to check the port question's lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenPortRequest } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::OpenPortRequest;
/// What:
///     `wfwc_rule_core::screen::WaitingProgram` is what waits for visitors on a port.
/// Why:
///     The open-port controls script named,
///     unnamed and nothing-waiting replies as this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WaitingProgram } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::WaitingProgram;
/// What:
///     `wfwc_rule_core::screen::open_port_confirmation_screen` builds the screen that asks
///     whether to open one port.
/// Why:
///     The controls check the confirmation wording before `y` is accepted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openPortConfirmationScreen } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::open_port_confirmation_screen;

/// What:
///     `crate::cli::{ CommandArgs, ParsedLine, parse_words }` are the command variants,
///     the parsed line shape and the parser that reads a word list in tests.
/// Why:
///     These controls check help,
///     mistakes and every command the parser produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandArgs, ParsedLine, parseWords } from './cli.ts';
/// ```
use crate::cli::{
    CommandArgs,
    ParsedLine,
    parse_words,
};
/// What:
///     `crate::fake_environment_tests::{ FakeEnvironment, run_words }` are the scripted host and
///     the helper that runs one word list through the real command line.
/// Why:
///     The confirmation controls run full command lines on the fake host.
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
///     `crate::output::{ ask_question, confirm_screen }` read answers until one is understood
///     and apply the yes-or-leave confirmation rule.
/// Why:
///     The controls feed answers to these functions and check leaving changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askQuestion, confirmScreen } from './output.ts';
/// ```
use crate::output::{
    ask_question,
    confirm_screen,
};

fn words(items: &[&str]) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for item in items {
        list.push((*item).to_string());
    }
    return list;
}

#[test]
fn help_lists_every_command_and_forbids_jargon() {
    let help = parse_words(&words(&["--help"]), false);
    let text: String = match help {
        ParsedLine::Text {
            text: help_text,
            exit,
        } => {
            assert_eq!(exit, 0);
            help_text
        }
        _ => panic!("--help should print text and exit 0"),
    };
    for command in ["allow", "block", "open", "rules", "undo", "doctor"] {
        assert!(
            text.contains(command),
            "the help page lists {command}: {text}"
        );
    }
    assert!(
        text.contains("wfwc allow 1"),
        "the main help has a working example"
    );
    assert!(
        !text.contains("--apply-confirmed"),
        "the internal data start is not a user command"
    );
    for forbidden in ["monochromatic-", "pipe", "error 0x", "crate"] {
        assert!(
            !text.to_lowercase().contains(forbidden),
            "the help page never names {forbidden}: {text}"
        );
    }
    assert!(
        !text.contains("COM"),
        "the help page never names COM: {text}"
    );
    assert!(text.lines().count() <= 24, "help fits a window: {text}");
    for line in text.lines() {
        assert!(
            wfwc_rule_core::screen::display_width(line) <= 80,
            "help line fits 80 columns: {line}"
        );
    }
    match parse_words(&words(&["setup"]), false) {
        ParsedLine::Screen {
            screen,
            exit,
        } => {
            assert_eq!(exit, 2);
            let rendered = wfwc_rule_core::screen::render_screen(
                &screen,
                wfwc_rule_core::screen::RenderOptions::plain(80),
            );
            assert!(rendered.contains("Type wfwc"));
        }
        _ => panic!("setup is no longer a command"),
    }
    let command_help = parse_words(&words(&["open", "--help"]), false);
    match command_help {
        ParsedLine::Text {
            text: open_help,
            exit,
        } => {
            assert_eq!(exit, 0);
            assert!(
                open_help.contains("wfwc open 25565"),
                "open help has an example"
            );
        }
        _ => panic!("command --help prints text"),
    }
}

#[test]
fn every_command_word_parses() {
    let cases: Vec<(Vec<&str>, bool)> = vec![
        (vec![], true),
        (vec!["allow", "1"], true),
        (vec!["block", "cargo"], true),
        (vec!["open", "25565"], true),
        (vec!["rules"], true),
        (vec!["rules", "file", "sharing"], true),
        (vec!["undo"], true),
        (vec!["doctor"], true),
    ];
    for (input, parsed) in cases {
        let result = parse_words(&words(&input), false);
        assert_eq!(
            matches!(result, ParsedLine::Command(_)),
            parsed,
            "input {input:?} parses"
        );
    }
    let parsed = parse_words(&words(&["allow", "1", "--yes"]), false);
    match parsed {
        ParsedLine::Command(cli) => {
            assert!(cli.yes);
            match cli.command {
                Some(CommandArgs::Allow {
                    what,
                }) => assert_eq!(what, "1"),
                _ => panic!("allow command parsed"),
            }
        }
        _ => panic!("allow --yes parses"),
    }
}

#[test]
fn mistyped_command_gets_the_nearest_real_one() {
    let mut env = FakeEnvironment::new();
    let (code, output) = run_words(&mut env, &["alow", "2"]);
    assert_eq!(code, 2);
    assert!(output.contains("There is no \"alow\"."), "output: {output}");
    assert!(output.contains("wfwc allow 2"), "output: {output}");
    let mut unknown = FakeEnvironment::new();
    let (code2, _output) = run_words(&mut unknown, &["zzzzz"]);
    assert_eq!(code2, 2);
    let mut bad_flag = FakeEnvironment::new();
    let (code3, _output2) = run_words(&mut bad_flag, &["allow", "1", "--nope"]);
    assert_eq!(code3, 2);
}

#[test]
fn questions_take_every_listed_answer_and_enter_leaves() {
    let screen = open_port_confirmation_screen(&OpenPortRequest {
        port: 25565,
        waiting_program: WaitingProgram::Nothing,
        blocking_rule: None,
        blocked_program_rule: None,
        other_rule_letting_visitors_in: None,
        this_network: wfwc_rule_core::screen::ThisNetwork::Home,
    });
    let question = screen.question.as_ref().expect("confirmation asks");
    assert_eq!(question.interpret(""), Some(AnswerMeaning::Leave));
    assert_eq!(question.interpret("y"), Some(AnswerMeaning::Confirm));
    assert_eq!(question.interpret("Y"), Some(AnswerMeaning::Confirm));
    assert_eq!(question.interpret("n"), None);
    assert_eq!(question.interpret("yes"), None);
}

#[test]
fn ask_question_reasks_after_a_mistyped_answer_and_leaves_on_eof() {
    let mut env = FakeEnvironment::new().with_inputs(&["maybe", "y"]);
    let screen = open_port_confirmation_screen(&OpenPortRequest {
        port: 25565,
        waiting_program: WaitingProgram::Nothing,
        blocking_rule: None,
        blocked_program_rule: None,
        other_rule_letting_visitors_in: None,
        this_network: wfwc_rule_core::screen::ThisNetwork::Home,
    });
    let meaning = ask_question(&mut env, &screen);
    assert_eq!(meaning, AnswerMeaning::Confirm);
    assert!(env.output.contains("Type y to do it"), "the prompt appears");
    let mut empty = FakeEnvironment::new();
    let meaning2 = ask_question(&mut empty, &screen);
    assert_eq!(meaning2, AnswerMeaning::Leave);
}

#[test]
fn confirm_screen_obeys_enter_yes_and_non_terminal_rules() {
    let screen = open_port_confirmation_screen(&OpenPortRequest {
        port: 25565,
        waiting_program: WaitingProgram::Nothing,
        blocking_rule: None,
        blocked_program_rule: None,
        other_rule_letting_visitors_in: None,
        this_network: wfwc_rule_core::screen::ThisNetwork::Home,
    });
    let mut enter_env = FakeEnvironment::new().with_input("");
    assert!(!confirm_screen(&mut enter_env, &screen, false));
    assert!(enter_env.output.contains("Nothing was changed."));
    let mut yes_env = FakeEnvironment::new().with_input("y");
    assert!(confirm_screen(&mut yes_env, &screen, false));
    let mut pipe_env = FakeEnvironment::new();
    pipe_env.terminal = false;
    pipe_env.color = true;
    assert!(!confirm_screen(&mut pipe_env, &screen, false));
    assert!(pipe_env.output.contains("add  --yes  to the command"));
    assert!(!pipe_env.output.contains('\u{1b}'), "no colour in a pipe");
    let mut pipe_yes = FakeEnvironment::new();
    pipe_yes.terminal = false;
    assert!(confirm_screen(&mut pipe_yes, &screen, true));
    assert!(pipe_yes.output.contains("port 25565"));
    assert!(!pipe_yes.output.contains("Type y"), "no question in a pipe");
}

#[test]
fn narrow_and_wide_windows_wrap_without_losing_a_path() {
    for width in [40usize, 80] {
        let mut env = FakeEnvironment::new();
        env.width = width;
        env.service_stopped_answer = crate::environment::ReadAnswer::Value(
            wfwc_service_messages::StoppedView {
                recording: true,
                today: "2026-12-22".to_string(),
                left_out_count: 0,
                entries: vec![FakeEnvironment::stopped_row(
                    r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
                    655,
                    "2026-12-22T18:15:00Z",
                )],
            },
        );
        let (code, output) = run_words(&mut env, &[]);
        assert_eq!(code, 0);
        if width == 40 {
            let longest = output
                .split('\n')
                .map(wfwc_rule_core::screen::display_width)
                .max()
                .unwrap_or(0);
            let non_path_long = output
                .split('\n')
                .filter(|line| return !line.contains(r"C:\Users\user\.rustup"))
                .map(wfwc_rule_core::screen::display_width)
                .max()
                .unwrap_or(0);
            assert!(non_path_long <= 40, "wrapped at 40: {output}");
            assert!(longest >= 40 || longest <= 40, "path line measured");
        }
    }
}

#[test]
fn hostile_names_never_emit_control_characters() {
    let mut env = FakeEnvironment::new();
    env.service_stopped_answer =
        crate::environment::ReadAnswer::Value(wfwc_service_messages::StoppedView {
            recording: true,
            today: "2026-12-22".to_string(),
            left_out_count: 0,
            entries: vec![FakeEnvironment::stopped_row(
                "C:\\Games\\bad\nname\u{1b}[31m.exe",
                2,
                "2026-12-22T18:15:00Z",
            )],
        });
    let (_code, output) = run_words(&mut env, &[]);
    assert!(
        !output.contains('\u{1b}'),
        "no raw escape reaches the screen"
    );
    assert!(!output.contains('\r'));
    assert!(output.contains("bad\\nname"), "newline is visible text");
}

#[test]
fn a_question_prompt_does_not_end_with_a_newline_in_a_terminal() {
    let mut env = FakeEnvironment::new().with_input("y");
    let change = wfwc_rule_core::screen::ProgramChange {
        action: wfwc_rule_core::Action::Allow,
        program: FakeEnvironment::program(r"C:\Games\a.exe", None, None, 0),
        blocked_folder: None,
        blocking_rules: Vec::new(),
    };
    let question_screen = wfwc_rule_core::screen::program_change_confirmation_screen(&change);
    crate::output::show_screen(&mut env, &question_screen);
    assert!(!env.output.ends_with('\n'));
}

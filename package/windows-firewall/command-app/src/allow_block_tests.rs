//! Controls for `wfwc allow` and `wfwc block`,
//! their questions and every service reply.

/// What:
///     `wfwc_rule_core::{ Action, ResolvedWord, WindowsPath }` are the allow or block action,
///     the result of resolving a typed word and the Windows path text.
/// Why:
///     The controls script every lookup reply and build program targets from these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, ResolvedWord, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    ResolvedWord,
    WindowsPath,
};
/// What:
///     `wfwc_rule_core::{ Expiry, Rule, Target }` are how long an answer lasts,
///     one stored answer and what it applies to.
/// Why:
///     The program-rule helper builds one stored rule with a program target and forever expiry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry, Rule, Target } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Expiry,
    Rule,
    Target,
};
/// What:
///     `wfwc_service_messages::{ AnswerView, AnswersView, Remaining }` are one stored answer,
///     the whole answer list and how much time an answer has left.
/// Why:
///     The controls script saved answers and remaining times for the confirmation and deletion screens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerView, AnswersView, Remaining } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    Remaining,
};

/// What:
///     `crate::environment::{ ChangeAnswer, ReadAnswer }` are a change outcome and the service's
///     three-way read reply.
/// Why:
///     Each control scripts the change answer or lookup reply that must reach its screen.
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
///     These controls run `wfwc allow` and `wfwc block` end to end on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FakeEnvironment, runWords } from './fake_environment_tests.ts';
/// ```
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};

fn answers_view(answers: Vec<AnswerView>) -> AnswersView {
    return AnswersView {
        now_unix_seconds: 1_000_000,
        current_boot_id: 7,
        answers,
    };
}

fn program_rule(
    path: &str,
    action: Action,
) -> Rule {
    return Rule::new(
        "id1",
        action,
        Target::Program {
            path: WindowsPath::new(path),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
}

#[test]
fn allow_program_shows_full_path_and_asks_before_changing() {
    let path = r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 655),
    });
    let (code, output) = run_words(&mut env, &["allow", "1"]);
    assert_eq!(code, 0);
    assert!(output.contains("cargo.exe will be able to use the internet."));
    assert!(output.contains(path));
    assert!(output.contains("Type y to do it"));
    assert!(output.contains("Done."));
    assert!(output.contains("Try again in cargo."));
    assert!(output.contains("wfwc undo"));
    assert!(output.contains("Windows asks for your permission in its own window."));
    assert_eq!(env.change_calls, 1);
}

/// Allowing System asks with its own words and stores the rule with System as its program.
#[test]
fn allow_system_asks_with_its_own_words_and_stores_system_as_program() {
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program("System", None, None, 17),
    });
    let (code, output) = run_words(&mut env, &["allow", "System"]);
    assert_eq!(code, 0);
    assert!(
        output.contains("System is the core of Windows."),
        "{output}"
    );
    assert!(
        output.contains("Allowing it lets Windows reach them."),
        "{output}"
    );
    // Nobody starts System, so nobody is told to try it again.
    assert!(!output.contains("Try again"), "{output}");
    assert!(output.contains("Type y to do it anyway"), "{output}");
    assert_eq!(env.change_calls, 1);
    let recorded = &env.change_requests[0];
    match recorded {
        crate::environment::ConfirmedChange::PutAnswer {
            seen,
            answer,
        } => match (&answer.target, seen) {
            (
                wfwc_rule_core::Target::Program {
                    path,
                    signer,
                    ..
                },
                wfwc_service_messages::SeenTarget::Program {
                    path: seen_path,
                    signer: seen_signer,
                },
            ) => {
                assert_eq!(path.as_str(), "System");
                assert_eq!(seen_path.as_str(), "System");
                assert!(signer.is_none());
                assert!(seen_signer.is_none());
            }
            other => panic!("expected a program target, got {other:?}"),
        },
        other => panic!("expected a put answer, got {other:?}"),
    }
}

/// Blocking System says what blocking means and asks `y anyway`.
#[test]
fn block_system_asks_with_its_own_words_and_anyway_question() {
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program("System", None, None, 17),
    });
    let (code, output) = run_words(&mut env, &["block", "System"]);
    assert_eq!(code, 0);
    assert!(
        output.contains("System is the core of Windows."),
        "{output}"
    );
    assert!(
        output.contains("Blocking it keeps Windows from reaching them"),
        "{output}"
    );
    assert!(output.contains("Type y to do it anyway"), "{output}");
    assert_eq!(env.change_calls, 1);
}

/// The rules list shows a System answer with the note that it is Windows itself.
#[test]
fn rules_list_shows_system_note() {
    let mut env = FakeEnvironment::new();
    env.service_answers_answer = ReadAnswer::Value(answers_view(vec![AnswerView {
        rule: program_rule("System", Action::Allow),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0);
    assert!(output.contains("System"), "{output}");
    assert!(
        output.contains("Windows itself, which opens shared folders and looks for other PCs"),
        "{output}"
    );
}

#[test]
fn enter_alone_never_changes_anything() {
    let path = r"C:\Program Files\ShareX\ShareX.exe";
    let mut env = FakeEnvironment::new().with_input("");
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, Some("ShareX"), None, 12),
    });
    let (code, output) = run_words(&mut env, &["block", "sharex"]);
    assert_eq!(code, 1);
    assert!(output.contains("will not be able to use the internet."));
    assert!(output.contains("Nothing was changed."));
    assert_eq!(env.change_calls, 0);
}

#[test]
fn block_program_already_blocked_spells_it_out() {
    let path = r"C:\Program Files\ShareX\ShareX.exe";
    let mut env = FakeEnvironment::new();
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, Some("ShareX"), None, 0),
    });
    env.service_answers_answer = ReadAnswer::Value(answers_view(vec![AnswerView {
        rule: program_rule(path, Action::Block),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let (code, output) = run_words(&mut env, &["block", "sharex"]);
    assert_eq!(code, 0);
    assert!(output.contains("is already blocked. You blocked it."));
    assert!(output.contains("Nothing was changed."));
    assert_eq!(env.change_calls, 0);
}

#[test]
fn allow_inside_blocked_folder_names_the_folder_and_remaining_count() {
    let path = r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe";
    let folder = r"C:\Program Files\Adobe";
    let folder_rule = Rule::new(
        "folder",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(folder),
        },
        Expiry::Forever,
    );
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    env.service_answers_answer = ReadAnswer::Value(answers_view(vec![AnswerView {
        rule: folder_rule,
        remaining: Remaining::Forever,
        folder_program_count: Some(266),
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let (code, output) = run_words(&mut env, &["allow", "acrobat"]);
    assert_eq!(code, 0);
    assert!(
        output.contains(
            "You blocked its folder, C:\\Program Files\\Adobe. The other 265 stay blocked."
        )
    );
}

#[test]
fn allow_inside_blocked_folder_counts_inner_allowed_folder_as_not_still_blocked() {
    let path = r"C:\trial-folder\fa.exe";
    let folder = r"C:\trial-folder";
    let outer = Rule::new(
        "outer",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(folder),
        },
        Expiry::Forever,
    );
    let inner = Rule::new(
        "inner",
        Action::Allow,
        Target::Folder {
            path: WindowsPath::new(r"C:\trial-folder\sub"),
        },
        Expiry::Forever,
    );
    let inner_answer = AnswerView {
        rule: inner,
        remaining: Remaining::Forever,
        folder_program_count: Some(1),
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    };
    let outer_answer = AnswerView {
        rule: outer,
        remaining: Remaining::Forever,
        folder_program_count: Some(5),
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    };
    let mut env = FakeEnvironment::new()
        .with_input("n")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    env.service_answers_answer = ReadAnswer::Value(answers_view(vec![outer_answer, inner_answer]));
    let (code, output) = run_words(&mut env, &["allow", "fa"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("You blocked its folder, C:\\trial-folder. The other 3 stay blocked."),
        "output: {output}"
    );
}

#[test]
fn allow_inside_blocked_folder_keeps_counting_a_program_block_decision_as_blocked() {
    let path = r"C:\trial-folder\fa.exe";
    let outer = Rule::new(
        "outer",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\trial-folder"),
        },
        Expiry::Forever,
    );
    let own_block = program_rule(r"C:\trial-folder\other.exe", Action::Block);
    let outer_answer = AnswerView {
        rule: outer,
        remaining: Remaining::Forever,
        folder_program_count: Some(5),
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    };
    let own_block_answer = AnswerView {
        rule: own_block,
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    };
    let mut env = FakeEnvironment::new()
        .with_input("n")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    env.service_answers_answer =
        ReadAnswer::Value(answers_view(vec![outer_answer, own_block_answer]));
    let (code, output) = run_words(&mut env, &["allow", "fa"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("You blocked its folder, C:\\trial-folder. The other 4 stay blocked."),
        "output: {output}"
    );
}

#[test]
fn allow_inside_blocked_folder_says_no_other_program_stays_when_none_does() {
    let path = r"C:\trial-folder\fa.exe";
    let outer = Rule::new(
        "outer",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\trial-folder"),
        },
        Expiry::Forever,
    );
    let inner = Rule::new(
        "inner",
        Action::Allow,
        Target::Folder {
            path: WindowsPath::new(r"C:\trial-folder\sub"),
        },
        Expiry::Forever,
    );
    let outer_answer = AnswerView {
        rule: outer,
        remaining: Remaining::Forever,
        folder_program_count: Some(2),
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    };
    let inner_answer = AnswerView {
        rule: inner,
        remaining: Remaining::Forever,
        folder_program_count: Some(1),
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    };
    let mut env = FakeEnvironment::new()
        .with_input("n")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    env.service_answers_answer = ReadAnswer::Value(answers_view(vec![outer_answer, inner_answer]));
    let (code, output) = run_words(&mut env, &["allow", "fa"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("You blocked its folder, C:\\trial-folder."),
        "output: {output}"
    );
    assert!(
        !output.contains("stay blocked"),
        "no other program stays blocked: {output}"
    );
}

#[test]
fn signed_and_shared_host_programs_get_their_extra_warning() {
    let path = r"C:\Windows\System32\svchost.exe";
    let mut env = FakeEnvironment::new();
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 91),
    });
    let (_code, output) = run_words(&mut env, &["allow", "4"]);
    assert!(output.contains("runs many parts of Windows at once"));
    assert!(output.contains("Type y to do it anyway"));

    let lenovo =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let mut signed = FakeEnvironment::new();
    signed.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(lenovo, None, Some("Lenovo"), 48),
    });
    let (_code2, output2) = run_words(&mut signed, &["allow", "lenovo"]);
    assert!(output2.contains("Signed by Lenovo, so this also covers its updates."));
}

#[test]
fn choices_suggestions_and_lookup_problems_change_nothing() {
    let nightly = r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let stable = r"C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe";
    let mut choice_env =
        FakeEnvironment::new()
            .with_inputs(&["1", "y"])
            .with_change(ChangeAnswer::Changed {
                undo_remaining_seconds: 60,
                conflicts: Vec::new(),
            });
    choice_env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Choices {
        choices: vec![
            FakeEnvironment::program(nightly, None, None, 655),
            FakeEnvironment::program(stable, None, None, 0),
        ],
    });
    let (code, output) = run_words(&mut choice_env, &["allow", "cargo"]);
    assert_eq!(code, 0);
    assert!(output.contains("2 programs are called cargo:"));
    assert!(output.contains("Type a number"));

    let mut suggestions_env =
        FakeEnvironment::new()
            .with_inputs(&["1", "y"])
            .with_change(ChangeAnswer::Changed {
                undo_remaining_seconds: 60,
                conflicts: Vec::new(),
            });
    suggestions_env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Suggestions {
        suggestions: vec![FakeEnvironment::program(
            r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe",
            None,
            None,
            0,
        )],
    });
    let (code2, output2) = run_words(&mut suggestions_env, &["block", "vantage"]);
    assert_eq!(code2, 0);
    assert!(output2.contains("No program is called vantage."));

    let mut no_match = FakeEnvironment::new();
    no_match.service_resolve_answer = ReadAnswer::Value(ResolvedWord::NoMatch);
    let (code3, output3) = run_words(&mut no_match, &["allow", "blender"]);
    assert_eq!(code3, 1);
    assert!(output3.contains("No program called blender was stopped"));

    let mut number = FakeEnvironment::new();
    number.service_resolve_answer = ReadAnswer::Value(ResolvedWord::NumberNotInList {
        list_length: 0,
    });
    let (code4, output4) = run_words(&mut number, &["allow", "3"]);
    assert_eq!(code4, 1);
    assert!(output4.contains("You have not seen a list yet, so there is no 3."));

    let mut empty = FakeEnvironment::new();
    empty.service_resolve_answer = ReadAnswer::Value(ResolvedWord::EmptyWord);
    let (code5, output5) = run_words(&mut empty, &["allow", ""]);
    assert_eq!(code5, 1);
    assert!(output5.contains("Type a program name, a full path, or a number"));

    let mut missing = FakeEnvironment::new();
    missing.service_resolve_answer = ReadAnswer::Value(ResolvedWord::MissingPath {
        path: WindowsPath::new(r"C:\Games\old.exe"),
    });
    let (code6, output6) = run_words(&mut missing, &["allow", r"C:\Games\old.exe"]);
    assert_eq!(code6, 1);
    assert!(output6.contains("There is nothing at C:\\Games\\old.exe"));

    let mut not_program = FakeEnvironment::new();
    not_program.service_resolve_answer = ReadAnswer::Value(ResolvedWord::NotProgram {
        path: WindowsPath::new(r"C:\Games\readme.txt"),
    });
    let (code7, output7) = run_words(&mut not_program, &["block", r"C:\Games\readme.txt"]);
    assert_eq!(code7, 1);
    assert!(output7.contains("is not a program"));
}

/// The service knows that a link leads from a blocked folder to a program that was just allowed.
/// Then the person does not read "Done.",
/// but what stays blocked and which decision keeps it so.
#[test]
fn an_earlier_block_that_still_holds_is_named_after_an_allow() {
    let block: Rule = Rule::new(
        "earlier",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Expiry::Forever,
    );
    for (programs, sentence) in [
        (
            Vec::from([r"D:\Library\chess.exe"]),
            "This is stored, but chess.exe stays blocked.",
        ),
        (
            Vec::from([r"D:\Library\chess.exe", r"D:\Library\go.exe"]),
            "This is stored, but 2 programs stay blocked.",
        ),
    ] {
        let mut env = FakeEnvironment::new().with_input("y");
        let mut allow: Rule = block.clone();
        // The next id is the one the decision made in this test gets.
        allow.id = crate::environment::Environment::new_rule_id(&mut FakeEnvironment::new());
        allow.action = Action::Allow;
        let mut conflicts: Vec<wfwc_service_messages::RuleConflictNotice> = Vec::new();
        for program in programs {
            conflicts.push(wfwc_service_messages::RuleConflictNotice {
                program: WindowsPath::new(program),
                block: block.clone(),
                allow: allow.clone(),
            });
        }
        env = env.with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts,
        });
        env.folder_count = Ok(2);
        env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
            path: WindowsPath::new(r"D:\Library"),
        });
        let (code, output) = run_words(&mut env, &["allow", r"D:\Library"]);
        assert_eq!(code, 1, "{output}");
        assert!(output.contains(sentence), "{output}");
        assert!(
            output.contains(r"You blocked C:\Games, which leads to"),
            "{output}"
        );
        assert!(output.contains(r"wfwc rules C:\Games"), "{output}");
        assert!(!output.contains("Done."), "{output}");
    }
}

/// A link to the folder of Windows looks like any other folder.
/// Before it is blocked the person reads where it leads and what that would do,
/// and the question says "anyway".
#[test]
fn a_folder_with_windows_in_it_is_named_before_the_question() {
    let folder: WindowsPath = WindowsPath::new(r"D:\tools\win");
    for (word, warning) in [
        ("block", "Without its services most programs"),
        ("allow", "Every part of it will be able"),
    ] {
        let mut env = FakeEnvironment::new().with_input("");
        env.folder_count = Ok(664);
        env.folder_leads_to = Some(WindowsPath::new(r"C:\Windows\System32"));
        // One program in the real folder has a decision of its own.
        env.service_answers_answer = ReadAnswer::Value(answers_view(vec![AnswerView {
            rule: program_rule(r"C:\Windows\System32\curl.exe", Action::Allow),
            remaining: Remaining::Forever,
            folder_program_count: None,
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        }]));
        env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
            path: folder.clone(),
        });
        let (_, output) = run_words(&mut env, &[word, folder.as_str()]);
        assert!(
            output.contains(r"D:\tools\win leads to C:\Windows\System32."),
            "{output}"
        );
        assert!(output.contains(warning), "{output}");
        assert!(
            output.contains("1 of them keeps what you decided about it."),
            "{output}"
        );
        assert!(output.contains("Type y to do it anyway"), "{output}");
        assert_eq!(env.change_calls, 0);
    }
}

#[test]
fn folder_block_and_allow_show_the_full_folder_path_and_count() {
    let folder = WindowsPath::new(r"C:\Program Files\Adobe");
    let mut block_env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    block_env.folder_count = Ok(266);
    block_env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
        path: folder.clone(),
    });
    let (code, output) = run_words(&mut block_env, &["block", r"C:\Program Files\Adobe"]);
    assert_eq!(code, 0);
    assert!(output.contains("Looking for programs in C:\\Program Files\\Adobe ... 266 found."));
    assert!(output.contains("Programs that appear in this folder later are blocked too"));

    let mut allow_env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    allow_env.folder_count = Ok(0);
    allow_env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
        path: folder,
    });
    let (code2, output2) = run_words(&mut allow_env, &["allow", r"C:\Program Files\Adobe"]);
    assert_eq!(code2, 0);
    assert!(output2.contains("none found"));
    assert!(output2.contains("Programs that appear in this folder later will be allowed"));

    let mut failing = FakeEnvironment::new();
    failing.folder_count = Err("cannot read the folder".to_string());
    failing.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
        path: WindowsPath::new(r"C:\Games"),
    });
    let (code3, output3) = run_words(&mut failing, &["block", r"C:\Games"]);
    assert_eq!(code3, 1);
    assert!(output3.contains("cannot read the folder"));
}

#[test]
fn every_change_reply_shows_its_screen() {
    let path = r"C:\Games\cargo.exe";
    let cases: Vec<(ChangeAnswer, i32, &str)> = vec![
        (
            ChangeAnswer::NotAsSeen {
                detail: "the file changed".to_string(),
            },
            1,
            "Something changed since you looked",
        ),
        (
            ChangeAnswer::Refused {
                reason: "Windows said no".to_string(),
            },
            1,
            "That did not work.",
        ),
        (
            ChangeAnswer::PermissionDenied,
            1,
            "You did not give permission",
        ),
        (
            ChangeAnswer::NoAnswer,
            1,
            "The background part of wfwc did not answer.",
        ),
        (ChangeAnswer::UndoTooLate, 1, "did not answer"),
    ];
    for (answer, expected_code, expected_text) in cases {
        let mut env = FakeEnvironment::new().with_input("y").with_change(answer);
        env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
            program: FakeEnvironment::program(path, None, None, 0),
        });
        let (code, output) = run_words(&mut env, &["allow", "cargo"]);
        assert_eq!(code, expected_code, "answer screen {expected_text}");
        assert!(
            output.contains(expected_text),
            "expected {expected_text} in {output}"
        );
    }
}

#[test]
fn service_answers_failure_stops_allow() {
    let path = r"C:\Games\cargo.exe";
    let mut refused = FakeEnvironment::new();
    refused.service_answers_answer = ReadAnswer::Refused("answers no".to_string());
    refused.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    let (code, output) = run_words(&mut refused, &["allow", "cargo"]);
    assert_eq!(code, 1);
    assert!(output.contains("answers no"));

    let mut no_answers = FakeEnvironment::new();
    no_answers.service_answers_answer = ReadAnswer::NoAnswer;
    no_answers.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    let (code2, output2) = run_words(&mut no_answers, &["allow", "cargo"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("did not answer"));
}

#[test]
fn non_terminal_allow_needs_yes_and_skips_permission_when_already_raised() {
    let path = r"C:\Games\cargo.exe";
    let mut pipe = FakeEnvironment::new();
    pipe.terminal = false;
    pipe.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    let (code, output) = run_words(&mut pipe, &["allow", "cargo"]);
    assert_eq!(code, 1);
    assert!(output.contains("add  --yes  to the command"));

    let mut pipe_yes = FakeEnvironment::new().with_change(ChangeAnswer::Changed {
        undo_remaining_seconds: 60,
        conflicts: Vec::new(),
    });
    pipe_yes.terminal = false;
    pipe_yes.elevated = false;
    pipe_yes.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    let (code2, output2) = run_words(&mut pipe_yes, &["allow", "cargo", "--yes"]);
    assert_eq!(code2, 0);
    assert!(output2.contains("Windows asks for your permission in its own window."));
    assert!(!output2.contains("Type y"));

    let mut raised = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    raised.elevated = true;
    raised.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    let (code3, output3) = run_words(&mut raised, &["allow", "cargo"]);
    assert_eq!(code3, 0);
    assert!(
        !output3.contains("Windows asks for your permission"),
        "an already raised prompt opens no window"
    );
}

#[test]
fn allowed_program_still_refused_by_a_named_rule_says_so() {
    let path = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    let mut env = FakeEnvironment::new();
    // The rules are read again after the change and the block is there,
    // as when another program puts it back at once.
    let mut blocking = FakeEnvironment::other_rule("File sharing", Action::Block, "");
    blocking.direction = wfwc_rule_core::Direction::Outgoing;
    blocking.application_name = path.to_string();
    env.all_other_rules = Ok(vec![blocking]);
    let code: i32 = crate::change_flow::show_change_answer(
        &mut env,
        &ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        },
        &crate::change_flow::ChangeKind::Program {
            action: Action::Allow,
            program: FakeEnvironment::program(path, None, None, 0),
        },
        Some(&program_rule(path, Action::Allow)),
    );
    assert_eq!(code, 1);
    assert!(env.output.contains("was allowed, but it is still refused."));
    assert!(env.output.contains("\"File sharing\" blocks it"));
    assert!(!env.output.contains("Done."), "output: {}", env.output);
}

#[test]
fn service_resolve_refusal_and_missing_answer_are_screens() {
    let mut refused = FakeEnvironment::new();
    refused.service_resolve_answer = ReadAnswer::Refused("lookup failed".to_string());
    let (code, output) = run_words(&mut refused, &["allow", "1"]);
    assert_eq!(code, 1);
    assert!(output.contains("lookup failed"));

    let mut missing = FakeEnvironment::new();
    missing.service_state_answer = ReadAnswer::NoAnswer;
    missing.service_resolve_answer = ReadAnswer::NoAnswer;
    let (code2, output2) = run_words(&mut missing, &["allow", "1"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("did not answer") || output2.contains("not running"));
}

#[test]
fn other_rules_error_does_not_break_an_allow() {
    let path = r"C:\Games\cargo.exe";
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    env.all_other_rules = Err("cannot read rules".to_string());
    let (code, output) = run_words(&mut env, &["allow", "cargo"]);
    assert_eq!(code, 0);
    assert!(output.contains("Done."));
}

#[test]
fn a_program_found_in_path_is_allowed() {
    let mut env = FakeEnvironment::new().with_input("y");
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::NoMatch);
    env.path_programs.insert(
        "curl.exe".to_string(),
        FakeEnvironment::program(r"C:\Windows\System32\curl.exe", None, None, 0),
    );
    env.change_answers.push_back(ChangeAnswer::Changed {
        undo_remaining_seconds: 60,
        conflicts: Vec::new(),
    });
    let (code, output) = run_words(&mut env, &["allow", "curl.exe"]);
    assert_eq!(code, 0, "output: {output}");
    assert!(output.contains("C:\\Windows\\System32\\curl.exe"));
    assert!(output.contains("Done."));
}

#[test]
fn deleting_a_block_says_it_may_use_the_internet_when_windows_allows_by_default() {
    let mut env = FakeEnvironment::new().with_inputs(&["1", "d", "y"]);
    env.firewall.outbound_allows_without_rule = true;
    env.service_answers_answer = ReadAnswer::Value(wfwc_service_messages::AnswersView {
        now_unix_seconds: 1_000_000,
        current_boot_id: 7,
        answers: vec![wfwc_service_messages::AnswerView {
            rule: Rule::new(
                "id1",
                Action::Block,
                wfwc_rule_core::Target::Program {
                    path: WindowsPath::new(r"C:\Games\cargo.exe"),
                    signer: None,
                    limit: None,
                },
                wfwc_rule_core::Expiry::Forever,
            ),
            remaining: wfwc_service_messages::Remaining::Forever,
            folder_program_count: None,
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        }],
    });
    env.change_answers.push_back(ChangeAnswer::Changed {
        undo_remaining_seconds: 60,
        conflicts: Vec::new(),
    });
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0);
    assert!(
        output.contains("It can use the internet"),
        "output: {output}"
    );
}

/// A folder confirmation counts programs that already have their own decision.
#[test]
fn folder_confirmation_counts_programs_with_own_decisions() {
    let folder = WindowsPath::new(r"C:\Program Files\Adobe");
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.folder_count = Ok(2);
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
        path: folder,
    });
    env.service_answers_answer = ReadAnswer::Value(answers_view(vec![AnswerView {
        rule: program_rule(
            r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe",
            Action::Allow,
        ),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let (code, output) = run_words(&mut env, &["block", r"C:\Program Files\Adobe"]);
    assert_eq!(code, 0);
    let flat: String = output.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(flat.contains(
        "1 of them keeps what you decided about it. The rest will be stopped from using the internet."
    ));
}

/// Programs in a decided folder inside the folder follow the closer decision.
/// They are counted once,
/// also when one of them or a folder deeper down has a decision too.
#[test]
fn folder_confirmation_counts_programs_of_decided_folders_inside() {
    let folder_answer = |id: &str, path: &str, count: u32| -> AnswerView {
        return AnswerView {
            rule: Rule::new(
                id,
                Action::Allow,
                wfwc_rule_core::Target::Folder {
                    path: WindowsPath::new(path),
                },
                wfwc_rule_core::Expiry::Forever,
            ),
            remaining: Remaining::Forever,
            folder_program_count: Some(count),
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        };
    };
    let program_answer = |path: &str| -> AnswerView {
        return AnswerView {
            rule: program_rule(path, Action::Allow),
            remaining: Remaining::Forever,
            folder_program_count: None,
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        };
    };
    let mut env = FakeEnvironment::new().with_input("");
    env.folder_count = Ok(10);
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
        path: WindowsPath::new(r"C:\Games"),
    });
    env.service_answers_answer = ReadAnswer::Value(answers_view(vec![
        folder_answer("inner", r"C:\Games\Steam", 3),
        folder_answer("deeper", r"C:\Games\Steam\bin", 2),
        folder_answer("elsewhere", r"C:\Games2", 7),
        program_answer(r"C:\Games\Steam\steam.exe"),
        program_answer(r"C:\Games\chess.exe"),
    ]));
    let (_, output) = run_words(&mut env, &["block", r"C:\Games"]);
    let flat: String = output.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(
        flat.contains("4 of them keep what you decided about them. The rest will be stopped from using the internet."),
        "output: {output}"
    );
}

/// Allowing a program names every whole-program block rule and asks once to delete them with the allow.
#[test]
fn allow_program_names_every_blocking_rule_before_asking() {
    let path = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    let mut env = FakeEnvironment::new().with_input("n");
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 4),
    });
    let mut first = FakeEnvironment::other_rule("Block Chrome", Action::Block, "");
    first.direction = wfwc_rule_core::Direction::Outgoing;
    first.application_name = path.to_string();
    first.grouping = "Other program".to_string();
    let mut second = FakeEnvironment::other_rule("Windows block", Action::Block, "");
    second.direction = wfwc_rule_core::Direction::Outgoing;
    second.application_name = path.to_string();
    second.grouping = "@FirewallAPI.dll,-28752".to_string();
    env.all_other_rules = Ok(vec![first, second]);
    let (code, output) = run_words(&mut env, &["allow", "chrome"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("A rule named \"Block Chrome\" keeps it off the internet."),
        "output: {output}"
    );
    assert!(
        output.contains("A rule named \"Windows block\" keeps it off the internet."),
        "output: {output}"
    );
    assert!(
        output.contains("This rule came with Windows. An update of Windows may bring it back."),
        "output: {output}"
    );
    assert!(
        output.contains("This deletes those rules."),
        "output: {output}"
    );
    assert_eq!(
        output.matches("This rule came with Windows").count(),
        1,
        "output: {output}"
    );
    assert_eq!(env.change_calls, 0);
}

/// Allowing a folder says how many programs a rule keeps blocked and names its rules.
#[test]
fn allow_folder_names_programs_and_rules_that_keep_them_blocked() {
    let folder = r"C:\Games";
    let mut env = FakeEnvironment::new().with_input("n");
    env.folder_count = Ok(3);
    env.programs_in_folder = Some(Ok(vec![
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\one.exe"),
            real_path: WindowsPath::new(r"C:\Games\one.exe"),
        },
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\two.exe"),
            real_path: WindowsPath::new(r"C:\Games\two.exe"),
        },
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\three.exe"),
            real_path: WindowsPath::new(r"C:\Games\three.exe"),
        },
    ]));
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
        path: WindowsPath::new(folder),
    });
    let mut first = FakeEnvironment::other_rule("Block One", Action::Block, "");
    first.direction = wfwc_rule_core::Direction::Outgoing;
    first.application_name = r"C:\Games\one.exe".to_string();
    first.grouping = "Other program".to_string();
    let mut second = FakeEnvironment::other_rule("Block Two", Action::Block, "");
    second.direction = wfwc_rule_core::Direction::Outgoing;
    second.application_name = r"C:\Games\two.exe".to_string();
    second.grouping = "Other program".to_string();
    let mut limited = FakeEnvironment::other_rule("Only port", Action::Block, "");
    limited.direction = wfwc_rule_core::Direction::Outgoing;
    limited.application_name = r"C:\Games\three.exe".to_string();
    limited.remote_ports = "25".to_string();
    env.all_other_rules = Ok(vec![first, second, limited]);
    let (code, output) = run_words(&mut env, &["allow", folder]);
    assert_eq!(code, 1);
    assert!(
        output.contains("2 of them stay blocked, because rules keep them off the internet:"),
        "output: {output}"
    );
    assert!(output.contains("\"Block One\""), "output: {output}");
    assert!(output.contains("\"Block Two\""), "output: {output}");
    assert!(
        output.contains("The others will be able to use the internet."),
        "output: {output}"
    );
    assert!(!output.contains("of Windows"), "output: {output}");
    assert!(
        output.contains("Allowing the folder does not delete those rules."),
        "output: {output}"
    );
    assert!(
        output.contains("wfwc allow C:\\Games\\one.exe"),
        "output: {output}"
    );
}

// Allowing a folder sends only the folder answer and no rule deletion.
#[test]
fn allow_folder_never_sends_rule_deletions() {
    let folder = r"C:\Games";
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.folder_count = Ok(2);
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
        path: WindowsPath::new(folder),
    });
    let mut blocker = FakeEnvironment::other_rule("Block One", Action::Block, "");
    blocker.direction = wfwc_rule_core::Direction::Outgoing;
    blocker.application_name = r"C:\Games\one.exe".to_string();
    env.all_other_rules = Ok(vec![blocker]);
    let (code, output) = run_words(&mut env, &["allow", folder]);
    assert_eq!(code, 0, "output: {output}");
    match env.change_requests.first().expect("one change") {
        crate::environment::ConfirmedChange::PutAnswer {
            answer,
            ..
        } => {
            assert!(matches!(
                answer.target,
                wfwc_rule_core::Target::Folder { .. }
            ));
        }
        other => panic!("folder allow must not delete rules: {other:?}"),
    }
}

// A policy blocking rule is named and the allow question is not asked at all.
#[test]
fn allow_program_blocked_by_policy_rule_asks_nothing() {
    let path = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    let mut env = FakeEnvironment::new();
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 4),
    });
    let mut policy = FakeEnvironment::other_rule("policy-block-gpo", Action::Block, "");
    policy.direction = wfwc_rule_core::Direction::Outgoing;
    policy.application_name = path.to_string();
    policy.managed = true;
    env.all_other_rules = Ok(vec![policy]);
    let (code, output) = run_words(&mut env, &["allow", "chrome"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("A rule named \"policy-block-gpo\" keeps chrome.exe off the internet."),
        "output: {output}"
    );
    assert!(
        output.contains("Whoever manages this PC set it, so allowing changes nothing."),
        "output: {output}"
    );
    assert!(!output.contains("Type y"), "output: {output}");
    assert_eq!(env.change_calls, 0);
}

// One yes sends the allow answer and both blocking rule removals as one change.
#[test]
fn allow_program_over_two_rules_sends_one_combined_change() {
    let path = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 4),
    });
    let mut first = FakeEnvironment::other_rule("Block One", Action::Block, "");
    first.direction = wfwc_rule_core::Direction::Outgoing;
    first.application_name = path.to_string();
    let mut second = FakeEnvironment::other_rule("Block Two", Action::Block, "");
    second.direction = wfwc_rule_core::Direction::Outgoing;
    second.application_name = path.to_string();
    env.all_other_rules = Ok(vec![first, second]);
    let (code, output) = run_words(&mut env, &["allow", "chrome"]);
    assert_eq!(code, 0, "output: {output}");
    assert_eq!(env.change_requests.len(), 1);
    match env.change_requests.first().expect("one change") {
        crate::environment::ConfirmedChange::PutAnswerOverRules {
            blocking_rules,
            ..
        } => {
            assert_eq!(blocking_rules.len(), 2);
        }
        other => panic!("unexpected change {other:?}"),
    }
}

// A script's --yes prints what it deletes and asks no question.
#[test]
fn allow_yes_script_names_deleted_rules_without_question() {
    let path = r"C:\Games\chrome.exe";
    let mut env = FakeEnvironment::new().with_change(ChangeAnswer::Changed {
        undo_remaining_seconds: 60,
        conflicts: Vec::new(),
    });
    env.terminal = false;
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 4),
    });
    let mut blocker = FakeEnvironment::other_rule("Block Chrome", Action::Block, "");
    blocker.direction = wfwc_rule_core::Direction::Outgoing;
    blocker.application_name = path.to_string();
    env.all_other_rules = Ok(vec![blocker]);
    let (code, output) = run_words(&mut env, &["allow", "chrome", "--yes"]);
    assert_eq!(code, 0, "output: {output}");
    assert!(output.contains("Block Chrome"), "output: {output}");
    assert!(
        output.contains("This deletes that rule."),
        "output: {output}"
    );
    assert!(!output.contains("Type y"), "output: {output}");
    assert_eq!(env.change_calls, 1);
}

// A port-limited rule stays and is named after the allow change when it still stops the program.
#[test]
fn allow_program_leaves_port_limited_rule_and_names_it_afterwards() {
    let path = r"C:\Games\chrome.exe";
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 4),
    });
    let mut limited = FakeEnvironment::other_rule("Only port 25", Action::Block, "");
    limited.direction = wfwc_rule_core::Direction::Outgoing;
    limited.application_name = path.to_string();
    limited.remote_ports = "25".to_string();
    env.all_other_rules = Ok(vec![limited]);
    let (code, output) = run_words(&mut env, &["allow", "chrome"]);
    assert_eq!(code, 0, "everything but port 25 gets out: {output}");
    assert!(
        !output.contains("This deletes that rule"),
        "a limited rule is not deleted: {output}"
    );
    assert!(output.contains("Done."), "output: {output}");
    assert!(
        output
            .contains("A rule named \"Only port 25\" still blocks some connections of chrome.exe."),
        "output: {output}"
    );
    match env.change_requests.first().expect("one change") {
        crate::environment::ConfirmedChange::PutAnswer {
            ..
        } => {}
        other => panic!("limited rule must not travel as a deletion: {other:?}"),
    }
}

// With both kinds of rules left the program does not get out,
// so the one that blocks everything is named although the other stands first.
#[test]
fn a_rule_that_blocks_everything_is_named_before_a_limited_one() {
    let path = r"C:\Games\chrome.exe";
    let mut env = FakeEnvironment::new();
    let mut limited = FakeEnvironment::other_rule("Only port 25", Action::Block, "");
    limited.direction = wfwc_rule_core::Direction::Outgoing;
    limited.application_name = path.to_string();
    limited.remote_ports = "25".to_string();
    let mut whole = FakeEnvironment::other_rule("Block Chrome", Action::Block, "");
    whole.direction = wfwc_rule_core::Direction::Outgoing;
    whole.application_name = path.to_string();
    env.all_other_rules = Ok(vec![limited, whole]);
    let allow = program_rule(path, Action::Allow);
    let left = crate::rule_left_after_an_allow::rule_left_after_an_allow(&mut env, Some(&allow))
        .expect("a rule is in the way");
    assert_eq!(left.rule_name, "Block Chrome");
    assert!(left.blocks_everything);
    let block = program_rule(path, Action::Block);
    assert_eq!(
        crate::rule_left_after_an_allow::rule_left_after_an_allow(&mut env, Some(&block)),
        None,
        "after a block no rule is in the way"
    );
}

// A folder counts only programs present now, not a program whose blocking rule outlived it.
#[test]
fn allow_folder_ignores_rule_for_program_that_is_gone() {
    let folder = r"C:\Games";
    let mut env = FakeEnvironment::new().with_input("n");
    env.folder_count = Ok(5);
    env.programs_in_folder = Some(Ok(vec![
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\one.exe"),
            real_path: WindowsPath::new(r"C:\Games\one.exe"),
        },
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\two.exe"),
            real_path: WindowsPath::new(r"C:\Games\two.exe"),
        },
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\three.exe"),
            real_path: WindowsPath::new(r"C:\Games\three.exe"),
        },
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\four.exe"),
            real_path: WindowsPath::new(r"C:\Games\four.exe"),
        },
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\five.exe"),
            real_path: WindowsPath::new(r"C:\Games\five.exe"),
        },
    ]));
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
        path: WindowsPath::new(folder),
    });
    let mut present = FakeEnvironment::other_rule("Block One", Action::Block, "");
    present.direction = wfwc_rule_core::Direction::Outgoing;
    present.application_name = r"C:\Games\one.exe".to_string();
    present.grouping = "Other program".to_string();
    let mut gone = FakeEnvironment::other_rule("Block Gone", Action::Block, "");
    gone.direction = wfwc_rule_core::Direction::Outgoing;
    gone.application_name = r"C:\Games\gone.exe".to_string();
    gone.grouping = "Other program".to_string();
    env.all_other_rules = Ok(vec![present, gone]);
    let (code, output) = run_words(&mut env, &["allow", folder]);
    assert_eq!(code, 1);
    assert!(
        output.contains("1 of them stays blocked, because a rule keeps it off the internet:"),
        "output: {output}"
    );
    assert!(
        !output.contains("2 of them stay blocked"),
        "output: {output}"
    );
    assert!(!output.contains("Block Gone"), "output: {output}");
}

// A folder with more than three blocking rules says how many more exist beyond the three named.
#[test]
fn allow_folder_says_how_many_more_rules_exist() {
    let folder = r"C:\Games";
    let mut env = FakeEnvironment::new().with_input("n");
    env.folder_count = Ok(5);
    env.programs_in_folder = Some(Ok(vec![
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\p1.exe"),
            real_path: WindowsPath::new(r"C:\Games\p1.exe"),
        },
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\p2.exe"),
            real_path: WindowsPath::new(r"C:\Games\p2.exe"),
        },
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\p3.exe"),
            real_path: WindowsPath::new(r"C:\Games\p3.exe"),
        },
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\p4.exe"),
            real_path: WindowsPath::new(r"C:\Games\p4.exe"),
        },
        crate::environment::FolderProgram {
            path: WindowsPath::new(r"C:\Games\p5.exe"),
            real_path: WindowsPath::new(r"C:\Games\p5.exe"),
        },
    ]));
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
        path: WindowsPath::new(folder),
    });
    let mut rules = Vec::new();
    for index in 1..=5 {
        let name = format!("Block {index}");
        let mut rule = FakeEnvironment::other_rule(name.as_str(), Action::Block, "");
        rule.direction = wfwc_rule_core::Direction::Outgoing;
        rule.application_name = format!(r"C:\Games\p{index}.exe");
        rule.grouping = "Other program".to_string();
        rules.push(rule);
    }
    env.all_other_rules = Ok(rules);
    let (code, output) = run_words(&mut env, &["allow", folder]);
    assert_eq!(code, 1);
    assert!(output.contains("Block 3"), "output: {output}");
    assert!(
        output.contains("2 more rules keep programs in this folder blocked."),
        "output: {output}"
    );
}

// Allowing a program through a link finds the Windows rule stored under its real path.
#[test]
fn allow_program_through_link_matches_rule_on_real_path() {
    let link = r"C:\Users\me\AppData\Local\mise\bin\chrome.exe";
    let real = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    let mut env = FakeEnvironment::new().with_input("n");
    env.real_paths
        .insert(link.to_string(), WindowsPath::new(real));
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Program {
        program: FakeEnvironment::program(link, None, None, 4),
    });
    let mut blocker = FakeEnvironment::other_rule("Block Chrome", Action::Block, "");
    blocker.direction = wfwc_rule_core::Direction::Outgoing;
    blocker.application_name = real.to_string();
    blocker.grouping = "Other program".to_string();
    env.all_other_rules = Ok(vec![blocker]);
    let (code, output) = run_words(&mut env, &["allow", "chrome"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("A rule named \"Block Chrome\" keeps it off the internet."),
        "output: {output}"
    );
    assert!(
        output.contains("This deletes that rule."),
        "output: {output}"
    );
    assert_eq!(env.change_calls, 0);
}

// A folder allow matches a rule stored under a present program's real path.
#[test]
fn allow_folder_matches_rule_on_program_real_path() {
    let folder = r"C:\Links";
    let link = r"C:\Links\chrome.exe";
    let real = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    let mut env = FakeEnvironment::new().with_input("n");
    env.folder_count = Ok(1);
    env.programs_in_folder = Some(Ok(vec![crate::environment::FolderProgram {
        path: WindowsPath::new(link),
        real_path: WindowsPath::new(real),
    }]));
    env.service_resolve_answer = ReadAnswer::Value(ResolvedWord::Folder {
        path: WindowsPath::new(folder),
    });
    let mut blocker = FakeEnvironment::other_rule("Block Chrome", Action::Block, "");
    blocker.direction = wfwc_rule_core::Direction::Outgoing;
    blocker.application_name = real.to_string();
    blocker.grouping = "Other program".to_string();
    env.all_other_rules = Ok(vec![blocker]);
    let (code, output) = run_words(&mut env, &["allow", folder]);
    assert_eq!(code, 1);
    assert!(
        output.contains("It stays blocked, because a rule keeps it off the internet:"),
        "output: {output}"
    );
    assert!(output.contains("Block Chrome"), "output: {output}");
}

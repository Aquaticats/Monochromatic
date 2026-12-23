//! What:
//!     Controls for removing wfwc:
//!     the question,
//!     the non-terminal refusal and flags,
//!     the one permission window,
//!     the crashed removal marker,
//!     the Installed apps entry,
//!     and the pure rule choices.
//! Why:
//!     Every branch of removal is checked on Linux against the scripted environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Tests run through the fake environment.
//! ```

/// What:
///     `crate::fake_environment_tests::{ FakeEnvironment, run_words }` are the scripted host and
///     the helper that runs one word list through the real command line.
/// Why:
///     Removal commands run without Windows through this fake,
///     and `run_words` drives the full command line.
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
///     `crate::uninstall_plan::{ rule_belongs_to_ending_answer, rule_is_unknown_wfwc, rule_is_wfwc_own, split_answers }`
///     are the pure removal decisions under control.
/// Why:
///     These choices decide which rules go and which stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleBelongsToEndingAnswer, ruleIsUnknownWfwc, ruleIsWfwcOwn, splitAnswers } from './uninstall_plan.ts';
/// ```
use crate::uninstall_plan::{
    rule_belongs_to_ending_answer,
    rule_is_unknown_wfwc,
    rule_is_wfwc_own,
    split_answers,
};
/// What:
///     `crate::uninstall_types::{ UninstallInventory, UninstallOutcome }` are the scripted removal values.
/// Why:
///     Each control scripts what the PC reports and what removal returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UninstallInventory, UninstallOutcome } from './uninstall_types.ts';
/// ```
use crate::uninstall_types::{
    UninstallInventory,
    UninstallOutcome,
};
/// What:
///     `wfwc_rule_core::screen::{ DecisionKinds, UninstallSummary }` are the kind counts and the summary the fake removal returns.
/// Why:
///     The question words come from the kind counts and the done screen words from the summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecisionKinds, UninstallSummary } from 'wfwc_rule_core::screen';
/// ```
use wfwc_rule_core::screen::{
    DecisionKinds,
    UninstallSummary,
};
/// What:
///     `wfwc_rule_core::{ Action, Expiry, Rule, Target, WindowsPath }` build stored answers.
/// Why:
///     The controls need lasting and ending answers.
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
///     `flat` joins wrapped screen output into one line of words for checks.
/// Why:
///     Long sentences wrap at forty columns under test width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flat(text: string): string { return text.split(/\s+/).join(' '); }
/// ```
fn flat(text: &str) -> String {
    return text.split_whitespace().collect::<Vec<&str>>().join(" ");
}

/// What:
///     `inventory` builds a scripted removal inventory with answers.
/// Why:
///     Each control changes only the count it cares about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inventory(decisions: number, ending: number, outboundBlocked: boolean): UninstallInventory
/// ```
fn inventory(
    decisions: usize,
    ending: usize,
    outbound_blocked: bool,
) -> UninstallInventory {
    return UninstallInventory {
        decisions,
        ending,
        outbound_blocked,
        kinds: DecisionKinds {
            allowed_programs: decisions.saturating_sub(ending),
            opened_ports: ending,
            ..DecisionKinds::default()
        },
        ending_kinds: DecisionKinds {
            opened_ports: ending,
            ..DecisionKinds::default()
        },
        has_anything: true,
    };
}

/// What:
///     `lasting_rule` builds one stored answer that lasts until changed.
/// Why:
///     Kept decisions are lasting answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastingRule(id: string): Rule
/// ```
fn lasting_rule(id: &str) -> Rule {
    return Rule::new(
        id,
        Action::Block,
        Target::Program {
            path: WindowsPath::new(r"C:\Games\game.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
}

/// What:
///     `ending_rule` builds one stored answer that ends when the PC restarts.
/// Why:
///     Ending answers always go when wfwc is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endingRule(id: string): Rule
/// ```
fn ending_rule(id: &str) -> Rule {
    return Rule::new(
        id,
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Games\other.exe"),
            signer: None,
            limit: None,
        },
        Expiry::UntilRestart {
            boot_id: 7,
        },
    );
}

/// What:
///     The help of `wfwc` names uninstall and its decisions option.
/// Why:
///     A person who wants wfwc gone looks in its help first.
#[test]
fn help_names_uninstall_and_decision_option() {
    let mut env = FakeEnvironment::new();
    let (code, output) = run_words(&mut env, &["--help"]);
    assert_eq!(code, 0);
    assert!(output.contains("wfwc uninstall"));
    let (help_code, help) = run_words(&mut env, &["uninstall", "--help"]);
    assert_eq!(help_code, 0);
    assert!(help.contains("--decisions keep|delete"));
    assert!(help.contains("Enter alone leaves wfwc installed."));
}

/// What:
///     When nothing is on the PC the command says so and opens no window.
/// Why:
///     A permission window for nothing would teach people to click it away.
#[test]
fn nothing_to_remove_says_so_in_terminal_and_script() {
    let mut env = FakeEnvironment::new();
    env.uninstall_inventory_answer = Ok(UninstallInventory {
        decisions: 0,
        ending: 0,
        outbound_blocked: false,
        ..UninstallInventory::default()
    });
    let (code, output) = run_words(&mut env, &["uninstall"]);
    assert_eq!(code, 0);
    assert!(output.contains("Nothing to remove."));
    assert!(env.uninstall_calls.is_empty());
    assert_eq!(env.permission_windows, 0);

    let mut script = FakeEnvironment::new();
    script.terminal = false;
    script.uninstall_inventory_answer = Ok(UninstallInventory {
        decisions: 0,
        ending: 0,
        outbound_blocked: false,
        ..UninstallInventory::default()
    });
    let (script_code, script_output) = run_words(&mut script, &["uninstall"]);
    assert_eq!(script_code, 0);
    assert!(script_output.contains("Nothing to remove."));
    assert!(script.uninstall_calls.is_empty());
}

/// What:
///     Without a terminal removal is refused unless both flags are given.
/// Why:
///     A script has nobody to ask,
///     and whether decisions stay is too much to guess.
#[test]
fn script_refuses_missing_flags_and_runs_with_both() {
    for words in [
        vec!["uninstall"],
        vec!["uninstall", "--yes"],
        vec!["uninstall", "--decisions", "keep"],
    ] {
        let mut env = FakeEnvironment::new();
        env.terminal = false;
        env.uninstall_inventory_answer = Ok(inventory(2, 0, false));
        let (code, output) = run_words(&mut env, words.as_slice());
        assert_eq!(code, 1, "words {words:?}");
        assert!(output.contains("not a terminal"), "output {output}");
        assert!(output.contains("--yes --decisions keep"), "output {output}");
        assert!(env.uninstall_calls.is_empty());
    }
    let mut keep = FakeEnvironment::new();
    keep.terminal = false;
    keep.uninstall_inventory_answer = Ok(inventory(2, 0, false));
    keep.uninstall_outcome = UninstallOutcome::Done(UninstallSummary {
        kept: 2,
        ..UninstallSummary::default()
    });
    let (code, output) = run_words(&mut keep, &["uninstall", "--yes", "--decisions", "keep"]);
    assert_eq!(code, 0, "output {output}");
    assert!(output.contains("Your 2 decisions stay in Windows Firewall."));
    assert_eq!(keep.uninstall_calls, vec![true]);
    assert_eq!(keep.permission_windows, 1);
    assert!(keep.person_state_removed);

    let mut delete = FakeEnvironment::new();
    delete.terminal = false;
    delete.uninstall_inventory_answer = Ok(inventory(2, 0, true));
    delete.uninstall_outcome = UninstallOutcome::Done(UninstallSummary {
        deleted: 2,
        ..UninstallSummary::default()
    });
    let (code2, output2) = run_words(
        &mut delete,
        &["uninstall", "--yes", "--decisions", "delete"],
    );
    assert_eq!(code2, 0, "output {output2}");
    assert!(flat(output2.as_str()).contains("cuts off the programs you allowed"));
    assert_eq!(delete.uninstall_calls, vec![false]);
}

/// What:
///     Enter at the question changes nothing and removes nothing.
/// Why:
///     The one question still follows the rule that Enter alone changes nothing.
#[test]
fn enter_at_question_removes_nothing() {
    let mut env = FakeEnvironment::new().with_input("");
    env.uninstall_inventory_answer = Ok(inventory(3, 1, true));
    let (code, output) = run_words(&mut env, &["uninstall"]);
    assert_eq!(code, 1);
    assert!(flat(output.as_str()).contains("You have 3 decisions in Windows Firewall."));
    assert!(flat(output.as_str()).contains("1 of them ends by itself."));
    assert!(flat(output.as_str()).contains("cuts off the programs you allowed"));
    assert!(output.contains("Nothing was changed."));
    assert!(env.uninstall_calls.is_empty());
    assert_eq!(env.permission_windows, 0);
}

/// What:
///     With only decisions that end by themselves the command asks yes or no and never offers to keep.
/// Why:
///     Offering to keep what goes in any case would promise something the removal does not do.
#[test]
fn only_ending_decisions_are_asked_about_with_yes_or_no() {
    let mut env = FakeEnvironment::new().with_input("y");
    env.uninstall_inventory_answer = Ok(inventory(2, 2, true));
    env.uninstall_outcome = UninstallOutcome::Done(UninstallSummary {
        ending_removed: 2,
        had_decisions: true,
        ..UninstallSummary::default()
    });
    let (code, output) = run_words(&mut env, &["uninstall"]);
    assert_eq!(code, 0, "output {output}");
    assert!(!flat(output.as_str()).contains("Type k to keep"));
    assert!(flat(output.as_str()).contains("end by themselves and go together with wfwc"));
    assert_eq!(env.uninstall_calls, vec![true]);
}

/// What:
///     k keeps,
///     d deletes,
///     and both use one permission window and show outcomes.
/// Why:
///     Both ways out of the one question have to end in a removed wfwc and say what became of the decisions.
#[test]
fn question_answer_keep_and_delete_with_one_permission_window() {
    let mut keep = FakeEnvironment::new().with_input("k");
    keep.uninstall_inventory_answer = Ok(inventory(1, 0, true));
    keep.uninstall_outcome = UninstallOutcome::Done(UninstallSummary {
        kept: 1,
        kept_folders: 1,
        had_decisions: true,
        ..UninstallSummary::default()
    });
    let (code, output) = run_words(&mut keep, &["uninstall"]);
    assert_eq!(code, 0);
    assert!(output.contains("Windows asks for your permission in its own window."));
    assert!(flat(output.as_str()).contains(
        "Your 1 decision stays in Windows Firewall and works on without wfwc, but nobody covers new programs in a folder any more."
    ));
    assert_eq!(keep.uninstall_calls, vec![true]);
    assert_eq!(keep.permission_windows, 1);
    assert!(keep.person_state_removed);

    let mut delete = FakeEnvironment::new().with_input("d");
    delete.uninstall_inventory_answer = Ok(inventory(1, 0, false));
    delete.uninstall_outcome = UninstallOutcome::Done(UninstallSummary {
        deleted: 1,
        had_decisions: true,
        ..UninstallSummary::default()
    });
    let (code2, output2) = run_words(&mut delete, &["uninstall"]);
    assert_eq!(code2, 0);
    assert!(output2.contains("Your 1 decision was deleted from Windows Firewall."));
    assert_eq!(delete.uninstall_calls, vec![false]);
    assert_eq!(delete.permission_windows, 1);
}

/// What:
///     A refused permission window and a failed removal each exit one and keep the person's state.
/// Why:
///     Nothing claims removal when Windows said No or a step failed.
#[test]
fn permission_denied_and_failure_keep_person_state() {
    let mut denied = FakeEnvironment::new().with_input("k");
    denied.uninstall_inventory_answer = Ok(inventory(1, 0, false));
    denied.uninstall_outcome = UninstallOutcome::PermissionDenied;
    let (code, output) = run_words(&mut denied, &["uninstall"]);
    assert_eq!(code, 1);
    assert!(output.contains("You did not give permission"));
    assert!(!denied.person_state_removed);

    let mut failed = FakeEnvironment::new().with_input("k");
    failed.uninstall_inventory_answer = Ok(inventory(1, 0, false));
    failed.uninstall_outcome = UninstallOutcome::Failed("the service did not stop".to_string());
    let (code2, output2) = run_words(&mut failed, &["uninstall"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("That did not work."));
    assert!(output2.contains("the service did not stop"));
    assert!(!failed.person_state_removed);
}

/// What:
///     A removal that stopped before finishing blocks other commands and doctor reports it.
/// Why:
///     Half of wfwc cannot do its work,
///     so every command points to the one that finishes the removal.
#[test]
fn pending_removal_blocks_commands_and_doctor_reports_it() {
    let mut env = FakeEnvironment::new();
    env.uninstall_pending = true;
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1);
    assert!(output.contains("Removing wfwc did not finish."));
    assert!(output.contains("Run wfwc uninstall to finish it."));

    let mut doctor = FakeEnvironment::new();
    doctor.uninstall_pending = true;
    doctor.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: false,
        recording: true,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    let (doctor_code, doctor_output) = run_words(&mut doctor, &["doctor"]);
    assert_eq!(doctor_code, 1);
    assert!(doctor_output.contains("Installed apps"));
    assert!(doctor_output.contains("removing wfwc did not finish"));
    let type_lines: Vec<&str> = doctor_output
        .lines()
        .filter(|line| return line.contains("Type:"))
        .collect();
    assert_eq!(type_lines.len(), 1, "output {doctor_output}");
    assert!(type_lines[0].contains("Type: wfwc uninstall"));
    assert_eq!(
        doctor_output.matches("wfwc uninstall").count(),
        1,
        "output {doctor_output}"
    );
}

/// What:
///     A missing or out-of-date Installed apps entry is trouble in doctor and offered as a setup step.
/// Why:
///     Without the entry a person cannot find wfwc where Windows lists what is installed.
#[test]
fn doctor_notices_missing_entry_and_setup_repairs_it() {
    let mut doctor = FakeEnvironment::new();
    doctor.install_entry = Ok(false);
    let (code, output) = run_words(&mut doctor, &["doctor"]);
    assert_eq!(code, 1);
    assert!(output.contains("Installed apps"));
    assert!(output.contains("wfwc is not listed in Installed apps"));

    let mut setup = FakeEnvironment::new().with_input("y");
    setup.install_entry = Ok(false);
    setup.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: false,

        marker_taking_over: false,
    });
    let (setup_code, setup_output) = run_words(&mut setup, &[]);
    assert_eq!(setup_code, 0, "setup offer: {setup_output}");
    assert!(flat(setup_output.as_str()).contains("put wfwc in Installed apps in Windows settings"));
    assert!(
        setup
            .setup_steps_seen
            .iter()
            .any(|steps| return steps.iter().any(|step| matches!(
                step,
                wfwc_rule_core::screen::SetupStep::RegisterInstalledApp
            )))
    );
    let mut state = crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: false,

        marker_taking_over: false,
    };
    let plan = crate::setup_plan::plan_setup(
        &state,
        &wfwc_rule_core::WindowsPath::new(r"C:\Program Files\wfwc"),
    );
    assert!(plan.steps.iter().any(|step| matches!(
        step,
        wfwc_rule_core::screen::SetupStep::RegisterInstalledApp
    )));
    assert!(crate::cmd_setup::has_other_missing(&state));
    state.install_entry_present = true;
    assert!(!crate::cmd_setup::has_other_missing(&state));
}

/// What:
///     Lasting and ending answers split,
///     and only wfwc rules for the right answer are selected.
/// Why:
///     Removing wfwc must never delete a rule that somebody else made.
#[test]
fn pure_plan_splits_answers_and_selects_only_wfwc_rules() {
    let lasting: Rule = lasting_rule("abc");
    let ending: Rule = ending_rule("def");
    let split = split_answers(&[lasting.clone(), ending]);
    assert_eq!(split.lasting.len(), 1);
    assert_eq!(split.ending.len(), 1);
    assert_eq!(split.lasting[0].id.as_str(), "abc");
    assert_eq!(split.ending[0].id.as_str(), "def");

    assert!(rule_is_wfwc_own("wfwc"));
    assert!(!rule_is_wfwc_own("File sharing"));
    assert!(rule_belongs_to_ending_answer(
        "wfwc",
        "wfwc def allow other.exe",
        split.ending.as_slice()
    ));
    assert!(!rule_belongs_to_ending_answer(
        "wfwc",
        "wfwc abc block game.exe",
        split.ending.as_slice()
    ));
    assert!(!rule_belongs_to_ending_answer(
        "Other program",
        "wfwc def allow other.exe",
        split.ending.as_slice()
    ));
    assert!(rule_is_unknown_wfwc(
        "wfwc",
        "wfwc 920d63f5c118 notepad OUT-BLOCK",
        split.lasting.as_slice()
    ));
    let folder: Rule = Rule::new(
        "folder",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Expiry::Forever,
    );
    assert_eq!(
        crate::uninstall_plan::count_folder_answers(&[lasting, folder]),
        1
    );
    assert!(crate::uninstall_plan::is_old_running_copy_name(
        "wfwc-uninstall-4256-1798009236400.exe"
    ));
    assert!(!crate::uninstall_plan::is_old_running_copy_name(
        "wfwc-uninstall-state.json"
    ));
    assert!(!crate::uninstall_plan::is_old_running_copy_name("wfwc.exe"));
}

/// What:
///     `kind_counts` counts each action and target direction into its own kind.
/// Why:
///     The removal screens depend on the exact kinds present in the stored answers.
#[test]
fn kind_counts_separates_programs_and_ports_by_action() {
    let rules: Vec<Rule> = Vec::from([
        Rule::new(
            "a",
            Action::Allow,
            Target::Program {
                path: WindowsPath::new(r"C:\Games\a.exe"),
                signer: None,
                limit: None,
            },
            Expiry::Forever,
        ),
        Rule::new(
            "b",
            Action::Block,
            Target::Folder {
                path: WindowsPath::new(r"C:\Games"),
            },
            Expiry::Forever,
        ),
        Rule::new(
            "c",
            Action::Allow,
            Target::Port {
                port: 80,
                protocol: wfwc_rule_core::PortProtocol::Tcp,
            },
            Expiry::Forever,
        ),
        Rule::new(
            "d",
            Action::Block,
            Target::Port {
                port: 81,
                protocol: wfwc_rule_core::PortProtocol::Tcp,
            },
            Expiry::Forever,
        ),
    ]);
    let counts: DecisionKinds = crate::uninstall_plan::kind_counts(rules.as_slice());
    assert_eq!(counts.allowed_programs, 1);
    assert_eq!(counts.blocked_programs, 1);
    assert_eq!(counts.opened_ports, 1);
    assert_eq!(counts.blocked_ports, 1);
}

/// What:
///     The command's question words opened-port effects and its done screen names the waiting copy.
/// Why:
///     The trial screens spoke of kinds that were absent and of a running program nobody saw.
#[test]
fn uninstall_words_present_kinds_and_the_waiting_copy() {
    let mut env = FakeEnvironment::new().with_input("");
    env.uninstall_inventory_answer = Ok(UninstallInventory {
        decisions: 1,
        ending: 0,
        outbound_blocked: true,
        kinds: DecisionKinds {
            opened_ports: 1,
            ..DecisionKinds::default()
        },
        ending_kinds: DecisionKinds::default(),
        has_anything: true,
    });
    let (code, output) = run_words(&mut env, &["uninstall"]);
    assert_eq!(code, 1);
    let words: String = flat(output.as_str());
    assert!(
        words.contains("Deleting closes the port you opened."),
        "output {output}"
    );
    assert!(
        !words.contains("cuts off the programs you allowed"),
        "output {output}"
    );

    let mut done = FakeEnvironment::new().with_input("d");
    done.uninstall_inventory_answer = Ok(UninstallInventory {
        decisions: 1,
        ending: 0,
        outbound_blocked: true,
        kinds: DecisionKinds {
            allowed_programs: 1,
            ..DecisionKinds::default()
        },
        ending_kinds: DecisionKinds::default(),
        has_anything: true,
    });
    done.uninstall_outcome = UninstallOutcome::Done(UninstallSummary {
        deleted: 1,
        had_decisions: true,
        outbound_blocked: true,
        restart_copy: Some(r"C:\ProgramData\wfwc-uninstall-123-456.exe".to_string()),
        deleted_kinds: DecisionKinds {
            allowed_programs: 1,
            ..DecisionKinds::default()
        },
        ..UninstallSummary::default()
    });
    let (done_code, done_output) = run_words(&mut done, &["uninstall"]);
    assert_eq!(done_code, 0, "output {done_output}");
    assert!(done_output.contains(r"C:\ProgramData\wfwc-uninstall-123-456.exe"));
    assert!(flat(done_output.as_str()).contains(
        "A copy of the wfwc program stays until the PC next starts, then Windows deletes it:"
    ));
}

//! What:
//!     Controls for the doctor,
//!     offered-setup and firewall screens.
//! Why:
//!     These screens have no recording,
//!     so their words and wrapping are checked directly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Screens are rendered through the shared test helpers.
//! ```

/// What:
///     `super::fixture_support` holds the shared test builders:
///     `program_match`,
///     `stopped_entry`,
///     `program_rule`,
///     `folder_rule`,
///     `rule_entry` and `NOW`.
/// Why:
///     The doctor and setup controls build their plain screen values with these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOW, folderRule, programMatch, programRule, ruleEntry, stoppedEntry } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its `Screen`,
///     `RenderOptions`,
///     `Lines` and the doctor,
///     setup and firewall builders under control here.
/// Why:
///     These controls call `doctor_screen`,
///     `setup_offer_screen`,
///     `firewall_off_screen` and the rest through the same module a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;

/// Renders one screen plain at the given width for the text checks.
fn plain_text(
    screen: &Screen,
    width: usize,
) -> String {
    return screen.render(RenderOptions::plain(width));
}

/// Every doctor check and the closing sentence appear in the doctor screen.
#[test]
fn doctor_screen_lists_every_check_and_last_line() {
    let report: DoctorReport = DoctorReport {
        checks: Vec::from([
            DoctorCheck {
                name: "Windows Firewall".to_string(),
                result: DoctorResult::Fine,
                reason: "on for the networks this PC is on".to_string(),
                details: Vec::new(),
                mend_command: None,
            },
            DoctorCheck {
                name: "Background service".to_string(),
                result: DoctorResult::Trouble,
                reason: "not running".to_string(),
                details: Vec::from(["Type wfwc, it offers to repair this.".to_string()]),
                mend_command: None,
            },
            DoctorCheck {
                name: "Windows rules".to_string(),
                result: DoctorResult::CouldNotCheck,
                reason: "the service did not answer".to_string(),
                details: Vec::new(),
                mend_command: None,
            },
        ]),
        last_line: "1 thing needs your attention.".to_string(),
    };
    let text: String = plain_text(&doctor_screen(&report), 80);
    assert!(text.contains("Windows Firewall: on for the networks this PC is on"));
    assert!(text.contains("Background service: not running"));
    assert!(text.contains("Windows rules: the service did not answer"));
    assert!(text.contains("  1 thing needs your attention."));
}

/// The offered setup screens and the firewall confirmation say what happens.
#[test]
fn setup_offer_and_firewall_screens_say_what_happens() {
    let plan: SetupPlan = SetupPlan {
        steps: Vec::from([SetupStep::SwitchOnFirewall, SetupStep::StartService]),
    };
    let offer: String = plain_text(
        &setup_offer_screen("The background part of wfwc is not running.", &plan),
        80,
    );
    assert!(offer.contains("The background part of wfwc is not running."));
    assert!(offer.contains("switch on Windows Firewall"));
    assert!(offer.contains("programs that nothing allows"));
    // The width keeps each sentence on one line, so the end of a line cannot part the words looked for.
    let firewall_question: String = plain_text(&switch_firewall_confirmation_screen(), 400);
    assert!(firewall_question.contains("Windows Firewall is off. Switching"));
    assert!(firewall_question.contains("leave it off"));
    let partial_question: String = plain_text(
        &crate::screen::switch_firewall_confirmation_screen_for("your work and home networks"),
        80,
    );
    assert!(partial_question.contains("Windows Firewall is off for your work and home networks."));
    assert!(plain_text(&setup_declined_again_screen(), 80).contains("wfwc will offer this again."));
    assert!(
        plain_text(&setup_needs_administrator_screen(), 80)
            .contains("Setting up needs an administrator.")
    );
    let nonterminal: String = plain_text(&setup_nonterminal_screen(true), 80);
    assert!(nonterminal.contains("wfwc --yes sets up what is missing."));
    assert!(nonterminal.contains("--yes does not switch Windows Firewall on."));
}

/// The firewall-off and open-port blocked screens say what is true.
#[test]
fn firewall_and_chain_screens_say_what_is_true() {
    let off: String = plain_text(
        &firewall_off_screen("a public network", true, false, true),
        80,
    );
    assert!(off.contains("Windows Firewall is off for a public network"));
    assert!(off.contains("Type wfwc, it offers to repair this."));
    let policy: String = plain_text(
        &firewall_off_screen("a public network", true, true, false),
        80,
    );
    assert!(policy.contains("keeps Windows Firewall off"));
    assert!(!policy.contains("Type wfwc"));
    assert_wrapped_screen_matches_section(
        &firewall_off_screen("", true, false, true),
        "Windows Firewall is off for every network",
    );
    assert_wrapped_screen_matches_section(
        &firewall_off_screen("your work and home networks", false, false, true),
        "Windows Firewall is off for another network while this PC is on one that is on",
    );
    assert_wrapped_screen_matches_section(
        &firewall_off_screen("a public network", false, true, true),
        "A policy keeps Windows Firewall off for another network",
    );
    assert!(plain_text(&terminal_word_missing_screen(true), 80).contains("Type wfwc"));
    assert!(plain_text(&no_setup_command_screen(), 80).contains("There is no setup command."));
    let program: ProgramMatch =
        program_match(r"C:\Program Files\Java\bin\java.exe", None, None, 0, false);
    let blocked: String = plain_text(
        &open_port_blocked_program_screen(&program, "Block Java"),
        80,
    );
    assert!(blocked.contains("a block wins over an open port"));
    assert!(blocked.contains("wfwc allow java.exe"));
}

/// A failed setup lists what happened and every firewall line keeps one indent.
#[test]
fn setup_failed_screen_and_firewall_paragraph_wrap_with_one_indent() {
    // What: `Vec::from([...])` makes an owned list from a fixed array of owned strings;
    //       `.to_string()` copies each borrowed literal into owned text.
    // Why: The failure detail lines are passed as one owned list.
    let details: Vec<String> = Vec::from([
        "Step 2 (install the background service) did not work: no access".to_string(),
        "Done: put the programs in C:\\Program Files\\wfwc".to_string(),
        "Next: run wfwc again to retry; steps already done are skipped.".to_string(),
    ]);
    let text: String = plain_text(&setup_failed_screen(&details), 80);
    assert!(text.contains("Setting up did not finish."));
    assert!(text.contains("Done: put the programs"));
    assert!(!text.contains("nothing was changed"));
    for width in [40usize, 80] {
        let paragraph: String = plain_text(&switch_firewall_confirmation_screen(), width);
        for line in paragraph.lines() {
            if line.is_empty() {
                continue;
            }
            assert!(
                line.starts_with("  "),
                "paragraph line keeps indent at {width}: {line:?}"
            );
        }
    }
}

/// Stopped and rule lists keep the path right under the name at three widths.
#[test]
fn stopped_and_rule_lists_keep_path_under_name_at_80_100_120() {
    // `&str` borrows the literal text without copying it; no `String` is needed here.
    let long_path: &str = r"C:\Users\someone\a-very-long-folder-name\another-long-folder-name\even-longer-folder\program-with-a-long-name.exe";
    let stopped: StoppedList = StoppedList {
        entries: vec![stopped_entry(
            program_match(
                long_path,
                Some("Long Product Name"),
                Some("Example Company"),
                4,
                false,
            ),
            Some(NOW - 34 * 60),
        )],
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: true,
    };
    for width in [80usize, 100, 120] {
        let text: String = plain_text(&stopped_list_screen(&stopped, NOW), width);
        let lines: Vec<&str> = text.lines().collect();
        let name_index: usize = lines
            .iter()
            .position(|line| {
                return line.contains("program-with-a-long-name.exe  ")
                    && line.contains("4 times, 34 minutes ago");
            })
            .expect("file name first");
        assert!(
            lines[name_index].contains("4 times, 34 minutes ago"),
            "summary stays whole at {width}: {}",
            lines[name_index]
        );
        assert!(
            lines[name_index + 1].trim() == long_path,
            "path right under the name at {width}: {}",
            lines[name_index + 1]
        );
        assert!(
            lines[name_index + 2].trim() == "Long Product Name",
            "product follows the path at {width}: {}",
            lines[name_index + 2]
        );
        assert!(!text.contains("signed by"), "signer stays out of the list");
        assert!(!text.lines().any(|line| return line.trim() == "ago"));
    }
    let rules: RulesList = RulesList {
        entries: vec![rule_entry(
            program_rule(
                long_path,
                Action::Allow,
                Some("Example Company"),
                None,
                Expiry::Forever,
            ),
            Some("Long Product Name"),
            None,
            None,
            None,
            false,
        )],
        notices: StatusNotices::all_good(),
        left_alone_count: 0,
    };
    for width in [80usize, 100, 120] {
        let text: String = plain_text(&rules_list_screen(&rules, NOW), width);
        let lines: Vec<&str> = text.lines().collect();
        let name_index: usize = lines
            .iter()
            .position(|line| {
                return line.contains("program-with-a-long-name.exe");
            })
            .expect("file name first");
        assert!(
            lines[name_index + 1].trim() == long_path,
            "rule path right under the name at {width}: {}",
            lines[name_index + 1]
        );
        assert!(
            lines[name_index + 2].trim() == "Long Product Name, signed by Example Company",
            "rule product follows the path at {width}: {}",
            lines[name_index + 2]
        );
    }
}

/// Long paths break at a backslash only when terminal options ask for it.
#[test]
fn long_paths_break_at_backslash_only_with_terminal_options() {
    let path_text: &str =
        r"C:\Users\someone\a-very-long-folder-name\another-long-folder-name\program.exe";
    let stopped: StoppedList = StoppedList {
        entries: vec![stopped_entry(
            program_match(path_text, None, None, 1, false),
            None,
        )],
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    let screen: Screen = stopped_list_screen(&stopped, NOW);
    let plain: String = screen.render(RenderOptions::plain(80));
    assert!(plain.contains(path_text), "pipe keeps path whole: {plain}");
    let broken: String = screen.render(RenderOptions::plain(80).with_path_breaks(true));
    let lines: Vec<&str> = broken.lines().collect();
    let first: usize = lines
        .iter()
        .position(|line| return line.trim_start().starts_with("C:\\Users\\someone"))
        .expect("path line");
    assert!(
        lines[first].ends_with('\\'),
        "break after backslash: {}",
        lines[first]
    );
    assert!(
        lines[first + 1].starts_with("       "),
        "continuation under path start: {:?}",
        lines[first + 1]
    );
    let mut joined: String = String::new();
    let mut index: usize = first;
    while index < lines.len() && !lines[index].trim().is_empty() {
        joined.push_str(lines[index].trim());
        index += 1;
    }
    assert_eq!(joined, path_text);
    assert!(broken.contains("program.exe"));
}

/// A long rules list starts with its heading and ends with the question.
#[test]
fn long_rules_list_starts_with_heading_and_ends_with_question() {
    // What: `Vec::new()` starts an empty owned list of rule entries;
    //       `0..49usize` is a half-open range of indexes used by the `for` loop.
    // Why: Forty-nine folder entries and ten program entries push the list past its cap.
    let mut entries: Vec<RuleEntry> = Vec::new();
    for index in 0..49usize {
        entries.push(rule_entry(
            folder_rule(
                format!(r"C:\Games\folder{index}").as_str(),
                Action::Block,
                Expiry::Forever,
            ),
            None,
            Some(FolderSummary {
                program_count: 267,
                with_own_decision: 0,
                new_today: 0,
            }),
            None,
            None,
            false,
        ));
    }
    for index in 0..10usize {
        entries.push(rule_entry(
            program_rule(
                format!(r"C:\Games\program{index}.exe").as_str(),
                Action::Allow,
                None,
                None,
                Expiry::Forever,
            ),
            None,
            None,
            None,
            None,
            false,
        ));
    }
    let list: RulesList = RulesList {
        entries,
        notices: StatusNotices::all_good(),
        left_alone_count: 0,
    };
    let text: String = plain_text(&rules_list_screen(&list, NOW), 80);
    assert!(text.starts_with("  What you decided:\n\n"));
    assert!(
        text.trim_end()
            .ends_with("Type a number to change or delete one, or press Enter to leave:")
    );
    assert!(text.contains("folder48"));
    assert!(text.contains("program9.exe"));
    let tail: Vec<&str> = text.lines().rev().take(4).collect();
    assert!(
        tail.iter()
            .any(|line| return line.contains("To find one in the list:")
                && line.contains("wfwc rules <words from its path>")),
        "tail: {tail:?}"
    );
}

/// A wrapped doctor line and the lines after it start under the check text.
#[test]
fn doctor_wrapped_line_and_following_lines_start_under_check_text() {
    let report: DoctorReport = DoctorReport {
        checks: Vec::from([DoctorCheck {
            name: "Windows Firewall".to_string(),
            result: DoctorResult::Trouble,
            reason: "a long reason that wraps to the next line because it is longer than the window width".to_string(),
            details: Vec::from(["Something follows the check.".to_string()]),
            mend_command: Some("wfwc".to_string()),
        }]),
        last_line: "1 thing needs your attention.".to_string(),
    };
    let text: String = plain_text(&doctor_screen(&report), 80);
    let lines: Vec<&str> = text.lines().collect();
    let first: usize = lines
        .iter()
        .position(|line| return line.starts_with("  trouble"))
        .expect("first line");
    assert!(
        lines[first + 1].starts_with("                "),
        "continuation indent: {:?}",
        lines[first + 1]
    );
    let detail: usize = lines
        .iter()
        .position(|line| return line.trim() == "Something follows the check.")
        .expect("detail");
    assert!(
        lines[detail].starts_with("                "),
        "detail indent: {:?}",
        lines[detail]
    );
    let command: usize = lines
        .iter()
        .position(|line| return line.contains("Type: wfwc"))
        .expect("command");
    assert!(
        lines[command].starts_with("                "),
        "command indent: {:?}",
        lines[command]
    );
}

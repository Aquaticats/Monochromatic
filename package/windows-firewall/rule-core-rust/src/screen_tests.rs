//! Controls for the screens:
//! every accepted screen compared as whole text with the two testdata files,
//! plus widths,
//! singular and plural speech,
//! long paths,
//! non-ASCII names,
//! hostile names,
//! colour and answer meanings.

/// Everything in the module under test,
/// its public types and screen builders included.
use super::*;
/// What:
///     `crate::rule::{ Action, Direction, Expiry, Limit, Networks, PortLimit, PortProtocol, Rule, Target }`
///     are the stored rule pieces the screen values are built from.
/// Why:
///     Rules list,
///     duration sample and conflict tests construct stored rules directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Expiry, Limit, Networks, PortLimit, PortProtocol, Rule, Target } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Direction,
    Expiry,
    Limit,
    Networks,
    PortLimit,
    PortProtocol,
    Rule,
    Target,
};
/// What:
///     `crate::windows_path::WindowsPath` is the crate's case-insensitive Windows path text.
/// Why:
///     Screen values and expected paths are built from Windows path text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `crate::word_lookup_types::{ ProgramMatch, ProgramSource }` are the matched program record
///     and where the lookup found it.
/// Why:
///     Every program screen takes a matched program value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch, ProgramSource } from '../word_lookup_types.ts';
/// ```
use crate::word_lookup_types::{
    ProgramMatch,
    ProgramSource,
};

/// The accepted recording screens,
/// read from the crate's testdata file at build time.
const APPROVED: &str = include_str!("../testdata/approved-screens-from-the-recording.txt");
/// The further accepted screens,
/// read from the crate's testdata file at build time.
const FURTHER: &str = include_str!("../testdata/further-screens.txt");
/// One fixed current time used by tests that speak elapsed or remaining time.
const NOW: i64 = 1_000_000;

/// One expected step parsed from a testdata file:
/// its whole screen text and the answer marker after its question,
/// when it has one.
struct FixtureStep {
    text: String,
    answer: Option<String>,
}

/// Builds a Windows path value from text.
fn path(text: &str) -> WindowsPath {
    return WindowsPath::new(text);
}

/// Builds one program match value for a screen.
fn program_match(
    path_text: &str,
    product_name: Option<&str>,
    signer: Option<&str>,
    refused_count: u32,
    runs_many_services: bool,
) -> ProgramMatch {
    return ProgramMatch {
        path: path(path_text),
        product_name: product_name.map(|name: &str| return name.to_string()),
        signer: signer.map(|company: &str| return company.to_string()),
        source: ProgramSource::Refused,
        refused_count,
        runs_many_services,
    };
}

/// Builds one stopped-list entry with its last refusal time.
fn stopped_entry(
    program: ProgramMatch,
    last_refused_at_unix_seconds: Option<i64>,
) -> StoppedEntry {
    return StoppedEntry {
        program,
        last_refused_at_unix_seconds,
    };
}

/// Builds one program rule for the rules list tests.
fn program_rule(
    path_text: &str,
    action: Action,
    signer: Option<&str>,
    limit: Option<Limit>,
    expiry: Expiry,
) -> Rule {
    return Rule::new(
        action,
        Target::Program {
            path: path(path_text),
            signer: signer.map(|company: &str| return company.to_string()),
            limit,
        },
        expiry,
    );
}

/// Builds one folder rule for the rules list tests.
fn folder_rule(
    path_text: &str,
    action: Action,
    expiry: Expiry,
) -> Rule {
    return Rule::new(
        action,
        Target::Folder {
            path: path(path_text),
        },
        expiry,
    );
}

/// Builds one visitors rule for the rules list tests.
fn port_rule(
    port_number: u16,
    action: Action,
    expiry: Expiry,
) -> Rule {
    return Rule::new(
        action,
        Target::Port {
            port: port_number,
            protocol: PortProtocol::Tcp,
        },
        expiry,
    );
}

/// Builds one rule row value with all optional notes named.
fn rule_entry(
    rule: Rule,
    product_name: Option<&str>,
    folder_summary: Option<FolderSummary>,
    visitors_program: Option<&str>,
    update_followed: Option<UpdateFollowed>,
    nobody_answered: bool,
) -> RuleEntry {
    return RuleEntry {
        rule,
        product_name: product_name.map(|name: &str| return name.to_string()),
        folder_summary,
        visitors_program: visitors_program.map(|name: &str| return name.to_string()),
        update_followed,
        nobody_answered,
    };
}

/// Renders one screen plain at the widest supported width.
fn rendered(screen: &Screen) -> String {
    return screen.render(RenderOptions::plain(MAX_SCREEN_WIDTH));
}

/// Renders one screen plain at the widest width and drops the final newline.
fn rendered_block(screen: &Screen) -> String {
    let text: String = rendered(screen);
    let stripped: Option<&str> = text.strip_suffix('\n');
    return stripped.unwrap_or(text.as_str()).to_string();
}

/// Splits a fixture line ending in an answer marker into its shown text and marker.
fn split_answer_annotation(line: &str) -> Option<(String, String)> {
    if !line.ends_with(']') {
        return None;
    }
    // `?` on an empty Option returns `None` from this helper at once.
    let open: usize = line.rfind('[')?;
    let marker: &str = &line[open + 1..line.len() - 1];
    let mut visible: &str = &line[..open];
    if marker == "you click Yes" {
        visible = visible.trim_end();
    }
    return Some((visible.to_string(), marker.to_string()));
}

/// Parses one command's output chunk from an approved section into expected screens and answers.
fn parse_chunk(lines: &[&str]) -> Vec<FixtureStep> {
    let mut start: usize = 0;
    if lines.first() == Some(&"") {
        start = 1;
    }
    let mut end: usize = lines.len();
    while end > start && lines[end - 1].is_empty() {
        end -= 1;
    }
    let mut steps: Vec<FixtureStep> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    for line in &lines[start..end] {
        let annotation: Option<(String, String)> = split_answer_annotation(line);
        match annotation {
            Some((visible, marker)) => {
                current.push(visible);
                let mut text: String = String::new();
                for (index, part) in current.iter().enumerate() {
                    if index > 0 {
                        text.push('\n');
                    }
                    text.push_str(part);
                }
                text.push('\n');
                steps.push(FixtureStep {
                    text,
                    answer: Some(marker),
                });
                current.clear();
            }
            None => current.push((*line).to_string()),
        }
    }
    if !current.is_empty() {
        let mut text: String = String::new();
        for (index, part) in current.iter().enumerate() {
            if index > 0 {
                text.push('\n');
            }
            text.push_str(part);
        }
        text.push('\n');
        steps.push(FixtureStep {
            text,
            answer: None,
        });
    }
    return steps;
}

/// Extracts the body of one numbered approved section from the fixture file.
fn approved_section(number: &str) -> String {
    let marker: String = format!("=== {number}.");
    let found: usize = APPROVED
        .find(&marker)
        .expect("approved section marker exists");
    let after_marker: usize = found + marker.len();
    let body_start: usize = match APPROVED[after_marker..].find('\n') {
        Some(offset) => after_marker + offset + 1,
        None => APPROVED.len(),
    };
    let remaining: &str = &APPROVED[body_start..];
    let body_end: usize = match remaining.find("\n=== ") {
        Some(offset) => body_start + offset,
        None => APPROVED.len(),
    };
    return APPROVED[body_start..body_end].to_string();
}

/// Parses every command chunk in one approved section into expected screen steps.
fn approved_steps(number: &str) -> Vec<FixtureStep> {
    let section: String = approved_section(number);
    let lines: Vec<&str> = section.lines().collect();
    let mut steps: Vec<FixtureStep> = Vec::new();
    let mut index: usize = 0;
    while index < lines.len() {
        let is_command: bool = lines[index].starts_with("> ");
        if !is_command {
            index += 1;
            continue;
        }
        index += 1;
        let mut chunk: Vec<&str> = Vec::new();
        while index < lines.len() && !lines[index].starts_with("> ") {
            chunk.push(lines[index]);
            index += 1;
        }
        for step in parse_chunk(&chunk) {
            steps.push(step);
        }
    }
    return steps;
}

/// Extracts one named section body from the further-screens fixture.
fn further_section(name: &str) -> String {
    let marker: String = format!("=== {name}");
    let found: usize = FURTHER
        .find(&marker)
        .expect("further section marker exists");
    let after_marker: usize = found + marker.len();
    let body_start: usize = match FURTHER[after_marker..].find('\n') {
        Some(offset) => after_marker + offset + 1,
        None => FURTHER.len(),
    };
    let remaining: &str = &FURTHER[body_start..];
    let body_end: usize = match remaining.find("\n=== ") {
        Some(offset) => body_start + offset,
        None => FURTHER.len(),
    };
    let block: &str = &FURTHER[body_start..body_end];
    return block.trim_end_matches('\n').to_string();
}

/// Compares actual screens and their question answers with expected fixture steps.
fn assert_steps_match(
    actual: &[Screen],
    expected: &[FixtureStep],
) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "the screen sequence has the same length as the fixture"
    );
    for index in 0..actual.len() {
        let screen: &Screen = &actual[index];
        let step: &FixtureStep = &expected[index];
        assert_eq!(
            rendered(screen),
            step.text,
            "screen {index} matches the fixture text"
        );
        let answer_marker: Option<&String> = step.answer.as_ref();
        if let Some(marker) = answer_marker
            && marker != "you click Yes"
        {
            let typed: &str = if marker == "Enter" {
                ""
            } else {
                marker.as_str()
            };
            let question: &Question = screen
                .question
                .as_ref()
                .expect("an annotated fixture screen asks a question");
            let meaning: Option<AnswerMeaning> = question.interpret(typed);
            assert!(
                meaning.is_some(),
                "the question accepts fixture answer {marker}"
            );
        }
    }
}

/// Compares one screen's whole text with a further fixture section.
fn assert_screen_matches_section(
    screen: &Screen,
    section_name: &str,
) {
    let expected: String = further_section(section_name);
    assert_eq!(
        rendered_block(screen),
        expected,
        "screen matches further section {section_name}"
    );
}

/// The opening three lines match the approved file.
#[test]
fn approved_intro_matches_the_file() {
    let header: String = APPROVED
        .split("\n=== 1.")
        .next()
        .expect("header exists")
        .trim_end_matches('\n')
        .to_string();
    assert_eq!(rendered_block(&intro_screen()), header);
}

/// Section 1 compares the stopped list as whole text.
#[test]
fn approved_stopped_list_matches_the_file() {
    let cargo_path: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let lenovo_path: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let sharex_path: &str = r"C:\Program Files\ShareX\ShareX.exe";
    let svchost_path: &str = r"C:\Windows\System32\svchost.exe";
    let entries: Vec<StoppedEntry> = vec![
        stopped_entry(
            program_match(cargo_path, None, None, 655, false),
            Some(NOW - 120),
        ),
        stopped_entry(
            program_match(lenovo_path, None, Some("Lenovo"), 48, false),
            None,
        ),
        stopped_entry(
            program_match(sharex_path, Some("ShareX"), None, 12, false),
            None,
        ),
        stopped_entry(program_match(svchost_path, None, None, 91, true), None),
    ];
    let list: StoppedList = StoppedList {
        entries,
        notices: StatusNotices::all_good(),
    };
    let screen: Screen = stopped_list_screen(&list, NOW);
    assert_steps_match(&[screen], &approved_steps("1"));
}

/// Section 2 compares the allow-program confirmation,
/// permission and done screens.
#[test]
fn approved_allow_program_matches_the_file() {
    let cargo_path: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let program: ProgramMatch = program_match(cargo_path, None, None, 655, false);
    let change: ProgramChange = ProgramChange {
        action: Action::Allow,
        program: program.clone(),
        blocked_folder: None,
    };
    let screens: Vec<Screen> = vec![
        program_change_confirmation_screen(&change),
        permission_window_screen(),
        done_after_program_change_screen(Action::Allow, &program),
    ];
    assert_steps_match(&screens, &approved_steps("2"));
}

/// Section 3 compares the open-port confirmation,
/// permission and done screens.
#[test]
fn approved_open_port_matches_the_file() {
    let java_path: &str = r"C:\Program Files\Java\bin\java.exe";
    let request: OpenPortRequest = OpenPortRequest {
        port: 25565,
        waiting_program: Some(program_match(java_path, None, None, 0, false)),
        blocking_rule: Some(BlockingRule {
            name: "Java".to_string(),
            came_with_windows: true,
        }),
    };
    let screens: Vec<Screen> = vec![
        open_port_confirmation_screen(&request),
        permission_window_screen(),
        done_after_open_port_screen(),
    ];
    assert_steps_match(&screens, &approved_steps("3"));
}

/// Section 4 compares the folder-block confirmation and outcome screens.
#[test]
fn approved_block_folder_matches_the_file() {
    let request: FolderBlockRequest = FolderBlockRequest {
        program_count: 266,
    };
    let screens: Vec<Screen> = vec![
        folder_block_confirmation_screen(&request),
        permission_window_screen(),
        done_after_folder_change_screen(),
    ];
    assert_steps_match(&screens, &approved_steps("4"));
}

/// Section 5 compares allowing a program inside a blocked folder and the undo screens.
#[test]
fn approved_allow_in_folder_and_undo_match_the_file() {
    let acrobat_path: &str = r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe";
    let program: ProgramMatch = program_match(acrobat_path, None, None, 0, false);
    let change: ProgramChange = ProgramChange {
        action: Action::Allow,
        program: program.clone(),
        blocked_folder: Some(BlockedFolder {
            path: path(r"C:\Program Files\Adobe"),
            other_programs_blocked: 265,
        }),
    };
    let undo: UndoConfirmation = UndoConfirmation {
        changed_at_unix_seconds: NOW - 20,
        change: UndoneChange::ProgramAllowed {
            path: path(acrobat_path),
        },
    };
    let screens: Vec<Screen> = vec![
        program_change_confirmation_screen(&change),
        permission_window_screen(),
        done_after_program_change_screen(Action::Allow, &program),
        undo_confirmation_screen(&undo, NOW),
        permission_window_screen(),
        done_after_undo_screen(),
    ];
    assert_steps_match(&screens, &approved_steps("5"));
}

/// Section 6 compares the rules list and the hint after leaving it.
#[test]
fn approved_rules_list_and_hint_match_the_file() {
    let entries: Vec<RuleEntry> = vec![
        rule_entry(
            folder_rule(r"C:\Program Files\Adobe", Action::Block, Expiry::Forever),
            None,
            Some(FolderSummary {
                program_count: 267,
                new_today: 1,
            }),
            None,
            None,
            false,
        ),
        rule_entry(
            program_rule(
                r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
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
        ),
        rule_entry(
            program_rule(
                r"C:\Users\user\.local\share\junie\versions\4327.10\junie\junie.exe",
                Action::Allow,
                Some("JetBrains s.r.o."),
                None,
                Expiry::Forever,
            ),
            None,
            None,
            None,
            Some(UpdateFollowed {
                from_version: "4231.2".to_string(),
                to_version: "4327.10".to_string(),
            }),
            false,
        ),
        rule_entry(
            port_rule(25565, Action::Allow, Expiry::Forever),
            None,
            None,
            Some("java.exe"),
            None,
            false,
        ),
    ];
    let list: RulesList = RulesList {
        entries,
        notices: StatusNotices::all_good(),
    };
    let screens: Vec<Screen> = vec![rules_list_screen(&list, NOW), rules_search_hint_screen()];
    assert_steps_match(&screens, &approved_steps("6"));
}

/// Section 7 compares choosing and deleting one of two same-named rules.
#[test]
fn approved_two_same_named_rules_and_delete_match_the_file() {
    let home_rule: RuleChoice = RuleChoice {
        action: Action::Allow,
        direction: Direction::Incoming,
        networks: Networks {
            domain: false,
            private: true,
            public: false,
        },
        address: Some("LocalSubnet".to_string()),
        local_port: Some(445),
        remote_port: None,
        program_path: None,
        came_with_windows: true,
    };
    let public_rule: RuleChoice = RuleChoice {
        action: Action::Allow,
        direction: Direction::Incoming,
        networks: Networks {
            domain: false,
            private: false,
            public: true,
        },
        address: None,
        local_port: Some(445),
        remote_port: None,
        program_path: None,
        came_with_windows: true,
    };
    let list: RuleChoiceList = RuleChoiceList {
        name: "File sharing".to_string(),
        choices: vec![home_rule, public_rule.clone()],
    };
    let deletion: RuleDeletion = RuleDeletion {
        rule: public_rule,
        home_still_reaches: true,
    };
    let screens: Vec<Screen> = vec![
        rule_choices_screen(&list),
        rule_action_screen(),
        delete_rule_confirmation_screen(&deletion),
        permission_window_screen(),
        done_after_rule_delete_screen(),
    ];
    assert_steps_match(&screens, &approved_steps("7"));
}

/// Section 8 compares no match,
/// a mistyped command and undo after one minute.
#[test]
fn approved_lookup_problems_and_late_undo_match_the_file() {
    let screens: Vec<Screen> = vec![
        no_match_screen("blender"),
        unknown_command_screen("alow", "wfwc allow 2"),
        undo_too_late_screen(),
    ];
    assert_steps_match(&screens, &approved_steps("8"));
}

/// The two status notices match their further fixture sections.
#[test]
fn further_status_notices_match_the_file() {
    assert_screen_matches_section(
        &service_not_running_screen(),
        "The service is not installed or not running (first lines of wfwc, before anything else)",
    );
    assert_screen_matches_section(&refusals_not_recorded_screen(), "Refusals are not recorded");
}

/// The empty stopped and empty rules screens match their further fixture sections.
#[test]
fn further_empty_lists_match_the_file() {
    assert_screen_matches_section(&stopped_empty_screen(), "wfwc, nothing was stopped");
    let empty_stopped: StoppedList = StoppedList::default();
    assert_screen_matches_section(
        &stopped_list_screen(&empty_stopped, NOW),
        "wfwc, nothing was stopped",
    );
    assert_screen_matches_section(&rules_empty_screen(), "wfwc rules, nothing decided yet");
    let empty_rules: RulesList = RulesList::default();
    assert_screen_matches_section(
        &rules_list_screen(&empty_rules, NOW),
        "wfwc rules, nothing decided yet",
    );
}

/// Program choices and suggestions match their further fixture sections.
#[test]
fn further_program_choices_and_suggestions_match_the_file() {
    let nightly: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let stable: &str =
        r"C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe";
    let choices: Vec<ProgramMatch> = vec![
        program_match(nightly, None, None, 655, false),
        program_match(stable, None, None, 0, false),
    ];
    assert_screen_matches_section(
        &program_choices_screen("cargo", &choices),
        "Several programs have the name (wfwc allow cargo)",
    );
    let vantage_path: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let suggestions: Vec<ProgramMatch> = vec![program_match(vantage_path, None, None, 0, false)];
    assert_screen_matches_section(
        &program_suggestions_screen("vantage", &suggestions),
        "No program has the name, some contain it (wfwc block vantage)",
    );
}

/// Lookup errors and the svchost warning match their further fixture sections.
#[test]
fn further_lookup_problems_and_svchost_match_the_file() {
    assert_screen_matches_section(
        &number_not_in_list_screen("9", 4),
        "A number that is not in the list",
    );
    assert_screen_matches_section(
        &missing_path_screen(&path(r"C:\Games\old.exe")),
        "A path that is not there",
    );
    assert_screen_matches_section(
        &not_program_screen(&path(r"C:\Games\readme.txt")),
        "A file that is not a program",
    );
    let svchost: ProgramMatch =
        program_match(r"C:\Windows\System32\svchost.exe", None, None, 91, true);
    let change: ProgramChange = ProgramChange {
        action: Action::Allow,
        program: svchost,
        blocked_folder: None,
    };
    assert_screen_matches_section(
        &program_change_confirmation_screen(&change),
        "svchost.exe (wfwc allow 4)",
    );
}

/// The signed-program note is present as its exact further fixture line.
#[test]
fn further_signed_program_note_matches_the_file() {
    let lenovo_path: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let change: ProgramChange = ProgramChange {
        action: Action::Allow,
        program: program_match(lenovo_path, None, Some("Lenovo"), 48, false),
        blocked_folder: None,
    };
    let screen: Screen = program_change_confirmation_screen(&change);
    let expected: String = further_section("A signed program, extra line in the question");
    let rendered_screen: String = rendered(&screen);
    let mut found: bool = false;
    for line in rendered_screen.split('\n') {
        if line == expected {
            found = true;
        }
    }
    assert!(found, "the signed note line matches the fixture exactly");
}

/// Already holds,
/// narrow-allow conflict and open-port screens match their further sections.
#[test]
fn further_already_holds_conflict_and_open_port_match_the_file() {
    let cargo: ProgramMatch = program_match(
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
        None,
        None,
        655,
        false,
    );
    let already: AnswerAlreadyHolds = AnswerAlreadyHolds {
        action: Action::Allow,
        program: cargo,
    };
    assert_screen_matches_section(&already_holds_screen(&already), "The answer already holds");
    let chrome: ProgramMatch = program_match(
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        None,
        None,
        0,
        false,
    );
    let conflict: BlockConflict = BlockConflict {
        program: chrome.clone(),
        block: folder_rule(r"C:\Program Files\Google", Action::Block, Expiry::Forever),
        allow: program_rule(
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            Action::Allow,
            None,
            Some(Limit::Port {
                port: PortLimit {
                    port: 443,
                    protocol: PortProtocol::Tcp,
                },
            }),
            Expiry::Forever,
        ),
    };
    assert_screen_matches_section(
        &block_conflict_screen(&conflict),
        "A narrow allow under a block (from the pop-up or a rule)",
    );
    let request: OpenPortRequest = OpenPortRequest {
        port: 25565,
        waiting_program: None,
        blocking_rule: None,
    };
    assert_screen_matches_section(
        &open_port_confirmation_screen(&request),
        "Opening a port nothing waits on (wfwc open 25565)",
    );
    assert_screen_matches_section(&not_a_port_screen("70000"), "Not a port (wfwc open 70000)");
}

/// Outcome screens match their further fixture sections.
#[test]
fn further_outcomes_match_the_file() {
    assert_screen_matches_section(&nothing_changed_screen(), "The person left the question");
    assert_screen_matches_section(
        &permission_denied_screen(),
        "Windows' permission window was answered with No",
    );
    assert_screen_matches_section(&change_failed_screen("<the message>"), "The change failed");
    assert_screen_matches_section(&nothing_to_undo_screen(), "wfwc undo, nothing to undo");
}

/// The rule-duration rows and port undo lines match their further fixture sections.
#[test]
fn further_rule_durations_and_port_undo_match_the_file() {
    let lenovo_path: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let sharex_path: &str = r"C:\Program Files\ShareX\ShareX.exe";
    let chrome_path: &str = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    let entries: Vec<RuleEntry> = vec![
        rule_entry(
            program_rule(
                lenovo_path,
                Action::Block,
                None,
                None,
                Expiry::UntilRestart {
                    boot_id: 4,
                },
            ),
            None,
            None,
            None,
            None,
            true,
        ),
        rule_entry(
            program_rule(
                sharex_path,
                Action::Allow,
                None,
                None,
                Expiry::At {
                    unix_seconds: NOW + 720,
                },
            ),
            Some("ShareX"),
            None,
            None,
            None,
            false,
        ),
        rule_entry(
            program_rule(
                chrome_path,
                Action::Allow,
                None,
                Some(Limit::Port {
                    port: PortLimit {
                        port: 443,
                        protocol: PortProtocol::Tcp,
                    },
                }),
                Expiry::Forever,
            ),
            None,
            None,
            None,
            None,
            false,
        ),
    ];
    let rows: Vec<Line> = super::rule_rows::rule_rows(&entries, NOW, false);
    let row_screen: Screen = Screen::new(rows, None);
    assert_screen_matches_section(&row_screen, "How long an answer still lasts, in wfwc rules");
    let undo: UndoConfirmation = UndoConfirmation {
        changed_at_unix_seconds: NOW - 30,
        change: UndoneChange::PortOpened {
            port: 25565,
            restored_rule_name: Some("Java".to_string()),
        },
    };
    let undo_screen: Screen = undo_confirmation_screen(&undo, NOW);
    let undo_text: String = rendered_block(&undo_screen);
    let mut first_two: Vec<&str> = Vec::new();
    for (index, line) in undo_text.split('\n').enumerate() {
        if index < 2 {
            first_two.push(line);
        }
    }
    let summary: String = first_two.join("\n");
    assert_eq!(summary, further_section("A port was opened, then undone"));
}

/// Counts and times use grammatical singular and plural speech.
#[test]
fn numbers_and_times_read_like_speech() {
    assert_eq!(format_count(1), "once");
    assert_eq!(format_count(2), "2 times");
    assert_eq!(format_count(655), "655 times");
    assert_eq!(format_ago(20), "20 seconds ago");
    assert_eq!(format_ago(60), "1 minute ago");
    assert_eq!(format_ago(120), "2 minutes ago");
    assert_eq!(format_remaining(60), "for 1 more minute");
    assert_eq!(format_remaining(720), "for 12 more minutes");
    assert_eq!(format_plural(1, "program", "programs"), "1 program");
    assert_eq!(format_plural(266, "program", "programs"), "266 programs");
}

/// Each question lists its answers and gives Enter alone the leave meaning.
#[test]
fn questions_carry_answers_and_enter_never_changes() {
    let request: OpenPortRequest = OpenPortRequest {
        port: 25565,
        waiting_program: None,
        blocking_rule: None,
    };
    let confirmation: Screen = open_port_confirmation_screen(&request);
    let question: &Question = confirmation.question.as_ref().expect("confirmation asks");
    assert_eq!(question.interpret("y"), Some(AnswerMeaning::Confirm));
    assert_eq!(question.interpret("Y"), Some(AnswerMeaning::Confirm));
    assert_eq!(question.interpret(""), Some(AnswerMeaning::Leave));
    assert_eq!(question.interpret("n"), None);

    let rule_action: Screen = rule_action_screen();
    let action_question: &Question = rule_action.question.as_ref().expect("action asks");
    assert_eq!(action_question.interpret("d"), Some(AnswerMeaning::Delete));
    assert_eq!(action_question.interpret("c"), Some(AnswerMeaning::Change));
    assert_eq!(action_question.interpret(""), Some(AnswerMeaning::Leave));

    let cargo: ProgramMatch = program_match(r"C:\Games\cargo.exe", None, None, 1, false);
    let choices: Vec<ProgramMatch> = vec![cargo];
    let choice_screen: Screen = program_choices_screen("cargo", &choices);
    let choice_question: &Question = choice_screen.question.as_ref().expect("choices ask");
    assert_eq!(
        choice_question.interpret("1"),
        Some(AnswerMeaning::Choose {
            index: 1,
        })
    );
    assert_eq!(choice_question.interpret(""), Some(AnswerMeaning::Leave));
}

/// Widths wrap prose inside sixty to ninety columns and never cut a long path.
#[test]
fn widths_wrap_prose_and_keep_long_paths_whole() {
    assert_eq!(RenderOptions::new(20, false).width, MIN_SCREEN_WIDTH);
    assert_eq!(RenderOptions::new(200, false).width, MAX_SCREEN_WIDTH);
    let spans: Vec<Span> = vec![Span::plain(
        "  This is a long sentence that has to wrap across several lines so every line fits inside sixty columns.",
    )];
    let prose: Screen = Screen::new(vec![Line::new(spans)], None);
    let wrapped: String = prose.render(RenderOptions::plain(MIN_SCREEN_WIDTH));
    let mut line_count: usize = 0;
    for line in wrapped.split('\n') {
        if line.is_empty() {
            continue;
        }
        line_count += 1;
        assert!(
            display_width(line) <= MIN_SCREEN_WIDTH,
            "wrapped prose line fits: {line:?}"
        );
    }
    assert!(line_count > 1, "the long sentence wrapped");

    let long_path: &str = r"C:\Users\someone\a-very-long-folder-name\another-long-folder-name\even-longer-folder\program.exe";
    let program: ProgramMatch = program_match(long_path, None, None, 1, false);
    let entries: Vec<StoppedEntry> = vec![stopped_entry(program.clone(), None)];
    let list: StoppedList = StoppedList {
        entries,
        notices: StatusNotices::all_good(),
    };
    let stopped: Screen = stopped_list_screen(&list, NOW);
    let narrow: String = stopped.render(RenderOptions::plain(MIN_SCREEN_WIDTH));
    let folder: String = parent_text(long_path);
    let expected_folder_line: String = format!("       {folder}");
    let mut folder_line_found: bool = false;
    for line in narrow.split('\n') {
        if line == expected_folder_line {
            folder_line_found = true;
            continue;
        }
        assert!(
            display_width(line) <= MIN_SCREEN_WIDTH,
            "line fits the narrow width: {line:?}"
        );
    }
    assert!(
        folder_line_found,
        "the long folder stayed whole on its own line"
    );

    let change: ProgramChange = ProgramChange {
        action: Action::Allow,
        program,
        blocked_folder: None,
    };
    let question_screen: Screen = program_change_confirmation_screen(&change);
    let question_narrow: String = question_screen.render(RenderOptions::plain(MIN_SCREEN_WIDTH));
    let expected_path_line: String = format!("  {long_path}");
    let mut full_path_found: bool = false;
    for line in question_narrow.split('\n') {
        if line == expected_path_line {
            full_path_found = true;
            continue;
        }
        assert!(
            display_width(line) <= MIN_SCREEN_WIDTH,
            "line fits the narrow width: {line:?}"
        );
    }
    assert!(
        full_path_found,
        "the long path stayed whole on its own line"
    );
}

/// Non-ASCII names pad by display columns so value columns still line up.
#[test]
fn non_ascii_names_keep_columns_aligned() {
    let entries: Vec<StoppedEntry> = vec![
        stopped_entry(
            program_match(r"C:\Games\Café.exe", Some("Café"), None, 655, false),
            None,
        ),
        stopped_entry(
            program_match(r"C:\Games\Cafééé.exe", Some("Cafééé"), None, 48, false),
            None,
        ),
    ];
    let list: StoppedList = StoppedList {
        entries,
        notices: StatusNotices::all_good(),
    };
    let screen: Screen = stopped_list_screen(&list, NOW);
    let text: String = rendered(&screen);
    let mut value_columns: Vec<usize> = Vec::new();
    for line in text.split('\n') {
        if let Some(byte_index) = line.find("655 times") {
            value_columns.push(display_width(&line[..byte_index]));
        }
        if let Some(byte_index) = line.find("48 times") {
            value_columns.push(display_width(&line[..byte_index]));
        }
    }
    assert_eq!(value_columns.len(), 2);
    assert_eq!(
        value_columns[0], value_columns[1],
        "the two value columns align despite non-ASCII letters"
    );
}

/// Hostile names and messages cannot add lines or emit control characters.
#[test]
fn hostile_names_cannot_change_the_screen() {
    let hostile_name: &str = "Evil\n  Fake line\u{1b}[31m";
    let hostile_path: &str = "C:\\Games\\bad\nname.exe";
    let program: ProgramMatch = program_match(
        hostile_path,
        Some(hostile_name),
        Some("Bad\rSigner"),
        1,
        false,
    );
    let entries: Vec<StoppedEntry> = vec![stopped_entry(program, None)];
    let list: StoppedList = StoppedList {
        entries,
        notices: StatusNotices::all_good(),
    };
    let text: String = rendered(&stopped_list_screen(&list, NOW));
    assert!(!text.contains('\u{1b}'), "no raw escape reaches the screen");
    assert!(
        !text.contains('\r'),
        "no raw carriage return reaches the screen"
    );
    assert!(
        text.contains("Evil\\n  Fake line"),
        "newline is visible as text"
    );
    let mut faked_line: bool = false;
    for line in text.split('\n') {
        if line == "  Fake line" {
            faked_line = true;
        }
    }
    assert!(!faked_line, "the hostile name did not fake a line");
    let missing: Screen = missing_path_screen(&path("C:\\Games\\a\nb.exe"));
    let missing_text: String = rendered(&missing);
    let mut missing_lines: usize = 0;
    for _line in missing_text.split('\n') {
        missing_lines += 1;
    }
    assert_eq!(missing_lines, 3, "two lines plus the final newline");
    let failed: String = rendered(&change_failed_screen("first\nsecond"));
    let mut failed_lines: usize = 0;
    for _line in failed.split('\n') {
        failed_lines += 1;
    }
    assert_eq!(failed_lines, 3, "the Windows message stays on one line");
}

/// Colour adds only weight and colour;
/// the plain text carries every word.
#[test]
fn colour_render_matches_plain_words() {
    let program: ProgramMatch = program_match(
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
        None,
        None,
        655,
        false,
    );
    let screen: Screen = done_after_program_change_screen(Action::Allow, &program);
    let plain: String = screen.render(RenderOptions::plain(MAX_SCREEN_WIDTH));
    let colored: String = screen.render(RenderOptions::colored(MAX_SCREEN_WIDTH));
    assert_ne!(plain, colored, "colour adds escape sequences");
    let mut stripped: String = colored.clone();
    for code in [
        "\u{1b}[1m",
        "\u{1b}[1;36m",
        "\u{1b}[1;32m",
        "\u{1b}[1;33m",
        "\u{1b}[0m",
    ] {
        stripped = stripped.replace(code, "");
    }
    assert_eq!(stripped, plain);
}

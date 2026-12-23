//! Shared helpers for the screen test files.
//! Each helper builds the plain values and parses the two fixture files.

/// What:
///     `super::*` is the `screen` module:
///     its `Screen`,
///     `Line`,
///     `RenderOptions`,
///     `Question`,
///     `AnswerMeaning` and `MAX_SCREEN_WIDTH` used by these helpers.
/// Why:
///     The helpers render screens,
///     build fixture lines and read question meanings through the same module a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;
/// What:
///     `crate::rule::{ Action, Direction, Expiry, Limit, Networks, PortLimit, PortProtocol, Rule, Target }`
///     are the stored rule pieces the screen values are built from.
/// Why:
///     The fixture support builders create stored program,
///     folder and port rules directly for the screen controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Expiry, Limit, Networks, PortLimit, PortProtocol, Rule, Target } from '../rule.ts';
/// ```
pub(super) use crate::rule::{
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
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     The screen test values are built with Windows path text from the owner's PC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
pub(super) use crate::windows_path::WindowsPath;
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
pub(super) use crate::word_lookup_types::{
    ProgramMatch,
    ProgramSource,
};

/// The accepted recording screens,
/// read from the crate's testdata file at build time.
pub(super) const APPROVED: &str =
    include_str!("../testdata/approved-screens-from-the-recording.txt");
/// The further accepted screens,
/// read from the crate's testdata file at build time.
pub(super) const FURTHER: &str = include_str!("../testdata/further-screens.txt");
/// One fixed current time used by tests that speak elapsed or remaining time.
pub(super) const NOW: i64 = 1_000_000;

/// One expected step parsed from a testdata file:
/// its whole screen text and the answer marker after its question,
/// when it has one.
pub(super) struct FixtureStep {
    pub(super) text: String,
    pub(super) answer: Option<String>,
}

/// Builds a Windows path value from text.
pub(super) fn path(text: &str) -> WindowsPath {
    // `WindowsPath::new` wraps the borrowed text and copies it into owned text.
    return WindowsPath::new(text);
}

/// Builds one program match value for a screen.
pub(super) fn program_match(
    path_text: &str,
    product_name: Option<&str>,
    signer: Option<&str>,
    refused_count: u32,
    runs_many_services: bool,
) -> ProgramMatch {
    return ProgramMatch {
        path: path(path_text),
        // What: `.map` turns `Option<&str>` into `Option<String>` when a value is present;
        //       the closure `|name: &str|` has the Rust bar syntax TS writes as `(name: string) =>`;
        //       `.to_string()` copies the borrowed name into owned text.
        // Why: The screen value owns its product name and signer after the builder returns.
        product_name: product_name.map(|name: &str| return name.to_string()),
        signer: signer.map(|company: &str| return company.to_string()),
        source: ProgramSource::Refused,
        refused_count,
        runs_many_services,
    };
}

/// Builds one stopped-list entry with its last refusal time.
pub(super) fn stopped_entry(
    program: ProgramMatch,
    last_refused_at_unix_seconds: Option<i64>,
) -> StoppedEntry {
    return StoppedEntry {
        program,
        last_refused_at_unix_seconds,
        // `Vec::new()` starts an empty owned list; `None` is the absent variant of `Option`.
        ports: Vec::new(),
        ports_truncated: false,
        blocked_by_rule: None,
        blocked_by_managed_rule: false,
        nobody_answered: false,
    };
}

/// Builds one program rule for the rules list tests.
pub(super) fn program_rule(
    path_text: &str,
    action: Action,
    signer: Option<&str>,
    limit: Option<Limit>,
    expiry: Expiry,
) -> Rule {
    return Rule::new(
        "T1",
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
pub(super) fn folder_rule(
    path_text: &str,
    action: Action,
    expiry: Expiry,
) -> Rule {
    return Rule::new(
        "T1",
        action,
        Target::Folder {
            path: path(path_text),
        },
        expiry,
    );
}

/// Builds one visitors rule for the rules list tests.
pub(super) fn port_rule(
    port_number: u16,
    action: Action,
    expiry: Expiry,
) -> Rule {
    return Rule::new(
        "T1",
        action,
        Target::Port {
            port: port_number,
            protocol: PortProtocol::Tcp,
        },
        expiry,
    );
}

/// Builds one rule row value with all optional notes named.
pub(super) fn rule_entry(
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
pub(super) fn rendered(screen: &Screen) -> String {
    return screen.render(RenderOptions::plain(MAX_SCREEN_WIDTH));
}

/// Renders one screen plain at the widest width and drops the final newline.
pub(super) fn rendered_block(screen: &Screen) -> String {
    let text: String = rendered(screen);
    // What: `.strip_suffix('\n')` returns the text without the final newline or `None`;
    //       `.unwrap_or(text.as_str())` picks the stripped text when present and borrows the whole
    //       text otherwise.
    // Why: The fixture sections have no trailing newline after their last line.
    let stripped: Option<&str> = text.strip_suffix('\n');
    // `.to_string()` copies the borrowed slice into owned text the caller can keep.
    return stripped.unwrap_or(text.as_str()).to_string();
}

/// Splits a fixture line ending in an answer marker into its shown text and marker.
pub(super) fn split_answer_annotation(line: &str) -> Option<(String, String)> {
    if !line.ends_with(']') {
        return None;
    }
    // `?` on `line.rfind('[')` returns `None` from this helper when no marker opening exists.
    let open: usize = line.rfind('[')?;
    // `[a..b]` takes a half-open slice of the string by byte offsets;
    // `&` borrows that slice without copying it.
    let marker: &str = &line[open + 1..line.len() - 1];
    let mut visible: &str = &line[..open];
    if marker == "you click Yes" {
        // `.trim_end()` borrows the text without trailing whitespace.
        visible = visible.trim_end();
    }
    // `Some((..., ...))` wraps a two-element tuple as the present variant of `Option`.
    return Some((visible.to_string(), marker.to_string()));
}

/// Parses one command's output chunk from an approved section into expected screens and answers.
pub(super) fn parse_chunk(lines: &[&str]) -> Vec<FixtureStep> {
    let mut start: usize = 0;
    // `lines.first()` is `Option<&&str>`; `Some(&"")` matches an empty first line.
    if lines.first() == Some(&"") {
        start = 1;
    }
    let mut end: usize = lines.len();
    while end > start && lines[end - 1].is_empty() {
        end -= 1;
    }
    // `Vec::new()` starts the empty owned list of fixture steps.
    let mut steps: Vec<FixtureStep> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    // `&lines[start..end]` borrows a slice of the input slice;
    // `for line in` walks its `&&str` items in order.
    for line in &lines[start..end] {
        let annotation: Option<(String, String)> = split_answer_annotation(line);
        // `match` on `Option` picks the annotated step or the continuation line.
        match annotation {
            Some((visible, marker)) => {
                current.push(visible);
                // `String::new()` starts an empty owned buffer for the step's whole text.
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
            // `(*line)` copies the `&str` out of the `&&str` item before `.to_string()`.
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
pub(super) fn approved_section(number: &str) -> String {
    // `format!` builds an owned `String` from the template and the section number.
    let marker: String = format!("=== {number}.");
    // `.find(...).expect("...")` returns the byte offset of the marker or stops the test.
    let found: usize = APPROVED
        .find(&marker)
        .expect("approved section marker exists");
    let after_marker: usize = found + marker.len();
    // `APPROVED[after_marker..]` borrows the rest of the text from that byte offset.
    let body_start: usize = match APPROVED[after_marker..].find('\n') {
        Some(offset) => after_marker + offset + 1,
        None => APPROVED.len(),
    };
    // `&APPROVED[body_start..]` borrows the section body as a `&str` slice.
    let remaining: &str = &APPROVED[body_start..];
    let body_end: usize = match remaining.find("\n=== ") {
        Some(offset) => body_start + offset,
        None => APPROVED.len(),
    };
    return APPROVED[body_start..body_end].to_string();
}

/// Parses every command chunk in one approved section into expected screen steps.
pub(super) fn approved_steps(number: &str) -> Vec<FixtureStep> {
    let section: String = approved_section(number);
    // `.lines()` splits the section at newlines and `.collect()` gathers the borrowed lines
    // into an owned `Vec<&str>`.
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
pub(super) fn further_section(name: &str) -> String {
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
    let next_section: Option<usize> = remaining.find("\n=== ");
    let next_heading: Option<usize> = remaining.find("\n# ");
    // What: `match (a, b)` matches a tuple of two `Option<usize>` values at once;
    //       `(Some(section), Some(heading))` means both endings exist and `.min` picks the earlier one.
    // Why: The section body ends at whichever of the next section or next heading comes first.
    let body_end: usize = match (next_section, next_heading) {
        (Some(section), Some(heading)) => body_start + section.min(heading),
        (Some(section), None) => body_start + section,
        (None, Some(heading)) => body_start + heading,
        (None, None) => FURTHER.len(),
    };
    let block: &str = &FURTHER[body_start..body_end];
    return block.trim_end_matches('\n').to_string();
}

/// Compares actual screens and their question answers with expected fixture steps.
pub(super) fn assert_steps_match(
    actual: &[Screen],
    expected: &[FixtureStep],
) {
    // What: `&[Screen]` is a borrowed slice of screens where `Vec<Screen>` would own a growable list;
    //       `assert_eq!` is the assertion macro: equal passes, unequal stops the test with both values.
    // Why: Both sequences are only read here, so borrowing keeps them with the caller.
    assert_eq!(
        actual.len(),
        expected.len(),
        "the screen sequence has the same length as the fixture"
    );
    // `0..actual.len()` is a half-open range of indexes walked by `for`.
    for index in 0..actual.len() {
        let screen: &Screen = &actual[index];
        let step: &FixtureStep = &expected[index];
        assert_eq!(
            rendered(screen),
            step.text,
            "screen {index} matches the fixture text"
        );
        // `.as_ref()` lends the optional answer marker as `Option<&String>` without moving it.
        let answer_marker: Option<&String> = step.answer.as_ref();
        // `if let Some(marker)` with `&&` combines two conditions: a marker exists and is not the click.
        if let Some(marker) = answer_marker
            && marker != "you click Yes"
        {
            let typed: &str = if marker == "Enter" {
                ""
            } else {
                // `.as_str()` lends the owned marker text as a borrowed `&str`.
                marker.as_str()
            };
            // `.question.as_ref().expect("...")` unwraps the screen's present question or stops.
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
pub(super) fn assert_screen_matches_section(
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

/// Compares one screen with a further section whose long lines wrap at the screen width.
pub(super) fn assert_wrapped_screen_matches_section(
    screen: &Screen,
    section_name: &str,
) {
    let section: String = further_section(section_name);
    // `.split('\n')` yields the lines without newlines,
    // `.map(Line::plain)` builds one plain screen line per string,
    // and `.collect()` gathers them into an owned `Vec<Line>`.
    let fixture_lines: Vec<Line> = section.split('\n').map(Line::plain).collect();
    let expected: String = rendered_block(&Screen::new(fixture_lines, None));
    assert_eq!(
        rendered_block(screen),
        expected,
        "wrapped screen matches further section {section_name}"
    );
}

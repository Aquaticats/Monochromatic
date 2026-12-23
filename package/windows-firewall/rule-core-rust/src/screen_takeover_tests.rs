//! Controls for taking the place of an older wfwc.

/// What:
///     `super::fixture_support` holds the shared test builders and fixture parsers:
///     `assert_screen_matches_section`,
///     `path` and `rendered`.
/// Why:
///     These controls build the take-over offer and side screens
///     and compare their whole rendered text with further-screens fixture sections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertScreenMatchesSection, path, rendered } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its `OlderTakeover`,
///     `SetupPlan`,
///     `SetupStep` and `Screen` values and the take-over offer,
///     refusal and outcome builders under control.
/// Why:
///     The controls call `takeover_offer_screen`,
///     `takeover_refusal_screen`,
///     `takeover_failed_screen` and the rest through the same module a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;

fn sample_offer() -> OlderTakeover {
    return OlderTakeover {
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
}

fn sample_plan(offer: OlderTakeover) -> SetupPlan {
    return SetupPlan {
        steps: Vec::from([
            SetupStep::TakeOverOlder {
                plan: offer,
                service_fingerprint: crate::file_fingerprint::FileFingerprint::default(),
            },
            SetupStep::PutPrograms {
                folder: path(r"C:\Program Files\wfwc"),
            },
            SetupStep::SwitchOnRecording,
            SetupStep::PutOnPath {
                folder: path(r"C:\Program Files\wfwc"),
            },
        ]),
    };
}

#[test]
fn takeover_offer_screen_matches_the_file() {
    let plan: SetupPlan = sample_plan(sample_offer());
    assert_screen_matches_section(
        &takeover_offer_screen(&plan, true),
        "An older wfwc is on this PC, offering to take its place",
    );
    let ordinary_plan: SetupPlan = sample_plan(sample_offer());
    assert_screen_matches_section(
        &takeover_offer_screen(&ordinary_plan, false),
        "An older wfwc offer for an ordinary person",
    );
}

#[test]
fn half_done_offer_says_so_and_asks_to_go_on() {
    let mut offer: OlderTakeover = sample_offer();
    offer.half_done = true;
    let plan: SetupPlan = sample_plan(offer);
    assert_screen_matches_section(
        &takeover_offer_screen(&plan, true),
        "An older wfwc is half done, offering to go on",
    );
}

#[test]
fn takeover_side_screens_match_the_file() {
    assert_screen_matches_section(
        &takeover_nonterminal_screen(),
        "An older wfwc offer without a terminal",
    );
    assert_screen_matches_section(
        &takeover_declined_screen(),
        "Leaving the older wfwc in place",
    );
    assert_screen_matches_section(&takeover_no_older_screen(), "No older wfwc to take over");
    assert_screen_matches_section(
        &takeover_failed_screen("cannot find the program path"),
        "Could not plan taking the older wfwc's place",
    );
}

#[test]
fn refusal_and_unreadable_screens_match_the_file() {
    let mut watch: OlderTakeover = sample_offer();
    watch.trusted = false;
    watch.problems = Vec::from([
        "an ordinary account can write the older watch list".to_string(),
        "an ordinary account can write the data folder".to_string(),
    ]);
    assert_screen_matches_section(
        &takeover_refusal_screen(&watch),
        "Refusing the older watch list that others can change",
    );
    let mut record: OlderTakeover = sample_offer();
    record.trusted = false;
    record.problems = Vec::from([
        "the takeover record is owned by an untrusted account".to_string(),
        "an ordinary account can write the data folder".to_string(),
        "remove the untrusted takeover record and data folder C:\\ProgramData\\wfwc by hand, or ask an administrator to, then try again".to_string(),
    ]);
    assert_screen_matches_section(
        &takeover_refusal_screen(&record),
        "Refusing a made-up record of an earlier take-over",
    );
    let mut other: OlderTakeover = sample_offer();
    other.trusted = false;
    other.problems = Vec::from([
        "the installed wfwc service runs C:\\OldWfwc\\other-app.exe, which is not this program"
            .to_string(),
    ]);
    assert_screen_matches_section(
        &takeover_refusal_screen(&other),
        "Refusing the wfwc service that runs another program",
    );
    let mut unreadable: OlderTakeover = sample_offer();
    unreadable.unreadable = Vec::from([
        "cannot inspect C:\\ProgramData\\wfwc\\watches.json: access denied".to_string(),
    ]);
    assert_screen_matches_section(
        &takeover_unreadable_screen(&unreadable, false),
        "What wfwc could not read of the older version",
    );
}

#[test]
fn takeover_screens_hold_no_words_from_inside_the_program() {
    let plan: SetupPlan = sample_plan(sample_offer());
    let mut screens: Vec<Screen> = Vec::from([
        takeover_offer_screen(&plan, false),
        takeover_nonterminal_screen(),
        takeover_declined_screen(),
        takeover_no_older_screen(),
        takeover_failed_screen("a rollback is in progress"),
    ]);
    let mut watch: OlderTakeover = sample_offer();
    watch.trusted = false;
    watch.problems = Vec::from(["an ordinary account can write the older watch list".to_string()]);
    screens.push(takeover_refusal_screen(&watch));
    let mut unreadable: OlderTakeover = sample_offer();
    unreadable.unreadable = Vec::from(["the takeover journal is not valid JSON".to_string()]);
    screens.push(takeover_unreadable_screen(&unreadable, true));
    for screen in &screens {
        let text: String = rendered(screen).to_lowercase();
        for forbidden in ["answer", "journal", "phase", "reconcile", "orphan"] {
            assert!(
                !text.contains(forbidden),
                "forbidden word {forbidden} in screen: {text}"
            );
        }
    }
}

#[test]
fn takeover_duration_grows_with_the_number_of_rules() {
    assert_eq!(
        takeover_duration_phrase(2009),
        "about two minutes for the 2009 rules on this PC"
    );
    assert_eq!(
        takeover_duration_phrase(500),
        "about 30 seconds for the 500 rules on this PC"
    );
}

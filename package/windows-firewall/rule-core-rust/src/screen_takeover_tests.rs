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

const PROGRAM: &str = r"C:\wfwc-new\wfwc.exe";

fn sample_offer() -> OlderTakeover {
    return OlderTakeover {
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
        &takeover_nonterminal_screen(PROGRAM),
        "An older wfwc offer without a terminal",
    );
    assert_screen_matches_section(
        &takeover_declined_screen(PROGRAM),
        "Leaving the older wfwc in place",
    );
    assert_screen_matches_section(&takeover_no_older_screen(), "No older wfwc to take over");
    assert_screen_matches_section(
        &takeover_failed_screen("cannot find the program path"),
        "Could not plan taking the older wfwc's place",
    );
}

/// A failed plan read never guesses a put-back from the words of its detail.
#[test]
fn failed_plan_screen_does_not_infer_put_back_from_words() {
    assert_screen_matches_section(
        &takeover_failed_screen("a rollback is in progress"),
        "Could not plan taking the older wfwc's place",
    );
}

/// The cut-off take-over screen asks once to finish putting the older version back.
#[test]
fn put_back_screens_match_the_file() {
    assert_screen_matches_section(
        &takeover_put_back_screen(true),
        "A take-over was cut off, asking to finish putting the older version back",
    );
    assert_screen_matches_section(
        &takeover_put_back_screen(false),
        "A take-over was cut off, asking an ordinary person to finish putting the older version back",
    );
    assert_screen_matches_section(
        &takeover_put_back_nonterminal_screen(PROGRAM),
        "Putting the older version back without a terminal",
    );
    assert_screen_matches_section(
        &takeover_put_back_declined_screen(PROGRAM),
        "Leaving the older version still being put back",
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
        takeover_nonterminal_screen(PROGRAM),
        takeover_declined_screen(PROGRAM),
        takeover_no_older_screen(),
        takeover_failed_screen("cannot find the program path"),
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

/// Doctor names the put-back state and asks for wfwc.
#[test]
fn put_back_doctor_words_name_wfwc() {
    assert_eq!(
        takeover_put_back_doctor_reason(),
        "the older version is still being put back"
    );
    assert_eq!(
        takeover_put_back_doctor_detail(PROGRAM),
        "Run C:\\wfwc-new\\wfwc.exe to ask about finishing putting the older version back."
    );
    assert_eq!(
        takeover_untouched_doctor_reason(),
        "an older wfwc is still installed"
    );
    assert_eq!(
        takeover_untouched_doctor_detail(PROGRAM),
        "Run C:\\wfwc-new\\wfwc.exe to take its place."
    );
}

/// Builds the doctor report for one older-version cause.
fn older_cause_report(
    reason: String,
    detail: String,
) -> DoctorReport {
    let older: DoctorCheck = DoctorCheck {
        name: "Older wfwc".to_string(),
        result: DoctorResult::Trouble,
        reason,
        details: Vec::from([detail]),
        mend_command: Some(PROGRAM.to_string()),
    };
    let firewall: DoctorCheck = DoctorCheck {
        name: "Windows Firewall".to_string(),
        result: DoctorResult::Fine,
        reason: "on for the networks this PC is on".to_string(),
        details: Vec::new(),
        mend_command: None,
    };
    let mut checks: Vec<DoctorCheck> = Vec::from([older, firewall]);
    for name in [
        "Background service",
        "Programs folder",
        "What Windows stops",
        "The word wfwc",
        "Windows rules",
        "Folders you decided on",
        "Allowed programs still blocked",
        "Installed apps",
    ] {
        checks.push(DoctorCheck {
            name: name.to_string(),
            result: DoctorResult::CouldNotCheck,
            reason: takeover_waiting_doctor_reason(),
            details: Vec::new(),
            mend_command: None,
        });
    }
    return DoctorReport {
        checks,
        last_line: "1 thing needs your attention.".to_string(),
    };
}

/// Doctor's three older-version cause screens keep one trouble first and dependents not checked.
#[test]
fn doctor_older_cause_screens_match_the_file() {
    let half: DoctorReport = older_cause_report(
        takeover_half_done_doctor_reason(),
        takeover_half_done_doctor_detail(PROGRAM),
    );
    assert_screen_matches_section(
        &doctor_screen(&half),
        "wfwc doctor, a take-over was begun and is half done",
    );
    let untouched: DoctorReport = older_cause_report(
        takeover_untouched_doctor_reason(),
        takeover_untouched_doctor_detail(PROGRAM),
    );
    assert_screen_matches_section(
        &doctor_screen(&untouched),
        "wfwc doctor, an older wfwc is still installed",
    );
    let put_back: DoctorReport = older_cause_report(
        takeover_put_back_doctor_reason(),
        takeover_put_back_doctor_detail(PROGRAM),
    );
    assert_screen_matches_section(
        &doctor_screen(&put_back),
        "wfwc doctor, the older version is still being put back",
    );
}

/// Wrapped offer and end values continue under their values,
/// never under their labels.
#[test]
fn wrapped_offer_and_end_lines_continue_under_their_values() {
    let plan: SetupPlan = sample_plan(sample_offer());
    let offer: String = takeover_offer_screen(&plan, true).render(RenderOptions::plain(80));
    assert!(
        offer.contains("\n                              stay in Windows as they are."),
        "{offer}"
    );
    let done: String = takeover_done_screen(&sample_offer()).render(RenderOptions::plain(80));
    assert!(done.contains("\n                          were."), "{done}");
}

/// A half-done take-over without a readable plan shows no numbers it does not know.
#[test]
fn half_done_offer_without_a_plan_shows_no_numbers() {
    let mut offer: OlderTakeover = sample_offer();
    offer.half_done = true;
    offer.plan_unknown = true;
    offer.folders = 0;
    offer.folder_answers = 0;
    offer.folders_kept = 0;
    offer.single_programs = 0;
    offer.programs = 0;
    offer.old_rules = 0;
    offer.rules_kept = 0;
    let plan: SetupPlan = SetupPlan {
        steps: Vec::from([
            SetupStep::TakeOverOlder {
                plan: offer,
                service_fingerprint: crate::file_fingerprint::FileFingerprint::default(),
            },
            SetupStep::SwitchOnRecording,
        ]),
    };
    assert_screen_matches_section(
        &takeover_offer_screen(&plan, true),
        "An older wfwc is half done and its plan could not be read",
    );
}

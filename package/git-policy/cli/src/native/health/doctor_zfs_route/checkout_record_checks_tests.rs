//! What:
//!  The controls of the checkout record's line:
//!  a record that stands prints its path and the checkout it names,
//!  a record that is not there is a finding carrying the command that records one,
//!  a file that is not the record is unknown with the reader's reason,
//!  and the command prints a mode word this build's own grammar accepts.
//! Why:
//!  the three states are what the line exists for,
//!  and the guest run of 2026-12-04 took the record away and read a section
//!  that had not changed,
//!  so each state is proved on built facts rather than on a run
//!  (`package/git-policy/cli/doc/doctor-s-route-report-on-the-checkout-the-pages-migration-made-2026-12-04.md`,
//!  "the-record-is-taken-away").
//!  No control here reads this machine's `/var/lib` and none opens a pool:
//!  the record travels in as the value the reader answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = reportLine({ check: 'checkout-record', outcome: checkCheckoutRecord(facts) });
//! expect(line).toContain('/var/lib/monochromatic-git-policy-cli/git-worktree-clone-checkout.json');
//! ```

use super::{
    CheckoutRecordFacts,
    TheRecordAtThePath,
    check_checkout_record,
};
/// What one check answered,
/// and the line its report prints.
use crate::health::doctor_zfs_route::check_outcome::{
    Check,
    CheckOutcome,
    CheckReport,
};
/// The names the design's layout fixes,
/// which the healthy record names.
use crate::health::doctor_zfs_route::route_test_facts::{
    CHECKOUT,
    CHECKOUT_DATASET,
    CONTAINER_DATASET,
    POOL,
    THE_RECORDED_GUID,
};
/// The install path the command is started by,
/// the words this build's grammar answers,
/// and the option a recording run takes.
use crate::worktree_clone_mount_handler::handler_install_paths::{
    CHECKOUT_RECORD_PATH,
    ROOT_MODE_INSTALL_PATH,
    root_modes_name,
};
use crate::worktree_clone_mount_handler::handler_mode_words::{
    CHECKOUT_OPTION,
    MODE_WORDS,
    RECORD_CHECKOUT_WORD,
};
/// The record's own format version,
/// and the record as its reader answers one.
use crate::worktree_clone_mount_handler::record_checkout_mode::{
    RECORD_VERSION,
    RecordedCheckout,
};
use std::path::PathBuf;

/// One record that stands,
/// as the reader answers it for this repository's checkout.
fn a_record_that_stands() -> RecordedCheckout {
    return RecordedCheckout {
        version: RECORD_VERSION,
        checkout: PathBuf::from(CHECKOUT),
        dataset: String::from(CHECKOUT_DATASET),
        guid: String::from(THE_RECORDED_GUID),
        container: String::from(CONTAINER_DATASET),
        pool: String::from(POOL),
    };
}

/// The facts of a machine whose record stands at the root-owned path.
fn the_record_stands() -> CheckoutRecordFacts {
    return CheckoutRecordFacts {
        path: PathBuf::from(CHECKOUT_RECORD_PATH),
        checkout: PathBuf::from(CHECKOUT),
        reading: TheRecordAtThePath::Recorded(a_record_that_stands()),
    };
}

/// What:
///  A record that stands answers a pass naming its path,
///  the checkout it names and each fact it records.
/// Why:
///  a person compares that line with the kernel before a boot relies on it,
///  and the path is what they open when the two disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(checkCheckoutRecord(theRecordStands())).toEqual(passContaining(CHECKOUT_RECORD_PATH));
/// ```
#[test]
fn a_record_that_stands_passes_and_names_the_checkout_it_records() {
    let outcome: CheckOutcome = check_checkout_record(&the_record_stands());
    let report: CheckReport = CheckReport::new(Check::CheckoutRecord, outcome);
    assert!(report.passed(), "{}", report.line());
    for wanted in [
        CHECKOUT_RECORD_PATH,
        CHECKOUT,
        CHECKOUT_DATASET,
        THE_RECORDED_GUID,
        POOL,
        CONTAINER_DATASET,
    ] {
        assert!(report.line().contains(wanted), "{}", report.line());
    }
    assert!(
        report.line().starts_with("zfs: checkout-record: pass: "),
        "{}",
        report.line()
    );
}

/// What:
///  A record that is not there is a finding at the record's path,
///  and it carries the one command that writes it.
/// Why:
///  the state a person meets on a machine whose setup run never recorded the
///  checkout must send them to a command this build accepts,
///  with the root-owned path choice 6 keeps in place of a short name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = checkCheckoutRecord({ ...theRecordStands(), reading: { kind: 'absent' } });
/// expect(outcome).toEqual(finding(CHECKOUT_RECORD_PATH, containing(theWordsToRecord())));
/// ```
#[test]
fn a_record_that_is_not_there_is_a_finding_carrying_the_command_that_records_one() {
    let facts: CheckoutRecordFacts = CheckoutRecordFacts {
        path: PathBuf::from(CHECKOUT_RECORD_PATH),
        checkout: PathBuf::from(CHECKOUT),
        reading: TheRecordAtThePath::Absent,
    };
    let outcome: CheckOutcome = check_checkout_record(&facts);
    let report: CheckReport = CheckReport::new(Check::CheckoutRecord, outcome);
    assert!(report.found(), "{}", report.line());
    let CheckOutcome::Finding {
        field,
        ..
    } = &report.outcome
    else {
        panic!("the absent record is a finding: {}", report.line());
    };
    assert_eq!(field, CHECKOUT_RECORD_PATH);
    // What:     the command the line prints, spelled the way the release spells it.
    // Why:      The words are the build's own, so this control proves the line carries them rather than a sentence a person has to translate.
    let command: String = format!(
        "{ROOT_MODE_INSTALL_PATH} {} {RECORD_CHECKOUT_WORD} {CHECKOUT_OPTION} {CHECKOUT}",
        root_modes_name()
    );
    assert!(report.line().contains(&command), "{}", report.line());
    assert!(
        report
            .line()
            .contains("no record stands there, so the boot's nested-dataset unit refuses"),
        "{}",
        report.line()
    );
}

/// What:
///  A file that is not the record answers unknown with the reader's reason,
///  and never the words a missing record answers.
/// Why:
///  a file standing at the path is not a record nobody wrote,
///  and a line that said so would send a person to the recording command with the file still in the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = checkCheckoutRecord({ ...theRecordStands(), reading: { kind: 'unreadable', why: 'it is not JSON' } });
/// expect(outcome).toEqual(unknown(containing('it is not JSON')));
/// ```
#[test]
fn a_file_that_is_not_the_record_is_unknown_with_its_reason_and_never_missing() {
    let facts: CheckoutRecordFacts = CheckoutRecordFacts {
        path: PathBuf::from(CHECKOUT_RECORD_PATH),
        checkout: PathBuf::from(CHECKOUT),
        reading: TheRecordAtThePath::Unreadable {
            why: String::from("it is not JSON (expected value at line 1 column 1)"),
        },
    };
    let outcome: CheckOutcome = check_checkout_record(&facts);
    let report: CheckReport = CheckReport::new(Check::CheckoutRecord, outcome);
    assert!(report.unknown(), "{}", report.line());
    assert!(
        report.line().contains("it is not JSON"),
        "{}",
        report.line()
    );
    assert!(
        report.line().contains(CHECKOUT_RECORD_PATH),
        "{}",
        report.line()
    );
    assert!(
        !report.line().contains("no record stands there"),
        "{}",
        report.line()
    );
}

/// What:
///  The word the command prints is one this build's grammar accepts.
/// Why:
///  a line that printed a word no parse matches would send a person to a refusal,
///  and the grammar's own list is where that word lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(MODE_WORDS).toContain(RECORD_CHECKOUT_WORD);
/// ```
#[test]
fn the_command_prints_a_mode_word_the_grammar_accepts() {
    assert!(
        MODE_WORDS.contains(&RECORD_CHECKOUT_WORD),
        "the grammar accepts {RECORD_CHECKOUT_WORD}: {MODE_WORDS:?}"
    );
}

//! What:
//!  The controls of the record's read:
//!  a record a recording run wrote is read as it stands,
//!  a path with no record answers the absent state,
//!  and a file that is not the record answers the unreadable state with the reader's own reason.
//! Why:
//!  the report prints three states and only the read can tell them apart,
//!  so each is proved on a fixture folder rather than on this machine's `/var/lib`:
//!  the reader refuses a folder another account could write,
//!  a file that is not the record's shape and a path that could not be read,
//!  and every one of those must reach the line as unknown with its reason.
//!  Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = TheFixturesReaders.made('record-read');
//! fixture.writeTheRecord();
//! expect(theCheckoutRecord(fixture.places, fixture.checkout).reading.kind).toBe('recorded');
//! ```

/// The fixture that writes a record the reader accepts,
/// and the file writer a refusal is made with.
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::one_fixtures_places_and_readers::{
    TheFixturesReaders,
    write_file,
};
/// The facts one read of the record's path answers.
use super::the_checkout_record;
/// The record's facts,
/// the three states,
/// and the record as its reader answers one.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::checkout_record_checks::{
    CheckoutRecordFacts,
    TheRecordAtThePath,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_boot_and_sanoid::THE_RECORDED_GUID;
/// The names the design's layout fixes,
/// which the record a control wrote holds.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::{
    CHECKOUT_DATASET,
    CONTAINER_DATASET,
    POOL,
};
/// The record's own format version.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::record_checkout_mode_record::RECORD_VERSION;
/// A borrowed path.
use std::path::Path;

/// What:
///  A record a recording run wrote is read as recorded,
///  with the path it stands at and every field it carries.
/// Why:
///  the pass line prints these fields,
///  so a read that dropped one would report a record a boot could not use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theCheckoutRecord(places, checkout);
/// expect(facts.reading.kind).toBe('recorded');
/// ```
#[test]
fn a_record_a_recording_run_wrote_is_read_with_every_field_it_carries() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("record-read-a-record");
    let written: std::path::PathBuf = fixture.write_the_record();
    let facts: CheckoutRecordFacts =
        the_checkout_record(&fixture.places, fixture.checkout.as_path());
    assert_eq!(facts.path, written);
    assert_eq!(facts.checkout, fixture.checkout);
    let TheRecordAtThePath::Recorded(record) = &facts.reading else {
        panic!(
            "the fixture wrote a record the reader accepts: {:?}",
            facts.reading
        );
    };
    assert_eq!(record.version, RECORD_VERSION);
    assert_eq!(record.checkout, fixture.checkout);
    assert_eq!(record.dataset, CHECKOUT_DATASET);
    assert_eq!(record.guid, THE_RECORDED_GUID);
    assert_eq!(record.container, CONTAINER_DATASET);
    assert_eq!(record.pool, POOL);
}

/// What:
///  A path with no record answers the absent state,
///  which is the one a person records from.
/// Why:
///  the line's finding carries the command,
///  and a record that is not there is not a file nobody could read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theCheckoutRecord(places, checkout).reading).toEqual({ kind: 'absent' });
/// ```
#[test]
fn a_path_with_no_record_answers_the_absent_state() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("record-read-no-record");
    let facts: CheckoutRecordFacts =
        the_checkout_record(&fixture.places, fixture.checkout.as_path());
    assert_eq!(facts.reading, TheRecordAtThePath::Absent);
}

/// What:
///  A file that is not the record answers the unreadable state with the reader's reason,
///  and not with a mode's sentence about what it did not write.
/// Why:
///  the report reads a file and writes nothing,
///  so a sentence about a write would tell a person about an act the report never made,
///  and the JSON parser's own words are what they mend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(places.checkout_record, 'not json\n');
/// expect(theCheckoutRecord(places, checkout).reading).toEqual({ kind: 'unreadable', why: containing('it is not JSON') });
/// ```
#[test]
fn a_file_that_is_not_the_record_answers_the_readers_own_reason() {
    let fixture: TheFixturesReaders = TheFixturesReaders::made("record-read-not-json");
    let path: &Path = fixture.places.checkout_record.as_path();
    write_file(path, "not json\n");
    let facts: CheckoutRecordFacts =
        the_checkout_record(&fixture.places, fixture.checkout.as_path());
    let TheRecordAtThePath::Unreadable {
        why,
    } = &facts.reading
    else {
        panic!("a file that is not JSON is unreadable: {:?}", facts.reading);
    };
    assert!(why.contains("it is not JSON"), "{why}");
    assert!(!why.contains("Nothing was written"), "{why}");
}

/// The caller's own folder is no substitute for the one containing the root checkout record.
#[test]
fn the_caller_cannot_substitute_the_checkout_record_folder() {
    let mut fixture: TheFixturesReaders = TheFixturesReaders::made("record-caller-substitution");
    let _record = fixture.write_the_record();
    fixture.places.route_file_owner = fixture.places.route_file_owner.wrapping_add(1);
    let facts: CheckoutRecordFacts =
        the_checkout_record(&fixture.places, fixture.checkout.as_path());
    let TheRecordAtThePath::Unreadable {
        why,
    } = facts.reading
    else {
        panic!("the report accepted the caller's folder");
    };
    assert!(
        why.contains(&format!("user {}", fixture.places.route_file_owner)),
        "{why}"
    );
}

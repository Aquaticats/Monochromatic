//! Unit tests for the library facts module.

use super::{
    FolderLook,
    LaunchEntry,
    LibraryFacts,
    ObservedFile,
};
use crate::appended_records::TrackFact;
use crate::decision::{
    Decision,
    DecisionKind,
};
use crate::policy::{
    CacheIdentity,
    default_policy,
};

const NON_WHOLE_TIME: i128 = 1_700_000_000_123_456_789;
const OTHER_NON_WHOLE_TIME: i128 = 1_700_000_099_987_654_321;
const TINY_NON_WHOLE_TIME: i128 = 123;

fn build_identity() -> CacheIdentity {
    return default_policy().cache_identity(101);
}

fn old_identity() -> CacheIdentity {
    return default_policy().cache_identity(202);
}

fn whole(seconds: i64) -> i128 {
    return i128::from(seconds) * 1_000_000_000;
}

fn observed(
    path: &[u8],
    size: u64,
    time_nanos: i128,
) -> ObservedFile {
    return ObservedFile {
        path: path.to_vec(),
        size,
        time_nanos,
    };
}

fn bare_fact(
    path: &[u8],
    size: u64,
    time_nanos: i128,
) -> TrackFact {
    return TrackFact {
        path: path.to_vec(),
        size,
        time_nanos,
        duration_secs: None,
        gain: None,
        measured_peak: None,
        decision_kind: None,
        measured_by: None,
        content_id: None,
        gone_since_day: None,
    };
}

fn measured_fact(
    path: &[u8],
    size: u64,
    time_nanos: i128,
    gain: f32,
    kind: DecisionKind,
    identity: CacheIdentity,
) -> TrackFact {
    return TrackFact {
        path: path.to_vec(),
        size,
        time_nanos,
        duration_secs: Some(123.5),
        gain: Some(gain),
        measured_peak: Some(0.75),
        decision_kind: Some(kind),
        measured_by: Some(identity),
        content_id: Some(42),
        gone_since_day: None,
    };
}

fn look_of(
    folder: &[u8],
    files: Vec<ObservedFile>,
    ended_without_error: bool,
) -> FolderLook {
    return FolderLook {
        opened_folder: folder.to_vec(),
        files,
        ended_without_error,
    };
}

fn entry_for<'a>(
    entries: &'a [LaunchEntry],
    path: &[u8],
) -> &'a LaunchEntry {
    return entries
        .iter()
        .find(|entry| return entry.path.as_slice() == path)
        .expect("launch entry for path");
}

fn record_for<'a>(
    records: &'a [TrackFact],
    path: &[u8],
) -> &'a TrackFact {
    return records
        .iter()
        .find(|record| return record.path.as_slice() == path)
        .expect("record for path");
}

fn ids(paths: &[Vec<u8>]) -> Vec<&[u8]> {
    return paths.iter().map(|path| return path.as_slice()).collect();
}

#[test]
fn look_reports_new_and_adds_record() {
    let mut facts = LibraryFacts::new(build_identity());
    let look = look_of(
        b"",
        vec![observed(b"Album/01 Track.flac", 100, NON_WHOLE_TIME)],
        true,
    );
    let report = facts.apply_look(&look, 10);
    assert_eq!(report.new_files, vec![b"Album/01 Track.flac".to_vec()]);
    assert_eq!(report.records_to_add.len(), 1);
}

#[test]
fn own_records_replace_earlier_for_same_path_and_launch_list_shows_length_and_level() {
    let identity = build_identity();
    let old = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let newer = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.6,
        DecisionKind::FullScanExact,
        identity,
    );
    let bare = bare_fact(b"B/2.flac", 200, OTHER_NON_WHOLE_TIME);
    let facts = LibraryFacts::from_own_records(identity, vec![old, newer, bare]);
    let list = facts.launch_list();
    assert_eq!(list.len(), 2);
    let a = entry_for(&list, b"A/1.flac");
    assert_eq!(a.duration_secs, Some(123.5));
    // The list carries which file each row is, so a launch asks the folder nothing.
    assert_eq!(a.size, 100);
    assert_eq!(a.time_nanos, NON_WHOLE_TIME);
    let level = a.level.expect("level present");
    assert_eq!(level.gain, 0.6);
    assert_eq!(level.kind, DecisionKind::FullScanExact);
    let b = entry_for(&list, b"B/2.flac");
    assert_eq!(b.duration_secs, None);
    assert_eq!(b.level, None);
}

#[test]
fn look_reports_known_new_changed_and_keeps_known_level() {
    let identity = build_identity();
    let known = measured_fact(
        b"Album/01.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let changed = measured_fact(
        b"Album/02.flac",
        200,
        OTHER_NON_WHOLE_TIME,
        0.5,
        DecisionKind::ProbeEstimate,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![known, changed]);
    let look = look_of(
        b"",
        vec![
            observed(b"Album/01.flac", 100, NON_WHOLE_TIME),
            observed(b"Album/02.flac", 200, NON_WHOLE_TIME),
            observed(b"Album/03.flac", 300, TINY_NON_WHOLE_TIME),
        ],
        true,
    );
    let report = facts.apply_look(&look, 10);
    assert_eq!(ids(&report.known), vec![b"Album/01.flac".as_slice()]);
    assert_eq!(ids(&report.changed), vec![b"Album/02.flac".as_slice()]);
    assert_eq!(ids(&report.new_files), vec![b"Album/03.flac".as_slice()]);
    assert_eq!(report.records_to_add.len(), 2);
    let changed_record = record_for(&report.records_to_add, b"Album/02.flac");
    assert_eq!(changed_record.gain, None);
    let list = facts.launch_list();
    assert_eq!(
        entry_for(&list, b"Album/01.flac")
            .level
            .expect("kept level")
            .gain,
        0.7
    );
    assert_eq!(entry_for(&list, b"Album/02.flac").level, None);
    assert_eq!(entry_for(&list, b"Album/03.flac").level, None);
}

#[test]
fn unchanged_look_adds_no_record() {
    let identity = build_identity();
    let one = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let two = bare_fact(b"B/2.flac", 200, OTHER_NON_WHOLE_TIME);
    let mut facts = LibraryFacts::from_own_records(identity, vec![one, two]);
    let look = look_of(
        b"",
        vec![
            observed(b"A/1.flac", 100, NON_WHOLE_TIME),
            observed(b"B/2.flac", 200, OTHER_NON_WHOLE_TIME),
        ],
        true,
    );
    let report = facts.apply_look(&look, 10);
    assert!(report.records_to_add.is_empty());
    assert_eq!(
        ids(&report.known),
        vec![b"A/1.flac".as_slice(), b"B/2.flac".as_slice()]
    );
    assert!(!facts.rewrite_is_due());
    let again = facts.apply_look(&look, 10);
    assert!(again.records_to_add.is_empty());
}

#[test]
fn gone_file_is_marked_with_day_kept_same_day_and_dropped_on_later_missing_day() {
    let identity = build_identity();
    let one = measured_fact(
        b"T/1.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![one]);
    let missing = look_of(b"", Vec::new(), true);
    let first = facts.apply_look(&missing, 10);
    assert_eq!(ids(&first.gone), vec![b"T/1.flac".as_slice()]);
    assert!(first.dropped.is_empty());
    assert_eq!(first.records_to_add.len(), 1);
    assert_eq!(first.records_to_add[0].gone_since_day, Some(10));
    assert_eq!(first.records_to_add[0].gain, Some(0.7));
    assert!(facts.launch_list().is_empty());
    let same = facts.apply_look(&missing, 10);
    assert!(same.records_to_add.is_empty());
    assert_eq!(ids(&same.gone), vec![b"T/1.flac".as_slice()]);
    assert!(same.dropped.is_empty());
    assert_eq!(
        record_for(&facts.records_to_write(), b"T/1.flac").gain,
        Some(0.7)
    );
    let later = facts.apply_look(&missing, 11);
    assert_eq!(ids(&later.dropped), vec![b"T/1.flac".as_slice()]);
    assert_eq!(ids(&later.gone), vec![b"T/1.flac".as_slice()]);
    assert!(later.records_to_add.is_empty());
    assert!(facts.records_to_write().is_empty());
    let back = look_of(b"", vec![observed(b"T/1.flac", 100, NON_WHOLE_TIME)], true);
    let returned = facts.apply_look(&back, 12);
    assert_eq!(ids(&returned.new_files), vec![b"T/1.flac".as_slice()]);
    assert_eq!(returned.records_to_add[0].gain, None);
}

#[test]
fn what_lies_at_or_below_an_unread_path_is_not_gone() {
    let identity = build_identity();
    let records: Vec<TrackFact> = [
        b"T/1.flac".as_slice(),
        b"T/sub/2.flac",
        b"T/link.flac",
        b"T/subway.flac",
    ]
    .iter()
    .map(|path| {
        return measured_fact(
            path,
            100,
            NON_WHOLE_TIME,
            0.7,
            DecisionKind::FullScanExact,
            identity,
        );
    })
    .collect();
    let mut facts = LibraryFacts::from_own_records(identity, records);
    let unread: Vec<Vec<u8>> = vec![b"T/sub".to_vec(), b"T/link.flac".to_vec()];
    let report = facts.apply_look_leaving(&look_of(b"", Vec::new(), true), &unread, 10);
    assert_eq!(
        ids(&report.gone),
        vec![b"T/1.flac".as_slice(), b"T/subway.flac"]
    );
    // The empty path is the library root: nothing below it was read.
    let whole = facts.apply_look_leaving(&look_of(b"", Vec::new(), true), &[Vec::new()], 11);
    assert!(whole.gone.is_empty() && whole.dropped.is_empty());
}

#[test]
fn half_finished_sync_returning_same_day_and_later_day_keeps_level() {
    let identity = build_identity();
    let one = measured_fact(
        b"T/1.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let present = look_of(b"", vec![observed(b"T/1.flac", 100, NON_WHOLE_TIME)], true);
    let missing = look_of(b"", Vec::new(), true);

    let mut same_day = LibraryFacts::from_own_records(identity, vec![one.clone()]);
    assert_eq!(same_day.apply_look(&missing, 10).records_to_add.len(), 1);
    let returned = same_day.apply_look(&present, 10);
    assert_eq!(ids(&returned.known), vec![b"T/1.flac".as_slice()]);
    assert_eq!(returned.records_to_add.len(), 1);
    assert_eq!(returned.records_to_add[0].gone_since_day, None);
    assert_eq!(returned.records_to_add[0].gain, Some(0.7));
    assert_eq!(
        entry_for(&same_day.launch_list(), b"T/1.flac")
            .level
            .expect("level")
            .gain,
        0.7
    );

    let mut later_day = LibraryFacts::from_own_records(identity, vec![one]);
    assert_eq!(later_day.apply_look(&missing, 10).records_to_add.len(), 1);
    let returned_later = later_day.apply_look(&present, 11);
    assert_eq!(ids(&returned_later.known), vec![b"T/1.flac".as_slice()]);
    assert!(returned_later.dropped.is_empty());
    assert_eq!(returned_later.records_to_add[0].gain, Some(0.7));
    assert_eq!(
        entry_for(&later_day.launch_list(), b"T/1.flac")
            .level
            .expect("level")
            .gain,
        0.7
    );
}

#[test]
fn look_with_error_marks_nothing_gone_but_still_adds_found_new_file() {
    let identity = build_identity();
    let one = measured_fact(
        b"T/1.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![one]);
    let errored = look_of(
        b"",
        vec![observed(b"T/new.flac", 50, TINY_NON_WHOLE_TIME)],
        false,
    );
    let report = facts.apply_look(&errored, 10);
    assert!(report.gone.is_empty());
    assert!(report.dropped.is_empty());
    assert_eq!(ids(&report.new_files), vec![b"T/new.flac".as_slice()]);
    assert_eq!(report.records_to_add.len(), 1);
    let list = facts.launch_list();
    assert_eq!(
        entry_for(&list, b"T/1.flac").level.expect("level").gain,
        0.7
    );
    assert_eq!(entry_for(&list, b"T/new.flac").level, None);
}

#[test]
fn look_inside_library_touches_nothing_outside_opened_folder() {
    let identity = build_identity();
    let outside = measured_fact(
        b"Other/x.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let sibling = measured_fact(
        b"Artist2/z.flac",
        100,
        NON_WHOLE_TIME,
        0.6,
        DecisionKind::FullScanExact,
        identity,
    );
    let inside = measured_fact(
        b"Artist/y.flac",
        100,
        NON_WHOLE_TIME,
        0.5,
        DecisionKind::FullScanExact,
        identity,
    );
    let nested = measured_fact(
        b"Artist/Sub/w.flac",
        100,
        NON_WHOLE_TIME,
        0.4,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts =
        LibraryFacts::from_own_records(identity, vec![outside, sibling, inside, nested]);
    let look = look_of(
        b"Artist",
        vec![
            observed(b"Artist/y.flac", 100, NON_WHOLE_TIME),
            observed(b"Other/new.flac", 10, TINY_NON_WHOLE_TIME),
        ],
        true,
    );
    let report = facts.apply_look(&look, 10);
    assert_eq!(ids(&report.known), vec![b"Artist/y.flac".as_slice()]);
    assert!(report.new_files.is_empty());
    assert_eq!(ids(&report.gone), vec![b"Artist/Sub/w.flac".as_slice()]);
    assert_eq!(report.records_to_add.len(), 1);
    assert_eq!(report.records_to_add[0].path, b"Artist/Sub/w.flac".to_vec());
    let list = facts.launch_list();
    assert_eq!(
        entry_for(&list, b"Other/x.flac")
            .level
            .expect("outside kept")
            .gain,
        0.7
    );
    assert_eq!(
        entry_for(&list, b"Artist2/z.flac")
            .level
            .expect("sibling kept")
            .gain,
        0.6
    );
    assert_eq!(
        entry_for(&list, b"Artist/y.flac")
            .level
            .expect("inside kept")
            .gain,
        0.5
    );
    assert!(
        list.iter()
            .all(|entry| return entry.path.as_slice() != b"Other/new.flac")
    );
}

#[test]
fn size_and_time_alone_never_count_for_another_path() {
    let identity = build_identity();
    let one = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![one]);
    let look = look_of(b"", vec![observed(b"B/1.flac", 100, NON_WHOLE_TIME)], true);
    let report = facts.apply_look(&look, 10);
    assert_eq!(ids(&report.new_files), vec![b"B/1.flac".as_slice()]);
    assert!(report.known.is_empty());
    assert_eq!(record_for(&report.records_to_add, b"B/1.flac").gain, None);
    let list = facts.launch_list();
    assert_eq!(entry_for(&list, b"B/1.flac").level, None);
}

#[test]
fn fat_time_shift_by_an_hour_keeps_level_and_adds_one_record_then_none() {
    let identity = build_identity();
    let original_time = whole(1_700_000_000);
    let shifted_time = original_time + 3_600_000_000_000;
    let one = measured_fact(
        b"Album/01 Track.flac",
        100,
        original_time,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![one]);
    let shifted = look_of(
        b"",
        vec![observed(b"Album/01 Track.flac", 100, shifted_time)],
        true,
    );
    let report = facts.apply_look(&shifted, 10);
    assert_eq!(ids(&report.known), vec![b"Album/01 Track.flac".as_slice()]);
    assert!(report.changed.is_empty());
    assert_eq!(report.records_to_add.len(), 1);
    assert_eq!(report.records_to_add[0].time_nanos, shifted_time);
    assert_eq!(report.records_to_add[0].gain, Some(0.7));
    assert_eq!(
        entry_for(&facts.launch_list(), b"Album/01 Track.flac")
            .level
            .expect("kept")
            .gain,
        0.7
    );
    let again = facts.apply_look(&shifted, 10);
    assert!(again.records_to_add.is_empty());
}

#[test]
fn replaced_file_of_same_size_is_changed_for_whole_and_fractional_times() {
    let identity = build_identity();
    let fractional = measured_fact(
        b"Album/01.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![fractional]);
    let replaced = look_of(
        b"",
        vec![observed(b"Album/01.flac", 100, OTHER_NON_WHOLE_TIME)],
        true,
    );
    let report = facts.apply_look(&replaced, 10);
    assert_eq!(ids(&report.changed), vec![b"Album/01.flac".as_slice()]);
    assert_eq!(report.records_to_add.len(), 1);
    assert_eq!(report.records_to_add[0].gain, None);
    assert_eq!(
        entry_for(&facts.launch_list(), b"Album/01.flac").level,
        None
    );

    let whole_measured = measured_fact(
        b"Album/02.flac",
        200,
        whole(1000),
        0.5,
        DecisionKind::ProbeEstimate,
        identity,
    );
    let mut whole_facts = LibraryFacts::from_own_records(identity, vec![whole_measured]);
    let replaced_whole = look_of(
        b"",
        vec![observed(b"Album/02.flac", 200, whole(1001))],
        true,
    );
    let whole_report = whole_facts.apply_look(&replaced_whole, 10);
    assert_eq!(
        ids(&whole_report.changed),
        vec![b"Album/02.flac".as_slice()]
    );
    assert_eq!(whole_report.records_to_add[0].gain, None);
}

#[test]
fn whole_second_modulo_fifteen_minutes_with_file_name_matches_moved_file() {
    let identity = build_identity();
    let one = measured_fact(
        b"Disc A/Old/01.flac",
        100,
        whole(1000),
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![one]);
    let moved = look_of(
        b"",
        vec![observed(b"Disc B/New/01.flac", 100, whole(1900))],
        true,
    );
    let report = facts.apply_look(&moved, 10);
    assert_eq!(ids(&report.known), vec![b"Disc B/New/01.flac".as_slice()]);
    assert_eq!(report.records_to_add[0].gain, Some(0.7));

    let different_name = measured_fact(
        b"Old/01.flac",
        100,
        whole(1000),
        0.6,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut name_facts = LibraryFacts::from_own_records(identity, vec![different_name]);
    let unmatched = look_of(b"", vec![observed(b"New/02.flac", 100, whole(1000))], true);
    let name_report = name_facts.apply_look(&unmatched, 10);
    assert_eq!(ids(&name_report.new_files), vec![b"New/02.flac".as_slice()]);
    assert_eq!(name_report.records_to_add[0].gain, None);
}

#[test]
fn moved_file_to_another_folder_keeps_level_by_name_rule_and_old_path_goes() {
    let identity = build_identity();
    let one = measured_fact(
        b"Music/Disc 1/Album/01 Track.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![one]);
    let look = look_of(
        b"",
        vec![observed(
            b"Music/Disc 2/Album/01 Track.flac",
            100,
            OTHER_NON_WHOLE_TIME,
        )],
        true,
    );
    let report = facts.apply_look(&look, 10);
    assert_eq!(
        ids(&report.known),
        vec![b"Music/Disc 2/Album/01 Track.flac".as_slice()]
    );
    assert_eq!(
        ids(&report.gone),
        vec![b"Music/Disc 1/Album/01 Track.flac".as_slice()]
    );
    let new_record = record_for(&report.records_to_add, b"Music/Disc 2/Album/01 Track.flac");
    assert_eq!(new_record.gain, Some(0.7));
    assert_eq!(new_record.time_nanos, OTHER_NON_WHOLE_TIME);
    let list = facts.launch_list();
    assert_eq!(list.len(), 1);
    assert_eq!(
        entry_for(&list, b"Music/Disc 2/Album/01 Track.flac")
            .level
            .expect("kept")
            .gain,
        0.7
    );
}

#[test]
fn folder_renamed_keeps_level_by_whole_second_stat_rule() {
    let identity = build_identity();
    let one = measured_fact(
        b"Old Album/01 Track.flac",
        100,
        whole(1000),
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![one]);
    let look = look_of(
        b"",
        vec![observed(b"New Album/01 Track.flac", 100, whole(1000))],
        true,
    );
    let report = facts.apply_look(&look, 10);
    assert_eq!(
        ids(&report.known),
        vec![b"New Album/01 Track.flac".as_slice()]
    );
    assert_eq!(report.records_to_add[0].gain, Some(0.7));
    assert_eq!(
        ids(&report.gone),
        vec![b"Old Album/01 Track.flac".as_slice()]
    );
}

#[test]
fn two_candidates_with_different_levels_take_none() {
    let identity = build_identity();
    let first = measured_fact(
        b"Disc A/Album/01.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let second = measured_fact(
        b"Disc B/Album/01.flac",
        100,
        OTHER_NON_WHOLE_TIME,
        0.4,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![first, second]);
    let look = look_of(
        b"Disc C",
        vec![observed(b"Disc C/Album/01.flac", 100, TINY_NON_WHOLE_TIME)],
        true,
    );
    let report = facts.apply_look(&look, 10);
    assert_eq!(report.records_to_add.len(), 1);
    assert_eq!(report.records_to_add[0].gain, None);
    assert_eq!(
        entry_for(&facts.launch_list(), b"Disc C/Album/01.flac").level,
        None
    );
}

#[test]
fn take_over_takes_level_length_and_content_only_for_present_recognized_file() {
    let identity = build_identity();
    let mut facts = LibraryFacts::new(identity);
    let present = vec![observed(b"A/1.flac", 100, NON_WHOLE_TIME)];
    let foreign = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut foreign_fit_nothing = measured_fact(
        b"Z/9.flac",
        900,
        TINY_NON_WHOLE_TIME,
        0.1,
        DecisionKind::ProbeEstimate,
        identity,
    );
    foreign_fit_nothing.gone_since_day = Some(3);
    let report = facts.take_over(&[foreign.clone(), foreign_fit_nothing], &present);
    assert_eq!(report.records_to_add.len(), 1);
    let record = &report.records_to_add[0];
    assert_eq!(record.path, b"A/1.flac".to_vec());
    assert_eq!(record.size, 100);
    assert_eq!(record.time_nanos, NON_WHOLE_TIME);
    assert_eq!(record.gain, Some(0.7));
    assert_eq!(record.decision_kind, Some(DecisionKind::FullScanExact));
    assert_eq!(record.measured_by, Some(identity));
    assert_eq!(record.duration_secs, Some(123.5));
    assert_eq!(record.content_id, Some(42));
    assert_eq!(record.gone_since_day, None);
    assert_eq!(facts.launch_list().len(), 1);
    assert_eq!(
        entry_for(&facts.launch_list(), b"A/1.flac")
            .level
            .expect("taken")
            .gain,
        0.7
    );
    let again = facts.take_over(&[foreign], &present);
    assert!(again.records_to_add.is_empty());
}

#[test]
fn take_over_of_a_better_level_keeps_the_content_id_this_device_read() {
    let identity = build_identity();
    let present = vec![observed(b"A/1.flac", 100, NON_WHOLE_TIME)];
    let own = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.8,
        DecisionKind::ProbeEstimate,
        identity,
    );
    // The other device never read the content, or read another.
    for foreign_content in [None, Some(7)] {
        let mut foreign = measured_fact(
            b"A/1.flac",
            100,
            NON_WHOLE_TIME,
            0.5,
            DecisionKind::FullScanExact,
            identity,
        );
        foreign.content_id = foreign_content;
        let mut facts = LibraryFacts::from_own_records(identity, vec![own.clone()]);
        let report = facts.take_over(&[foreign], &present);
        assert_eq!(report.records_to_add[0].gain, Some(0.5));
        assert_eq!(report.records_to_add[0].content_id, own.content_id);
    }
}

#[test]
fn take_over_prefers_whole_over_estimate_and_own_over_other_of_same_kind() {
    let identity = build_identity();
    let present = vec![observed(b"A/1.flac", 100, NON_WHOLE_TIME)];

    let mut own_rich = measured_fact(
        b"Here/Album/01.flac",
        100,
        NON_WHOLE_TIME,
        0.8,
        DecisionKind::FullScanExact,
        identity,
    );
    own_rich.duration_secs = Some(111.0);
    own_rich.content_id = Some(7);
    let mut foreign_rich = measured_fact(
        b"Aaa/Album/01.flac",
        100,
        NON_WHOLE_TIME,
        0.8,
        DecisionKind::FullScanExact,
        identity,
    );
    foreign_rich.duration_secs = Some(222.0);
    foreign_rich.content_id = Some(999);
    let present_here = vec![observed(b"Here/Album/01.flac", 100, NON_WHOLE_TIME)];
    let mut own_keeps_fields = LibraryFacts::from_own_records(identity, vec![own_rich]);
    let rich_report = own_keeps_fields.take_over(&[foreign_rich], &present_here);
    assert!(rich_report.records_to_add.is_empty());
    let rich_list = own_keeps_fields.launch_list();
    assert_eq!(
        entry_for(&rich_list, b"Here/Album/01.flac").duration_secs,
        Some(111.0)
    );
    assert_eq!(
        record_for(&own_keeps_fields.records_to_write(), b"Here/Album/01.flac").content_id,
        Some(7)
    );

    let own_whole = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.8,
        DecisionKind::FullScanExact,
        identity,
    );
    let foreign_same = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.5,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut same_kind = LibraryFacts::from_own_records(identity, vec![own_whole]);
    let same_report = same_kind.take_over(&[foreign_same], &present);
    assert!(same_report.records_to_add.is_empty());
    assert_eq!(
        entry_for(&same_kind.launch_list(), b"A/1.flac")
            .level
            .expect("own kept")
            .gain,
        0.8
    );

    let own_estimate = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.8,
        DecisionKind::ProbeEstimate,
        identity,
    );
    let foreign_whole = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.5,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut whole_wins = LibraryFacts::from_own_records(identity, vec![own_estimate]);
    let whole_report = whole_wins.take_over(&[foreign_whole], &present);
    assert_eq!(whole_report.records_to_add.len(), 1);
    assert_eq!(whole_report.records_to_add[0].gain, Some(0.5));
    assert_eq!(
        whole_report.records_to_add[0].decision_kind,
        Some(DecisionKind::FullScanExact)
    );
    assert_eq!(
        entry_for(&whole_wins.launch_list(), b"A/1.flac")
            .level
            .expect("whole taken")
            .gain,
        0.5
    );

    let own_whole_again = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.8,
        DecisionKind::FullScanExact,
        identity,
    );
    let foreign_estimate = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.5,
        DecisionKind::ProbeEstimate,
        identity,
    );
    let mut own_kept = LibraryFacts::from_own_records(identity, vec![own_whole_again]);
    let kept_report = own_kept.take_over(&[foreign_estimate], &present);
    assert!(kept_report.records_to_add.is_empty());
    assert_eq!(
        entry_for(&own_kept.launch_list(), b"A/1.flac")
            .level
            .expect("own whole kept")
            .gain,
        0.8
    );
}

#[test]
fn take_over_two_foreign_levels_of_one_kind_that_differ_takes_none() {
    let identity = build_identity();
    let mut facts = LibraryFacts::new(identity);
    let present = vec![observed(b"Here/Album/01.flac", 100, NON_WHOLE_TIME)];
    let look = look_of(b"", present.clone(), true);
    facts.apply_look(&look, 10);
    let first = measured_fact(
        b"Dev1/Album/01.flac",
        100,
        OTHER_NON_WHOLE_TIME,
        0.7,
        DecisionKind::ProbeEstimate,
        identity,
    );
    let second = measured_fact(
        b"Dev2/Album/01.flac",
        100,
        TINY_NON_WHOLE_TIME,
        0.4,
        DecisionKind::ProbeEstimate,
        identity,
    );
    let report = facts.take_over(&[first, second], &present);
    assert!(report.records_to_add.is_empty());
    assert_eq!(
        entry_for(&facts.launch_list(), b"Here/Album/01.flac").level,
        None
    );
}

#[test]
fn take_over_does_not_take_for_changed_present_file_at_same_path() {
    let identity = build_identity();
    let mut facts = LibraryFacts::new(identity);
    let present = vec![observed(b"A/1.flac", 100, OTHER_NON_WHOLE_TIME)];
    let look = look_of(b"", present.clone(), true);
    facts.apply_look(&look, 10);
    let foreign = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let report = facts.take_over(&[foreign], &present);
    assert!(report.records_to_add.is_empty());
    assert_eq!(entry_for(&facts.launch_list(), b"A/1.flac").level, None);
}

/// The desktop writes a file's time in nanoseconds,
/// Android sees the same file's in milliseconds,
/// and a sync may have cut it to a second.
/// Each takes over the level the other one measured,
/// and a later save of the file still counts as a change.
#[test]
fn a_level_is_taken_over_from_a_device_that_tells_times_more_or_less_finely() {
    let identity = build_identity();
    let milliseconds: i128 = NON_WHOLE_TIME - NON_WHOLE_TIME.rem_euclid(1_000_000);
    let seconds: i128 = NON_WHOLE_TIME - NON_WHOLE_TIME.rem_euclid(1_000_000_000);
    for (theirs, ours) in [
        (NON_WHOLE_TIME, milliseconds),
        (milliseconds, NON_WHOLE_TIME),
        (NON_WHOLE_TIME, seconds),
        (seconds, milliseconds),
    ] {
        let mut facts = LibraryFacts::new(identity);
        let present = vec![observed(b"A/1.flac", 100, ours)];
        facts.apply_look(&look_of(b"", present.clone(), true), 10);
        let foreign = measured_fact(
            b"A/1.flac",
            100,
            theirs,
            0.7,
            DecisionKind::FullScanExact,
            identity,
        );
        let report = facts.take_over(&[foreign], &present);
        assert_eq!(
            record_for(&report.records_to_add, b"A/1.flac").gain,
            Some(0.7),
            "{theirs} on a device that sees {ours}"
        );
        assert_eq!(
            record_for(&report.records_to_add, b"A/1.flac").time_nanos,
            ours,
            "the device keeps the time it sees"
        );
        assert!(
            facts
                .apply_look(&look_of(b"", present, true), 10)
                .records_to_add
                .is_empty(),
            "the next look writes nothing"
        );
        let saved_again = vec![observed(b"A/1.flac", 100, ours + 1_000_000_000)];
        let changed = facts.apply_look(&look_of(b"", saved_again, true), 10);
        assert_eq!(
            ids(&changed.changed),
            vec![b"A/1.flac".as_slice()],
            "a file saved a second later has changed"
        );
    }
}

#[test]
fn take_over_ignores_level_from_stale_identity() {
    let identity = build_identity();
    let mut facts = LibraryFacts::new(identity);
    let present = vec![observed(b"A/1.flac", 100, NON_WHOLE_TIME)];
    let look = look_of(b"", present.clone(), true);
    facts.apply_look(&look, 10);
    let mut foreign = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        old_identity(),
    );
    foreign.content_id = None;
    let report = facts.take_over(&[foreign], &present);
    assert!(report.records_to_add.is_empty());
    assert_eq!(entry_for(&facts.launch_list(), b"A/1.flac").level, None);
}

#[test]
fn stale_identity_level_is_not_used_and_file_counts_as_not_measured() {
    let identity = build_identity();
    let stale = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        old_identity(),
    );
    let facts = LibraryFacts::from_own_records(identity, vec![stale]);
    let list = facts.launch_list();
    let entry = entry_for(&list, b"A/1.flac");
    assert_eq!(entry.level, None);
    assert_eq!(entry.duration_secs, Some(123.5));
    let records = facts.records_to_write();
    let record = record_for(&records, b"A/1.flac");
    assert_eq!(record.gain, None);
    assert_eq!(record.measured_peak, None);
    assert_eq!(record.decision_kind, None);
    assert_eq!(record.measured_by, None);
    assert_eq!(record.content_id, Some(42));
}

#[test]
fn own_records_that_come_after_another_devices_record_replace_it_in_order() {
    let identity = build_identity();
    let taken = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.4,
        DecisionKind::FullScanExact,
        identity,
    );
    let own = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.9,
        DecisionKind::FullScanExact,
        identity,
    );
    let facts = LibraryFacts::from_own_records(identity, vec![taken, own]);
    assert_eq!(
        entry_for(&facts.launch_list(), b"A/1.flac")
            .level
            .expect("later own")
            .gain,
        0.9
    );
    let records = facts.records_to_write();
    assert_eq!(records.len(), 1);
    assert_eq!(record_for(&records, b"A/1.flac").gain, Some(0.9));
}

#[test]
fn rewrite_is_due_after_more_than_half_replaced_and_write_list_has_one_record_per_file() {
    let identity = build_identity();
    let a1 = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.1,
        DecisionKind::FullScanExact,
        identity,
    );
    let a2 = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.2,
        DecisionKind::FullScanExact,
        identity,
    );
    let a3 = measured_fact(
        b"A/1.flac",
        100,
        NON_WHOLE_TIME,
        0.3,
        DecisionKind::FullScanExact,
        identity,
    );
    let b = measured_fact(
        b"B/2.flac",
        200,
        OTHER_NON_WHOLE_TIME,
        0.4,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![a1, a2, a3, b]);
    assert!(!facts.rewrite_is_due());
    let look = look_of(
        b"",
        vec![
            observed(b"A/1.flac", 100, TINY_NON_WHOLE_TIME),
            observed(b"B/2.flac", 200, OTHER_NON_WHOLE_TIME),
        ],
        true,
    );
    let report = facts.apply_look(&look, 10);
    assert_eq!(ids(&report.changed), vec![b"A/1.flac".as_slice()]);
    assert!(facts.rewrite_is_due());
    let written = facts.records_to_write();
    assert_eq!(written.len(), 2);
    assert_eq!(
        ids(&written
            .iter()
            .map(|record| return record.path.clone())
            .collect::<Vec<_>>()),
        vec![b"A/1.flac".as_slice(), b"B/2.flac".as_slice()]
    );
    assert_eq!(record_for(&written, b"A/1.flac").gain, None);
    assert_eq!(record_for(&written, b"B/2.flac").gain, Some(0.4));
}

#[test]
fn dropped_file_is_omitted_from_records_to_write_and_counts_as_replaced() {
    let identity = build_identity();
    let one = measured_fact(
        b"T/1.flac",
        100,
        NON_WHOLE_TIME,
        0.7,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![one]);
    let missing = look_of(b"", Vec::new(), true);
    facts.apply_look(&missing, 10);
    facts.apply_look(&missing, 11);
    assert!(facts.records_to_write().is_empty());
    assert!(facts.rewrite_is_due());
}

#[test]
fn record_measurement_adds_level_and_returns_no_record_when_unchanged() {
    let identity = build_identity();
    let mut facts = LibraryFacts::new(identity);
    let file = observed(b"A/1.flac", 100, NON_WHOLE_TIME);
    let look = look_of(b"", vec![file.clone()], true);
    facts.apply_look(&look, 10);
    let decision = Decision {
        gain: 0.6,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.8,
        duration_secs: 200.0,
    };
    let first = facts.record_measurement(&file, decision, identity, Some(77));
    let record = first.expect("measurement record");
    assert_eq!(record.gain, Some(0.6));
    assert_eq!(record.duration_secs, Some(200.0));
    assert_eq!(record.content_id, Some(77));
    let list = facts.launch_list();
    let entry = entry_for(&list, b"A/1.flac");
    assert_eq!(entry.duration_secs, Some(200.0));
    assert_eq!(entry.level.expect("level").gain, 0.6);
    let second = facts.record_measurement(&file, decision, identity, Some(77));
    assert!(second.is_none());
}

#[test]
fn look_and_take_over_at_a_million_files_scale_with_the_library() {
    const COUNT: u64 = 1_000_000;
    let identity = build_identity();
    let mut records: Vec<TrackFact> = Vec::with_capacity(COUNT as usize);
    let mut present: Vec<ObservedFile> = Vec::with_capacity(COUNT as usize);
    for index in 0..COUNT {
        let path = format!("dir-{}/track-{index}.flac", index % 1000).into_bytes();
        let time = NON_WHOLE_TIME + i128::from(index);
        records.push(measured_fact(
            &path,
            1000 + index,
            time,
            0.5,
            DecisionKind::FullScanExact,
            identity,
        ));
        present.push(observed(&path, 1000 + index, time));
    }
    let mut facts = LibraryFacts::from_own_records(identity, records);
    let look = look_of(b"", present.clone(), true);
    let report = facts.apply_look(&look, 10);
    assert!(report.records_to_add.is_empty());
    assert_eq!(report.known.len(), COUNT as usize);
    let foreign: Vec<TrackFact> = present
        .iter()
        .map(|file| return bare_fact(&file.path, file.size, file.time_nanos))
        .collect();
    let taken = facts.take_over(&foreign, &present);
    assert!(taken.records_to_add.is_empty());
    assert_eq!(facts.launch_list().len(), COUNT as usize);
}

#[test]
fn watcher_changes_add_and_change_files_and_mark_removed_gone_leaving_others_alone() {
    let identity = build_identity();
    let kept = measured_fact(
        b"kept.flac",
        10,
        NON_WHOLE_TIME,
        0.5,
        DecisionKind::FullScanExact,
        identity,
    );
    let gone = measured_fact(
        b"gone.flac",
        20,
        NON_WHOLE_TIME + 1,
        0.6,
        DecisionKind::FullScanExact,
        identity,
    );
    let mut facts = LibraryFacts::from_own_records(identity, vec![kept, gone]);
    let added = observed(b"new.flac", 30, NON_WHOLE_TIME + 2);
    let report = facts.apply_changes(std::slice::from_ref(&added), &[b"gone.flac".to_vec()], 12);
    assert_eq!(ids(&report.new_files), vec![b"new.flac".as_slice()]);
    assert_eq!(ids(&report.gone), vec![b"gone.flac".as_slice()]);
    let list = facts.launch_list();
    assert!(entry_for(&list, b"new.flac").level.is_none());
    assert_eq!(
        entry_for(&list, b"kept.flac").level.expect("level").gain,
        0.5
    );
    assert!(!list.iter().any(|entry| return entry.path == b"gone.flac"));
}

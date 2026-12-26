//! Unit tests of the shared music-folder library logic over an in-memory folder.

use super::test_folder::{
    Fault,
    InMemoryApp,
    InMemoryCache,
};
use super::*;
use crate::appended_records::{
    FileKind,
    ListeningState,
    file_name,
};
use crate::decision::{
    Decision,
    DecisionKind,
};
use crate::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};

const TIME_A: i128 = 1_700_000_000_123_456_789;
const TIME_B: i128 = 1_700_000_100_987_654_321;

fn identity() -> CacheIdentity {
    return crate::policy::default_policy().cache_identity(101);
}

fn observed(
    path: &[u8],
    size: u64,
    time: i128,
) -> ObservedFile {
    return ObservedFile {
        path: path.to_vec(),
        size,
        time_nanos: time,
    };
}

fn decision(gain: f32) -> Decision {
    return Decision {
        gain,
        kind: DecisionKind::FullScanExact,
        measured_peak: 0.8,
        duration_secs: 120.0,
    };
}

fn look(files: Vec<ObservedFile>) -> FolderLook {
    return FolderLook {
        opened_folder: Vec::new(),
        files,
        ended_without_error: true,
    };
}

fn own_name(
    installation: u64,
    kind: FileKind,
    number: u64,
) -> String {
    return file_name(kind, installation, number);
}

fn state(
    path: &[u8],
    position: f64,
    written: i128,
) -> ListeningState {
    return ListeningState {
        path: path.to_vec(),
        position_secs: position,
        written_at_nanos: written,
    };
}

fn open_library(
    cache: &InMemoryCache,
    app: &InMemoryApp,
) -> (MusicFolderLibrary, OpenAnswer) {
    return MusicFolderLibrary::open(Box::new(cache.clone()), Box::new(app.clone()), identity())
        .expect("library opens");
}

#[test]
fn a_failed_first_write_needs_room_for_the_whole_new_file_and_gives_its_time_back() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let file = observed(b"A/1.flac", 10, TIME_A);
    let (mut library, _) = open_library(&cache, &app);
    assert_eq!(library.recorded_file(b"A/1.flac"), None);
    library.apply_look(&look(vec![file.clone()]), 10);
    assert_eq!(library.recorded_file(b"A/1.flac"), Some(file));
    cache.fail_with_enospc(Fault::CreateTemp);
    let failed = library.flush_facts();
    let failure = failed.failure.expect("create fails");
    let record = crate::appended_records::Record::Fact(failed.kept[0].clone());
    let frame = crate::appended_records::encode_frame(&record).expect("encodes");
    assert_eq!(
        failure.bytes_needed,
        (crate::appended_records::HEADER_LEN + frame.len()) as u64
    );
}

/// Adding a batch to the file costs the batch:
/// only a write that makes the file anew collects the list of every live record.
#[test]
fn an_appended_batch_does_not_collect_the_whole_library() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let files = vec![
        observed(b"A/1.flac", 10, TIME_A),
        observed(b"A/2.flac", 20, TIME_A),
    ];
    let (mut library, _) = open_library(&cache, &app);
    library.apply_look(&look(files.clone()), 10);
    assert!(library.flush_facts().failure.is_none());
    assert_eq!(
        library.whole_lists_built.get(),
        1,
        "the first write makes the file"
    );
    assert!(
        library
            .record_measurement(&files[0], decision(0.5), None)
            .is_some()
    );
    let appended = library.flush_facts();
    assert!(appended.failure.is_none());
    assert_eq!(appended.written.len(), 1);
    assert_eq!(
        library.whole_lists_built.get(),
        1,
        "an appended batch reads no other record"
    );
}

#[test]
fn open_without_cache_answers_empty_and_creates_nothing() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let (_library, answer) = open_library(&cache, &app);
    assert!(answer.launch_list.is_empty());
    assert!(answer.levels.is_empty());
    assert!(answer.last_listening_state.is_none());
    assert_eq!(answer.writer_number, 7);
    assert!(!answer.damaged_start);
    assert!(!answer.newer_format);
    assert!(cache.names().is_empty());
    assert!(cache.reads().is_empty());
    assert_eq!(app.note_writes(), 0);
}

#[test]
fn open_reads_only_the_own_two_files_and_no_other_file() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    {
        let (mut library, _) = open_library(&cache, &app);
        library.apply_look(&look(present.clone()), 10);
        assert!(library.flush_facts().failure.is_none());
        library.write_listening_state(state(b"A/1.flac", 3.0, TIME_A));
    }
    let other = format!("{}", own_name(8, FileKind::Facts, 1));
    cache.put_raw(&other, vec![1, 2, 3]);
    let before = cache.reads().len();
    let (_library, answer) = open_library(&cache, &app);
    assert_eq!(answer.launch_list.len(), 1);
    let new_reads: Vec<String> = cache.reads().into_iter().skip(before).collect();
    let mut expected = vec![
        own_name(7, FileKind::Facts, 1),
        own_name(7, FileKind::ListeningState, 1),
    ];
    expected.sort();
    let mut sorted = new_reads;
    sorted.sort();
    assert_eq!(sorted, expected);
}

#[test]
fn unchanged_library_over_two_launches_makes_no_write() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    {
        let (mut library, _) = open_library(&cache, &app);
        library.apply_look(&look(present.clone()), 10);
        let first = library.flush_facts();
        assert!(first.failure.is_none());
        assert_eq!(first.written.len(), 1);
        assert!(
            library
                .record_measurement(&present[0], decision(0.5), Some(5))
                .is_some()
        );
        assert!(library.flush_facts().failure.is_none());
    }
    let names_before = cache.names();
    let facts_before = cache.bytes(&own_name(7, FileKind::Facts, 1));
    let note_writes_before = app.note_writes();
    let (mut library, answer) = open_library(&cache, &app);
    assert_eq!(answer.levels.len(), 1);
    library.apply_look(&look(present), 10);
    let second = library.flush_facts();
    assert!(second.written.is_empty());
    assert!(second.kept.is_empty());
    assert!(second.failure.is_none());
    assert_eq!(cache.names(), names_before);
    assert_eq!(cache.bytes(&own_name(7, FileKind::Facts, 1)), facts_before);
    assert_eq!(app.note_writes(), note_writes_before);
}

#[test]
fn takeover_reads_only_a_changed_other_file_and_feeds_the_own_file() {
    let cache = InMemoryCache::new();
    let app_a = InMemoryApp::new(7);
    let app_b = InMemoryApp::new(8);
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    {
        let (mut library, _) = open_library(&cache, &app_a);
        library.apply_look(&look(present.clone()), 10);
        assert!(library.flush_facts().failure.is_none());
        assert!(
            library
                .record_measurement(&present[0], decision(0.4), Some(9))
                .is_some()
        );
        assert!(library.flush_facts().failure.is_none());
    }
    {
        let (mut library_b, _) = open_library(&cache, &app_b);
        let report = library_b.take_over(&present).expect("takeover lists");
        assert_eq!(report.records_to_add.len(), 1);
        let flush = library_b.flush_facts();
        assert!(flush.failure.is_none());
        assert_eq!(flush.written.len(), 1);
        assert_eq!(library_b.levels()[0].1.gain, 0.4);
    }
    let (mut library_b, answer) = open_library(&cache, &app_b);
    assert_eq!(answer.levels[0].1.gain, 0.4);
    let before_reads = cache.reads().len();
    let report = library_b
        .take_over(&present)
        .expect("second takeover lists");
    assert!(report.records_to_add.is_empty());
    assert_eq!(cache.reads().len(), before_reads);
}

#[test]
fn killed_between_note_and_write_keeps_the_own_file_and_appends_again() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let first_file = observed(b"A/1.flac", 10, TIME_A);
    let second_file = observed(b"A/2.flac", 20, TIME_B);
    {
        let (mut library, _) = open_library(&cache, &app);
        library.apply_look(&look(vec![first_file.clone()]), 10);
        assert!(library.flush_facts().failure.is_none());
    }
    let facts_name = own_name(7, FileKind::Facts, 1);
    let before = cache.bytes(&facts_name).expect("facts exist");
    cache.fail_once(Fault::OpenAppend);
    {
        let (mut library, _) = open_library(&cache, &app);
        library.apply_look(&look(vec![first_file.clone(), second_file.clone()]), 10);
        let failed = library.flush_facts();
        assert!(failed.failure.is_some());
        assert_eq!(failed.kept.len(), 1);
        assert_eq!(cache.bytes(&facts_name).expect("facts exist"), before);
        assert!(app.note("library-facts-pending").is_some());
    }
    cache.clear_faults();
    let (mut library, _) = open_library(&cache, &app);
    library.apply_look(&look(vec![first_file, second_file]), 10);
    let done = library.flush_facts();
    assert!(done.failure.is_none());
    assert_eq!(done.written.len(), 1);
    assert_eq!(app.take_new_calls(), 0);
    assert_eq!(
        cache.names(),
        vec![facts_name.clone()],
        "the same numbered file is appended to"
    );
    assert!(cache.size(&facts_name).expect("facts size") > before.len() as u64);
}

#[test]
fn killed_after_append_before_the_current_note_is_still_recognized() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let first_file = observed(b"A/1.flac", 10, TIME_A);
    let second_file = observed(b"A/2.flac", 20, TIME_B);
    {
        let (mut library, _) = open_library(&cache, &app);
        library.apply_look(&look(vec![first_file.clone()]), 10);
        assert!(library.flush_facts().failure.is_none());
    }
    cache.fail_with_enospc(Fault::AppendSync);
    {
        let (mut library, _) = open_library(&cache, &app);
        library.apply_look(&look(vec![first_file.clone(), second_file.clone()]), 10);
        let failed = library.flush_facts();
        let failure = failed.failure.expect("sync fails");
        assert_eq!(failure.error.kind(), std::io::ErrorKind::StorageFull);
        assert!(failure.earlier_write_worked);
        assert_eq!(failed.kept.len(), 1);
        // An append needed room for the kept record alone.
        let record = crate::appended_records::Record::Fact(failed.kept[0].clone());
        let frame = crate::appended_records::encode_frame(&record).expect("encodes");
        assert_eq!(failure.bytes_needed, frame.len() as u64);
    }
    cache.clear_faults();
    let (mut library, _) = open_library(&cache, &app);
    library.apply_look(&look(vec![first_file, second_file.clone()]), 10);
    library.record_measurement(&second_file, decision(0.5), Some(2));
    let done = library.flush_facts();
    assert!(done.failure.is_none());
    assert_eq!(app.take_new_calls(), 0);
}

/// A kill between the records of one appended batch,
/// or within one,
/// leaves a file this copy still owns.
#[test]
fn an_append_cut_short_by_a_kill_is_rewritten_under_the_same_number() {
    // How far short of the whole batch the file stops: the whole last record, and part of it.
    for torn_in_the_last_record in [false, true] {
        let cache = InMemoryCache::new();
        let app = InMemoryApp::new(7);
        let first_file = observed(b"A/1.flac", 10, TIME_A);
        let second_file = observed(b"A/2.flac", 20, TIME_B);
        let third_file = observed(b"A/3.flac", 30, TIME_B);
        let all = vec![first_file.clone(), second_file.clone(), third_file.clone()];
        let facts_name = own_name(7, FileKind::Facts, 1);
        {
            let (mut library, _) = open_library(&cache, &app);
            library.apply_look(&look(vec![first_file.clone()]), 10);
            assert!(library.flush_facts().failure.is_none());
        }
        // The batch of two records is written and nothing after it, then cut as a kill cuts it.
        cache.fail_once(Fault::AppendSync);
        let last_frame: usize = {
            let (mut library, _) = open_library(&cache, &app);
            library.apply_look(&look(all.clone()), 10);
            let failed = library.flush_facts();
            assert_eq!(failed.kept.len(), 2);
            let last = crate::appended_records::Record::Fact(failed.kept[1].clone());
            crate::appended_records::encode_frame(&last)
                .expect("encodes")
                .len()
        };
        cache.clear_faults();
        let mut held = cache.bytes(&facts_name).expect("facts exist");
        let cut: usize = if torn_in_the_last_record {
            last_frame / 2
        } else {
            last_frame
        };
        held.truncate(held.len() - cut);
        cache.put_raw(&facts_name, held);
        let (mut library, _) = open_library(&cache, &app);
        library.apply_look(&look(all.clone()), 10);
        let done = library.flush_facts();
        assert!(done.failure.is_none());
        assert_eq!(
            app.take_new_calls(),
            0,
            "torn in the last record: {torn_in_the_last_record}"
        );
        assert_eq!(
            cache.names(),
            vec![own_name(7, FileKind::Facts, 2)],
            "one facts file stays"
        );
        let (reread, _) = open_library(&cache, &app);
        assert_eq!(reread.pending_fact_count(), 0);
    }
}

#[test]
fn a_changed_own_file_takes_a_new_number_and_leaves_the_old_file() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    {
        let (mut library, _) = open_library(&cache, &app);
        library.apply_look(&look(present.clone()), 10);
        assert!(library.flush_facts().failure.is_none());
    }
    let old_name = own_name(7, FileKind::Facts, 1);
    let other_cache = InMemoryCache::new();
    let other_app = InMemoryApp::new(7);
    let other_file = observed(b"B/2.flac", 30, TIME_B);
    {
        let (mut other, _) = open_library(&other_cache, &other_app);
        other.apply_look(&look(vec![other_file.clone()]), 10);
        assert!(other.flush_facts().failure.is_none());
    }
    let changed = other_cache.bytes(&old_name).expect("other facts bytes");
    cache.put_raw(&old_name, changed.clone());
    let (mut library, _) = open_library(&cache, &app);
    library.record_measurement(&other_file, decision(0.7), Some(1));
    let result = library.flush_facts();
    assert!(result.failure.is_none());
    assert_eq!(app.take_new_calls(), 1);
    assert_eq!(cache.bytes(&old_name), Some(changed));
    let new_name = own_name(8, FileKind::Facts, 1);
    assert!(
        cache.bytes(&new_name).is_some(),
        "new number file was written"
    );
}

#[test]
fn failed_write_keeps_every_record_and_the_next_write_retries_them() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    let (mut library, _) = open_library(&cache, &app);
    library.apply_look(&look(present.clone()), 10);
    cache.fail_with_enospc(Fault::SyncNew);
    let failed = library.flush_facts();
    let failure = failed.failure.expect("full drive fails");
    assert_eq!(failure.error.kind(), std::io::ErrorKind::StorageFull);
    assert!(!failure.earlier_write_worked);
    assert_eq!(failed.kept.len(), 1);
    assert_eq!(library.pending_fact_count(), 1);
    cache.clear_faults();
    let retried = library.flush_facts();
    assert!(retried.failure.is_none());
    assert_eq!(retried.written.len(), 1);
    assert_eq!(library.pending_fact_count(), 0);
    cache.fail_with_enospc(Fault::AppendSync);
    library.record_measurement(&present[0], decision(0.6), Some(3));
    let failed_again = library.flush_facts();
    let second_failure = failed_again.failure.expect("second failure");
    assert!(second_failure.earlier_write_worked);
    assert_eq!(failed_again.kept.len(), 1);
    cache.clear_faults();
    assert!(library.flush_facts().failure.is_none());
}

#[test]
fn rewrite_writes_the_next_number_and_deletes_the_old_one_after_readback() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    let (mut library, _) = open_library(&cache, &app);
    library.apply_look(&look(present.clone()), 10);
    assert!(library.flush_facts().failure.is_none());
    library.record_measurement(&present[0], decision(0.4), None);
    assert!(library.flush_facts().failure.is_none());
    library.record_measurement(&present[0], decision(0.5), None);
    cache.fail_once(Fault::ReadBackNew);
    let failed = library.flush_facts();
    assert!(failed.failure.is_some());
    let first_name = own_name(7, FileKind::Facts, 1);
    assert!(
        cache.bytes(&first_name).is_some(),
        "old file stays when new readback fails"
    );
    cache.clear_faults();
    let done = library.flush_facts();
    assert!(done.failure.is_none());
    let second_name = own_name(7, FileKind::Facts, 2);
    assert!(cache.bytes(&second_name).is_some());
    assert!(
        cache.bytes(&first_name).is_none(),
        "older file is deleted after readback"
    );
    assert_eq!(cache.deletes(), 1);
}

#[test]
fn damaged_start_is_left_and_a_new_number_is_written() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let damaged_name = own_name(7, FileKind::Facts, 1);
    let damaged_bytes = b"not a valid header".to_vec();
    cache.put_raw(&damaged_name, damaged_bytes.clone());
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    let (mut library, answer) = open_library(&cache, &app);
    assert!(answer.damaged_start);
    assert!(answer.launch_list.is_empty());
    assert_eq!(cache.bytes(&damaged_name), Some(damaged_bytes.clone()));
    library.apply_look(&look(present), 10);
    assert!(library.flush_facts().failure.is_none());
    assert_eq!(cache.bytes(&damaged_name), Some(damaged_bytes));
    assert!(cache.bytes(&own_name(7, FileKind::Facts, 2)).is_some());
    assert!(library.damaged_start());
}

#[test]
fn newer_format_file_is_left_alone_and_own_file_is_written_above_it() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let newer_name = own_name(7, FileKind::Facts, 1);
    let mut newer = b"MONOAPND".to_vec();
    newer.extend_from_slice(&(crate::appended_records::FORMAT_VERSION + 1).to_le_bytes());
    cache.put_raw(&newer_name, newer.clone());
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    let (mut library, answer) = open_library(&cache, &app);
    assert!(answer.newer_format);
    assert!(answer.launch_list.is_empty());
    library.apply_look(&look(present), 10);
    assert!(library.flush_facts().failure.is_none());
    assert_eq!(cache.bytes(&newer_name), Some(newer));
    assert!(cache.bytes(&own_name(7, FileKind::Facts, 2)).is_some());
}

#[test]
fn listening_state_is_written_only_on_the_call_and_rewritten_after_half() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let present = vec![observed(b"A/1.flac", 10, TIME_A)];
    let (mut library, answer) = open_library(&cache, &app);
    assert!(answer.last_listening_state.is_none());
    library.apply_look(&look(present), 10);
    assert!(library.flush_facts().failure.is_none());
    assert!(
        !cache
            .names()
            .iter()
            .any(|name| return name.starts_with("listening-")),
        "opening or a facts flush creates no listening file"
    );
    let one = library.write_listening_state(state(b"A/1.flac", 1.0, TIME_A));
    assert!(one.failure.is_none());
    let first_name = own_name(7, FileKind::ListeningState, 1);
    assert!(cache.bytes(&first_name).is_some());
    let two = library.write_listening_state(state(b"A/1.flac", 2.0, TIME_A + 1));
    assert!(two.failure.is_none());
    let three = library.write_listening_state(state(b"A/1.flac", 3.0, TIME_A + 2));
    assert!(three.failure.is_none());
    let second_name = own_name(7, FileKind::ListeningState, 2);
    assert!(cache.bytes(&second_name).is_some());
    assert!(cache.bytes(&first_name).is_none());
    let (_reopened, reopened_answer) = open_library(&cache, &app);
    assert_eq!(
        reopened_answer
            .last_listening_state
            .expect("state")
            .position_secs,
        3.0
    );
}

#[test]
fn equal_listening_state_is_not_written_again_and_a_clock_set_back_still_increases_the_time() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let (mut library, _) = open_library(&cache, &app);
    let first = library.write_listening_state(state(b"A/1.flac", 2.0, TIME_B));
    assert!(first.failure.is_none());
    let before = cache.names();
    let writes_before = app.note_writes();
    let same = library.write_listening_state(state(b"A/1.flac", 2.4, TIME_B));
    assert!(same.failure.is_none());
    assert!(same.written.is_empty(), "an equal place does not write");
    assert_eq!(cache.names(), before);
    assert_eq!(app.note_writes(), writes_before);
    let second = library.write_listening_state(state(b"A/2.flac", 1.0, TIME_A));
    assert!(second.failure.is_none());
    let reopened = open_library(&cache, &app)
        .1
        .last_listening_state
        .expect("state");
    assert_eq!(reopened.path, b"A/2.flac".to_vec());
    assert!(
        reopened.written_at_nanos > TIME_B,
        "the clock set back was raised above the earlier write"
    );
}

#[test]
fn every_write_step_can_fail_or_stop_and_recover_without_a_new_number() {
    let steps = [
        Fault::CreateTemp,
        Fault::SyncNew,
        Fault::ReadBackNew,
        Fault::RenameNew,
        Fault::AfterRename,
        Fault::PendingNoteWrite,
    ];
    for fault in steps {
        let cache = InMemoryCache::new();
        let app = InMemoryApp::new(7);
        let present = vec![observed(b"A/1.flac", 10, TIME_A)];
        {
            let (mut library, _) = open_library(&cache, &app);
            library.apply_look(&look(present.clone()), 10);
            if fault == Fault::PendingNoteWrite {
                app.fail_once(fault);
            } else {
                cache.fail_once(fault);
            }
            let result = library.flush_facts();
            if fault != Fault::AfterRename {
                assert!(result.failure.is_some(), "fault {fault:?} must be reported");
                assert_eq!(result.kept.len(), 1, "fault {fault:?} keeps records");
            }
        }
        cache.clear_faults();
        app.clear_faults();
        let (mut library, _) = open_library(&cache, &app);
        library.apply_look(&look(present), 10);
        let done = library.flush_facts();
        assert!(done.failure.is_none(), "fault {fault:?} retries");
        assert_eq!(
            app.take_new_calls(),
            0,
            "fault {fault:?} keeps the writer number"
        );
    }
}

#[test]
fn append_steps_can_fail_and_retry_without_losing_records() {
    let steps = [Fault::OpenAppend, Fault::AppendWrite, Fault::AppendSync];
    for fault in steps {
        let cache = InMemoryCache::new();
        let app = InMemoryApp::new(7);
        let first_file = observed(b"A/1.flac", 10, TIME_A);
        let second_file = observed(b"A/2.flac", 20, TIME_B);
        {
            let (mut library, _) = open_library(&cache, &app);
            library.apply_look(&look(vec![first_file.clone()]), 10);
            assert!(library.flush_facts().failure.is_none());
            library.apply_look(&look(vec![first_file.clone(), second_file.clone()]), 10);
            cache.fail_with_enospc(fault);
            let failed = library.flush_facts();
            assert!(failed.failure.is_some(), "fault {fault:?} reported");
            assert_eq!(failed.kept.len(), 1);
        }
        cache.clear_faults();
        let (mut library, _) = open_library(&cache, &app);
        library.apply_look(&look(vec![first_file, second_file]), 10);
        let done = library.flush_facts();
        assert!(done.failure.is_none(), "fault {fault:?} retries");
        assert_eq!(app.take_new_calls(), 0, "fault {fault:?} keeps the number");
    }
}

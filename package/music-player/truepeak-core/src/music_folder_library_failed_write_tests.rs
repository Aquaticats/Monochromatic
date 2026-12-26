//! A write that fails at any of its steps costs no level,
//! measured here or taken from another device.
//!
//! Every test arms the faults of the test folders one at a time,
//! at every step a write passes,
//! and then asks a fresh launch what it holds.

use super::test_folder::{
    Fault,
    InMemoryApp,
    InMemoryCache,
};
use super::*;
use crate::appended_records::{
    FileKind,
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

/// The steps of a write that the music folder can fail.
const FOLDER_STEPS: [Fault; 11] = [
    Fault::List,
    Fault::OpenRead,
    Fault::OpenAppend,
    Fault::AppendWrite,
    Fault::AppendSync,
    Fault::CreateTemp,
    Fault::WriteNew,
    Fault::SyncNew,
    Fault::ReadBackNew,
    Fault::RenameNew,
    Fault::AfterRename,
];

/// The steps of a write that the app's own folder can fail.
const APP_STEPS: [Fault; 5] = [
    Fault::NoteRead,
    Fault::PendingNoteWrite,
    Fault::CurrentNoteWrite,
    Fault::NoteDelete,
    Fault::NoteWrite,
];

fn identity() -> CacheIdentity {
    return crate::policy::default_policy().cache_identity(101);
}

fn observed(number: u64) -> ObservedFile {
    return ObservedFile {
        path: format!("A/{number}.flac").into_bytes(),
        size: number * 10,
        time_nanos: 1_700_000_000_123_456_789,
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

fn look(
    library: &mut MusicFolderLibrary,
    files: &[ObservedFile],
) {
    library.apply_look(
        &FolderLook {
            opened_folder: Vec::new(),
            files: files.to_vec(),
            ended_without_error: true,
        },
        10,
    );
}

fn open(
    cache: &InMemoryCache,
    app: &InMemoryApp,
) -> MusicFolderLibrary {
    return MusicFolderLibrary::open(Box::new(cache.clone()), Box::new(app.clone()), identity())
        .expect("library opens")
        .0;
}

fn arm(
    cache: &InMemoryCache,
    app: &InMemoryApp,
    fault: Fault,
) {
    if APP_STEPS.contains(&fault) {
        app.fail_once(fault);
    } else {
        cache.fail_once(fault);
    }
}

fn clear(
    cache: &InMemoryCache,
    app: &InMemoryApp,
) {
    cache.clear_faults();
    app.clear_faults();
}

fn gains(library: &MusicFolderLibrary) -> Vec<f32> {
    let mut held: Vec<f32> = library
        .levels()
        .iter()
        .map(|(_, level)| return level.gain)
        .collect();
    held.sort_by(f32::total_cmp);
    return held;
}

#[test]
fn a_failed_position_note_keeps_the_writer_number_through_a_second_failed_write() {
    // The first write of a file is a whole one and the later ones are appended: both note their position.
    for first_write_is_whole in [false, true] {
        for second in FOLDER_STEPS.iter().chain(APP_STEPS.iter()).copied() {
            let case = format!("whole first write {first_write_is_whole}, then {second:?}");
            let cache = InMemoryCache::new();
            let app = InMemoryApp::new(7);
            let files = [observed(1), observed(2)];
            let mut library = open(&cache, &app);
            look(&mut library, &files);
            if !first_write_is_whole {
                assert!(library.flush_facts().failure.is_none(), "{case}");
            }
            app.fail_once(Fault::CurrentNoteWrite);
            library.record_measurement(&files[0], decision(0.25), None);
            assert!(library.flush_facts().failure.is_none(), "{case}");
            clear(&cache, &app);
            arm(&cache, &app, second);
            library.record_measurement(&files[1], decision(0.5), None);
            let _ = library.flush_facts();
            clear(&cache, &app);
            assert!(library.flush_facts().failure.is_none(), "{case}");
            assert_eq!(
                app.take_new_calls(),
                0,
                "{case}: the own file is still known as own"
            );
            assert_eq!(gains(&open(&cache, &app)), vec![0.25, 0.5], "{case}");
        }
    }
}

#[test]
fn a_write_that_fails_at_any_step_keeps_the_writer_number_and_the_levels() {
    for first_write_is_whole in [false, true] {
        for fault in FOLDER_STEPS.iter().chain(APP_STEPS.iter()).copied() {
            let case = format!("whole write {first_write_is_whole}, {fault:?}");
            let cache = InMemoryCache::new();
            let app = InMemoryApp::new(7);
            let files = [observed(1), observed(2)];
            let mut library = open(&cache, &app);
            look(&mut library, &files);
            if !first_write_is_whole {
                assert!(library.flush_facts().failure.is_none(), "{case}");
            }
            library.record_measurement(&files[0], decision(0.25), None);
            library.record_measurement(&files[1], decision(0.5), None);
            arm(&cache, &app, fault);
            let _ = library.flush_facts();
            clear(&cache, &app);
            assert!(library.flush_facts().failure.is_none(), "{case}");
            assert_eq!(app.take_new_calls(), 0, "{case}");
            assert_eq!(gains(&open(&cache, &app)), vec![0.25, 0.5], "{case}");
        }
    }
}

#[test]
fn another_devices_level_reaches_the_own_file_after_a_failed_write_and_a_second_look() {
    // Whether this device already has its own file decides between an appended and a whole write.
    for own_file_exists in [false, true] {
        for fault in FOLDER_STEPS.iter().chain(APP_STEPS.iter()).copied() {
            let case = format!("own file {own_file_exists}, {fault:?}");
            let cache = InMemoryCache::new();
            let other = InMemoryApp::new(7);
            let own = InMemoryApp::new(8);
            let files = [observed(1), observed(2)];
            if own_file_exists {
                let mut library = open(&cache, &own);
                look(&mut library, &files);
                library.record_measurement(&files[1], decision(0.5), None);
                assert!(library.flush_facts().failure.is_none(), "{case}");
            }
            {
                let mut library = open(&cache, &other);
                look(&mut library, &files);
                library.record_measurement(&files[0], decision(0.25), None);
                assert!(library.flush_facts().failure.is_none(), "{case}");
            }
            {
                let mut library = open(&cache, &own);
                look(&mut library, &files);
                arm(&cache, &own, fault);
                let _ = library.take_over(&files);
                let _ = library.flush_facts();
                clear(&cache, &own);
                // The write keeps failing while the folder is looked at again, and then the app ends.
                cache.fail_once(Fault::OpenAppend);
                cache.fail_once(Fault::CreateTemp);
                let _ = library.take_over(&files);
                clear(&cache, &own);
            }
            {
                let mut library = open(&cache, &own);
                look(&mut library, &files);
                library.take_over(&files).expect("lists");
                assert!(library.flush_facts().failure.is_none(), "{case}");
            }
            let held = gains(&open(&cache, &own));
            assert!(held.contains(&0.25), "{case}: {held:?}");
        }
    }
}

#[test]
fn a_file_this_app_cannot_read_survives_every_later_rewrite() {
    let mut newer = b"MONOAPND".to_vec();
    newer.extend_from_slice(&(crate::appended_records::FORMAT_VERSION + 1).to_le_bytes());
    let damaged = b"not a header of this app".to_vec();
    for held in [newer, damaged] {
        let cache = InMemoryCache::new();
        let app = InMemoryApp::new(7);
        let facts_name = file_name(FileKind::Facts, 7, 1);
        let listening_name = file_name(FileKind::ListeningState, 7, 1);
        cache.put_raw(&facts_name, held.clone());
        cache.put_raw(&listening_name, held.clone());
        let files = [observed(1)];
        // Every round is a new launch, and enough of them replace more than half of the records.
        for round in 1..8_u8 {
            let mut library = open(&cache, &app);
            look(&mut library, &files);
            library.record_measurement(&files[0], decision(f32::from(round) / 10.0), None);
            assert!(library.flush_facts().failure.is_none());
            let written = library.write_listening_state(crate::appended_records::ListeningState {
                path: files[0].path.clone(),
                position_secs: f64::from(round),
                written_at_nanos: i128::from(round),
            });
            assert!(written.failure.is_none());
        }
        assert!(
            !cache.names().contains(&file_name(FileKind::Facts, 7, 2)),
            "the facts were rewritten"
        );
        assert!(
            !cache
                .names()
                .contains(&file_name(FileKind::ListeningState, 7, 2)),
            "the places were rewritten"
        );
        assert_eq!(cache.bytes(&facts_name), Some(held.clone()));
        assert_eq!(cache.bytes(&listening_name), Some(held));
    }
}

#[test]
fn a_note_of_a_taken_over_file_waits_for_the_write_and_is_then_written() {
    let cache = InMemoryCache::new();
    let other = InMemoryApp::new(7);
    let own = InMemoryApp::new(8);
    let files = [observed(1)];
    {
        let mut library = open(&cache, &other);
        look(&mut library, &files);
        library.record_measurement(&files[0], decision(0.25), None);
        assert!(library.flush_facts().failure.is_none());
    }
    let note = format!("takeover-{}", file_name(FileKind::Facts, 7, 1));
    let mut library = open(&cache, &own);
    look(&mut library, &files);
    library.take_over(&files).expect("lists");
    cache.fail_once(Fault::CreateTemp);
    assert!(library.flush_facts().failure.is_some());
    library.take_over(&files).expect("lists");
    assert_eq!(own.note(&note), None, "nothing is in the own file yet");
    assert!(library.flush_facts().failure.is_none());
    assert!(own.note(&note).is_some());
}

//! A folder whose files take no additions,
//! as on an rclone mount with its defaults:
//! the facts file is written anew beside the old one.

use super::test_folder::{
    Fault,
    InMemoryApp,
    InMemoryCache,
};
use super::*;
use crate::appended_records::parse_file_name;
use crate::decision::{
    Decision,
    DecisionKind,
};
use crate::facts_of_a_library::{
    FolderLook,
    ObservedFile,
};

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

fn measure(
    library: &mut MusicFolderLibrary,
    number: u64,
) {
    library.record_measurement(
        &observed(number),
        Decision {
            gain: 0.5,
            kind: DecisionKind::FullScanExact,
            measured_peak: 0.8,
            duration_secs: 120.0,
        },
        None,
    );
}

fn open(
    cache: &InMemoryCache,
    app: &InMemoryApp,
) -> MusicFolderLibrary {
    let mut library =
        MusicFolderLibrary::open(Box::new(cache.clone()), Box::new(app.clone()), identity())
            .expect("library opens")
            .0;
    library.apply_look(
        &FolderLook {
            opened_folder: Vec::new(),
            files: (1..=4).map(observed).collect(),
            ended_without_error: true,
        },
        10,
    );
    return library;
}

fn facts_files(cache: &InMemoryCache) -> Vec<String> {
    return cache
        .names()
        .into_iter()
        .filter(|name| return parse_file_name(std::ffi::OsStr::new(name)).is_some())
        .collect();
}

#[test]
fn a_folder_that_takes_no_additions_gets_the_file_written_anew() {
    // Once with a file already there, once with the first write of all.
    for file_is_there in [true, false] {
        let cache = InMemoryCache::new();
        let app = InMemoryApp::new(7);
        let mut library = open(&cache, &app);
        if file_is_there {
            assert!(library.flush_facts().failure.is_none());
        }
        cache.take_no_additions();
        measure(&mut library, 1);
        let first = library.flush_facts();
        assert!(
            first.failure.is_none(),
            "file there {file_is_there}: {:?}",
            first.failure.map(|failed| return failed.error)
        );
        assert_eq!(facts_files(&cache).len(), 1, "the older file went");
        assert_eq!(open(&cache, &app).levels().len(), 1);
        // Adding is not tried again: an armed addition fault stays unused.
        cache.fail_once(Fault::OpenAppend);
        measure(&mut library, 2);
        assert!(library.flush_facts().failure.is_none());
        cache.clear_faults();
        assert_eq!(open(&cache, &app).levels().len(), 2);
        assert_eq!(app.take_new_calls(), 0, "the own file stays known as own");
    }
}

#[test]
fn a_folder_that_takes_nothing_new_either_keeps_the_records_and_the_first_failure() {
    let cache = InMemoryCache::new();
    let app = InMemoryApp::new(7);
    let mut library = open(&cache, &app);
    assert!(library.flush_facts().failure.is_none());
    measure(&mut library, 1);
    cache.fail_with_enospc(Fault::AppendWrite);
    cache.fail_with_enospc(Fault::CreateTemp);
    let refused = library.flush_facts();
    let failure = refused.failure.expect("both ways failed");
    assert_eq!(failure.error.kind(), std::io::ErrorKind::StorageFull);
    assert_eq!(refused.kept.len(), 1);
    // The drive takes writes again: the file is added to as before, and nothing is left beside it.
    cache.clear_faults();
    assert!(library.flush_facts().failure.is_none());
    assert_eq!(facts_files(&cache).len(), 1);
    assert_eq!(open(&cache, &app).levels().len(), 1);
    assert_eq!(app.take_new_calls(), 0, "the own file stays known as own");
}

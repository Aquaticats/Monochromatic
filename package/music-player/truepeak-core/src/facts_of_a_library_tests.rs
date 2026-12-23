//! Unit tests for the library facts module.

/// Import the module's public types.
use super::{
    FolderLook,
    LibraryFacts,
    ObservedFile,
};
/// Import the shared facts identity builder.
use crate::appended_records::cache_identity_for_facts;

/// Return the build identity the tests measure with.
fn build_identity() -> crate::policy::CacheIdentity {
    return cache_identity_for_facts("desktop:symphonia-0.6+opus-rev-5598766+f32le");
}

#[test]
fn look_reports_new_and_adds_record() {
    let mut facts = LibraryFacts::new(build_identity());
    let look = FolderLook {
        opened_folder: Vec::new(),
        files: vec![ObservedFile {
            path: b"Album/01 Track.flac".to_vec(),
            size: 100,
            time_nanos: 1_700_000_000_123_456_789,
        }],
        ended_without_error: true,
    };
    let report = facts.apply_look(&look, 10);
    assert_eq!(report.new_files, vec![b"Album/01 Track.flac".to_vec()]);
    assert_eq!(report.records_to_add.len(), 1);
}

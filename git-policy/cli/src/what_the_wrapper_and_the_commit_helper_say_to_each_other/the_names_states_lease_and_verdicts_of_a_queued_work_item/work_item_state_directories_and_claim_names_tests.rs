//! Controls of one state directory's listing:
//! the names of the records standing in it,
//! and never the staging file a writer fills for one.

use super::*;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::{
    staging_beside,
    write_private_file_unsynced,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// What:
///  A state directory that holds one record and one staging file of it,
///  listed as the one record.
/// Why:
///   Every reader of a state directory takes each listed name for the id of a record of that state:
///  a claim renames the name it was given,
///  a drain reads it,
///  and a count of what is queued counts it.
///  A record is published by staging its bytes beside its own name and renaming them over it,
///  so a listing that runs while another command writes one meets that staging file.
///  Taken for a record it would be renamed away or read as the record it is not,
///  which leaves the writer publishing nothing and the state holding a record nothing wrote.
///  The staging file is made by the writer's own function,
///  so no name of that shape is typed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staged = stagingBeside(record);                    // held open, as its writer holds it
/// const names = entriesOldestFirst(work, PENDING);
/// expect(names.map(([name]) => name)).toEqual([recordName]);
/// ```
#[test]
fn a_state_directory_lists_a_record_and_never_the_staging_file_a_writer_fills() {
    let root: PathBuf = fixture("state-listing-staging-file");
    let work: PathBuf = root.join("work");
    let pending: PathBuf = state_directory(work.as_path(), PENDING);
    std::fs::create_dir_all(pending.as_path()).expect("the folder of the state a record waits in");
    let record_name: String = String::from("a-record-of-a-delete");
    let record: PathBuf = pending.join(record_name.as_str());
    write_private_file_unsynced(record.as_path(), b"a record\n").expect("the record");
    let staged: tempfile::NamedTempFile =
        staging_beside(record.as_path()).expect("the writer's staging file beside the record");
    let listed: Vec<String> = entries_oldest_first(work.as_path(), PENDING)
        .into_iter()
        .map(|(name, _modified)| return name)
        .collect();
    assert_eq!(
        listed,
        vec![record_name.clone()],
        "the folder holds one record and a staging file of it, so the listing names one: {listed:?}"
    );
    drop(staged);
    remove(root.as_path());
}

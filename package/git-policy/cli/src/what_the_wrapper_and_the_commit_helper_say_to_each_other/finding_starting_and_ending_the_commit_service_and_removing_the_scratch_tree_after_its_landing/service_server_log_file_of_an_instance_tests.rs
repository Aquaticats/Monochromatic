//! Controls of the file a service's output goes to:
//! its name,
//! beside the files of its instance.

use super::*;

/// What:
///  A folder of this control's own under the test fixtures.
/// Why:
///  Nothing here reads the home folder or a runtime folder of the machine that runs the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = join(fixtureRoot(), `service-log-${name}`);
/// ```
fn folder(name: &str) -> std::path::PathBuf {
    let root: std::path::PathBuf =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_root().join(format!("service-log-{name}"));
    std::fs::create_dir_all(&root).expect("fixture folder");
    return root;
}

/// What:
///  The file is named after the instance,
///  in the folder the caller gives.
/// Why:
///  Two worktrees' services write two files,
///  and the one a start that did not greet names is the one of the worktree the commit was for.
#[test]
fn the_file_is_named_after_the_instance() {
    let root: std::path::PathBuf = folder("path");
    assert_eq!(path(root.as_path(), "3f9a"), root.join("3f9a.log"));
    assert_ne!(
        path(root.as_path(), "3f9a"),
        path(root.as_path(), "4b0c"),
        "each instance has its own file"
    );
    assert!(
        path(root.as_path(), "3f9a").ends_with(format!("3f9a{LOG_ENDING}")),
        "the ending is the one the name says"
    );
}

/// What:
///  A service log at its size bound moves aside to a generation before the next line,
///  the line being written lands whole in the fresh file,
///  and a reader holding the old file keeps reading it.
/// Why:
///  Issue 7320 measured a service log of 493 MB;
///  the log now rotates at `ROTATE_AT_BYTES` with the wrapper's own appender and keeps its newest lines whole,
///  while a reader of the old file is not disturbed by the rotation.
#[test]
fn a_full_service_log_rotates_without_losing_the_line_or_a_reader() {
    use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::log_lines_appended_without_a_lock::ROTATE_AT_BYTES;
    use std::io::Read;
    use std::io::Seek;
    let root: std::path::PathBuf = folder("cap");
    let target: std::path::PathBuf = path(root.as_path(), "3f9a");
    let mut full: Vec<u8> = vec![b'x'; ROTATE_AT_BYTES as usize - 1];
    full.push(b'\n');
    std::fs::write(target.as_path(), full.as_slice()).expect("a full service log");
    let mut reader: std::fs::File = std::fs::File::open(target.as_path()).expect("a reader");
    let source: std::path::PathBuf = root.join("service-output");
    std::fs::write(source.as_path(), b"first whole line\nsecond whole line\n").expect("output");
    let output: std::fs::File = std::fs::File::open(source.as_path()).expect("the output");
    drain_the_service_output_into(output, target.as_path());
    let generation: std::path::PathBuf = std::path::PathBuf::from(format!("{}.1", target.display()));
    assert_eq!(
        std::fs::metadata(generation.as_path())
            .expect("a generation")
            .len(),
        ROTATE_AT_BYTES,
        "the full log moved aside whole"
    );
    assert_eq!(
        std::fs::read(target.as_path()).expect("the fresh log"),
        b"first whole line\nsecond whole line\n",
        "both lines landed whole in the newest file"
    );
    let mut seen: Vec<u8> = Vec::new();
    reader.rewind().expect("rewind the old file");
    reader.read_to_end(&mut seen).expect("read the old file");
    assert_eq!(seen.len(), ROTATE_AT_BYTES as usize, "a holding reader keeps its file");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

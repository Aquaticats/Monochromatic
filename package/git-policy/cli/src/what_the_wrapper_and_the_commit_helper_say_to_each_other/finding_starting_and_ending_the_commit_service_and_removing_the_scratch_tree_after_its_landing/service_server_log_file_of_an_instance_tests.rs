//! Controls of the file a service's output goes to:
//! its name,
//! the cap on its size,
//! and the last line a service that aborts leaves in it.

use super::*;

/// Tells a child that it is the process whose standard streams this control sends to its log.
const LOG_CHILD: &str = "CLI_GIT_SERVICE_LOG_CHILD";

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
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join(format!("service-log-{name}"));
    std::fs::create_dir_all(&root).expect("fixture folder");
    return root;
}

/// What:
///  The path libtest answers to for the test called `name` of this module.
/// Why:
///  A child that runs one test is named without the crate's first path segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exactTest = modulePath().replace(/^[^:]+::/, '') + '::' + name;
/// ```
fn test_path(name: &str) -> String {
    let module: &str = module_path!();
    let (_, rest) = module
        .split_once("::")
        .expect("module path has a crate name before the module");
    return format!("{rest}::{name}");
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
///  A service that aborts after writing a line leaves that line in the file the kernel already holds.
/// Why:
///  Issue 7320's log had to be bounded without losing what the service said last;
///  a pipe drained by a thread of the same process lost the lines it had read but not yet written when the process aborted.
#[test]
fn a_service_that_aborts_leaves_its_last_line_in_the_log() {
    if let Some(given) = std::env::var_os(LOG_CHILD) {
        let target: std::path::PathBuf = std::path::PathBuf::from(given);
        keep_standard_streams_in_the_capped_log(target.as_path()).expect("the log opens");
        println!("the last line before the abort");
        std::io::Write::flush(&mut std::io::stdout()).expect("the line reaches the file");
        std::process::abort();
    }
    let root: std::path::PathBuf = folder("abort");
    let target: std::path::PathBuf = path(root.as_path(), "3f9a");
    let environment: [(&str, &std::ffi::OsStr); 1] = [(LOG_CHILD, target.as_os_str())];
    let ended: std::process::Output =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::finished(
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
                exact_test: test_path("a_service_that_aborts_leaves_its_last_line_in_the_log").as_str(),
                environment: environment.as_slice(),
                ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
            },
        )
        .expect("the child ends within the deadline");
    assert!(!ended.status.success(), "the child ended by the abort");
    let logged: String =
        std::fs::read_to_string(target.as_path()).expect("the log the child wrote");
    assert!(
        logged.contains("the last line before the abort"),
        "the line written before the abort is in the log: {logged:?}"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A log that has reached `ROTATE_AT_BYTES` moves aside,
///  and the next line the service writes lands whole in the fresh file under the live name.
/// Why:
///  Issue 7320 measured a service log of 493 MB;
///  the log now moves aside at the bound every other log of the wrapper keeps,
///  and a reader holding the old file keeps reading it.
#[test]
fn a_full_service_log_moves_aside_and_the_next_line_lands_in_the_new_file() {
    use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::log_lines_appended_without_a_lock::ROTATE_AT_BYTES;
    use std::io::Write;
    if let Some(given) = std::env::var_os(LOG_CHILD) {
        let target: std::path::PathBuf = std::path::PathBuf::from(given);
        keep_standard_streams_in_the_capped_log(target.as_path()).expect("the log opens");
        let fill: Vec<u8> = vec![b'x'; ROTATE_AT_BYTES as usize];
        std::io::stdout()
            .write_all(fill.as_slice())
            .expect("the full log is written");
        std::io::stdout()
            .flush()
            .expect("the full log reaches the file");
        rotate_the_log_when_full();
        writeln!(std::io::stdout(), "the next line").expect("the next line is written");
        std::io::stdout()
            .flush()
            .expect("the next line reaches the file");
        std::process::exit(0);
    }
    let root: std::path::PathBuf = folder("cap");
    let target: std::path::PathBuf = path(root.as_path(), "3f9a");
    let environment: [(&str, &std::ffi::OsStr); 1] = [(LOG_CHILD, target.as_os_str())];
    let ended: std::process::Output =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::finished(
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
                exact_test: test_path("a_full_service_log_moves_aside_and_the_next_line_lands_in_the_new_file").as_str(),
                environment: environment.as_slice(),
                ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
            },
        )
        .expect("the child ends within the deadline");
    assert!(
        ended.status.success(),
        "the child wrote its lines and exited"
    );
    let generation: std::path::PathBuf =
        std::path::PathBuf::from(format!("{}.1", target.display()));
    assert_eq!(
        std::fs::metadata(generation.as_path())
            .expect("a generation")
            .len(),
        ROTATE_AT_BYTES,
        "the full log moved aside whole"
    );
    assert_eq!(
        std::fs::read(target.as_path()).expect("the fresh log"),
        b"the next line\n",
        "the line after the rotation landed whole in the newest file"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

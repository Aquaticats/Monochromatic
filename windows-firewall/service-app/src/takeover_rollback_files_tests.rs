//! Controls for restoring older files and deleting new leftovers from every state twice.

/// What:
///     `restore_binaries` and `restore_old_data_files` are the file restore steps rollback runs.
/// Why:
///     The controls drive real files in a throwaway folder and check what remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { restoreBinaries, restoreOldDataFiles } from './takeover_rollback_files.ts';
/// ```
use crate::takeover_files::{
    COMMAND_PROGRAM_FILE,
    NEW_SERVICE_STATE_FILE,
    OLD_LOGS_FOLDER,
    OLD_POLICY_BACKUP_FILE,
    OLD_WATCHES_FILE,
    POPUP_PROGRAM_FILE,
    SERVICE_PROGRAM_FILE,
    TAKEOVER_JOURNAL_FILE,
    TAKEOVER_REPORT_FILE,
    kept_older_name,
};
/// What:
///     `restore_binaries` and `restore_old_data_files` are the tested restore steps.
/// Why:
///     Each state starts with a real older installation and new takeover leftovers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { restoreBinaries, restoreOldDataFiles } from './takeover_rollback_files.ts';
/// ```
use crate::takeover_rollback_files::{
    remove_finished_journal,
    restore_binaries,
    restore_old_data_files,
};
/// What:
///     `BTreeMap` stores sorted relative file paths and their bytes for snapshot comparison.
/// Why:
///     Two restores must leave exactly the same files and contents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const snapshots: Map<string, Uint8Array> = new Map();
/// ```
use std::collections::BTreeMap;
/// What:
///     `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///     The controls create and walk throwaway program and data folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Makes a fresh throwaway program and data pair beside the test program.
fn test_folders(name: &str) -> (PathBuf, PathBuf) {
    let program: PathBuf = std::env::current_exe().expect("the test program has a path");
    let parent: &Path = program.parent().expect("a program is inside a folder");
    let root: PathBuf = parent
        .join("test-files")
        .join("service-app-rollback-files")
        .join(name);
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("the old test folder is removed");
    }
    let programs: PathBuf = root.join("programs");
    let data: PathBuf = root.join("data");
    std::fs::create_dir_all(&programs).expect("the program folder is made");
    std::fs::create_dir_all(&data).expect("the data folder is made");
    return (programs, data);
}

fn write_file(
    folder: &Path,
    name: &str,
    bytes: &[u8],
) {
    std::fs::write(folder.join(name), bytes).expect("a test file is written");
}

fn snapshot_folder(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut result: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    collect_files(folder, Path::new(""), &mut result);
    return result;
}

fn collect_files(
    folder: &Path,
    prefix: &Path,
    result: &mut BTreeMap<String, Vec<u8>>,
) {
    for entry_result in std::fs::read_dir(folder).expect("a folder is readable") {
        let entry = entry_result.expect("a folder entry is readable");
        let name = entry.file_name();
        let relative: PathBuf = prefix.join(name);
        let path: PathBuf = entry.path();
        if path.is_dir() {
            collect_files(path.as_path(), relative.as_path(), result);
        } else {
            let bytes: Vec<u8> = std::fs::read(path.as_path()).expect("a test file is readable");
            // Windows puts a backslash between folder and file, and the expected names have a slash.
            let name_with_slashes: String = relative.to_string_lossy().replace('\\', "/");
            result.insert(name_with_slashes, bytes);
        }
    }
}

fn write_older_install(
    programs: &Path,
    data: &Path,
) {
    write_file(programs, SERVICE_PROGRAM_FILE, b"old-svc");
    write_file(programs, COMMAND_PROGRAM_FILE, b"old-exe");
    write_file(data, OLD_WATCHES_FILE, b"old-watches");
    write_file(data, OLD_POLICY_BACKUP_FILE, b"old-policy");
    std::fs::create_dir_all(data.join(OLD_LOGS_FOLDER)).expect("the logs folder is made");
    write_file(&data.join(OLD_LOGS_FOLDER), "old.log", b"old-log");
    write_file(data, TAKEOVER_JOURNAL_FILE, b"journal");
}

fn expected_after_rollback() -> BTreeMap<String, Vec<u8>> {
    let mut expected: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    expected.insert(
        format!("programs/{SERVICE_PROGRAM_FILE}"),
        b"old-svc".to_vec(),
    );
    expected.insert(
        format!("programs/{COMMAND_PROGRAM_FILE}"),
        b"old-exe".to_vec(),
    );
    expected.insert(format!("data/{OLD_WATCHES_FILE}"), b"old-watches".to_vec());
    expected.insert(
        format!("data/{OLD_POLICY_BACKUP_FILE}"),
        b"old-policy".to_vec(),
    );
    expected.insert(
        format!("data/{OLD_LOGS_FOLDER}/old.log"),
        b"old-log".to_vec(),
    );
    expected.insert(format!("data/{TAKEOVER_JOURNAL_FILE}"), b"journal".to_vec());
    return expected;
}

fn snapshot_both(
    programs: &Path,
    data: &Path,
) -> BTreeMap<String, Vec<u8>> {
    let mut combined: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (path, bytes) in snapshot_folder(programs) {
        combined.insert(format!("programs/{path}"), bytes);
    }
    for (path, bytes) in snapshot_folder(data) {
        combined.insert(format!("data/{path}"), bytes);
    }
    return combined;
}

fn write_new_prepared(data: &Path) {
    write_file(data, NEW_SERVICE_STATE_FILE, b"new-state");
    write_file(data, TAKEOVER_REPORT_FILE, b"new-report");
}

fn write_staged_programs(programs: &Path) {
    write_file(programs, &format!("{SERVICE_PROGRAM_FILE}.new"), b"new-svc");
    write_file(programs, &format!("{COMMAND_PROGRAM_FILE}.new"), b"new-exe");
    write_file(programs, &format!("{POPUP_PROGRAM_FILE}.new"), b"new-popup");
}

fn write_swapped_programs(programs: &Path) {
    std::fs::rename(
        programs.join(SERVICE_PROGRAM_FILE),
        programs.join(kept_older_name(SERVICE_PROGRAM_FILE)),
    )
    .expect("the old service is kept");
    std::fs::rename(
        programs.join(COMMAND_PROGRAM_FILE),
        programs.join(kept_older_name(COMMAND_PROGRAM_FILE)),
    )
    .expect("the old command is kept");
    write_file(programs, SERVICE_PROGRAM_FILE, b"new-svc");
    write_file(programs, COMMAND_PROGRAM_FILE, b"new-exe");
    write_file(programs, POPUP_PROGRAM_FILE, b"new-popup");
}

fn write_kept_old_data(data: &Path) {
    std::fs::rename(
        data.join(OLD_WATCHES_FILE),
        data.join(kept_older_name(OLD_WATCHES_FILE)),
    )
    .expect("the old watches are kept");
    std::fs::rename(
        data.join(OLD_POLICY_BACKUP_FILE),
        data.join(kept_older_name(OLD_POLICY_BACKUP_FILE)),
    )
    .expect("the old policy backup is kept");
    std::fs::rename(
        data.join(OLD_LOGS_FOLDER),
        data.join(kept_older_name(OLD_LOGS_FOLDER)),
    )
    .expect("the old logs are kept");
}

fn write_old_rollback_leftovers(
    programs: &Path,
    data: &Path,
) {
    write_file(
        programs,
        &format!("{SERVICE_PROGRAM_FILE}.new-wfwc"),
        b"aside",
    );
    write_file(programs, &format!("{SERVICE_PROGRAM_FILE}.new"), b"staged");
    write_file(programs, "wfwc.layout.new-wfwc", b"marker-aside");
    write_file(data, "service-state.json.new-wfwc", b"state-aside");
    write_file(data, "takeover-report.json.new-wfwc", b"report-aside");
}

fn set_up_phase(
    programs: &Path,
    data: &Path,
    phase: usize,
) {
    write_older_install(programs, data);
    if phase >= 1 {
        write_new_prepared(data);
    }
    if phase >= 2 {
        write_staged_programs(programs);
    }
    if phase >= 4 {
        write_swapped_programs(programs);
    }
    if phase >= 6 {
        write_kept_old_data(data);
    }
    if phase >= 7 {
        write_file(programs, "wfwc.layout", b"taking-over");
    }
    if phase >= 8 {
        write_old_rollback_leftovers(programs, data);
    }
}

/// Each phase restores twice to the same older installation with only the journal left.
#[test]
fn rollback_from_every_phase_twice_ends_the_same() {
    for phase in 0..=8 {
        let (programs, data): (PathBuf, PathBuf) = test_folders(&format!("phase-{phase}"));
        set_up_phase(programs.as_path(), data.as_path(), phase);
        let expected: BTreeMap<String, Vec<u8>> = expected_after_rollback();
        for run in 0..2 {
            restore_old_data_files(data.as_path()).expect("the old data files are restored");
            restore_binaries(programs.as_path(), true, true, false)
                .expect("the old programs are restored");
            assert_eq!(
                snapshot_both(programs.as_path(), data.as_path()),
                expected,
                "phase {phase} after run {run} left different files"
            );
        }
        let root: &Path = programs.parent().expect("the test root exists");
        std::fs::remove_dir_all(root).expect("the test folder is removed");
    }
}

/// A leftover that cannot be deleted because it is open does not fail going back.
#[test]
fn undeletable_leftovers_do_not_fail_going_back() {
    let (programs, data): (PathBuf, PathBuf) = test_folders("open-leftovers");
    write_older_install(programs.as_path(), data.as_path());
    write_new_prepared(data.as_path());
    write_swapped_programs(programs.as_path());
    std::fs::remove_file(programs.join(POPUP_PROGRAM_FILE))
        .expect("the new popup file is removed before blocking its path");
    std::fs::create_dir(programs.join(POPUP_PROGRAM_FILE))
        .expect("the popup path refuses deletion as an open file would");
    std::fs::create_dir(programs.join("wfwc.layout.new-wfwc"))
        .expect("the marker leftover refuses deletion");
    std::fs::create_dir(data.join("service-state.json.new-wfwc"))
        .expect("the state leftover refuses deletion");
    restore_old_data_files(data.as_path()).expect("old data files come back despite leftovers");
    restore_binaries(programs.as_path(), true, true, false)
        .expect("old programs come back despite leftovers");
    assert_eq!(
        std::fs::read(programs.join(SERVICE_PROGRAM_FILE)).expect("old service read"),
        b"old-svc"
    );
    assert_eq!(
        std::fs::read(programs.join(COMMAND_PROGRAM_FILE)).expect("old command read"),
        b"old-exe"
    );
    assert!(!data.join(NEW_SERVICE_STATE_FILE).exists());
    assert!(!data.join(TAKEOVER_REPORT_FILE).exists());
    assert!(data.join(TAKEOVER_JOURNAL_FILE).exists());
    let root: &Path = programs.parent().expect("the test root exists");
    std::fs::remove_dir_all(root).expect("the test folder is removed");
}

/// A finished rollback deletes the journal so the data folder holds what it held before.
#[test]
fn finished_rollback_removes_the_journal() {
    let (programs, data): (PathBuf, PathBuf) = test_folders("finished-journal");
    let journal_path: PathBuf = data.join(TAKEOVER_JOURNAL_FILE);
    std::fs::write(journal_path.as_path(), b"journal").expect("journal is written");
    remove_finished_journal(journal_path.as_path());
    assert!(!journal_path.exists());
    remove_finished_journal(journal_path.as_path());
    assert!(!journal_path.exists());
    let root: &Path = programs.parent().expect("the test root exists");
    std::fs::remove_dir_all(root).expect("the test folder is removed");
}

/// An older popup that existed before is restored once and kept on the second rollback.
#[test]
fn older_popup_is_kept_across_repeated_rollbacks() {
    let (programs, data): (PathBuf, PathBuf) = test_folders("old-popup");
    write_older_install(programs.as_path(), data.as_path());
    write_file(
        programs.as_path(),
        kept_older_name(POPUP_PROGRAM_FILE).as_str(),
        b"old-popup",
    );
    write_new_prepared(data.as_path());
    write_swapped_programs(programs.as_path());
    for _ in 0..2 {
        restore_old_data_files(data.as_path()).expect("old data files are restored");
        restore_binaries(programs.as_path(), true, true, true)
            .expect("old programs and popup are restored");
        assert_eq!(
            std::fs::read(programs.join(POPUP_PROGRAM_FILE)).expect("old popup read"),
            b"old-popup"
        );
    }
    let root: &Path = programs.parent().expect("the test root exists");
    std::fs::remove_dir_all(root).expect("the test folder is removed");
}

/// The older program comes back also while the new one is still running,
/// and what is left of the new one goes with the next going back.
#[cfg(windows)]
#[test]
fn the_older_program_comes_back_while_the_new_one_still_runs() {
    let (programs, data): (PathBuf, PathBuf) = test_folders("running-program");
    write_older_install(programs.as_path(), data.as_path());
    write_swapped_programs(programs.as_path());
    let active: PathBuf = programs.join(SERVICE_PROGRAM_FILE);
    let system: PathBuf =
        PathBuf::from(std::env::var_os("SystemRoot").expect("Windows names its folder"));
    std::fs::copy(system.join("System32").join("ping.exe"), active.as_path())
        .expect("a program that runs for a while is copied");
    let mut running = std::process::Command::new(active.as_path())
        .args(["-n", "60", "127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("the copied program starts");
    assert!(
        std::fs::remove_file(active.as_path()).is_err(),
        "Windows refuses to delete a running program"
    );
    let first = restore_binaries(programs.as_path(), true, true, false);
    let old_bytes = std::fs::read(active.as_path());
    running.kill().expect("the program is ended");
    let _ = running.wait().expect("the program has ended");
    first.expect("the older program comes back");
    assert_eq!(old_bytes.expect("the older program is there"), b"old-svc");
    restore_binaries(programs.as_path(), true, true, false)
        .expect("going back again changes nothing");
    let left: Vec<String> = std::fs::read_dir(programs.as_path())
        .expect("the program folder is read")
        .map(|entry| {
            return entry
                .expect("an entry is read")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
        .filter(|name| return name.ends_with(".new-wfwc"))
        .collect();
    assert!(left.is_empty(), "{left:?}");
    let root: &Path = programs.parent().expect("the test root exists");
    std::fs::remove_dir_all(root).expect("the test folder is removed");
}

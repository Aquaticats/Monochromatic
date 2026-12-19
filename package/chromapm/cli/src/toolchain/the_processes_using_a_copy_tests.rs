//! What:
//! Unit tests of the read that says which running processes of this account execute or map a copy,
//! and the fake process table every control of that read and of the install removals uses.
//! Why:
//! A control must judge a table it wrote itself,
//! never whichever processes this workstation happens to be running,
//! and this module holds both the table the controls write and the tests of the scan over it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-processes-using-a-copy-tests.ts
//! class AProcessTable { executing(pid, program); mapping(pid, paths); unreadableMaps(pid); ... }
//! test('the scan counts one process that executes a copy and one that maps it');
//! ```

/// Imports `fs` from `std`,
/// which creates the fake process table and its process entries.
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the guard that arms the table for this test thread,
/// and clears it when the table drops.
use super::the_processes_using_a_copy::{
    AProcessTableGuardForThisTestThread,
    read_the_process_table_as,
};
/// Imports the scan under test.
use super::the_processes_using_a_copy::{
    ProcessesUsingCopies,
    processes_still_using_it,
    the_line_about_processes_this_run_cannot_read,
};

/// What:
/// A process table a control owns,
/// armed for its test thread until the value drops.
/// Why:
/// The install removals read the armed table instead of the workstation's,
/// and the control writes the processes it wants the scan to see into this folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AProcessTable {
///   constructor(parent: string)
///   executing(pid: number, program: string): void
///   mapping(pid: number, paths: string[]): void
///   unreadableMaps(pid: number): void
///   unreadableExe(pid: number): void
///   remove(pid: number): void
/// }
/// ```
pub(in crate::toolchain) struct AProcessTable {
    /// The folder the scan reads as this account's process table.
    directory: PathBuf,
    /// Clears the armed table when this value drops.
    _guard: AProcessTableGuardForThisTestThread,
}

/// The methods of `AProcessTable`.
impl AProcessTable {
    /// What:
    /// Makes an empty process table inside `parent` and arms it for this test thread.
    /// Why:
    /// An empty table names no process,
    /// so an install removal reads a copy as held by nothing unless a control writes
    /// a process into it.
    pub(in crate::toolchain) fn a_process_table_in(parent: &Path) -> AProcessTable {
        let directory: PathBuf = parent.join("a-process-table-the-control-owns");
        fs::create_dir_all(&directory).expect("make the fake process table");
        let guard: AProcessTableGuardForThisTestThread = read_the_process_table_as(&directory);
        return AProcessTable {
            directory,
            _guard: guard,
        };
    }

    /// The folder this table sits in.
    pub(in crate::toolchain) fn path(&self) -> &Path {
        return &self.directory;
    }

    /// What:
    /// Writes one process of this account that executes `program`.
    /// Why:
    /// The executable link is one of the two reads the scan makes,
    /// and a copy named there must be kept.
    pub(in crate::toolchain) fn a_process_executing(
        &self,
        pid: u32,
        program: &Path,
    ) {
        let process: PathBuf = self.a_process_directory_without_records(pid);
        std::os::unix::fs::symlink(program, process.join("exe")).expect("point exe at the program");
        fs::write(process.join("maps"), "").expect("write an empty map table");
    }

    /// What:
    /// Writes one process of this account whose executable is outside every copy and which maps `mapped`.
    /// Why:
    /// A mapped file is the other read the scan makes,
    /// and a copy named there alone must be kept through that path.
    pub(in crate::toolchain) fn a_process_mapping(
        &self,
        pid: u32,
        mapped: &[&Path],
    ) {
        let process: PathBuf = self.a_process_directory_without_records(pid);
        let outside: PathBuf = self.directory.join("a-program-outside-every-copy");
        std::os::unix::fs::symlink(&outside, process.join("exe"))
            .expect("point exe outside every copy");
        let mut text: String = String::new();
        for (index, path) in mapped.iter().enumerate() {
            text.push_str(&format!(
                "00400000-00401000 r-xp 00000000 08:01 {} {}",
                index,
                path.to_str().expect("a UTF-8 fixture path")
            ));
            text.push('\n');
        }
        fs::write(process.join("maps"), text).expect("write the process's map table");
    }

    /// What:
    /// Writes one process of this account whose map table cannot be read.
    /// Why:
    /// The scan skips such a process and names its number,
    /// and a directory where the map table belongs is refused by the file system.
    pub(in crate::toolchain) fn a_process_whose_maps_cannot_be_read(
        &self,
        pid: u32,
    ) {
        let process: PathBuf = self.a_process_directory_without_records(pid);
        let outside: PathBuf = self.directory.join("a-program-outside-every-copy");
        std::os::unix::fs::symlink(&outside, process.join("exe"))
            .expect("point exe outside every copy");
        fs::create_dir(process.join("maps")).expect("make the map table unreadable");
    }

    /// What:
    /// Writes one process of this account whose executable link cannot be read.
    /// Why:
    /// The scan skips such a process as well and names its number,
    /// and a directory where the executable link belongs is refused by the file system.
    pub(in crate::toolchain) fn a_process_whose_exe_cannot_be_read(
        &self,
        pid: u32,
    ) {
        let process: PathBuf = self.a_process_directory_without_records(pid);
        fs::create_dir(process.join("exe")).expect("make the executable record unreadable");
        fs::write(process.join("maps"), "").expect("write an empty map table");
    }

    /// What:
    /// Removes one process from this table,
    /// so a later install sees it gone.
    /// Why:
    /// The controls prove that a later install removes the copy once nothing runs from it.
    pub(in crate::toolchain) fn remove_the_process(
        &self,
        pid: u32,
    ) {
        fs::remove_dir_all(self.directory.join(pid.to_string()))
            .expect("remove the process from the fake table");
    }

    /// Makes the process's own directory,
    /// which starts with no records inside it.
    fn a_process_directory_without_records(
        &self,
        pid: u32,
    ) -> PathBuf {
        let process: PathBuf = self.directory.join(pid.to_string());
        fs::create_dir_all(&process).expect("make the process entry");
        return process;
    }
}

#[test]
fn the_scan_keeps_a_copy_executed_by_one_process_and_mapped_by_another() {
    // What: a disposable folder holding a copy path the fake processes name.
    // Why: the scan judges paths against the copy it is asked about, so the fixture must be its own.
    let fixture = crate::test_scratch::scratch();
    let copy: PathBuf = fixture.path().join("node").join("26.15.1");
    let program: PathBuf = copy.join("bin").join("node");
    let mapped: PathBuf = copy.join("lib").join("libnode.so");
    let table = AProcessTable::a_process_table_in(fixture.path());
    // Control: the copy is held by nothing before the table names a process.
    let before = ProcessesUsingCopies::read();
    assert_eq!(
        before.count_holding(&copy),
        0,
        "an empty table holds nothing"
    );
    // What: one process executes the copy and one other maps a file inside it.
    // Why: both reads are what the rule is made of, and one count names both processes.
    table.a_process_executing(101, &program);
    table.a_process_mapping(102, &[mapped.as_path()]);
    let scanned = ProcessesUsingCopies::read();
    assert_eq!(
        scanned.count_holding(&copy),
        2,
        "one process executes the copy and one maps it"
    );
    assert_eq!(
        scanned.count_holding(&fixture.path().join("another-copy")),
        0,
        "a copy no process names is held by nothing"
    );
}

#[test]
fn one_process_that_both_executes_and_maps_a_copy_is_counted_once() {
    let fixture = crate::test_scratch::scratch();
    let copy: PathBuf = fixture.path().join("node");
    let program: PathBuf = copy.join("bin").join("node");
    let table = AProcessTable::a_process_table_in(fixture.path());
    let process = table.path().join("201");
    fs::create_dir_all(&process).expect("make the process entry");
    std::os::unix::fs::symlink(&program, process.join("exe")).expect("point exe at the copy");
    fs::write(
        process.join("maps"),
        format!(
            "00400000-00401000 r-xp 00000000 08:01 0 {}",
            program.to_str().expect("a UTF-8 fixture path")
        ),
    )
    .expect("write a map table naming the same copy");
    let scanned = ProcessesUsingCopies::read();
    assert_eq!(
        scanned.count_holding(&copy),
        1,
        "one process is one holder however many of its paths name the copy"
    );
}

#[test]
fn a_process_whose_record_cannot_be_read_is_skipped_and_named_and_the_copy_goes() {
    let fixture = crate::test_scratch::scratch();
    let copy: PathBuf = fixture.path().join("node");
    let table = AProcessTable::a_process_table_in(fixture.path());
    table.a_process_whose_exe_cannot_be_read(301);
    table.a_process_whose_maps_cannot_be_read(302);
    let scanned = ProcessesUsingCopies::read();
    assert_eq!(scanned.unreadable_pids(), [301, 302]);
    assert_eq!(
        scanned.count_holding(&copy),
        0,
        "a process whose record could not be read was skipped"
    );
    let line: String = the_line_about_processes_this_run_cannot_read(&scanned)
        .expect("the line names the skipped processes");
    assert!(line.contains("301, 302"), "the line names which: {line}");
    assert!(line.contains("could not read"), "{line}");
    assert_eq!(
        processes_still_using_it(2),
        "2 running processes still execute or map it"
    );
    assert_eq!(
        processes_still_using_it(1),
        "1 running process still executes or maps it"
    );
}

#[test]
fn a_map_table_that_cannot_be_listed_is_named_and_the_scan_holds_nothing() {
    let fixture = crate::test_scratch::scratch();
    let copy: PathBuf = fixture.path().join("node");
    let missing: PathBuf = fixture.path().join("a-table-that-is-not-there");
    let _guard = read_the_process_table_as(&missing);
    let scanned = ProcessesUsingCopies::read();
    assert_eq!(scanned.count_holding(&copy), 0);
    assert!(scanned.table_problem().is_some(), "{scanned:?}");
    let line: String = the_line_about_processes_this_run_cannot_read(&scanned)
        .expect("the line names the table it could not list");
    assert!(
        line.contains("a-table-that-is-not-there"),
        "the line names the table: {line}"
    );
}

#[test]
fn a_mapped_path_with_spaces_and_the_deleted_suffix_still_names_the_copy() {
    let fixture = crate::test_scratch::scratch();
    let copy: PathBuf = fixture.path().join("a tool folder");
    let mapped: PathBuf = copy.join("lib").join("a mapped file.so");
    let table = AProcessTable::a_process_table_in(fixture.path());
    let process = table.path().join("401");
    fs::create_dir_all(&process).expect("make the process entry");
    let outside: PathBuf = table.path().join("a-program-outside-every-copy");
    std::os::unix::fs::symlink(&outside, process.join("exe")).expect("point exe outside the copy");
    let deleted: String = format!("{} (deleted)", mapped.to_str().expect("UTF-8"));
    fs::write(
        process.join("maps"),
        format!("00400000-00401000 r-xp 00000000 08:01 0 {deleted}\n"),
    )
    .expect("write a map line with spaces and the deleted suffix");
    let scanned = ProcessesUsingCopies::read();
    assert_eq!(scanned.count_holding(&copy), 1);
}

#[test]
fn a_non_numeric_table_entry_names_no_process() {
    let fixture = crate::test_scratch::scratch();
    let table = AProcessTable::a_process_table_in(fixture.path());
    fs::write(table.path().join("uptime"), "123").expect("write a table entry that is no process");
    let scanned = ProcessesUsingCopies::read();
    assert_eq!(scanned.unreadable_pids(), [] as [u32; 0]);
    assert!(scanned.table_problem().is_none());
    assert!(the_line_about_processes_this_run_cannot_read(&scanned).is_none());
}

//! What:
//!  The controls of the words a holder is named in:
//!  the process number a scan task path names,
//!  the program and start time read from a fixture `/proc`,
//!  a process that has ended,
//!  and a program name that tries to rewrite the line.
//! Why:
//!  A person acts on the holder line,
//!  so the program,
//!  the process number and the start time must be named,
//!  an ended or unreadable process must be said plainly,
//!  and a program name another program chose must not rewrite the line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theProcessNumberOfAScanTask('/proc/1234/task/1235')).toBe(1234);
//! expect(theHolderLineForAReport(...)).toContain('process 4242 (catatonit), which has run since');
//! ```

use super::{
    the_holder_line_for_a_report,
    the_process_number_of_a_scan_task,
    the_process_words_for_a_process_number,
    the_process_words_for_a_scan_task,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::STARTED_FIELD;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The kernel's own `/proc/<pid>/stat` record for one fixture process,
///  written in the field order `parse_linux_stat` reads.
/// Why:
///  A fixture process has no kernel behind it,
///  so its record is built the way the kernel prints one,
///  with the start tick at the field `STARTED_FIELD` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stat = `4242 (${command}) S 1 777 777 0 ... 987\n`;
/// ```
fn a_stat_record(
    command: &str,
    started: u64,
) -> String {
    let mut fields: Vec<String> = vec![String::from("S")];
    fields.push(String::from("1"));
    fields.push(String::from("777"));
    fields.push(String::from("777"));
    for _filler in 0..(STARTED_FIELD - 4) {
        fields.push(String::from("0"));
    }
    fields.push(started.to_string());
    return format!("4242 ({command}) {}\n", fields.join(" "));
}

/// What:
///  One fixture `/proc` root with one process's comm and stat records and an uptime.
/// Why:
///  The reader takes everything from the tree it is handed,
///  so a control reads no live process of this machine and states its own start ticks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proc = fixtureRoot.join('proc');
/// await writeFile(`${proc}/4242/comm`, 'catatonit\n');
/// await writeFile(`${proc}/4242/stat`, aStatRecord('catatonit', 987));
/// await writeFile(`${proc}/uptime`, '100.00 0.00\n');
/// ```
fn a_proc_tree(
    name: &str,
    program: &str,
) -> PathBuf {
    let root: PathBuf = fixture(name);
    let proc: PathBuf = root.join("proc");
    let process: PathBuf = proc.join("4242");
    std::fs::create_dir_all(process.as_path()).expect("the fixture process folder is made");
    std::fs::write(process.join("comm"), format!("{program}\n").as_bytes())
        .expect("the fixture comm is written");
    std::fs::write(process.join("stat"), a_stat_record(program, 987).as_bytes())
        .expect("the fixture stat is written");
    std::fs::write(proc.join("uptime"), b"100.00 0.00\n").expect("the fixture uptime is written");
    return proc;
}

/// The tree is removed however the control ends or fails.
fn remove_tree(proc: &Path) {
    let root: &Path = proc
        .parent()
        .expect("the fixture root is above the proc folder");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root);
}

/// What:
///  A task path names the process before `task`,
///  not its thread.
/// Why:
///  The kernel lists threads under `/proc/<pid>/task/<tid>`,
///  and the program and start time belong to the process number.
#[test]
fn a_task_path_names_the_process_before_task() {
    assert_eq!(
        the_process_number_of_a_scan_task(Path::new("/proc/1234/task/1235")),
        Some(1234)
    );
    assert_eq!(
        the_process_number_of_a_scan_task(Path::new("/proc/1234")),
        Some(1234)
    );
    assert_eq!(
        the_process_number_of_a_scan_task(Path::new("/proc/not-a-number/task/not-a-number")),
        None
    );
}

/// What:
///  A live process's holder line names its program,
///  its process number and when it started.
/// Why:
///  A person releases the holder by its program and checks the start time against a reused number.
#[test]
fn a_holder_line_names_the_program_process_number_and_start_time() {
    let proc: PathBuf = a_proc_tree("holder-words-live", "catatonit");
    let words: String = the_process_words_for_a_process_number(4242, proc.as_path());
    assert!(words.contains("process 4242"), "{words}");
    assert!(words.contains("(catatonit)"), "{words}");
    assert!(words.contains("has run since"), "{words}");
    let line: String = the_holder_line_for_a_report(
        "mnt:[4026532001]",
        Path::new("/proc/4242/task/4242"),
        41,
        Path::new("/srv/holder"),
        proc.as_path(),
    );
    assert!(line.contains("namespace mnt:[4026532001]"), "{line}");
    assert!(line.contains("/srv/holder"), "{line}");
    assert!(line.contains("mount 41"), "{line}");
    assert!(line.contains("process 4242 (catatonit)"), "{line}");
    assert!(line.contains("has run since"), "{line}");
    remove_tree(proc.as_path());
}

/// What:
///  A process that has ended since the scan is named with its number and said to have ended.
/// Why:
///  The program and start time can no longer be read,
///  and the holder line says so instead of claiming a start time or dropping the holder.
#[test]
fn an_ended_process_says_its_program_and_start_time_are_unknown() {
    let root: PathBuf = fixture("holder-words-ended");
    let proc: PathBuf = root.join("proc");
    std::fs::create_dir_all(proc.as_path()).expect("the fixture proc root is made");
    let words: String = the_process_words_for_a_process_number(4242, proc.as_path());
    assert!(words.contains("process 4242"), "{words}");
    assert!(words.contains("program unknown"), "{words}");
    assert!(words.contains("has ended since the scan"), "{words}");
    assert!(words.contains("start time is unknown"), "{words}");
    remove_tree(proc.as_path());
}

/// What:
///  A program name that holds a parenthesis and an escape cannot rewrite the holder line.
/// Why:
///  The name comes from `/proc/<pid>/comm`,
///  which the program itself chose,
///  and the line is shown to a person on a terminal.
#[test]
fn a_program_name_cannot_rewrite_the_holder_line() {
    let proc: PathBuf = a_proc_tree("holder-words-escape", "x) FORGED\u{1b}[2K");
    let words: String = the_process_words_for_a_process_number(4242, proc.as_path());
    assert!(words.contains("(x\\) FORGED"), "{words}");
    assert!(!words.contains('\u{1b}'), "{words}");
    assert!(!words.contains('\n'), "{words}");
    remove_tree(proc.as_path());
}

/// What:
///  A process names its program from the stat record and its start time from the boot time
///  when the profile refuses the comm file and the uptime file.
/// Why:
///  The `git` profile may read a confined process's stat record and `/proc/stat`
///  but not its comm file or `/proc/uptime`;
///  the holder line still names the program and the time it started.
#[test]
fn a_process_names_its_program_and_start_without_comm_or_uptime() {
    let root: PathBuf = fixture("holder-words-fallback");
    let proc: PathBuf = root.join("proc");
    let process: PathBuf = proc.join("4242");
    std::fs::create_dir_all(process.as_path()).expect("the fixture process folder is made");
    std::fs::write(process.join("stat"), a_stat_record("ffmpeg", 987))
        .expect("the fixture stat is written");
    std::fs::write(proc.join("stat"), "cpu  1 0 1 0\nbtime 1700000000\n")
        .expect("the fixture boot time is written");
    let words: String = the_process_words_for_a_process_number(4242, proc.as_path());
    assert!(words.contains("process 4242 (ffmpeg)"), "{words}");
    assert!(words.contains("has run since"), "{words}");
    remove_tree(proc.as_path());
}

/// What:
///  The process words of a scan task path read the process before `task`.
/// Why:
///  A holder row keeps a thread path,
///  and the words name the process that thread belongs to.
#[test]
fn a_scan_task_path_reads_the_process_it_names() {
    let proc: PathBuf = a_proc_tree("holder-words-task", "catatonit");
    let words: String =
        the_process_words_for_a_scan_task(Path::new("/proc/4242/task/4243"), proc.as_path());
    assert!(words.contains("process 4242"), "{words}");
    assert!(words.contains("(catatonit)"), "{words}");
    remove_tree(proc.as_path());
}

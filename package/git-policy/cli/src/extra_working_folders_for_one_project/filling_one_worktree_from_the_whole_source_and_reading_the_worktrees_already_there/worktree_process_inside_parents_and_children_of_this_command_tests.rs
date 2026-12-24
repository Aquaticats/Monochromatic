//! What:
//!  Controls for which command lines that name a worktree belong to the command removing it.
//! Why:
//!  A removal must not be refused by the programs that were given the path in order to start it,
//!  nor go through under a program that works there,
//!  and both are told apart by parents a control writes itself in a process table of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(processWorkingInside(worktree, table, own)).toBe(undefined);
//! ```

use super::{
    is_part_of_this_command,
    record_of,
    the_programs_that_led_to,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside::process_working_inside_from;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside_answers::WorkingProcesses;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// The number this control gives the command that removes the worktree.
const THE_COMMAND: u32 = 300;

/// A worktree,
/// its Git directory and an empty process table.
fn a_scene(name: &str) -> (PathBuf, PathBuf) {
    let worktree: PathBuf = fixture(format!("process-parents-{name}").as_str());
    let table: PathBuf = fixture(format!("process-parents-table-{name}").as_str()).join("proc");
    std::fs::create_dir_all(worktree.join(".git").as_path()).expect("the Git directory");
    std::fs::create_dir_all(table.as_path()).expect("a process table");
    return (worktree, table);
}

/// Writes the record the kernel keeps of one process:
/// its parent and its start.
fn a_record(
    table: &Path,
    pid: u32,
    parent: u32,
    started: u64,
) {
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    std::fs::write(
        entry.join("stat").as_path(),
        format!("{pid} (a b) S {parent} 1 1 0 0 0 0 0 0 0 0 0 0 0 20 0 1 0 {started} 0\n"),
    )
    .expect("a process record");
}

/// A process whose working folder the kernel refuses and whose command line names the worktree.
fn a_hidden_process_naming(
    table: &Path,
    pid: u32,
    parent: u32,
    started: u64,
    worktree: &Path,
) {
    a_record(table, pid, parent, started);
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::write(entry.join("cwd").as_path(), b"refused").expect("a refused working folder");
    std::fs::write(
        entry.join("cmdline").as_path(),
        format!("a-program\0{}\0", worktree.display()),
    )
    .expect("a command line");
}

/// A process whose working folder reads as `working` and whose command line names the worktree.
fn a_readable_process_naming(
    table: &Path,
    pid: u32,
    parent: u32,
    working: &Path,
    worktree: &Path,
) {
    a_record(table, pid, parent, u64::from(pid));
    let entry: PathBuf = table.join(pid.to_string());
    std::os::unix::fs::symlink(working, entry.join("cwd")).expect("a working folder");
    std::fs::write(
        entry.join("cmdline").as_path(),
        format!("a-program\0{}\0", worktree.display()),
    )
    .expect("a command line");
}

/// The numbers of the processes that keep the worktree when the command numbered `THE_COMMAND` asks.
fn kept_by(
    worktree: &Path,
    table: &Path,
    listed: &[u32],
) -> Vec<u32> {
    let entries: Vec<Result<PathBuf, String>> = listed
        .iter()
        .map(|pid| return Ok(table.join(pid.to_string())))
        .collect();
    let found: Option<WorkingProcesses> = process_working_inside_from(
        worktree,
        worktree.join(".git").as_path(),
        table,
        THE_COMMAND,
        entries,
    )
    .expect("a listing without an error");
    let mut numbers: Vec<u32> = Vec::new();
    if let Some(processes) = found {
        for one in processes.processes.iter() {
            numbers.push(one.pid);
        }
    }
    return numbers;
}

#[test]
fn a_hidden_program_that_led_to_this_command_keeps_nothing_by_naming_the_worktree() {
    let (worktree, table) = a_scene("led-here");
    a_hidden_process_naming(table.as_path(), 100, 1, 100, worktree.as_path());
    a_hidden_process_naming(table.as_path(), 200, 100, 200, worktree.as_path());
    a_record(table.as_path(), THE_COMMAND, 200, 300);
    // A hidden program that is no parent of this command still keeps the worktree.
    a_hidden_process_naming(table.as_path(), 500, 100, 500, worktree.as_path());
    assert_eq!(
        kept_by(worktree.as_path(), table.as_path(), &[100, 200, 500]),
        vec![500]
    );
}

#[test]
fn a_hidden_program_this_command_started_keeps_nothing_by_naming_the_worktree() {
    let (worktree, table) = a_scene("started-here");
    a_record(table.as_path(), THE_COMMAND, 1, 300);
    a_hidden_process_naming(table.as_path(), 400, THE_COMMAND, 400, worktree.as_path());
    a_hidden_process_naming(table.as_path(), 401, 400, 401, worktree.as_path());
    assert_eq!(
        kept_by(worktree.as_path(), table.as_path(), &[400, 401]),
        Vec::<u32>::new()
    );
}

#[test]
fn the_first_process_leads_to_every_command_whose_parents_reach_it() {
    let (worktree, table) = a_scene("first-process");
    a_hidden_process_naming(table.as_path(), 1, 0, 1, worktree.as_path());
    a_record(table.as_path(), THE_COMMAND, 1, 300);
    assert_eq!(
        kept_by(worktree.as_path(), table.as_path(), &[1]),
        Vec::<u32>::new()
    );
}

#[test]
fn a_program_that_led_here_and_stands_in_the_worktree_keeps_it() {
    let (worktree, table) = a_scene("parent-stands-there");
    a_readable_process_naming(
        table.as_path(),
        200,
        1,
        worktree.as_path(),
        worktree.as_path(),
    );
    a_record(table.as_path(), THE_COMMAND, 200, 300);
    assert_eq!(
        kept_by(worktree.as_path(), table.as_path(), &[200]),
        vec![200]
    );
}

#[test]
fn a_program_whose_working_folder_reads_elsewhere_is_not_judged_by_its_words() {
    let (worktree, table) = a_scene("readable-elsewhere");
    let elsewhere: PathBuf = fixture("process-parents-elsewhere");
    a_record(table.as_path(), THE_COMMAND, 1, 300);
    a_readable_process_naming(
        table.as_path(),
        500,
        1,
        elsewhere.as_path(),
        worktree.as_path(),
    );
    assert_eq!(
        kept_by(worktree.as_path(), table.as_path(), &[500]),
        Vec::<u32>::new()
    );
}

#[test]
fn a_parent_whose_number_was_given_again_proves_no_parent() {
    let (worktree, table) = a_scene("number-given-again");
    // The process now numbered 200 started after its supposed child, so it is not that child's parent.
    a_hidden_process_naming(table.as_path(), 200, 1, 301, worktree.as_path());
    a_record(table.as_path(), THE_COMMAND, 200, 300);
    assert_eq!(
        kept_by(worktree.as_path(), table.as_path(), &[200]),
        vec![200]
    );
}

#[test]
fn a_parent_that_ended_leaves_every_hidden_program_counted() {
    let (worktree, table) = a_scene("parent-ended");
    a_hidden_process_naming(table.as_path(), 200, 100, 200, worktree.as_path());
    a_record(table.as_path(), THE_COMMAND, 200, 300);
    // Process 100 has no record: the walk cannot be finished, so 200 is not proved to have led here.
    assert_eq!(
        kept_by(worktree.as_path(), table.as_path(), &[200]),
        vec![200]
    );
}

#[test]
fn a_command_that_cannot_read_its_own_record_discounts_nobody() {
    let (worktree, table) = a_scene("own-record-missing");
    a_hidden_process_naming(table.as_path(), 200, 1, 200, worktree.as_path());
    assert_eq!(
        kept_by(worktree.as_path(), table.as_path(), &[200]),
        vec![200]
    );
}

#[test]
fn a_number_that_passed_on_while_its_words_were_read_is_not_discounted() {
    let (worktree, table) = a_scene("passed-on");
    a_hidden_process_naming(table.as_path(), 200, 1, 200, worktree.as_path());
    a_record(table.as_path(), THE_COMMAND, 200, 300);
    let command = the_programs_that_led_to(table.as_path(), THE_COMMAND);
    let before = record_of(table.as_path(), 200).expect("the parent's record");
    assert!(is_part_of_this_command(table.as_path(), &command, &before));
    // The number passes to a process that started later, after the record and the words were read.
    a_record(table.as_path(), 200, 1, 900);
    assert!(!is_part_of_this_command(table.as_path(), &command, &before));
}

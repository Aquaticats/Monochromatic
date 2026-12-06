//! What:
//! The control that the record-of-locks repair a run prints,
//! run exactly as printed,
//! is a command that works once a person has done the first thing the sentence names,
//! and one that does not work before that.
//! Why:
//! The record at `<data home>/monochromatic-dev/mpm-shadow/read-locks` is written after the machine-wide lock
//! step,
//! and a record this account cannot read or write stops `install --global` and `update --global` before they
//! install anything (`M3` of `doc/second-pass-read-of-0.2.7-alpha.32-of-2026-12-01.md`).
//! The sentence that state prints is the whole remedy a person gets for it,
//! so it has to say what to mend first,
//! with the file and the operating system's own words,
//! and only then the command to run:
//! a sentence that named no command left them with "run the command again" and nothing to paste.
//! Both arms are measured here rather than reasoned from the source:
//! the command the sentence names,
//! run while the record is still broken,
//! fails;
//! the same command,
//! after the one mend the sentence names,
//! answers `toolchain lock already current` and leaves the record naming the lock.
//! The second control holds the other repair this state can print,
//! the keep line that names `mpm-shadow install --global` for a folder that holds no plan:
//! that command refuses until the machine-wide plan is there,
//! which is the first thing the sentence now names.
//! The machine is `a_machine_with_both_scopes_installed`'s,
//! so nothing here reads or writes the real `~/.config`,
//! `~/.local` or `~/.cargo`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // printed_remedy/the_record_repairs_run_as_printed.test.ts
//! const printed = refusalOf(install('--global', '--lockfile-only'), { record: 'unreadable' });
//! expect(printed).toMatch(theRecordPath);
//! expect(printed.indexOf('make ' + theRecordPath + ' readable')).toBeLessThan(printed.indexOf(printedCommand(printed)));
//! expect(shell(printedCommand(printed), Place.Global).status).not.toBe(0);
//! chmod(theRecordPath, 0o600);
//! expect(shell(printedCommand(printed), Place.Global).status).toBe(0);
//! ```

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Output;

use crate::a_machine_with_both_scopes_installed::{
    Machine,
    Place,
    SHADOW_PROGRAM,
};
use crate::text;

/// What the run prints once it is past the record of locks and at the install step,
/// which is the work the record's failure had stopped.
/// Why:
/// The command the sentence names is the run's own install,
/// so passing means the lock step and the install step both
/// ran;
/// a report line from the install step is what proves the second one did.
const THE_INSTALL_STEP: &str = "toolchain install:";

/// What:
/// The command a sentence prints,
/// which is the first backticked span that starts with the program.
/// Why:
/// A sentence prints other backticked words before its command
/// (`--lockfile-only`,
/// a mode),
/// so the program is what identifies the command,
/// and a sentence that names no command fails here with the sentence it printed.
fn the_printed_command(sentence: &str) -> String {
    let mut rest: &str = sentence;
    while let Some(open) = rest.find('`') {
        let after: &str = &rest[open + 1..];
        let Some(close) = after.find('`') else {
            break;
        };
        let span: &str = &after[..close];
        if span.starts_with(&format!("{SHADOW_PROGRAM} "))
            || span.starts_with("mpm-shadow ")
            || span.starts_with("mpm ")
        {
            return span.to_string();
        }
        rest = &after[close + 1..];
    }
    panic!("the sentence names no command a person can run: {sentence}");
}

/// What:
/// What one run of the fixture's `mpm-shadow` printed on both streams.
/// Why:
/// A failure's sentence goes to standard error and a report to standard output,
/// and a control that read one of them would miss the other's sentence.
fn both_streams(run: &Output) -> String {
    return format!("{}{}", text(&run.stdout), text(&run.stderr));
}

/// What:
/// The first thing the sentence says to do,
/// which is the mend it puts before its command.
/// Why:
/// The order is the whole point of this round's change:
/// a person reads what to mend with the file and the operating system's own words before they read a command,
/// so both positions are read out of the sentence's own text.
fn the_mend_comes_before_its_command(
    sentence: &str,
    the_mend: &str,
    command: &str,
) {
    let mend_at: usize = match sentence.find(the_mend) {
        Some(at) => at,
        None => panic!("the sentence names no mend of `{the_mend}` before its command: {sentence}"),
    };
    let command_at: usize = match sentence.find(command) {
        Some(at) => at,
        None => panic!("the sentence names no command `{command}`: {sentence}"),
    };
    assert!(
        mend_at < command_at,
        "the sentence says what to mend before it names a command: {sentence}"
    );
}

#[test]
fn the_record_repair_runs_as_printed_once_the_record_is_mended_and_not_before() {
    // What: a machine-wide plan and lock the fixture wrote, and a record this account may not read.
    // Why: that is the state `install --global` stops in before it installs anything, and the one whose sentence this
    //  control reads out of the real binary.
    let machine: Machine = Machine::new();
    // What: the fixture's own machine-wide install, which puts `mpm-shadow` and the demo tool in the farm a fresh
    //  shell reads.
    // Why: the sentence is run as printed, so the shell has to find the program it names the way a person's does.
    let installed: Output = machine.install_global();
    assert_eq!(
        installed.status.code(),
        Some(0),
        "the fixture's machine-wide install failed:\n{}",
        both_streams(&installed)
    );
    // What: a second lock for the record to hold, which is what a run that published one earlier leaves.
    // Why: the fixture's own plan declares one tool and its lock names that tool, so a run over it records the lock
    //  and writes nothing else: the record has to be missing the lock's own line for the write to happen at all.
    let lock: PathBuf = machine.global_lock_file();
    let record: PathBuf = machine.record_file();
    fs::create_dir_all(record.parent().expect("the record's folder"))
        .expect("make the record's folder");
    fs::write(
        &record,
        "# the lock files a run of mpm-shadow has read or written, one to a line; delete a line when no lock will be at that path again\nlock /a/folder/other.lock.json\n",
    )
    .expect("plant a record that names another lock");
    fs::set_permissions(&record, fs::Permissions::from_mode(0o000))
        .expect("make the record unreadable");

    let refused: Output =
        machine.shell("mpm-shadow install --global --lockfile-only", Place::Global);
    let printed: String = both_streams(&refused);
    assert_ne!(
        refused.status.code(),
        Some(0),
        "a record this account may not read stops the run: {printed}"
    );
    // What: the operating system's own words for the record, which the sentence has to carry.
    // Why: a sentence that named the file and not what is wrong with it leaves a person guessing at the mend, and the
    //  answer is the kernel's.
    assert!(
        printed.contains(&format!(
            "{}: Permission denied (os error 13)",
            record.display()
        )),
        "the sentence carries the record's path and the system's own words: {printed}"
    );
    // What: the mend the sentence puts first, which names the record and what to do to it.
    // Why: the record cannot be repaired by any verb of this tool, so the sentence's first step is a person's own,
    //  and the command comes after it because nothing this tool runs can get past the record before it.
    let the_mend: String = format!("make {} readable", record.display());
    let command: String = the_printed_command(&printed);
    the_mend_comes_before_its_command(&printed, &the_mend, &command);
    // What: the sentence's own command, run in the state the sentence was printed in.
    // Why: the whole claim of this round is that the command comes *after* the mend, so this arm shows the command is
    //  not one that works in the unmended state by itself: it is the mend that makes it work.
    let before_the_mend: Output = machine.shell(&command, Place::Global);
    assert_ne!(
        before_the_mend.status.code(),
        Some(0),
        "`{command}` still stops at the record before the record is mended: {}",
        both_streams(&before_the_mend)
    );
    assert!(
        both_streams(&before_the_mend)
            .contains(&format!("{}: Permission denied", record.display())),
        "and it stops at the same record the sentence named: {}",
        both_streams(&before_the_mend)
    );

    // What: the one step the sentence asks for first, done by hand as a person would do it.
    // Why: the arm below is only about the command if the state it runs in is the state the sentence leaves a person
    //  in, which is the record mended and nothing else changed.
    fs::set_permissions(&record, fs::Permissions::from_mode(0o600))
        .expect("make the record readable again");
    let after_the_mend: Output = machine.shell(&command, Place::Global);
    assert_eq!(
        after_the_mend.status.code(),
        Some(0),
        "`{command}` runs as printed once the record is mended; it printed\n{}",
        both_streams(&after_the_mend)
    );
    assert!(
        both_streams(&after_the_mend).contains(THE_INSTALL_STEP),
        "and the run is past the record and at its install step, which the record had stopped: {}",
        both_streams(&after_the_mend)
    );
    let recorded: String = fs::read_to_string(&record).expect("the record is readable again");
    assert!(
        recorded.contains(&format!("lock {}\n", lock.display())),
        "the record now names the machine-wide lock: {recorded}"
    );
}

#[test]
fn the_keep_line_names_the_plan_before_the_command_that_needs_it() {
    // What: a checkout whose machine-wide folder is empty, which is the keep line that names `install --global`.
    // Why: the folder holding nothing means the machine-wide plan is not there either, and a command that needs the
    //  plan refuses before it writes the lock: that is the repair this state printed and could not be carried out.
    let machine: Machine = Machine::new();
    // What: the fixture's own machine-wide install, which puts `mpm-shadow` in the farm before the plan is taken away.
    // Why: a fresh shell has to find the program the keep line names, and this fixture's farm is built by that install.
    let installed: Output = machine.install_global();
    assert_eq!(
        installed.status.code(),
        Some(0),
        "the fixture's machine-wide install failed:\n{}",
        both_streams(&installed)
    );
    fs::remove_file(machine.global_plan_file()).expect("take the machine-wide plan away");
    fs::remove_file(machine.global_lock_file()).expect("take the machine-wide lock away");
    // What: a record that names no lock below that folder, which is an account that never read or wrote one there.
    // Why: the record `install --global` just wrote names the lock, and the keep line this control is about is the one
    //  a record without a line for it leaves: the folder is asked instead.
    fs::write(
        machine.record_file(),
        "# the lock files a run of mpm-shadow has read or written, one to a line; delete a line when no lock will be at that path again\nlock /a/folder/other.lock.json\n",
    )
    .expect("plant a record that names no lock below the machine-wide folder");
    // What: the checkout is a Git repository, which is what the prune asks for the worktrees of.
    // Why: `prune --toolchain` reads `git worktree list` before it judges the machine-wide lock's absence, so a
    //  folder that is not a repository refuses before the keep line this control is about.
    let made: Output = machine.shell(
        &format!("cd {} && git init --quiet", machine.repo().display()),
        Place::Global,
    );
    assert_eq!(
        made.status.code(),
        Some(0),
        "the checkout became a Git repository:\n{}",
        both_streams(&made)
    );
    // What: the checkout's own prune, run where the checkout is, which is the run that prints the keep line.
    // Why: the sentence is printed for a run that reads the machine-wide lock from a checkout, and the checkout is the
    //  working directory the real command is given.
    let pruned: Output = machine.shell(
        &format!(
            "cd {} && mpm-shadow prune --toolchain",
            machine.repo().display()
        ),
        Place::Global,
    );
    let printed: String = both_streams(&pruned);
    assert!(
        printed.contains(
            "is empty, which is what a mount point whose file system is not mounted leaves"
        ),
        "the run prints the keep line for the empty folder: {printed}"
    );
    let command: String = the_printed_command(&printed);
    // What: the command the keep line names, run in the state the keep line is printed in.
    // Why: measured, this command was the repair that could not be carried out, and this arm is the red it was.
    let before_the_plan: Output = machine.shell(&command, Place::Global);
    assert_ne!(
        before_the_plan.status.code(),
        Some(0),
        "`{command}` needs the machine-wide plan: {}",
        both_streams(&before_the_plan)
    );
    assert!(
        both_streams(&before_the_plan).contains("does not exist"),
        "and it says the plan is what it lacks: {}",
        both_streams(&before_the_plan)
    );
    // What: the first thing the sentence names, done by hand: the machine-wide plan written in that folder.
    // Why: the sentence says the folder is empty, so the plan it has to name first is the file that is missing.
    let the_mend: String = format!(
        "write the machine-wide plan at {}",
        machine.global_plan_file().display()
    );
    the_mend_comes_before_its_command(&printed, &the_mend, &command);
    machine.write_global_plan_text("{\n  \"schemaVersion\": 1,\n  \"tools\": {}\n}\n");
    let after_the_plan: Output = machine.shell(&command, Place::Global);
    assert_eq!(
        after_the_plan.status.code(),
        Some(0),
        "`{command}` runs as printed once the plan it needs is there; it printed\n{}",
        both_streams(&after_the_plan)
    );
    assert!(
        machine.global_lock_file().is_file(),
        "and it writes the machine-wide lock the keep line promised"
    );
}

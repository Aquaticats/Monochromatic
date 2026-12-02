//! The tests of the record of where a pass stopped:
//! a position is read back,
//! a list continues after it,
//! a record that is missing or unreadable means the front of the list,
//! and neither name of the record is ever followed through a link or opened on a pipe.

use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::{
        Path,
        PathBuf,
    },
};

use crate::lean_progress::{
    HEADER,
    LongPass,
    PROGRESS_FILE_NAME,
    Progress,
    RETIRED_STAGING_FILE_NAME,
    resume_index,
    state_directory,
};
use crate::lean_test_support::{
    make_pipe,
    within,
};
use crate::test_scratch::scratch;
/// What:
/// `use crate::test_scratch::stated_state_directory::the_environment_is_this_tests_subject;` imports the statement that makes
/// the environment the subject of the one test that resolves this tool's state directory from it.
/// Why:
/// `state_directory()` refuses the environment in a test that states no directory (issue 6854),
/// and the resolution is this test's whole subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theEnvironmentIsThisTestsSubject } from '../test-scratch/stated-state-directory.ts';
/// ```
use crate::test_scratch::stated_state_directory::the_environment_is_this_tests_subject;

/// Three keys in the order a pass walks them.
fn keys() -> Vec<PathBuf> {
    return vec![
        PathBuf::from("/base/00/aaaa"),
        PathBuf::from("/base/00/bbbb"),
        PathBuf::from("/base/01/cccc"),
    ];
}

#[test]
fn with_no_record_a_pass_starts_at_the_front() {
    assert_eq!(resume_index(&keys(), None), 0);
}

#[test]
fn a_pass_continues_after_the_key_the_last_run_stopped_at() {
    assert_eq!(resume_index(&keys(), Some(Path::new("/base/00/aaaa"))), 1);
    assert_eq!(resume_index(&keys(), Some(Path::new("/base/00/bbbb"))), 2);
}

#[test]
fn a_key_that_is_gone_still_orders_the_list() {
    // The tree a run stopped at may have been removed by that run, so the key need not be in the list.
    assert_eq!(resume_index(&keys(), Some(Path::new("/base/00/aaab"))), 1);
}

#[test]
fn a_key_past_the_end_means_the_list_is_finished() {
    assert_eq!(
        resume_index(&keys(), Some(Path::new("/base/02/zzzz"))),
        keys().len()
    );
    assert_eq!(
        resume_index(&keys(), Some(Path::new("/base/01/cccc"))),
        keys().len()
    );
}

#[test]
fn a_position_survives_being_written_and_read() {
    let root = scratch();
    let mut progress: Progress = Progress::default();
    progress.set(LongPass::Trees, Some(PathBuf::from("/base/00/bbbb")));
    progress.set(
        LongPass::Units,
        Some(PathBuf::from("/base/0b/ab24900891e355/debug")),
    );
    progress.save(root.path()).expect("saved");
    let (read, notes) = crate::lean_progress::read(root.path());
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(
        read.after(LongPass::Trees),
        Some(Path::new("/base/00/bbbb"))
    );
    assert_eq!(
        read.after(LongPass::Units),
        Some(Path::new("/base/0b/ab24900891e355/debug"))
    );
}

#[test]
fn a_pass_that_finished_its_list_leaves_no_position_behind() {
    let root = scratch();
    let mut progress: Progress = Progress::default();
    progress.set(LongPass::Trees, Some(PathBuf::from("/base/00/bbbb")));
    progress.save(root.path()).expect("saved");
    progress.set(LongPass::Trees, None);
    progress.save(root.path()).expect("saved");
    let (read, _notes) = crate::lean_progress::read(root.path());
    assert_eq!(
        read.after(LongPass::Trees),
        None,
        "the next run starts at the front"
    );
}

#[test]
fn a_missing_record_is_the_first_run_and_is_not_a_failure() {
    let root = scratch();
    let (read, notes) = crate::lean_progress::read(root.path());
    assert_eq!(read.after(LongPass::Trees), None);
    assert_eq!(read.after(LongPass::Units), None);
    assert!(
        notes.is_empty(),
        "a first run says nothing about a record it never had: {notes:?}"
    );
}

#[test]
fn an_unreadable_record_means_the_front_and_says_so() {
    let root = scratch();
    fs::write(
        root.path().join(PROGRESS_FILE_NAME),
        b"\xff\xfe not a record\n",
    )
    .expect("a record nothing can read");
    let (read, notes) = crate::lean_progress::read(root.path());
    assert_eq!(read.after(LongPass::Trees), None);
    assert_eq!(read.after(LongPass::Units), None);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("starts at the front"), "{notes:?}");
}

#[test]
fn a_record_of_another_shape_means_the_front() {
    let root = scratch();
    fs::write(
        root.path().join(PROGRESS_FILE_NAME),
        b"trees /base/00/bbbb\n",
    )
    .expect("a record of no version this build knows");
    let (read, notes) = crate::lean_progress::read(root.path());
    assert_eq!(read.after(LongPass::Trees), None);
    assert_eq!(notes.len(), 1, "{notes:?}");
}

#[test]
fn a_path_with_a_newline_in_it_is_one_line_in_the_record() {
    let root = scratch();
    let odd: PathBuf = PathBuf::from("/base/00/line\nbreak\\back");
    let mut progress: Progress = Progress::default();
    progress.set(LongPass::Trees, Some(odd.clone()));
    progress.save(root.path()).expect("saved");
    let text: String =
        fs::read_to_string(root.path().join(PROGRESS_FILE_NAME)).expect("the record");
    assert_eq!(
        text.lines().count(),
        2,
        "the header and one tree line: {text:?}"
    );
    let (read, _notes) = crate::lean_progress::read(root.path());
    assert_eq!(read.after(LongPass::Trees), Some(odd.as_path()));
}

#[test]
fn the_state_directory_is_the_state_home_or_the_home_for_that() {
    // What: `$XDG_STATE_HOME` is the first variable the resolver reads, and a value that is empty names nothing.
    // Why: the resolution is this test's subject, so it states that the environment is what it reads rather than naming a
    // directory of its own; an empty variable means unset, as the resolver treats it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = (process.env.XDG_STATE_HOME ?? '') === '' ? undefined : process.env.XDG_STATE_HOME;
    // ```
    let named: Option<std::ffi::OsString> = std::env::var_os("XDG_STATE_HOME").filter(|value| {
        return !value.is_empty();
    });
    // What: `$HOME` is the second variable, which the resolver reads only when the first names nothing.
    // Why: an empty `HOME` names nothing either, and the resolver then answers no directory at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = (process.env.HOME ?? '') === '' ? undefined : process.env.HOME;
    // ```
    let home: Option<std::ffi::OsString> = std::env::var_os("HOME").filter(|value| {
        return !value.is_empty();
    });
    // What: `expected` is the directory those two variables name, read the way the resolver reads them.
    // Why: the control says which of the two answers, rather than only that some path came back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = named !== undefined ? join(named, 'cargo-shadow') : home !== undefined ? join(home, '.local/state/cargo-shadow') : undefined;
    // ```
    let expected: Option<PathBuf> = match (named, home) {
        (Some(state_home), _) => Some(PathBuf::from(state_home).join("cargo-shadow")),
        (None, Some(home_directory)) => Some(
            PathBuf::from(home_directory)
                .join(".local")
                .join("state")
                .join("cargo-shadow"),
        ),
        (None, None) => None,
    };
    the_environment_is_this_tests_subject();
    assert_eq!(
        state_directory(),
        expected,
        "the resolver answered something other than what the two variables name"
    );
}

/// A name this run did not create is neither opened nor removed:
/// a second name someone gives one of their files at the staging name between the check and the open
/// would otherwise be truncated through that name.
#[test]
fn a_file_at_a_staging_name_this_run_did_not_create_keeps_its_bytes() {
    let root = scratch();
    let retired: PathBuf = root.path().join(RETIRED_STAGING_FILE_NAME);
    let original: &str = "bytes a killed run of another version left at a staging name\n";
    fs::write(&retired, original).expect("a file at a staging name this run did not create");
    let before: u64 = fs::symlink_metadata(&retired)
        .expect("metadata of the file that was there")
        .ino();
    let mut progress: Progress = Progress::default();
    progress.set(LongPass::Trees, Some(PathBuf::from("/base/00/bbbb")));
    progress
        .save(root.path())
        .expect("the position is still recorded");
    assert_eq!(
        fs::read_to_string(&retired)
            .expect("a file at a staging name this run did not create survives"),
        original
    );
    let record: u64 = fs::symlink_metadata(root.path().join(PROGRESS_FILE_NAME))
        .expect("the record")
        .ino();
    assert_ne!(
        record, before,
        "the record is a file this run created, never one that was already there"
    );
    let (read, notes) = crate::lean_progress::read(root.path());
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(
        read.after(LongPass::Trees),
        Some(Path::new("/base/00/bbbb"))
    );
}

/// The environment variable that gives the staged-write fixture the directory it stages a record into.
const FIXTURE_STAGED_DIRECTORY: &str = "CARGO_SHADOW_FIXTURE_STAGED_DIRECTORY";

/// The name of the record the staged-write fixture writes,
/// so the trace of the kernel's calls names it in all three of them.
const FIXTURE_STAGED_NAME: &str = "the-record-the-fixture-stages";

/// The helper process of the staged-write syscall test:
/// it writes one record through the production staging write and exits.
/// Run on its own it does nothing.
#[test]
#[ignore = "the helper process of the_staged_record_is_on_the_disk_before_it_takes_its_name"]
fn staged_record_write_fixture() {
    let Ok(directory) = std::env::var(FIXTURE_STAGED_DIRECTORY) else {
        return;
    };
    crate::lean_progress::save_staged(
        Path::new(&directory),
        FIXTURE_STAGED_NAME,
        "a staged record the fixture writes\n",
    )
    .expect("stages the record");
}

/// The record's bytes are forced to the disk before the rename gives them the record's name.
/// A regression that kept the staging write and dropped the `fsync` is invisible in the process;
/// the fixture runs under `strace` and the test reads the calls the kernel was given:
/// `write` of the record's text,
/// then `fsync` of the staging file,
/// then the rename of the staging name onto the record's name.
/// Without the sync a crash between the bytes and the name leaves a record cut short at the name,
/// which is the state in which every pass withholds everything until a person removes the file.
/// A host without `strace` says so and stops (this host has it).
#[test]
fn the_staged_record_is_on_the_disk_before_it_takes_its_name() {
    if std::process::Command::new("strace")
        .arg("--version")
        .output()
        .is_err()
    {
        crate::test_scratch::skip_or_fail(
            "strace is not installed, so the system calls of the staged write cannot be observed here",
        );
        return;
    }
    let directory = scratch();
    let log: PathBuf = directory.path().join("strace.log");
    let status = std::process::Command::new("strace")
        .args([
            "-f",
            "-y",
            "-e",
            "trace=write,fsync,rename,renameat,renameat2",
            "-o",
        ])
        .arg(&log)
        .arg(std::env::current_exe().expect("this test executable"))
        .args([
            "--ignored",
            "--exact",
            "lean_progress::lean_progress_tests::staged_record_write_fixture",
            "--nocapture",
        ])
        .env(FIXTURE_STAGED_DIRECTORY, directory.path())
        .status()
        .expect("strace runs the fixture");
    assert!(status.success(), "{status:?}");
    let text: String = std::fs::read_to_string(&log).expect("the strace log");
    // What: the kernel's calls that name this fixture's record or the staging name it was written under.
    // Why: the same call shape is made by the two records beside this one, so only the calls naming this name are the subject.
    let calls: Vec<&str> = text
        .lines()
        .filter(|line| {
            return line.contains(FIXTURE_STAGED_NAME);
        })
        .collect();
    // What: the three calls of the record's write, each as the place it stands in the kernel's calls, and nothing when it is absent.
    // Why: the assertions below are about their order, so one place reads all three and one pattern says what is missing.
    let places: (Option<usize>, Option<usize>, Option<usize>) = (
        // What: the write of the record's text, which strace prints with the beginning of what was written, cut to fit the line.
        // Why: it has to come first, or the sync is the sync of a file that was never written.
        calls.iter().position(|line| {
            return line.contains("write(");
        }),
        // What: the `fsync` of the staging file, answered with zero.
        // Why: it is the call this test exists for: the bytes are on the disk only when the kernel says so.
        calls.iter().position(|line| {
            return line.contains("fsync(") && line.contains("= 0");
        }),
        // What: the rename that gives the record its name.
        // Why: it has to come after the sync, so the name never stands over bytes the disk does not hold.
        calls.iter().position(|line| {
            return (line.contains("rename(")
                || line.contains("renameat(")
                || line.contains("renameat2("))
                && line.contains("= 0");
        }),
    );
    // What: `places` opened into the three numbers the assertions compare, or a panic naming the calls when one is absent.
    // Why: a missing call is the regression itself, and the kernel's own lines are the evidence of it.
    let (Some(written_at), Some(synced_at), Some(renamed_at)) = places else {
        panic!(
            "the kernel was not given a write, an fsync and a rename of the staged record: {calls:?}"
        );
    };
    assert!(
        written_at < synced_at,
        "the staging file was synchronized before its bytes were written: {calls:?}"
    );
    assert!(
        synced_at < renamed_at,
        "the staging file took the record's name before its bytes were on the disk: {calls:?}"
    );
}

/// Two saves leave the record and nothing else,
/// so a staging name this run made its own is consumed by the rename that publishes the record.
#[test]
fn a_save_leaves_only_the_record_behind() {
    let root = scratch();
    let mut progress: Progress = Progress::default();
    progress.set(LongPass::Trees, Some(PathBuf::from("/base/00/bbbb")));
    progress.save(root.path()).expect("saved");
    progress.set(LongPass::Trees, Some(PathBuf::from("/base/00/cccc")));
    progress.save(root.path()).expect("saved again");
    let names: Vec<String> = fs::read_dir(root.path())
        .expect("the state directory")
        .map(|entry| {
            return entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .to_string();
        })
        .collect();
    assert_eq!(
        names,
        vec![String::from(PROGRESS_FILE_NAME)],
        "only the record is left behind"
    );
}

/// A link at the record's name is not a file of this tool's,
/// so the record is not read through it into whatever it names.
#[test]
fn a_link_at_the_record_name_is_not_followed() {
    let root = scratch();
    let elsewhere: PathBuf = root.path().join("a-file-of-the-user");
    fs::write(&elsewhere, format!("{HEADER}\ntrees /base/00/bbbb\n"))
        .expect("a record-shaped file of the user's");
    std::os::unix::fs::symlink(&elsewhere, root.path().join(PROGRESS_FILE_NAME))
        .expect("a link at the record's name");
    let (read, notes) = crate::lean_progress::read(root.path());
    assert_eq!(
        read.after(LongPass::Trees),
        None,
        "a link says nothing about where a pass stopped"
    );
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("starts at the front"), "{notes:?}");
}

/// A file larger than any record this version writes is not read at all:
/// a device at the record's name never reaches its end,
/// and reading one until it does is a run that never returns.
#[test]
fn a_file_larger_than_any_record_this_version_writes_is_not_read() {
    let root = scratch();
    let oversized: String = format!("{HEADER}\ntrees /base/00/bbbb\n{}", "x".repeat(1024 * 1024));
    fs::write(root.path().join(PROGRESS_FILE_NAME), oversized)
        .expect("a file longer than any record");
    let directory: PathBuf = root.path().to_path_buf();
    let (read, notes) = within(move || {
        return crate::lean_progress::read(&directory);
    });
    assert_eq!(
        read.after(LongPass::Trees),
        None,
        "a file longer than any record says nothing about where a pass stopped"
    );
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("starts at the front"), "{notes:?}");
}

/// A pipe at the record's own name is not a record this version reads,
/// and reading it waits for nothing.
#[test]
fn a_pipe_at_the_record_name_does_not_wait_for_a_writer() {
    let root = scratch();
    make_pipe(&root.path().join(PROGRESS_FILE_NAME));
    let directory: PathBuf = root.path().to_path_buf();
    let (read, notes) = within(move || {
        return crate::lean_progress::read(&directory);
    });
    assert_eq!(
        read.after(LongPass::Trees),
        None,
        "a pipe says nothing about where a pass stopped"
    );
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("starts at the front"), "{notes:?}");
}

/// What:
/// `fn names_in(directory: &Path) -> Vec<String>` is every entry of a folder by name,
/// sorted,
/// so a control says which files are there without depending on the order a file system lists them in.
/// Why:
/// The control of a write that failed is about which entries a folder holds and not about how many,
/// and a staging file left behind has a name that begins where the record's name does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesIn = (directory: string): string[] => readdirSync(directory).sort()
/// ```
fn names_in(directory: &Path) -> Vec<String> {
    // What: `names` is one entry name per line of the folder's listing, as text.
    // Why: a control compares names, and a name is read as a string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: string[] = []
    // ```
    let mut names: Vec<String> = fs::read_dir(directory)
        .expect("the folder")
        // What: `entry` is one directory entry, and `.expect` panics with the kernel's own reason when the listing failed for it.
        // Why: a listing that fails partway is not a state this control can judge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // .map((entry) => { if (entry === undefined) throw new Error('entry'); return entry })
        // ```
        .map(|entry| {
            return entry.expect("entry");
        })
        // What: `.file_name()` is the entry's last component and `.to_string_lossy()` reads it as text even when it is not UTF-8.
        // Why: a staging name is ASCII, and the record's name is one of these entries too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // .map((entry) => entry.name.toString())
        // ```
        .map(|entry| {
            return entry.file_name().to_string_lossy().to_string();
        })
        // What: `.collect()` gathers the iterator into the `Vec<String>` the caller gets.
        // Why: sorting is the next step, and a vector can be sorted in place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // .toArray()
        // ```
        .collect();
    // What: `.sort()` orders the names lexicographically in place, and the call returns nothing.
    // Why: the assertion compares the whole list, so the order has to be the same on every run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // names.sort()
    // ```
    names.sort();
    // What: `names` is the tail expression, so the sorted list is the answer.
    // Why: the caller asserts on exactly this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names
    // ```
    return names;
}

/// A write that failed is a write whose staging file this process made and did not publish.
/// Nothing else knows the name it made,
/// so the write itself is the only thing that can remove it:
/// a file left there is named after a process number and a count,
/// no reader of the record opens it,
/// and no remover of that name exists.
/// The failure is made with a folder at the record's name,
/// which the rename onto it refuses,
/// so the bytes of the record are written and staged and the publish is what fails.
#[test]
fn a_write_that_failed_leaves_no_staging_file_behind() {
    // What: `root` is one empty folder of this control's own, which stands in for the tool's state directory.
    // Why: the state directory of the account is not a control's to write.
    let root = scratch();
    // What: `record` is the name the record is published under.
    // Why: the failure is built at that name, so the control holds the very rename a write makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = join(root, PROGRESS_FILE_NAME)
    // ```
    let record: PathBuf = root.path().join(PROGRESS_FILE_NAME);
    // What: `fs::create_dir(&record)` makes a folder where the record's name is, and `.expect` panics with the kernel's reason if it
    // cannot.
    // Why: a rename of a file onto a folder that is not empty is refused, which is the failed publish this control needs, and a
    // fixture cannot fill a disk to make the write itself fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(record)
    // ```
    fs::create_dir(&record).expect("a folder at the record's name");
    // What: `fs::write(record.join("kept"), ...)` puts a file inside that folder, so the folder is not empty.
    // Why: a rename onto an empty folder is refused too, but a file inside makes the state one a person could have made by accident.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(record, 'kept'), 'a file inside it\n')
    // ```
    fs::write(
        record.join("kept"),
        "a file inside it, so the folder is not empty\n",
    )
    .expect("a file inside the folder at the record's name");
    // What: `progress` is a position this control asks to be saved.
    // Why: the save is what makes the staging file, so the control needs something to save.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const progress = { trees: '/base/00/bbbb', units: undefined }
    // ```
    let mut progress: Progress = Progress::default();
    // What: `.set(LongPass::Trees, Some(...))` records the position of the idle-trees pass.
    // Why: a record with one line is enough for the write to be staged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // progress.trees = '/base/00/bbbb'
    // ```
    progress.set(LongPass::Trees, Some(PathBuf::from("/base/00/bbbb")));
    // What: `failed` is the answer of the save, which must be the error variant.
    // Why: the publish is what this control breaks, and a save that answered success would mean it wrote somewhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let failed: string | undefined
    // try { progress.save(root) } catch (error) { failed = String(error) }
    // ```
    let failed: Result<(), String> = progress.save(root.path());
    assert!(
        failed.is_err(),
        "a write whose rename was refused reports that it failed: {failed:?}"
    );
    // What: `names` is every entry of the state directory after the failed write, sorted.
    // Why: the record's own name is the folder this control made, and a staging file is the second entry the failed write leaves
    // today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = namesIn(root)
    // ```
    let names: Vec<String> = names_in(root.path());
    assert_eq!(
        names,
        vec![String::from(PROGRESS_FILE_NAME)],
        "a write that failed leaves nothing behind, so the record's name is all the directory holds: {names:?}"
    );
}

/// What:
/// `fn one_more_than_this_kernels_largest_process_number() -> u32` is a process number no process of this kernel can have.
/// Why:
/// A staging file whose writer is gone is removed,
/// and a control that wrote such a file needs a number that is certainly gone:
/// `pid_max` is where this kernel's numbers wrap,
/// so no process is given it and no process is given the number after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oneMoreThanThisKernelsLargestProcessNumber = (): number => Number(readFileSync('/proc/sys/kernel/pid_max', 'utf8').trim()) + 1
/// ```
fn one_more_than_this_kernels_largest_process_number() -> u32 {
    // What: `largest` is the kernel's own ceiling for a process number, read from the file that holds it.
    // Why: the ceiling belongs to the kernel and is not a number this control may type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const largest: number = Number(readFileSync('/proc/sys/kernel/pid_max', 'utf8').trim())
    // ```
    let largest: u32 = fs::read_to_string("/proc/sys/kernel/pid_max")
        .expect("this kernel's ceiling for a process number")
        .trim()
        .parse()
        .expect("a number");
    return largest.saturating_add(1);
}

/// A staging file a pass that was killed left is not the record,
/// and no reader of the record opens it,
/// so a pass that runs later is the only thing that can ever remove one.
/// It may not remove a file a process that is still running is writing:
/// another copy of the tool,
/// or another pass of this one,
/// holds the staging file it made open until its rename publishes the record.
/// The number in a staging name is the number of the process that made it,
/// so a name whose process is not there any more is a name nothing is writing.
#[test]
fn a_staging_file_left_by_a_process_that_is_gone_is_removed_and_one_a_live_process_made_is_left() {
    // What: `root` is one empty folder of this control's own, which stands in for the tool's state directory.
    // Why: the state directory of the account is not a control's to write.
    let root = scratch();
    // What: `gone` is a process number nothing on this kernel has.
    // Why: the file named with it is the leftover of a pass that was killed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = oneMoreThanThisKernelsLargestProcessNumber()
    // ```
    let gone: u32 = one_more_than_this_kernels_largest_process_number();
    // What: `live` is this test process's own number, which is a process that is certainly running.
    // Why: the file named with it is the file a live pass would be writing at this moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = process.pid
    // ```
    let live: u32 = std::process::id();
    // What: `left` is the four names this control puts in the state directory before the pass writes:
    // a staging file of the progress record whose writer is gone,
    // a staging file of the clock record whose writer is gone,
    // a staging file of the progress record whose writer is this process,
    // and a file of another name that no record of this tool stages.
    // Why:
    // The first two are the leftovers a killed pass leaves and a later pass removes;
    // the third is what a live pass is writing, which may not be removed;
    // the fourth is not this tool's name, which no pass may take for its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = [`lean-progress.${gone}-0.new`, `lean-clock.${gone}-3.new`, `lean-progress.${live}-0.new`, `someone-elses-file.${gone}-0.new`]
    // ```
    let left: [String; 4] = [
        format!("lean-progress.{gone}-0.new"),
        format!("lean-clock.{gone}-3.new"),
        format!("lean-progress.{live}-0.new"),
        format!("someone-elses-file.{gone}-0.new"),
    ];
    for name in &left {
        fs::write(root.path().join(name), "the bytes a stopped write left\n")
            .expect("a staging file a stopped write left");
    }
    // What: `retired` is the name versions before this one staged the record under, which this version neither opens nor
    // removes.
    // Why: it is a file a killed run of an older version left, and the record's own documentation says nothing takes it away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const retired = join(root, RETIRED_STAGING_FILE_NAME)
    // ```
    let retired: PathBuf = root.path().join(RETIRED_STAGING_FILE_NAME);
    fs::write(
        &retired,
        "bytes a killed run of another version left at a staging name\n",
    )
    .expect("the name an older version staged under");
    // What: `progress` is a position this control asks to be saved.
    // Why: the save is the write a pass makes, and it is where a leftover is removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const progress = { trees: '/base/00/bbbb' }
    // ```
    let mut progress: Progress = Progress::default();
    progress.set(LongPass::Trees, Some(PathBuf::from("/base/00/bbbb")));
    progress.save(root.path()).expect("saved");
    // What: `names` is every entry of the state directory after the save, sorted.
    // Why: the leftovers of a gone process are gone, the live process's file and the two files no pass staged are still there,
    // and the record is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = namesIn(root)
    // ```
    let names: Vec<String> = names_in(root.path());
    // What: `wanted` is the list of names this state directory holds after one pass wrote its own record.
    // Why: one sorted list says both what went and what stayed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = [PROGRESS_FILE_NAME, `lean-progress.${live}-0.new`, `someone-elses-file.${gone}-0.new`, RETIRED_STAGING_FILE_NAME].sort()
    // ```
    let mut wanted: Vec<String> = vec![
        String::from(PROGRESS_FILE_NAME),
        format!("lean-progress.{live}-0.new"),
        format!("someone-elses-file.{gone}-0.new"),
        String::from(RETIRED_STAGING_FILE_NAME),
    ];
    wanted.sort();
    assert_eq!(
        names, wanted,
        "a pass removes the staging files of processes that are gone and leaves every other file where it was: {names:?}"
    );
}

/// A name in the state directory is a staging name only when it is one of the four records a pass writes,
/// a dot,
/// a process number,
/// a hyphen and a count,
/// and `.new`.
/// Everything else is another program's file,
/// and the sweep leaves it exactly where it is.
#[test]
fn a_name_is_a_staging_name_only_when_this_tool_would_have_made_it() {
    // What: `answers` is one name of the state directory and whether the sweep reads a process number out of it.
    // Why: the sweep's own reading is the only thing that decides what it may remove, so it is held on its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answers: [string, boolean][] = [...]
    // ```
    let answers: [(&str, bool); 9] = [
        ("lean-progress.4194305-0.new", true),
        ("lean-clock.1-12.new", true),
        ("lean-access-times.9-0.new", true),
        ("lean-mount-points.7-3.new", true),
        ("lean-progress.new", false),
        ("someone-elses-file.4194305-0.new", false),
        ("lean-progress.4194305.new", false),
        ("lean-progress.4194305-0.old", false),
        ("lean-progress.abc-0.new", false),
    ];
    for (name, wanted) in answers {
        // What: `found` is the process number the sweep reads out of this name, and `None` when the name is not one of this tool's.
        // Why: a name it does not read is a name it never removes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = stagingFileProcess(name) !== undefined
        // ```
        let found: bool = super::staging_file_process(name).is_some();
        assert_eq!(found, wanted, "{name}");
    }
    assert_eq!(
        super::staging_file_process("lean-clock.1-12.new"),
        Some(1),
        "the number the name carries is the process that made it"
    );
}

/// A state directory that is not there holds no staging file,
/// and a pass that cannot list it removes nothing and fails nothing.
#[test]
fn a_state_directory_that_is_not_there_has_no_staging_file_to_remove() {
    // What: `root` is one empty folder of this control's own, and `absent` a name inside it that nothing is at.
    // Why: a pass with no state directory is the ordinary first pass, and the sweep must not turn it into a failure.
    let root = scratch();
    // What: `absent` is a path inside that folder that no entry is at.
    // Why: the sweep reads a folder, and a folder that is not there answers no entry at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absent = join(root, 'not-there')
    // ```
    let absent: PathBuf = root.path().join("not-there");
    assert_eq!(
        super::remove_the_staging_files_of_processes_that_are_gone(&absent),
        Vec::<String>::new(),
        "a folder nothing is at holds no staging file"
    );
}

/// The environment variable that gives the killed-pass fixture the directory it stages a record into.
const FIXTURE_KILLED_DIRECTORY: &str = "CARGO_SHADOW_FIXTURE_KILLED_DIRECTORY";

/// The name of the record the killed-pass fixture stages,
/// so the file it leaves is named after a record this tool writes.
const FIXTURE_KILLED_NAME: &str = "lean-progress";

/// The helper process of the killed-pass control:
/// it makes a staging name through the production function,
/// writes half a record into it,
/// and kills itself,
/// which is the state a pass that is killed between its open and its rename leaves.
/// Run on its own it does nothing.
#[test]
#[ignore = "the helper process of a_staging_file_a_killed_pass_left_is_removed_by_a_later_pass"]
fn staging_file_left_by_a_killed_pass_fixture() {
    // What: `directory` is the folder the control hands this fixture, and the `let Ok(..) else` returns when it was handed none.
    // Why: the fixture runs as an ordinary test in every other run, and it must do nothing then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = process.env.CARGO_SHADOW_FIXTURE_KILLED_DIRECTORY; if (directory === undefined) return
    // ```
    let Ok(directory) = std::env::var(FIXTURE_KILLED_DIRECTORY) else {
        return;
    };
    // What: `staging` is the name the production staging function makes for this process, which carries this process's number.
    // Why: the control reads the number out of the name, and only the production function can promise that shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staging = stagingName(directory, FIXTURE_KILLED_NAME)
    // ```
    let staging: PathBuf = super::staging_name(Path::new(&directory), FIXTURE_KILLED_NAME);
    // What: `fs::write(staging, ...)` leaves half a record at that name, as a write killed in the middle does.
    // Why: the file's bytes are not what the control is about, and a half record is what a kill leaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(staging, 'half a record\n')
    // ```
    fs::write(&staging, "half a record\n").expect("half a record at the staging name");
    // What: `rustix::process::kill_process(getpid(), SIGKILL)` ends this process with a signal no handler can catch, and
    // `.expect` panics with the kernel's reason if it cannot.
    // Why: a pass that is killed leaves its staging file, and only a real signal makes that state.
    // Gotcha: this never returns; the parent's answer is the child's signal, and the code below it is dead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(process.pid, 'SIGKILL')
    // ```
    rustix::process::kill_process(rustix::process::getpid(), rustix::process::Signal::KILL)
        .expect("kill this process");
}

/// A pass that is killed between its open of the staging name and the rename that publishes the record leaves that file,
/// and no reader of a record opens a staging name,
/// so a later pass is the only thing that can ever take it away.
/// This control makes the state with a real killed process:
/// a copy of this test binary runs the fixture above,
/// which stages half a record under a name carrying its own process number and then kills itself,
/// and the control reads the signal and then sweeps the folder.
#[test]
fn a_staging_file_a_killed_pass_left_is_removed_by_a_later_pass() {
    // What: `directory` is one empty folder of this control's own, which stands in for the tool's state directory.
    // Why: the fixture writes into it and the sweep reads it.
    let directory = scratch();
    // What: `status` is how the fixture process ended.
    // Why: a kill by signal is the state under test, and an ordinary exit would mean the fixture never staged its record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = spawnSync(process.execPath, [__filename, '--ignored', '--exact', 'lean_progress::lean_progress_tests::staging_file_left_by_a_killed_pass_fixture', '--nocapture'], { env: { ...process.env, CARGO_SHADOW_FIXTURE_KILLED_DIRECTORY: directory } })
    // ```
    let status: std::process::ExitStatus =
        std::process::Command::new(std::env::current_exe().expect("this test executable"))
            .args([
                "--ignored",
                "--exact",
                "lean_progress::lean_progress_tests::staging_file_left_by_a_killed_pass_fixture",
                "--nocapture",
            ])
            .env(FIXTURE_KILLED_DIRECTORY, directory.path())
            .status()
            .expect("the fixture runs");
    // What: `.signal()` is the number of the signal that ended the process, which `std::os::unix::process::ExitStatusExt`
    // offers on Unix.
    // Why: only a process a signal ended can be the state a killed pass leaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signal = status.signal
    // ```
    let signal: Option<i32> = std::os::unix::process::ExitStatusExt::signal(&status);
    assert_eq!(
        signal,
        Some(rustix::process::Signal::KILL.as_raw()),
        "the fixture staged its half record and was then killed: {status:?}"
    );
    // What: `left` is every staging file the killed fixture left in the folder, sorted.
    // Why: the control sweeps exactly what the kill left, and a name it did not expect would make the next assertion say so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = namesIn(directory).filter((name) => name.endsWith('.new'))
    // ```
    let mut left: Vec<String> = names_in(directory.path())
        .into_iter()
        .filter(|name| {
            return name.ends_with(".new");
        })
        .collect();
    left.sort();
    assert_eq!(
        left.len(),
        1,
        "the killed fixture left one staging file: {left:?}"
    );
    assert!(
        left[0].starts_with(&format!("{FIXTURE_KILLED_NAME}.")),
        "the file is named after the record the fixture staged: {left:?}"
    );
    assert_eq!(
        super::remove_the_staging_files_of_processes_that_are_gone(directory.path()),
        left,
        "a later pass removes the staging file a killed pass left"
    );
    assert!(
        names_in(directory.path()).is_empty(),
        "the folder holds nothing after the sweep: {:?}",
        names_in(directory.path())
    );
}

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
    // The reader takes both variables from the environment, so this test states what it read.
    if let Some(found) = state_directory() {
        assert!(found.ends_with("cargo-shadow"), "{}", found.display());
    }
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
        .args(["-f", "-y", "-e", "trace=write,fsync,rename,renameat,renameat2", "-o"])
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
            return (line.contains("rename(") || line.contains("renameat(") || line.contains("renameat2("))
                && line.contains("= 0");
        }),
    );
    // What: `places` opened into the three numbers the assertions compare, or a panic naming the calls when one is absent.
    // Why: a missing call is the regression itself, and the kernel's own lines are the evidence of it.
    let (Some(written_at), Some(synced_at), Some(renamed_at)) = places else {
        panic!("the kernel was not given a write, an fsync and a rename of the staged record: {calls:?}");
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

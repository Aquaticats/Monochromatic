//! A guest measurement of the ZFS add over a checkout that holds a few thousand large files (Git LFS):
//! the files the add writes and the bytes it reads,
//! with the wrapper under test and,
//! when the run names one,
//! an earlier wrapper,
//! by turns.
//! Why:
//!  The add's conversion write used to send every such file through Git and its LFS filter,
//!  although the clone held it.
//!  A count of written files and of read bytes says what an add does,
//!  whatever the machine's other load;
//!  the time is printed beside them.
//!  The control also holds every large file of the new worktree to the checkout's bytes.
//!  It runs only in a throwaway guest whose driver names `CLI_GIT_ZFS_ADD_LARGE_FILES`,
//!  the number of long files to make,
//!  and needs `git-lfs` at `/usr/bin/git-lfs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const round of [0, 1, 2]) for (const wrapper of [earlier, underTest]) measureOneAdd(wrapper);
//! ```

use crate::zfs_add_guest::{
    COMMAND_CEILING,
    Fixture,
    guest,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::time::{
    Duration,
    Instant,
};

use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::ADD_TIMING_FILE;

/// The number of long large files to make,
/// which turns this control on.
const LARGE_FILES_VARIABLE: &str = "CLI_GIT_ZFS_ADD_LARGE_FILES";

/// An earlier wrapper to run by turns with the one under test.
const EARLIER_WRAPPER_VARIABLE: &str = "CLI_GIT_ZFS_ADD_EARLIER_WRAPPER";

/// The wrapper under test when the run names a build of its own,
/// such as a release build,
/// in place of the test run's.
const WRAPPER_VARIABLE: &str = "CLI_GIT_ZFS_ADD_WRAPPER";

/// The folder of the checkout that holds the large files.
const FOLDER: &str = "large";

/// The bytes of one long file.
const LONG_BYTES: usize = 64 * 1024;

/// The bytes of one short file,
/// shorter than a pointer text can be long,
/// so the add reads it.
const SHORT_BYTES: usize = 200;

/// The long files for each short one.
const LONG_FILES_FOR_EACH_SHORT_ONE: usize = 100;

/// How often each wrapper adds.
const ROUNDS: usize = 3;

/// The bytes of one file:
/// a sequence its number seeds,
/// so no two files are alike and none compresses away.
fn content(
    number: usize,
    length: usize,
) -> Vec<u8> {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(number as u64 + 1);
    let mut bytes: Vec<u8> = Vec::with_capacity(length);
    while bytes.len() < length {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        bytes.extend_from_slice(&state.to_le_bytes());
    }
    bytes.truncate(length);
    return bytes;
}

/// Run one Git command in the checkout with `git-lfs` on its path,
/// and require success.
fn git_with_large_files(
    fixture: &Fixture,
    arguments: &[&str],
) {
    let mut command: Command = Command::new("/usr/bin/git");
    command
        .current_dir(fixture.root.as_path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", fixture.home_folder())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .args(arguments);
    let output: Output = output_of_within_bound(&mut command, COMMAND_CEILING)
        .expect("Git runs and answers within the arm's ceiling");
    assert!(
        output.status.success(),
        "git {arguments:?} was refused: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// Commit `count` long large files and a short one for each hundred of them,
/// and answer their names.
fn commit_the_large_files(
    fixture: &Fixture,
    count: usize,
) -> Vec<String> {
    for (key, value) in [
        ("filter.lfs.clean", "git-lfs clean -- %f"),
        ("filter.lfs.smudge", "git-lfs smudge -- %f"),
        ("filter.lfs.process", "git-lfs filter-process"),
        ("filter.lfs.required", "true"),
    ] {
        git_with_large_files(fixture, &["config", key, value]);
    }
    std::fs::write(
        fixture.root.join(".gitattributes"),
        b"*.bin filter=lfs diff=lfs merge=lfs -text\n",
    )
    .expect("the attributes");
    std::fs::create_dir_all(fixture.root.join(FOLDER)).expect("the folder of the large files");
    let short_files: usize = count / LONG_FILES_FOR_EACH_SHORT_ONE;
    let mut names: Vec<String> = Vec::with_capacity(count + short_files);
    for number in 0..count + short_files {
        let length: usize = if number < count {
            LONG_BYTES
        } else {
            SHORT_BYTES
        };
        let name: String = format!("{FOLDER}/{number:05}.bin");
        std::fs::write(fixture.root.join(name.as_str()), content(number, length))
            .expect("a large file");
        names.push(name);
    }
    // A file written in the same second as the index is one the clean check does not take on its times.
    std::thread::sleep(std::time::Duration::from_secs(1));
    git_with_large_files(fixture, &["add", ".gitattributes", FOLDER]);
    git_with_large_files(fixture, &["commit", "--quiet", "-m", "the large files"]);
    return names;
}

/// The bytes this process and every child it has waited for have read and written through system calls.
fn read_and_written_bytes() -> (u64, u64) {
    let text: String = std::fs::read_to_string("/proc/self/io").expect("this process's counts");
    let mut read: u64 = 0;
    let mut written: u64 = 0;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("rchar: ") {
            read = value.parse().expect("a count");
        }
        if let Some(value) = line.strip_prefix("wchar: ") {
            written = value.parse().expect("a count");
        }
    }
    return (read, written);
}

/// What tells a file Git wrote in the clone from the one the clone holds as the checkout does:
/// its inode and its times.
fn identity(path: &Path) -> (u64, i64, i64) {
    use std::os::unix::fs::MetadataExt as _;
    let found: std::fs::Metadata = std::fs::symlink_metadata(path).expect("a large file");
    return (found.ino(), found.mtime(), found.mtime_nsec());
}

/// One add with `wrapper`,
/// the files it wrote and the bytes it read,
/// with every large file of the new worktree held to the checkout's bytes.
fn measure_one_add(
    fixture: &mut Fixture,
    wrapper: &Path,
    names: &[String],
    label: &str,
) -> usize {
    fixture.wrapper = wrapper.to_path_buf();
    fixture.make_the_wrapper_link();
    let slot_name: &str = "large-files";
    let (read_before, written_before): (u64, u64) = read_and_written_bytes();
    let began: Instant = Instant::now();
    let output: Output = fixture.run_add(slot_name);
    let took: Duration = began.elapsed();
    let (read_after, written_after): (u64, u64) = read_and_written_bytes();
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(output.status.success(), "the add failed: {said}");
    assert!(
        said.contains("made the worktree as a ZFS clone"),
        "the add was not the ZFS clone: {said}"
    );
    let slot: PathBuf = fixture.slot(slot_name);
    let mut written_files: usize = 0;
    for name in names {
        let in_the_checkout: PathBuf = fixture.root.join(name.as_str());
        let in_the_worktree: PathBuf = slot.join(name.as_str());
        if identity(in_the_checkout.as_path()) != identity(in_the_worktree.as_path()) {
            written_files += 1;
        }
        assert_eq!(
            std::fs::read(in_the_worktree.as_path()).expect("the worktree's file"),
            std::fs::read(in_the_checkout.as_path()).expect("the checkout's file"),
            "{name} differs"
        );
    }
    let timing: String =
        std::fs::read_to_string(fixture.common().join(ADD_TIMING_FILE)).unwrap_or_default();
    println!(
        "MEASUREMENT large-files {label}: large_files={} written_files={written_files} read_bytes={} written_bytes={} seconds={:.3}",
        names.len(),
        read_after - read_before,
        written_after - written_before,
        took.as_secs_f64()
    );
    println!(
        "MEASUREMENT large-files-record {label}: {}",
        timing.lines().last().unwrap_or("no record")
    );
    fixture.clear_the_slot(slot_name);
    return written_files;
}

#[test]
fn the_add_leaves_the_large_files_the_clone_holds_and_says_what_it_reads() {
    if !guest() {
        return;
    }
    let Some(count) = std::env::var(LARGE_FILES_VARIABLE).ok() else {
        println!("UNRUN large-files: {LARGE_FILES_VARIABLE} is unset");
        return;
    };
    let count: usize = count.parse().expect("a number of files");
    let mut fixture: Fixture = Fixture::prepare();
    let names: Vec<String> = commit_the_large_files(&fixture, count);
    let under_test: PathBuf = match std::env::var_os(WRAPPER_VARIABLE) {
        Some(program) => PathBuf::from(program),
        None => fixture.wrapper.clone(),
    };
    let earlier: Option<PathBuf> = std::env::var_os(EARLIER_WRAPPER_VARIABLE).map(PathBuf::from);
    for round in 1..=ROUNDS {
        if let Some(program) = earlier.as_deref() {
            let _written_by_the_earlier: usize = measure_one_add(
                &mut fixture,
                program,
                names.as_slice(),
                format!("earlier round {round}").as_str(),
            );
        }
        let written_files: usize = measure_one_add(
            &mut fixture,
            under_test.as_path(),
            names.as_slice(),
            format!("under-test round {round}").as_str(),
        );
        assert_eq!(
            written_files, 0,
            "the add wrote large files the clone already held"
        );
    }
}

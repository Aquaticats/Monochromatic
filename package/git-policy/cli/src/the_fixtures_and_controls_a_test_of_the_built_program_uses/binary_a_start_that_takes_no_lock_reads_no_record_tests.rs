//! What:
//!  What one start of the wrapper reads of a repository before the command reaches Git,
//!  counted in the calls that read it rather than in seconds:
//!  the directory listings of the record folder,
//!  the directory listings under Git's own rerere cache,
//!  the record files opened,
//!  and the lock files any process of the command created.
//! Why:
//!  Issue 6923 measured 8,306 directory listings and 3,019 opens in the wrapper's own process of one
//!  `git --version` in this repository's main checkout:
//!  3,432 listings of a record folder holding 1,756,015 records,
//!  4,094 under `.git/rr-cache`,
//!  and 514 opens of record files,
//!  which cost about 1.2 s of every Git command.
//!  None of it is the command's business when the command takes no lock:
//!  a lock a killed command left protects nothing from a command that writes no index,
//!  reference,
//!  `HEAD`,
//!  `packed-refs`,
//!  shallow file or reftable list.
//!  So each control here runs the real wrapped binary under `strace` on one disposable repository,
//!  reads every `getdents64` and `openat` of the whole process tree,
//!  attributes each listing to the directory whose descriptor it read,
//!  and compares exact counts with zero.
//!  The arm that takes a lock is the other way round:
//!  a command that does take a lock still runs the pass,
//!  so a killed command's lock is cleared and its own line names it.
//!  One arm holds what a lock-taking start pays as the folder grows:
//!  the calls it lists the record folder in at 4,000 records and at 20,000,
//!  which the reading's bound makes the same number (`lock_holder_record_reads.rs`,
//!  `MOST_ENTRIES_READ`),
//!  and the opens that read a record,
//!  which the bound holds to the same number as well
//!  and which no writer's own record can move.
//!  The measurement at the end reports the four commands of the issue against real Git in the same fixture,
//!  as a ratio with its range from arms taken in turn,
//!  because this host's load moves a single time by more than the cost measured
//!  (`AGENTS.md` rules `NQB` and `TVC`).
//!  The controls need `strace`;
//!  a run without it fails them,
//!  or names each one and passes only when the run states that the absence is known
//!  (`CLI_GIT_STRACE_ABSENT_ACKNOWLEDGED`,
//!  `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/strace_the_controls_run_under.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const counts = countListings(trace, { recordFolder, gitDir }); expect(counts.recordFolderListings).toBe(0);
//! ```

/// The settled removal a fixture whose folder another process may still add to is taken away with.
use super::commit::remove_settled;
/// The planted lock,
/// the record a killed command leaves,
/// and a holder that is proven gone.
use super::killed_holder_lock::{
    a_dead_holder,
    plant_lock,
};
/// `strace`,
///  which these controls run a wrapped command under,
///  and the rule each of them follows when this run has none.
use super::strace::{
    strace_available_or_acknowledged,
    strace_program,
};
use super::support::wrapped;
use crate::support_fixture_directories::fixture;
/// The fixture,
/// the wrapper's own bounded command,
/// a repository,
/// real Git and the readers of what a command left.
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::native_git;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
/// The record folder of a repository and the text one record holds,
///  so a planted record is written the writer's own way.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::{
    folder_of,
    record_text,
};
/// The binding record,
///  its grammar and its writer,
///  so the fixture's worktree records are ones the wrapper's reader accepts.
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    DatasetGuid,
    RequestNonce,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::{
    FolderIdentity,
    Request,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    RequestForm,
};
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
use git_policy_cli::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    home_folder,
    open_or_create_home,
};
/// The folder name of the drawn shadows,
/// which the start must not walk.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SHADOW_DRAWN_FOLDER;
/// The one wait this file makes on a child,
///  with a ceiling of the control's own:
///  the crate's helper that runs a command and waits for it under a bound,
///  rather than `.output()`,
///  whose wait has none.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// `OsStr` is borrowed operating-system text,
/// which names the fixture's repository directory.
use std::ffi::OsStr;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// `Command` starts a program and `Output` is what it left.
use std::process::{
    Command,
    Output,
};
/// `Duration` is a length of time and `Instant` a reading of the clock,
/// which one arm is measured against another with.
use std::time::{
    Duration,
    Instant,
};

/// The calls the trace is asked for,
///  as the value of `strace --trace=`.
///  `getdents64` is the one call that reads a directory's entries,
///  and `openat` and `openat2` are how a file is opened,
///  so these three are every way the wrapper can read a folder or a record.
const TRACED_CALLS: &str = "getdents64,openat,openat2";

/// How many records the large fixture's record folder holds,
///  which is far more than one reading of a folder lists (`lock_holder_record_reads.rs`,
///  `MOST_ENTRIES_READ`) and many more than one `getdents64` returns at once,
///  so the red arm opens every record the pass is willing to read and lists the folder in many calls.
///  The main checkout held 1,756,015 records when issue 6923 was measured,
///  and this is the smallest count that moves both figures off zero and past one call's rounding.
const RECORDS: usize = 20_000;

/// How many records the small fixture's record folder holds,
///  which is far more than one reading of a folder lists and a fifth of `RECORDS`,
///  so a listing that stopped at the reading's bound shows the same calls at both sizes
///  where one that listed the whole folder would show five times as many at `RECORDS`.
const RECORDS_OF_THE_SMALL_FOLDER: usize = 4_000;

/// How many filler records the arm whose planted record the pass must read holds:
///  none,
///  because a reading lists a bounded window of the folder and the record a kill left is the pass's whole question
///  there.
///  A folder of `RECORDS` gives a reading a window this record need not be in,
///  and the arm would fail for the folder's order rather than for the proof.
const NO_FILLER_RECORDS: usize = 0;

/// How many entries the fixture's rerere cache holds,
///  each a directory with the preimage and postimage Git writes in it.
///  One entry would already make the walk descend,
///  and this many keeps the listings of `.git/rr-cache` from being one call's rounding.
const RERERE_ENTRIES: usize = 256;

/// How many reference files the small shape of the status arms holds.
///  The large shape holds more,
///  so a status start whose opens grow with references is told from one that does not.
const SMALL_REFERENCES: usize = 8;

/// How many reference files the large shape of the status arms holds.
const LARGE_REFERENCES: usize = 64;

/// How many linked-worktree administrative folders the small shape of the status arms holds.
const SMALL_WORKTREES: usize = 2;

/// How many linked-worktree administrative folders the large shape of the status arms holds.
const LARGE_WORKTREES: usize = 8;

/// How many times each arm of the measurement runs,
///  taken in turn,
///  so both arms meet the same host load and a median is a median of seven.
const PAIRS: usize = 7;

/// How many binding records the small shape of the worktree-record arm holds.
const FEW_WORKTREE_RECORDS: usize = 2;

/// How many binding records the large shape of the worktree-record arm holds.
const MANY_WORKTREE_RECORDS: usize = 100;

/// How many drawn trees the small shape of the worktree-record arm holds.
const FEW_DRAWN_TREES: usize = 2;

/// How many drawn trees the large shape of the worktree-record arm holds.
const MANY_DRAWN_TREES: usize = 200;

/// What:
///  A fixture time older than any index this test writes,
///  in seconds since the Unix epoch.
/// Why:
///  `status` must rewrite a tracked file's cached stat for the index to need writing on Git 2.98,
///  and a fixed time in 2001 is older than a freshly made index whatever this host's clock says.
///  It is a test fixture time and not a shipped limit.
const STALE_FILE_TIME_SECONDS: u64 = 1_000_000_000;

/// How long this file waits for one traced command,
///  which is the ceiling of its own that the wait carries:
///  every traced start of this file took between ten milliseconds and five seconds on the rented machine,
///  the wrapped command's own `timeout` bound is the shared backstop of ten minutes,
///  and the harness that runs this control is the same ten minutes,
///  so five minutes is thirty times the slowest start measured and ends a `strace` that hangs before either.
const TRACED_CEILING: Duration = Duration::from_secs(300);

/// What:
///  The figures one trace shows of what a start read of its repository,
///  and what it wrote there.
/// Why:
///  Each figure is a call a person can point at in the trace,
///  so a failure names what grew and not a total time nobody can take apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Counts = { recordFolderListings: number; rerereListings: number; refsListings: number; worktreesListings: number; cloneRecordListings: number; cloneRecordOpens: number; drawnListings: number; drawnOpens: number; recordOpens: number; folderOpens: number; recordReads: number; recordWrites: number; refsOpens: number; worktreesOpens: number; gitOpens: number; locksCreated: number };
/// ```
#[derive(Debug, Default, Eq, PartialEq)]
struct Counts {
    /// How many `getdents64` calls read the record folder itself.
    record_folder_listings: usize,
    /// How many `getdents64` calls read any directory of the rerere cache or the cache itself.
    rerere_listings: usize,
    /// How many `getdents64` calls read `refs` or a directory below it.
    refs_listings: usize,
    /// How many `getdents64` calls read `worktrees` or a directory below it.
    worktrees_listings: usize,
    /// How many `getdents64` calls read the worktree-clone record folder.
    clone_record_listings: usize,
    /// How many opens named a path inside the worktree-clone record folder.
    clone_record_opens: usize,
    /// How many `getdents64` calls read a folder of drawn shadows or one of its worktree folders.
    drawn_listings: usize,
    /// How many opens named a path inside the drawn shadows folder.
    drawn_opens: usize,
    /// How many opens named a path inside the record folder,
    ///  which holds the folder's own open,
    ///  every record a reader read and every record a writer wrote.
    record_opens: usize,
    /// How many opens named the record folder itself,
    ///  which is the one call that reads its names.
    folder_opens: usize,
    /// How many opens named a record and asked for no write,
    ///  which is a reader opening the record it listed,
    ///  and is the figure one reading of the folder is held to.
    record_reads: usize,
    /// How many opens named a record and asked to write it,
    ///  which is `note` writing the start's own record:
    ///  one exclusive create for its first line,
    ///  and one append for each line after that
    ///  (`lock_holder_records.rs`).
    ///  It is the figure no reading of the folder decides,
    ///  and the one the four reds of 2026-12-08 moved by one.
    record_writes: usize,
    /// How many opens named a path inside `refs` or below it.
    refs_opens: usize,
    /// How many opens named a path inside `worktrees` or below it.
    worktrees_opens: usize,
    /// How many opens named a path inside the Git directory,
    ///  which includes the record folder's own and is printed with a failure to show the whole of it.
    git_opens: usize,
    /// How many opens created a path ending in `.lock`,
    ///  which is how a command takes a lock of the repository.
    locks_created: usize,
}

/// What:
///  Whether an open call asked to write the name it opened,
///  by any of the flags that say so.
/// Why:
///  One reading of the record folder opens a record to read it and nothing else,
///  and the writer of the start's own record opens that record to write it,
///  so the two are told apart by the flags the call itself carries
///  and no name is guessed at.
///  `O_RDONLY` alone is a read,
///  whether or not `O_NONBLOCK`,
///  `O_CLOEXEC`,
///  `O_NOFOLLOW` or `O_DIRECTORY` stands beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// asksToWrite('openat(AT_FDCWD, "/r/.git/x", O_WRONLY|O_APPEND|O_CLOEXEC) = 3') // true
/// asksToWrite('openat(AT_FDCWD, "/r/.git/x", O_RDONLY|O_NOFOLLOW) = 3')         // false
/// ```
fn asks_to_write(call: &str) -> bool {
    // The flags that mean the caller wants to change what it opened, which no reader of a record asks for.
    const WRITING_FLAGS: &[&str] = &["O_WRONLY", "O_RDWR", "O_CREAT", "O_APPEND", "O_TRUNC"];
    for flag in WRITING_FLAGS {
        if call.contains(flag) {
            return true;
        }
    }
    return false;
}

/// What:
///  Resolve the pathname in a traced `openat` or `openat2` call against its starting directory.
/// Why:
///  An absolute name stands alone.
///  A relative name uses the path printed with the first descriptor.
///  Only the part before the quoted argument can name that directory.
///  A successful call can also print a descriptor for the opened file after the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// openedPath('openat(3</r/holders>, "record", O_RDONLY) = 4</r/holders/record>') // '/r/holders/record'
/// ```
fn opened_path(call: &str) -> Option<PathBuf> {
    // The fixtures use plain pathnames and the trace prints the full quoted argument.
    let (before, quoted) = call.split_once('"')?;
    let (name, _rest) = quoted.split_once('"')?;
    let path: &Path = Path::new(name);
    if path.is_absolute() {
        return Some(path.to_path_buf());
    }
    // With --decode-fds=path the directory is visible even for an open relative to AT_FDCWD.
    let folder: &Path = Path::new(descriptor_path(before)?);
    return Some(folder.join(path));
}

/// What:
///  The path a descriptor was decoded as,
///  which `strace -y` writes as `<path>` after the descriptor's number.
/// Why:
///  A `getdents64` call names only a descriptor,
///  so the directory it read is known from that decoding alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// descriptorPath('getdents64(4</r/.git/rr-cache>, 0x7f, 32768) = 48') // '/r/.git/rr-cache'
/// ```
fn descriptor_path(call: &str) -> Option<&str> {
    // `.find('<')` is the position of the opening angle bracket, or nothing when the descriptor was not decoded.
    let opened: usize = call.find('<')?;
    // The rest of the line from that bracket on, which is what the closing one is looked for in.
    let rest: &str = &call[opened + 1..];
    // `.find('>')` is the position of the closing bracket, or nothing when the line holds none.
    let closed: usize = rest.find('>')?;
    return Some(&rest[..closed]);
}

/// What:
///  Count the listings and the opens of one trace that belong to the fixture's Git directory.
/// Why:
///  The wrapper's cost is what it reads,
///  so the trace is read into the calls that read directories and files,
///  and every figure is attributed to the path the call itself names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function counted(trace: string, recordFolder: string, gitDir: string): Counts;
/// ```
fn counted(
    trace: &str,
    record_folder: &Path,
    git_dir: &Path,
) -> Counts {
    // The directory listing uses the decoded path as printed.
    let record_folder_text: &str = record_folder.to_str().expect("a UTF-8 fixture path");
    // The rerere cache's own path, below the Git directory.
    let rerere_text: String = git_dir
        .join("rr-cache")
        .to_str()
        .expect("a UTF-8 path")
        .to_owned();
    // The references' own path, below the Git directory.
    let refs_path: PathBuf = git_dir.join("refs");
    // The references' own path as text, which is what a listing's decoded descriptor is compared with.
    let refs_text: String = refs_path.to_str().expect("a UTF-8 fixture path").to_owned();
    // The linked worktrees' folder, below the Git directory.
    let worktrees_path: PathBuf = git_dir.join("worktrees");
    // The linked worktrees' folder as text, compared with a decoded listing descriptor.
    let worktrees_text: String = worktrees_path
        .to_str()
        .expect("a UTF-8 fixture path")
        .to_owned();
    // The folder of this repository's worktree-clone records, which the start must not list or read about another worktree.
    let clone_records_path: PathBuf = home_folder(git_dir);
    // The same folder as text, compared with a decoded listing descriptor.
    let clone_records_text: String = clone_records_path
        .to_str()
        .expect("a UTF-8 fixture path")
        .to_owned();
    // The folder of drawn shadows, which the start must not walk.
    let drawn_path: PathBuf = git_dir.join(SHADOW_DRAWN_FOLDER);
    // The same folder as text, compared with a decoded listing descriptor.
    let drawn_text: String = drawn_path
        .to_str()
        .expect("a UTF-8 fixture path")
        .to_owned();
    // The figures this trace shows.
    let mut counts: Counts = Counts::default();
    // `for line in trace.lines()` walks every traced call; a line that is not a call is skipped by the prefixes below.
    for line in trace.lines() {
        // The process ID the line starts with and the call after it, or nothing when the line is a signal or a message.
        let Some((_id, remainder)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        // The call with the process ID removed, which is what the two prefixes below are asked about.
        let call: &str = remainder.trim_start();
        if call.starts_with("getdents64(") {
            // The directory whose descriptor the call read, which is what a listing is attributed to.
            let Some(read) = descriptor_path(call) else {
                continue;
            };
            if read == record_folder_text {
                counts.record_folder_listings += 1;
            }
            if read == rerere_text || read.starts_with(format!("{rerere_text}/").as_str()) {
                counts.rerere_listings += 1;
            }
            if read == refs_text || read.starts_with(format!("{refs_text}/").as_str()) {
                counts.refs_listings += 1;
            }
            if read == worktrees_text || read.starts_with(format!("{worktrees_text}/").as_str()) {
                counts.worktrees_listings += 1;
            }
            if read == clone_records_text {
                counts.clone_record_listings += 1;
            }
            if read == drawn_text || read.starts_with(format!("{drawn_text}/").as_str()) {
                counts.drawn_listings += 1;
            }
            continue;
        }
        if !(call.starts_with("openat(") || call.starts_with("openat2(")) {
            continue;
        }
        // Use the same path for counts and for repeated names.
        let Some(path) = opened_path(call) else {
            continue;
        };
        if path.starts_with(record_folder) {
            counts.record_opens += 1;
            // What: the folder's own open and a record's open are counted apart, by the path being the folder itself.
            // Why:  the folder's open is the listing's, and only a record's opens say what a reading read and what a
            //       writer wrote, so the two figures the control compares are read from the paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (path === recordFolderText) counts.folderOpens += 1;
            // else if (asksToWrite(call)) counts.recordWrites += 1;
            // else counts.recordReads += 1;
            // ```
            if path == record_folder {
                counts.folder_opens += 1;
            } else if asks_to_write(call) {
                counts.record_writes += 1;
            } else {
                counts.record_reads += 1;
            }
        }
        if path.starts_with(refs_path.as_path()) {
            counts.refs_opens += 1;
        }
        if path.starts_with(worktrees_path.as_path()) {
            counts.worktrees_opens += 1;
        }
        if path.starts_with(clone_records_path.as_path()) {
            counts.clone_record_opens += 1;
        }
        if path.starts_with(drawn_path.as_path()) {
            counts.drawn_opens += 1;
        }
        if path.starts_with(git_dir) {
            counts.git_opens += 1;
            // A lock file is the one path a command takes a lock with: Git creates its target's name with `.lock` on the
            //  end and renames it over the target when the work is done.
            if path.as_os_str().as_encoded_bytes().ends_with(b".lock") && call.contains("O_CREAT") {
                counts.locks_created += 1;
            }
        }
    }
    return counts;
}

/// What:
///  One line for each figure a start must show none of,
///  each naming the figure and what it counted,
///  so a failure says which read came back.
/// Why:
///  A control that failed with one number would leave a reader guessing which listing returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = ['record folder listings: 3 should be 0', ...];
/// ```
fn figures_that_must_be_zero(counts: &Counts) -> Vec<String> {
    // The four figures a command that takes no lock must show nothing of.
    let figures: [(&str, usize); 4] = [
        (
            "listings of the record folder",
            counts.record_folder_listings,
        ),
        ("listings under the rerere cache", counts.rerere_listings),
        ("opens of a record", counts.record_opens),
        ("lock files created", counts.locks_created),
    ];
    // The lines for the figures that are not zero, in the order above.
    let mut lines: Vec<String> = Vec::new();
    for (name, seen) in figures {
        if seen != 0 {
            lines.push(format!("  {name}: {seen}, must be 0"));
        }
    }
    return lines;
}

/// What:
///  A fixture with one repository of one commit,
///  a record folder holding `records` records,
///  and a rerere cache holding `RERERE_ENTRIES` entries,
///  which is the repository every control of this file reads.
/// Why:
///  The two folders are what a start pays for in this repository's main checkout,
///  so a fixture that holds neither could not show whether a start reads them.
///  `record_count` is the caller's:
///  one arm wants a folder far past one reading of it,
///  and another wants one reading to hold every record the arm wrote.
///  Every record names a holder of a boot that has ended and no machine of this one,
///  which the proof reads as unknown rather than gone,
///  so no pass of any arm removes the fixture's own records and the counts of a second command are the first one's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { fixture, repo } = fixtureHoldingRecordsAndARerereCache('start-takes-no-lock', RECORDS);
/// ```
fn fixture_holding_records_and_a_rerere_cache(
    name: &str,
    record_count: usize,
) -> (Fixture, PathBuf) {
    // The disposable directory, its `bin/git` link to the built wrapper and its own home.
    let fixture: Fixture = fixture(name);
    // The repository of one empty commit, made by real Git.
    let made: PathBuf = repository(&fixture, OsStr::new("repo"));
    // The same directory with every symbolic link resolved, because a trace names the path the kernel reports and the
    //  fixture's own root may be reached through a link.
    let repo: PathBuf =
        std::fs::canonicalize(made.as_path()).expect("the repository's resolved path");
    // The folder the wrapper records the processes it starts in.
    let records: PathBuf = folder_of(repo.join(".git").as_path());
    std::fs::create_dir_all(records.as_path()).expect("the record folder");
    // The identity every planted record names: a boot that has ended, and no machine, so a reader answers unknown.
    let identity: String = format!("linux:1#{}", "0".repeat(32));
    for number in 0..record_count {
        // The process number the record is named after, which is no process of this table.
        let pid: i64 = 900_000 + i64::try_from(number).expect("a count this small fits");
        // The file the writer would have made: its number and a digest of its identity.
        let file: PathBuf = records.join(format!("{pid}.{}", "a".repeat(32)));
        std::fs::write(
            file.as_path(),
            record_text(&[("self", pid, identity.clone())]),
        )
        .expect("a planted record");
    }
    // The rerere cache, which is Git's own folder of the conflicts it remembers how it resolved.
    let rerere: PathBuf = repo.join(".git/rr-cache");
    std::fs::create_dir_all(rerere.as_path()).expect("the rerere cache");
    for entry in 0..RERERE_ENTRIES {
        // One conflict's own directory, named the way Git names it: the hash of the conflict as hexadecimal text.
        let directory: PathBuf = rerere.join(format!("{entry:040x}"));
        std::fs::create_dir_all(directory.as_path()).expect("a rerere entry");
        std::fs::write(directory.join("preimage"), b"one\n").expect("the conflict's preimage");
        std::fs::write(directory.join("postimage"), b"two\n").expect("the conflict's resolution");
    }
    return (fixture, repo);
}

/// What:
///  Give `repo` a tracked file whose cached stat is older than the file on disk,
///  so an ordinary `git status` refreshes its index entry and writes the index.
/// Why:
///  Git 2.98's `git status` takes the optional index lock only when the index needs a write
///  (`repo_lock_and_update_index_if_able` in `builtin/commit.c` calls `index_needs_write` in `read-cache.c`),
///  while Git 2.56 took that lock on every ordinary status;
///  a stale modification time with unchanged content makes the refresh rewrite the index on both releases,
///  so the tests' lock-taking control proves an optional lock was actually taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeFileSync(repo + '/tracked.txt', 'tracked\n');
/// git(repo, ['add', '--', 'tracked.txt']);
/// git(repo, ['commit', '--quiet', '--message=tracked']);
/// fs.utimesSync(repo + '/tracked.txt', STALE_FILE_TIME_SECONDS, STALE_FILE_TIME_SECONDS);
/// ```
fn a_tracked_file_whose_refresh_writes_the_index(
    fixture: &Fixture,
    repo: &Path,
) {
    let tracked: PathBuf = repo.join("tracked.txt");
    std::fs::write(tracked.as_path(), b"tracked\n").expect("a tracked file");
    git(fixture, repo, &["add", "--", "tracked.txt"]);
    git(fixture, repo, &["commit", "--quiet", "--message=tracked"]);
    let older: std::time::SystemTime =
        std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(STALE_FILE_TIME_SECONDS);
    let file: std::fs::File = std::fs::File::options()
        .write(true)
        .open(tracked.as_path())
        .expect("the tracked file opens");
    file.set_modified(older)
        .expect("the tracked file takes the older time");
}

/// What:
///  Plant `references` reference files under `.git/refs/heads/walked` and `worktrees` administrative folders
///  under `.git/worktrees`,
///  all of which a full lock walk used to descend,
///  each registration holding the `HEAD`,
///  `refs/worktree`,
///  `monochromatic-git-policy-cli/notices`,
///  `-scratch` and `-merges` folders a real registration holds.
/// Why:
///  A start that needs no other worktree must open no more of the Git directory when a repository holds many
///  references and worktree registrations than when it holds few;
///  planting them makes the old walk's growth countable and the new start's equal count visible (issue 7028).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantReferencesAndWorktrees(repo, 64, 8);
/// ```
fn plant_references_and_worktrees(
    repo: &Path,
    references: usize,
    worktrees: usize,
) {
    // The one branch folder below refs that holds the planted reference files.
    let branch_folder: PathBuf = repo.join(".git/refs/heads/walked");
    std::fs::create_dir_all(branch_folder.as_path()).expect("the planted branch folder");
    for number in 0..references {
        // The file one reference takes, holding a syntactically valid object name.
        let reference: PathBuf = branch_folder.join(format!("reference-{number}"));
        std::fs::write(reference, b"0000000000000000000000000000000000000000\n")
            .expect("a planted reference");
    }
    for number in 0..worktrees {
        // One linked worktree's administrative folder, with the HEAD file and folders a registration holds.
        let admin: PathBuf = repo
            .join(".git/worktrees")
            .join(format!("worktree-{number}"));
        std::fs::create_dir_all(admin.as_path()).expect("a planted worktree folder");
        std::fs::write(admin.join("HEAD"), b"ref: refs/heads/main\n")
            .expect("a planted worktree HEAD");
        for folder in [
            "refs/worktree",
            "monochromatic-git-policy-cli/notices",
            "monochromatic-git-policy-cli/work",
            "monochromatic-git-policy-cli-scratch",
            "monochromatic-git-policy-cli-merges",
        ] {
            std::fs::create_dir_all(admin.join(folder))
                .expect("a folder of a linked worktree registration");
        }
    }
}

/// One filled binding record for a fixture's slot,
///  shaped the way the add writes it.
/// Why:
///  The start reads a real record of the family,
///  not a stand-in its reader refuses.
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = filledRecord(slot, registration);
/// ```
fn filled_record(
    slot: &Path,
    registration: &Path,
) -> BindingRecord {
    // One dataset number of the fixture.
    let guid = |value: &str| return DatasetGuid::parse(value).expect("a fixture GUID");
    return BindingRecord {
        claim: 1,
        nonce: RequestNonce::parse("9f2c41d7b0a34e6c8f5d1a2b3c4d5e6f").expect("a fixture nonce"),
        request: Request::with_argument(RequestForm::Branch, b"topic"),
        phase: Phase::Filled,
        settle_reason: None,
        checkout_dataset: String::from("tank/checkout"),
        checkout_dataset_guid: guid("4815162342109876543"),
        repository: b"/fixture/.git".to_vec(),
        repository_identity: FolderIdentity::decode("131074:1763750400:123456789")
            .expect("a fixture identity"),
        slot: slot.as_os_str().as_encoded_bytes().to_vec(),
        slot_identity: Some(
            FolderIdentity::decode("131074:1763750400:123456789").expect("a fixture identity"),
        ),
        registration: Some(registration.as_os_str().as_encoded_bytes().to_vec()),
        registration_identity: Some(
            FolderIdentity::decode("131074:1763750400:123456789").expect("a fixture identity"),
        ),
        pool: String::from("tank"),
        pool_guid: guid("17293822569102704641"),
        origin_snapshot: String::from("tank/checkout@git-worktree-clone-origin-fixture"),
        origin_snapshot_guid: Some(guid("16371409254608711923")),
        origin_snapshot_createtxg: Some(121_293),
        origin_dataset: Some(String::from("tank/checkout")),
        origin_dataset_guid: Some(guid("4815162342109876543")),
        clone_dataset: String::from("tank/monochromatic-git-worktree-clone-datasets/topic"),
        clone_guid: Some(guid("4821193048571903102")),
        clone_createtxg: Some(121_294),
        pointer: Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    };
}

/// What:
///  Plant `worktrees` filled worktree records and `drawn` drawn shadow trees in `repo`'s Git directory,
///  the way live worktrees and a night of landings leave them.
/// Why:
///  The start of an ordinary command must read nothing whose amount grows with worktrees or drawn trees,
///  and both planted sets make that growth countable in one trace.
/// In TS you'd write (pseudocode):
/// ```ts
/// plantWorktreeRecordsAndDrawnTrees(repo, MANY_WORKTREE_RECORDS, MANY_DRAWN_TREES);
/// ```
fn plant_worktree_records_and_drawn_trees(
    repo: &Path,
    worktrees: usize,
    drawn: usize,
) {
    // The Git common directory holding both folders.
    let common: PathBuf = repo.join(".git");
    // The record folder the add's writer publishes into.
    let home: std::fs::File =
        open_or_create_home(common.as_path()).expect("the worktree record home opens");
    // The folder of drawn shadows.
    let drawn_root: PathBuf = common.join(SHADOW_DRAWN_FOLDER);
    // One filled record for every slot, filed under the slot's own name.
    for number in 0..worktrees {
        // The slot's name in the record folder.
        let slot_name: String = format!("worktree-{number}");
        // The slot folder the record names.
        let slot: PathBuf = common
            .join("..")
            .join(".claude")
            .join("worktrees")
            .join(slot_name.as_str());
        // The registration path the record names.
        let registration: PathBuf = common.join("worktrees").join(slot_name.as_str());
        // The record the add of this slot would have written once the worktree was filled.
        let record: BindingRecord = filled_record(slot.as_path(), registration.as_path());
        write_binding(&home, slot_name.as_str(), &record).expect("a planted worktree record");
    }
    // The drawn trees, spread over the worktree folders the sweep walks.
    for number in 0..drawn {
        // Which worktree's drawn folder holds this tree; a fixture with more trees than records puts several in one.
        let folder_number: usize = number % worktrees.max(1);
        // The folder of one worktree's drawn shadows.
        let folder: PathBuf = drawn_root.join(format!("worktree-{folder_number}"));
        // One drawn tree, named as a draw names it.
        let tree: PathBuf = folder.join(format!("drawn-{number:08x}-0000-4000-8000-000000000000"));
        std::fs::create_dir_all(tree.as_path()).expect("a planted drawn tree");
        std::fs::write(tree.join("HEAD"), b"ref: refs/heads/main\n")
            .expect("a file in the drawn tree");
    }
}

/// What:
///  The command `inner` run under `strace` with every call of `TRACED_CALLS` written to `trace`,
///  in the directory and the environment `inner` was given.
/// Why:
///  The counts are only exact when the trace holds every call of the whole process tree,
///  so the trace follows forks,
///  keeps the exits that make a short trace visible,
///  and decodes each descriptor to the path it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outer = strace(['--follow-forks', '-y', `--output=${trace}`], inner);
/// ```
fn traced(
    inner: &Command,
    trace: &Path,
) -> Command {
    // The tracing program, which every control of this file needs and none may assume.
    let mut outer: Command = Command::new(strace_program().expect("strace is installed"));
    outer
        .arg("--follow-forks")
        .arg("--quiet")
        // A fixture's paths are longer than the 32 characters a trace keeps by default.
        .arg("--string-limit=4096")
        .arg("--no-abbrev")
        // The descriptor's path is what attributes a listing to the directory it read.
        .arg("--decode-fds=path")
        .arg(format!("--output={}", trace.display()))
        .arg(format!("--trace={TRACED_CALLS}"))
        .arg(inner.get_program())
        .args(inner.get_args());
    outer.env_clear();
    for (name, setting) in inner.get_envs() {
        if let Some(text) = setting {
            outer.env(name, text);
        }
    }
    if let Some(directory) = inner.get_current_dir() {
        outer.current_dir(directory);
    }
    return outer;
}

/// What:
///  The commands of `TRACED_CALLS` one wrapped invocation made in the fixture's Git directory,
///  traced the way `traced` traces them.
/// Why:
///  Every arm of this file asks the same question of one command,
///  so the run,
///  the trace file and the reading sit in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counts = tracedCounts(fixture, repo, ['rev-parse', 'HEAD'], undefined); // Counts
/// ```
fn traced_counts_and_stderr(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
    optional_locks: Option<&str>,
) -> (Counts, String) {
    // One trace file in the fixture's own root, named after nothing that a second arm would write over.
    let trace: PathBuf = fixture.root.join("trace.txt");
    // The wrapper's own bounded command in the repository, which is the start every arm measures.
    let mut inner: Command = wrapped(fixture);
    inner.current_dir(repo).args(arguments);
    if let Some(value) = optional_locks {
        inner.env("GIT_OPTIONAL_LOCKS", value);
    }
    // The tracing command, built once so the bounded wait below can take it as its own.
    let mut outer: Command = traced(&inner, trace.as_path());
    // The run itself, waited for under this file's own ceiling rather than for as long as it likes.
    let run: Output =
        output_of_within_bound(&mut outer, TRACED_CEILING).expect("strace starts the command");
    assert!(
        run.status.success(),
        "'git {}' failed under the trace: {}",
        arguments.join(" "),
        String::from_utf8_lossy(run.stderr.as_slice())
    );
    // The words the start wrote to standard error, which a control reads when it must say what the command printed.
    let said: String = String::from_utf8_lossy(run.stderr.as_slice()).into_owned();
    // The trace as text, which is what the counts are read from.
    let text: String = std::fs::read_to_string(trace.as_path()).expect("the trace");
    return (
        counted(
            text.as_str(),
            folder_of(repo.join(".git").as_path()).as_path(),
            repo.join(".git").as_path(),
        ),
        said,
    );
}

/// What:
///  `traced_counts_and_stderr` without the words the start wrote.
/// Why:
///  Most arms count a start and never read what it said;
///  one figure serves both,
///  and the words are dropped where nobody reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counts = tracedCounts(fixture, repo, ['rev-parse', 'HEAD'], undefined); // Counts
/// ```
fn traced_counts(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
    optional_locks: Option<&str>,
) -> Counts {
    // The counts of the traced start, its words dropped.
    let (counts, _said): (Counts, String) =
        traced_counts_and_stderr(fixture, repo, arguments, optional_locks);
    return counts;
}

/// What:
///  `#[test] fn a_start_that_takes_no_lock_reads_no_record_and_lists_no_rerere_entry` requires that every command
///  whose answer takes no lock lists the record folder no time and lists nothing under Git's own rerere cache.
/// Why:
///  Issue 6923 measured 3,432 listings of a record folder holding 1,756,015 records and 4,094 listings under
///  `.git/rr-cache` in the wrapper's own process of one `git --version`.
///  A command that writes no index,
///  reference,
///  `HEAD`,
///  `packed-refs`,
///  shallow file or reftable list meets no lock of the pass,
///  and leaves none,
///  so every one of those listings is work whose answer changes nothing it could say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('lists none of them', () => { for (const args of commands) expect(tracedCounts(fixture, repo, args, undefined)).toEqual(zeros); });
/// ```
#[test]
fn a_start_that_takes_no_lock_reads_no_record_and_lists_no_rerere_entry() {
    // The label a run without `strace` is known by, which names this control's own meaning.
    let label: &str = "a_start_that_takes_no_lock_reads_no_record_and_lists_no_rerere_entry";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    // One fixture for the whole control, holding the record folder and the rerere cache every arm reads.
    let (fixture, repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(label, RECORDS);
    // These invocations must leave the record folder alone, even though ordinary
    // status can refresh the index and needs the pass.
    let commands: &[&[&str]] = &[
        &["--version"],
        &["--no-optional-locks", "status", "--short"],
        &["rev-parse", "HEAD"],
        &["rev-list", "--count", "HEAD..HEAD"],
        &["cat-file", "-t", "HEAD"],
        &["log", "--oneline", "-1"],
        &["show", "--stat", "HEAD"],
        &["ls-tree", "HEAD"],
        &["for-each-ref"],
        &["merge-base", "HEAD", "HEAD"],
        &["version"],
    ];
    for arguments in commands {
        // What the one start read, counted in calls, which is the whole claim of this control.
        let counts: Counts = traced_counts(&fixture, repo.as_path(), *arguments, None);
        // The figures that came back off zero, each naming what it counted.
        let differing: Vec<String> = figures_that_must_be_zero(&counts);
        assert!(
            differing.is_empty(),
            "'git {}': the start read and wrote what a command that takes no lock must not, \
             and `opens inside the Git directory` is every open of the whole tree:\n{}\n\
             opens inside the Git directory: {}\nrecord folder: {}",
            arguments.join(" "),
            differing.join("\n"),
            counts.git_opens,
            folder_of(repo.join(".git").as_path()).display()
        );
    }
    // The same Git command must skip the record directory only when the environment
    // actually disables optional locks. Neither run changes this process's environment.
    // Give status an index refresh must rewrite, so Git 2.98 takes its optional lock as Git 2.56 does.
    a_tracked_file_whose_refresh_writes_the_index(&fixture, repo.as_path());
    let status: &[&str] = &["status", "--short"];
    let disabled = traced_counts(&fixture, &repo, status, Some("0"));
    let extra = figures_that_must_be_zero(&disabled);
    assert!(
        extra.is_empty(),
        "read-only status did extra work: {extra:?}"
    );
    let enabled = traced_counts(&fixture, &repo, status, Some("1"));
    assert!(
        enabled.locks_created > 0,
        "the ordinary status must actually take a lock"
    );
    // Ordinary status meets only its own optional index lock: it writes its own record, lists no record folder or
    //  rerere cache and walks no references or worktrees, while the lock it takes is still created.
    assert_eq!(
        enabled.record_folder_listings, 0,
        "ordinary status must list no record folder: it judges only its own index lock"
    );
    assert_eq!(
        enabled.record_reads, 0,
        "ordinary status with no index lock must read no record"
    );
    assert_eq!(
        enabled.rerere_listings, 0,
        "ordinary status must list nothing under the rerere cache"
    );
    assert_eq!(
        enabled.worktrees_listings, 0,
        "ordinary status must list nothing under worktrees"
    );
    assert_eq!(
        enabled.record_writes, 1,
        "ordinary status writes its own one record so a killed status's lock can still be proved gone"
    );
    // The fixture goes, and its records with it.
    remove_settled(&fixture);
}

/// What:
///  `#[test] fn a_start_that_takes_a_lock_still_runs_the_pass` plants the lock a killed command leaves,
///  forwards a command that takes a lock,
///  and requires the lock to be cleared and the command's own line to name it.
/// Why:
///  The skip is for commands that take no lock and for no others:
///  a command that writes the index meets a dead holder's `index.lock` on every start until one of these passes clears
///  it,
///  so a skip that reached this command would leave every `git add` in the repository waiting a minute for a process
///  that will never let go.
///  This arm is also the positive control of the trace above:
///  the same reader must see the record folder listed and the record opened for this command,
///  or the zeroes of the other arm would be a trace that shows nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('clears a dead holder lock', () => { plantLock(repo, 'index.lock', dead); expect(runWrapped(['add', 'a.txt']).stderr).toContain('index.lock'); });
/// ```
#[test]
fn a_start_that_takes_a_lock_still_runs_the_pass() {
    // The label a run without `strace` is known by.
    let label: &str = "a_start_that_takes_a_lock_still_runs_the_pass";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    // The fixture this arm reads, with its record folder and its rerere cache. It holds no filler record, so one
    //  reading of the folder holds the record the kill left below.
    let (fixture, repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(label, NO_FILLER_RECORDS);
    // A command that was killed while it held the index, read while it still ran so its birth was readable.
    let (pid, identity): (i64, String) = a_dead_holder();
    // The index lock, the PID file beside it and the record the killed command left, planted the way a kill leaves them.
    //  The folder holds this record alone, so the pass reads it: a reading lists a bounded window of the folder's names,
    //  and the record of a killed holder outside that window would keep the lock below for a reason this control did not
    //  mean to test.
    plant_lock(
        repo.as_path(),
        "index.lock",
        pid,
        Some(&identity),
        "0-the-killed-command",
    );
    std::fs::write(repo.join("a.txt"), b"a change to stage\n").expect("a change to stage");
    // One trace file of this arm's own, so the other arm's trace is not read here.
    let trace: PathBuf = fixture.root.join("add-trace.txt");
    // The wrapper's own bounded command, which is the `git add` a person would type.
    let mut inner: Command = wrapped(&fixture);
    inner.current_dir(repo.as_path()).args(["add", "a.txt"]);
    // The tracing command, built once so the bounded wait below can take it as its own.
    let mut outer: Command = traced(&inner, trace.as_path());
    // The traced add, waited for under this file's own ceiling, and its figures show whether the pass ran.
    let run: Output =
        output_of_within_bound(&mut outer, TRACED_CEILING).expect("strace starts the command");
    assert_eq!(
        run.status.code(),
        Some(0),
        "the add must go on rather than wait for a holder that is gone: {}",
        String::from_utf8_lossy(run.stderr.as_slice())
    );
    assert!(
        !repo.join(".git/index.lock").exists(),
        "the lock the killed command left must be cleared by the add"
    );
    // What the add said, which must name the file it removed and the number the PID file held.
    let said: String = String::from_utf8_lossy(run.stderr.as_slice()).into_owned();
    assert!(
        said.contains("index.lock"),
        "the add's own line must name the lock it cleared, and it said {said:?}"
    );
    // The trace as text, which the positive control reads.
    let text: String = std::fs::read_to_string(trace.as_path()).expect("the trace");
    // What the add's start read of the repository, which a command that takes a lock must have read.
    let counts: Counts = counted(
        text.as_str(),
        folder_of(repo.join(".git").as_path()).as_path(),
        repo.join(".git").as_path(),
    );
    assert!(
        counts.record_folder_listings > 0,
        "the pass must still list the record folder for a command that takes a lock, and this trace shows none"
    );
    assert!(
        counts.record_opens > 0,
        "the pass must still read the repository's records for a command that takes a lock, and this trace shows none"
    );
    assert!(
        counts.locks_created > 0,
        "the add itself must take the index lock, or the trace cannot show a lock being taken at all"
    );
    // The fixture goes, and its records with it.
    remove_settled(&fixture);
}

/// What:
///  `#[test] fn an_ordinary_command_opens_no_more_with_many_worktree_records_and_drawn_trees` runs `cat-file -t HEAD`
///  under the trace against a repository with a few and one with many filled worktree records and drawn shadow trees,
///  and requires the same opens and listings of the worktree-clone record folder and the drawn folder at both sizes.
/// Why:
///  A repository of about a hundred worktrees held a record of each in `worktree-clones/v1` and hundreds of drawn trees
///  in `shadow-drawn`;
///  a start that read every record and walked every drawn tree cost seconds before Git started.
///  An ordinary command in the main checkout needs no other worktree's record and no drawn tree,
///  so its reads cannot grow with either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const small = tracedCounts(fewFixture, fewRepo, ['cat-file', '-t', 'HEAD'], undefined);
/// const large = tracedCounts(manyFixture, manyRepo, ['cat-file', '-t', 'HEAD'], undefined);
/// expect(large.gitOpens).toBe(small.gitOpens); expect(large.cloneRecordOpens).toBe(0); expect(large.drawnOpens).toBe(0);
/// ```
#[test]
fn an_ordinary_command_opens_no_more_with_many_worktree_records_and_drawn_trees() {
    // The label a run without `strace` is known by, which names this control's own meaning.
    let label: &str =
        "an_ordinary_command_opens_no_more_with_many_worktree_records_and_drawn_trees";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    // The two fixtures, each with a repository of one commit and no filler lock-holder records.
    let (small_fixture, small_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache("worktree-records-small", NO_FILLER_RECORDS);
    let (large_fixture, large_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(label, NO_FILLER_RECORDS);
    // Plant the few and the many worktree records and drawn trees.
    plant_worktree_records_and_drawn_trees(
        small_repo.as_path(),
        FEW_WORKTREE_RECORDS,
        FEW_DRAWN_TREES,
    );
    plant_worktree_records_and_drawn_trees(
        large_repo.as_path(),
        MANY_WORKTREE_RECORDS,
        MANY_DRAWN_TREES,
    );
    // Positive control: the fixture really holds the records and trees the arms compare.
    assert!(
        home_folder(large_repo.join(".git").as_path())
            .join("worktree-99.binding")
            .is_file(),
        "the large fixture holds many worktree records"
    );
    assert!(
        large_repo.join(".git").join(SHADOW_DRAWN_FOLDER).exists(),
        "the large fixture holds drawn trees"
    );
    // One ordinary read-only command in each repository, traced the way every arm of this file is.
    let command: &[&str] = &["cat-file", "-t", "HEAD"];
    let small: Counts = traced_counts(&small_fixture, small_repo.as_path(), command, None);
    let large: Counts = traced_counts(&large_fixture, large_repo.as_path(), command, None);
    eprintln!(
        "cat-file -t HEAD: at {} worktree records and {} drawn trees the start opened {} paths inside the Git \
         directory ({} worktree-clone record opens, {} drawn opens), listed the worktree-clone record folder {} \
         times and the drawn folder {} times; at {} records and {} drawn trees it opened {} paths inside the Git \
         directory ({} worktree-clone record opens, {} drawn opens), listed the record folder {} times and the drawn \
         folder {} times",
        FEW_WORKTREE_RECORDS,
        FEW_DRAWN_TREES,
        small.git_opens,
        small.clone_record_opens,
        small.drawn_opens,
        small.clone_record_listings,
        small.drawn_listings,
        MANY_WORKTREE_RECORDS,
        MANY_DRAWN_TREES,
        large.git_opens,
        large.clone_record_opens,
        large.drawn_opens,
        large.clone_record_listings,
        large.drawn_listings,
    );
    for (name, counts) in [("small", &small), ("large", &large)] {
        assert_eq!(
            counts.clone_record_opens, 0,
            "{name}: an ordinary command opens no worktree-clone record"
        );
        assert_eq!(
            counts.drawn_opens, 0,
            "{name}: an ordinary command opens nothing under the drawn folder"
        );
    }
    assert_eq!(
        large.git_opens, small.git_opens,
        "an ordinary command opens the same number of paths inside the Git directory with many worktree records and drawn trees as with few"
    );
    assert_eq!(
        large.clone_record_listings, small.clone_record_listings,
        "an ordinary command lists the worktree-clone record folder as often at the large shape as at the small one"
    );
    assert_eq!(
        large.drawn_listings, small.drawn_listings,
        "an ordinary command lists drawn folders as often at the large shape as at the small one"
    );
    // Both fixtures go, and their records with them.
    remove_settled(&small_fixture);
    remove_settled(&large_fixture);
}

/// What:
///  `#[test] fn a_status_start_does_not_grow_with_references_worktrees_or_records` runs ordinary `status` under the
///  trace against a small and a large fixture and requires the same opens of the Git directory,
///  no listing of refs or worktrees and no read of a record.
/// Why:
///  Ordinary status asks only for Git's optional index lock,
///  so it needs no walk of the Git directory and no record window when no index lock stands.
///  The small fixture holds `SMALL_REFERENCES` references,
///  `SMALL_WORKTREES` worktree registrations and `RECORDS_OF_THE_SMALL_FOLDER` records;
///  the large one holds `LARGE_REFERENCES`,
///  `LARGE_WORKTREES` and `RECORDS`.
///  A walk that descends references,
///  worktrees or the record folder moves the opens and listings between the two,
///  and the printed line shows what one start opened at each size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const small = tracedCounts(smallFixture, smallRepo, ['status', '--short'], undefined);
/// const large = tracedCounts(largeFixture, largeRepo, ['status', '--short'], undefined);
/// expect(large.git_opens).toBe(small.git_opens);
/// ```
#[test]
fn a_status_start_does_not_grow_with_references_worktrees_or_records() {
    // The label a run without `strace` is known by, which names this control's own meaning.
    let label: &str = "a_status_start_does_not_grow_with_references_worktrees_or_records";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    // The two fixtures: a small repository and one five times larger in records and larger in refs and worktrees.
    let (small_fixture, small_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(
            "status-small-shape",
            RECORDS_OF_THE_SMALL_FOLDER,
        );
    plant_references_and_worktrees(small_repo.as_path(), SMALL_REFERENCES, SMALL_WORKTREES);
    let (large_fixture, large_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(label, RECORDS);
    plant_references_and_worktrees(large_repo.as_path(), LARGE_REFERENCES, LARGE_WORKTREES);
    // Give each status an index refresh must rewrite, so Git 2.98 takes its optional lock as Git 2.56 does.
    a_tracked_file_whose_refresh_writes_the_index(&small_fixture, small_repo.as_path());
    a_tracked_file_whose_refresh_writes_the_index(&large_fixture, large_repo.as_path());
    // One ordinary status in each fixture, traced the way every arm of this file is.
    let status: &[&str] = &["status", "--short"];
    let small: Counts = traced_counts(&small_fixture, small_repo.as_path(), status, None);
    let large: Counts = traced_counts(&large_fixture, large_repo.as_path(), status, None);
    eprintln!(
        "ordinary status: at {} references, {} worktrees and {} records the start opened {} paths inside the Git \
         directory ({} under refs, {} under worktrees), listed refs {} and worktrees {} times, listed the record \
         folder {} times and read {} records; at {} references, {} worktrees and {} records it opened {} paths \
         inside the Git directory ({} under refs, {} under worktrees), listed refs {} and worktrees {} times, listed \
         the record folder {} times and read {} records",
        SMALL_REFERENCES,
        SMALL_WORKTREES,
        RECORDS_OF_THE_SMALL_FOLDER,
        small.git_opens,
        small.refs_opens,
        small.worktrees_opens,
        small.refs_listings,
        small.worktrees_listings,
        small.record_folder_listings,
        small.record_reads,
        LARGE_REFERENCES,
        LARGE_WORKTREES,
        RECORDS,
        large.git_opens,
        large.refs_opens,
        large.worktrees_opens,
        large.refs_listings,
        large.worktrees_listings,
        large.record_folder_listings,
        large.record_reads,
    );
    for (name, counts) in [("small", &small), ("large", &large)] {
        // What: the figures no ordinary status may move at either fixture size.
        // Why:  each one is a read a full lock walk makes, and this start must make none of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(counts.recordFolderListings).toBe(0);
        // ```
        assert_eq!(
            counts.record_folder_listings, 0,
            "{name}: no record folder listing"
        );
        assert_eq!(counts.record_reads, 0, "{name}: no record read");
        assert_eq!(counts.rerere_listings, 0, "{name}: no rerere listing");
        assert_eq!(counts.worktrees_listings, 0, "{name}: no worktrees listing");
        assert_eq!(
            counts.worktrees_opens, 0,
            "{name}: no worktree registration open"
        );
        assert!(
            counts.record_writes > 0,
            "{name}: the start writes its own record"
        );
        assert!(
            counts.locks_created > 0,
            "{name}: ordinary status takes its optional index lock"
        );
    }
    assert_eq!(
        large.git_opens, small.git_opens,
        "a status start opens the same number of paths inside the Git directory at the large shape as at the small one"
    );
    assert_eq!(
        large.refs_opens, small.refs_opens,
        "a status start opens the same number of paths under refs at both shapes"
    );
    assert_eq!(
        large.refs_listings, small.refs_listings,
        "a status start lists refs the same number of times at both shapes"
    );
    assert_eq!(
        large.worktrees_opens, small.worktrees_opens,
        "a status start opens the same number of worktree registrations at both shapes"
    );
    // Both fixtures go, and their records with them.
    remove_settled(&small_fixture);
    remove_settled(&large_fixture);
}

/// What:
///  `#[test] fn a_lock_taking_start_does_not_grow_with_linked_worktree_registrations` runs a command the wrapper
///  sends through the full lock pass against a small and a large fixture,
///  and requires the same opens of the Git directory and no open or listing of a registration.
/// Why:
///  Issue 7028 measured every command that runs the lock pass opening each folder under `.git/worktrees`,
///  about 2,500 paths with 200 worktrees.
///  A command that needs nothing of another worktree opens none of its files,
///  so the count cannot grow with the number of registrations.
///  The command is `git ls-files`,
///  the read-only command the issue measured;
///  the wrapper sends it through the full pass because it is not in the list of answers that take no lock,
///  and the trace's own record write and record-folder listing show that the pass ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const small = tracedCounts(smallFixture, smallRepo, ['ls-files'], undefined);
/// const large = tracedCounts(largeFixture, largeRepo, ['ls-files'], undefined);
/// expect(large.gitOpens).toBe(small.gitOpens); expect(large.worktreesOpens).toBe(0);
/// ```
#[test]
fn a_lock_taking_start_does_not_grow_with_linked_worktree_registrations() {
    // The label a run without `strace` is known by, which names this control's own meaning.
    let label: &str = "a_lock_taking_start_does_not_grow_with_linked_worktree_registrations";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    // The two fixtures: a small repository and one four times larger in worktree registrations.
    let (small_fixture, small_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache("worktrees-small-shape", NO_FILLER_RECORDS);
    plant_references_and_worktrees(small_repo.as_path(), SMALL_REFERENCES, SMALL_WORKTREES);
    let (large_fixture, large_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(label, NO_FILLER_RECORDS);
    plant_references_and_worktrees(large_repo.as_path(), LARGE_REFERENCES, LARGE_WORKTREES);
    // One read-only command the wrapper sends through the full pass, traced the way every arm of this file is.
    let command: &[&str] = &["ls-files"];
    let small: Counts = traced_counts(&small_fixture, small_repo.as_path(), command, None);
    let large: Counts = traced_counts(&large_fixture, large_repo.as_path(), command, None);
    eprintln!(
        "git ls-files: at {} worktrees the start opened {} paths inside the Git directory ({} under worktrees), \
         listed worktrees {} times and listed the record folder {} times; at {} worktrees it opened {} paths inside \
         the Git directory ({} under worktrees), listed worktrees {} times and listed the record folder {} times",
        SMALL_WORKTREES,
        small.git_opens,
        small.worktrees_opens,
        small.worktrees_listings,
        small.record_folder_listings,
        LARGE_WORKTREES,
        large.git_opens,
        large.worktrees_opens,
        large.worktrees_listings,
        large.record_folder_listings,
    );
    // Positive control: the trace saw the start's own record and its pass over the repository.
    assert!(
        small.record_writes > 0 && small.git_opens > 0,
        "the traced start wrote its own record and read the Git directory"
    );
    for (name, counts) in [("small", &small), ("large", &large)] {
        assert_eq!(
            counts.worktrees_opens, 0,
            "{name}: a command that needs no other worktree opens no registration"
        );
        assert_eq!(
            counts.worktrees_listings, 0,
            "{name}: a command that needs no other worktree lists no registration"
        );
    }
    assert_eq!(
        large.git_opens, small.git_opens,
        "the start opens the same number of paths inside the Git directory at either count of worktrees"
    );
    // Both fixtures go, and their records with them.
    remove_settled(&small_fixture);
    remove_settled(&large_fixture);
}

/// What:
///  `#[test] fn a_status_clears_its_own_abandoned_index_lock_and_leaves_other_locks_to_a_full_pass` plants a dead
///  holder's `index.lock` and another abandoned lock,
///  runs ordinary `status`,
///  and requires status to clear only the index lock and name it,
///  while a later `git add` clears the other lock.
/// Why:
///  Ordinary status meets only its own optional index lock,
///  so that lock is still found by the command it would meet.
///  A lock of another name belongs to a command that must take a lock,
///  and its full pass still finds and clears it.
///  The control therefore holds both requirements together:
///  the optional pass repairs what status meets,
///  and the full pass is not skipped for the command it would stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantLock(repo, 'index.lock', dead); plantLock(repo, 'packed-refs.lock', dead);
/// const statusRun = runWrapped(['status', '--short']);
/// expect(indexLock).not.toExist(); expect(otherLock).toExist();
/// const addRun = runWrapped(['add', 'a.txt']); expect(otherLock).not.toExist();
/// ```
#[test]
fn a_status_clears_its_own_abandoned_index_lock_and_leaves_other_locks_to_a_full_pass() {
    // The label a run without `strace` is known by.
    let label: &str =
        "a_status_clears_its_own_abandoned_index_lock_and_leaves_other_locks_to_a_full_pass";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    // The fixture holds no filler record, so one reading of the folder holds the two records planted below.
    let (fixture, repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(label, NO_FILLER_RECORDS);
    // A command that was killed while it held the index, read while it still ran so its birth was readable.
    let (pid, identity): (i64, String) = a_dead_holder();
    // Both locks the dead holder could leave; status meets only the index lock.
    plant_lock(
        repo.as_path(),
        "index.lock",
        pid,
        Some(&identity),
        "0-status-dead-index",
    );
    plant_lock(
        repo.as_path(),
        "packed-refs.lock",
        pid,
        Some(&identity),
        "1-status-dead-other",
    );
    // Ordinary status meets and clears its own optional index lock and prints the line naming it.
    let mut status: Command = wrapped(&fixture);
    status
        .current_dir(repo.as_path())
        .args(["status", "--short"]);
    let status_run: Output =
        output_of_within_bound(&mut status, TRACED_CEILING).expect("status starts");
    assert_eq!(
        status_run.status.code(),
        Some(0),
        "status goes on after clearing an abandoned index lock: {}",
        String::from_utf8_lossy(status_run.stderr.as_slice())
    );
    assert!(
        !repo.join(".git/index.lock").exists(),
        "status must clear the optional index lock whose holder is gone"
    );
    let said: String = String::from_utf8_lossy(status_run.stderr.as_slice()).into_owned();
    assert!(
        said.contains("index.lock"),
        "status's own line must name the lock it cleared, and it said {said:?}"
    );
    assert!(
        repo.join(".git/packed-refs.lock").exists(),
        "status must leave a lock of another name to the command that would stop on it"
    );
    assert!(
        repo.join(".git/cli-git-lock-holders/1-status-dead-other")
            .exists(),
        "status must not sweep the record that can explain the other standing lock"
    );
    // A lock-taking command still runs the full pass and clears the lock status left.
    std::fs::write(repo.join("a.txt"), b"a change to stage\n").expect("a change to stage");
    let mut add: Command = wrapped(&fixture);
    add.current_dir(repo.as_path()).args(["add", "a.txt"]);
    let add_run: Output = output_of_within_bound(&mut add, TRACED_CEILING).expect("the add starts");
    assert_eq!(
        add_run.status.code(),
        Some(0),
        "the add goes on after clearing the other abandoned lock: {}",
        String::from_utf8_lossy(add_run.stderr.as_slice())
    );
    assert!(
        !repo.join(".git/packed-refs.lock").exists(),
        "the full pass of a lock-taking command must clear the abandoned lock status left"
    );
    let add_said: String = String::from_utf8_lossy(add_run.stderr.as_slice()).into_owned();
    assert!(
        add_said.contains("packed-refs.lock"),
        "the add's own line must name the lock it cleared, and it said {add_said:?}"
    );
    // The fixture goes, and its records with it.
    remove_settled(&fixture);
}

/// What:
///  The trace of one lock-taking start of the wrapper:
///  a `git add` of a changed file,
///  which takes the index lock and so runs the pass,
///  traced the way `traced` traces every arm of this file.
/// Why:
///  A command whose answer takes no lock skips the pass,
///  so what one reading of the record folder costs is counted through a command that takes one.
///  Each arm names its own trace file,
///  so two fixtures of one control cannot read each other's trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trace = lockTakingStartsTrace(fixture, repo, 'large-trace.txt'); // the trace's text
/// ```
fn lock_taking_starts_trace(
    fixture: &Fixture,
    repo: &Path,
    trace_name: &str,
) -> String {
    // The file the add stages, changed first so the add has work of its own to do under the trace.
    std::fs::write(repo.join("a.txt"), b"a change to stage\n").expect("a change to stage");
    // The trace file of this arm's own, in the fixture's root.
    let trace: PathBuf = fixture.root.join(trace_name);
    // The wrapper's own bounded command, which is the `git add` a person would type.
    let mut inner: Command = wrapped(fixture);
    inner.current_dir(repo).args(["add", "a.txt"]);
    // The tracing command, built once so the bounded wait below can take it as its own.
    let mut outer: Command = traced(&inner, trace.as_path());
    // The traced add, waited for under this file's own ceiling.
    let run: Output =
        output_of_within_bound(&mut outer, TRACED_CEILING).expect("strace starts the command");
    assert!(
        run.status.success(),
        "the traced add failed: {}",
        String::from_utf8_lossy(run.stderr.as_slice())
    );
    return std::fs::read_to_string(trace.as_path()).expect("the trace");
}

/// What:
///  The listing calls the reading of the record folder made in one trace:
///  the calls of the last run of `getdents64` calls on that folder by one process.
/// Why:
///  A pass lists the record folder twice over,
///  and only one of them is a reading of it:
///  until this round the walk of the Git directory read the folder's entries up to its own entry bound
///  (`abandoned_locks.rs`,
///  `MOST_ENTRIES`),
///  and the reading that judges the locks reads a window of it
///  (`lock_holder_record_reads.rs`,
///  `MOST_ENTRIES_READ`).
///  The two folder names that hold no lock of the worktree's state are in the walk's skip list now
///  (`abandoned_locks.rs`,
///  `SKIPPED_FOLDERS`,
///  whose `cli-git-lock-holders` is this folder),
///  so the walk lists the folder no time at all and every listing of it is the reading's own.
///  The reading is the last thing a command lists the folder for:
///  what follows it is the opening of the records it read and the sweep of the ones that explain nothing,
///  and neither lists the folder again.
///  Measured on a rented machine's btrfs at 4,000 and at 20,000 records of the same names,
///  one start's trace held two such runs before the walk skipped the folder,
///  the reading's and the walk's,
///  and holds the reading's alone since.
///  The walk's own made 9 calls at the small folder and 16 at the large one.
///  The reading's made two at either size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readingListings(trace, folder) // 2
/// ```
fn reading_listings(
    trace: &str,
    folder: &Path,
) -> usize {
    // The folder as text, which is how the trace spells the descriptor's path.
    let folder_text: &str = folder.to_str().expect("a UTF-8 fixture path");
    // The process and the call of every traced line, in the trace's own order.
    let mut calls: Vec<(&str, &str)> = Vec::new();
    for line in trace.lines() {
        let Some((id, remainder)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        calls.push((id, remainder.trim_start()));
    }
    // Whether a call is a listing of the record folder, by the descriptor's decoded path.
    let mut listing: Vec<bool> = Vec::with_capacity(calls.len());
    for (_, call) in &calls {
        let read: Option<&str> = match call.starts_with("getdents64(") {
            true => descriptor_path(call),
            false => None,
        };
        listing.push(read == Some(folder_text));
    }
    // The runs: a listing call that the line after it continues in the same process, and the calls in between.
    let mut runs: Vec<usize> = Vec::new();
    // The length of the run being walked, and whether the last call was a listing of the folder.
    let mut length: usize = 0;
    for index in 0..calls.len() {
        let continues: bool = listing[index]
            && index > 0
            && listing[index - 1]
            && calls[index].0 == calls[index - 1].0;
        if !listing[index] {
            if length > 0 {
                runs.push(length);
                length = 0;
            }
            continue;
        }
        length = match continues {
            true => length + 1,
            false => 1,
        };
    }
    if length > 0 {
        runs.push(length);
    }
    return runs.last().copied().unwrap_or(0);
}

/// What:
///  Which opens of a record a walk of one trace counts:
///  the reads,
///  which are one reading of the folder,
///  or the writes,
///  which are the start writing its own record.
/// Why:
///  The reds of 2026-12-08 print one record opened 3 and 4 times,
///  and the count alone cannot say whether a reading read a record it listed once more
///  or the start wrote its own record one more line,
///  so the two kinds are counted apart:
///  the reads are what the control holds to the folder's size,
///  and the writes are printed and named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Opens = 'read' | 'written';
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
enum Opens {
    /// An open that asked for no write,
    ///  which is a reader opening a record.
    Read,
    /// An open that asked to write,
    ///  which is the start writing its own record.
    Written,
}

impl Opens {
    /// What:
    ///  Whether one open call is of the kind this value names.
    /// Why:
    ///  The walk asks this of each call,
    ///  and the flags the call carries decide and no name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// (opens, call) => opens === 'written' ? asksToWrite(call) : !asksToWrite(call);
    /// ```
    fn accepts(
        self,
        call: &str,
    ) -> bool {
        // What: the call's own answer about whether it writes, which is what tells the two kinds apart.
        // Why:  one walk serves the two questions, so the classifier is the one `asks_to_write` states.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const writing = asksToWrite(call);
        // ```
        let writing: bool = asks_to_write(call);
        // What: the kind this value names, as a plain three-way answer.
        // Why:  `match` on the enum is exhaustive, so a kind added later cannot be counted as another.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self === 'either' ? true : self === 'written' ? writing : !writing;
        // ```
        return match self {
            Opens::Read => !writing,
            Opens::Written => writing,
        };
    }
}

/// What:
///  The record names one trace opened more than once in the way `opens` names,
///  each with how many times it opened it,
///  in the folder's own order of names.
/// Why:
///  A red of the control below printed 516 record opens at the small folder and 517 at the large one,
///  and a count alone cannot say whether one record was opened twice or one more record was opened:
///  the names are what tells those two apart,
///  and each is a name this control's own fixture wrote,
///  or else the start's own record,
///  which the printed name itself says by its process number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repeated = namesOpenedMoreThanOnce(largeTrace, folder, 'read'); // [['record-0001', 2]]
/// ```
fn names_opened_more_than_once(
    trace: &str,
    record_folder: &Path,
    opens: Opens,
) -> Vec<(String, usize)> {
    // What: how often this trace opened each record, counted by the first name below the folder.
    // Why:  the record a reading opens is one file in the folder, and the call's path names it that way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = new Map<string, number>();
    // ```
    let mut opened: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for line in trace.lines() {
        // The process ID the line starts with and the call after it, or nothing when the line is a signal or a message.
        let Some((_id, remainder)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let call: &str = remainder.trim_start();
        if !(call.starts_with("openat(") || call.starts_with("openat2(")) {
            continue;
        }
        // Use the same path for counts and for repeated names.
        let Some(path) = opened_path(call) else {
            continue;
        };
        // What: an open of the other kind than the one this walk counts is skipped here.
        // Why:  a reading's opens and the writer's opens are asked for apart, so a record opened once by each is not read
        //       as a record opened twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!opens.accepts(call)) continue;
        // ```
        if !opens.accepts(call) {
            continue;
        }
        // An open of the directory itself (including ".") has no record name.
        let Ok(below) = path.strip_prefix(record_folder) else {
            continue;
        };
        let Some(name) = below.iter().next() else {
            continue;
        };
        let times: &mut usize = opened
            .entry(name.to_string_lossy().into_owned())
            .or_insert(0);
        *times += 1;
    }
    let mut repeated: Vec<(String, usize)> = Vec::new();
    for (name, times) in opened {
        if times > 1 {
            repeated.push((name, times));
        }
    }
    return repeated;
}

/// What:
///  The sentence a failed record-opens assertion prints:
///  the record names each arm opened more than once.
/// Why:
///   It reads both traces,
///   so it is called only from that assertion's message,
///  and it is one function rather than a `format!` among a message's arguments,
///  which the crate's lint refuses as a format inside a format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = repeatedNamesSentence(smallTrace, smallFolder, largeTrace, largeFolder);
/// ```
fn repeated_names_sentence(
    small_trace: &str,
    small_folder: &Path,
    large_trace: &str,
    large_folder: &Path,
    opens: Opens,
) -> String {
    // What: the small arm's repeated names, and the large arm's, as the sentence's two halves.
    // Why:  each half is read from its own trace, and this is the only place both are held together.
    let small: String =
        at_most(names_opened_more_than_once(small_trace, small_folder, opens).as_slice());
    let large: String =
        at_most(names_opened_more_than_once(large_trace, large_folder, opens).as_slice());
    // What: the word the sentence names the kind of open with: read or written.
    // Why:  a reader of a red has to know whether a reading read a record again or a start wrote it again,
    //       and one word says which.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verb = opens === Opens.Read ? 'read' : 'written';
    // ```
    let verb: &str = match opens {
        Opens::Read => "read",
        Opens::Written => "written",
    };
    return format!(
        "the records {verb} more than once were, at the small folder, {small}; and at the large one, {large}"
    );
}

/// What:
///  At most eight of those names as one line,
///  and how many were left out.
/// Why:
///  A message holds what a reader needs and never a whole folder's listing:
///  a fault that opened every record twice would otherwise put the folder in the run's log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = atMost([['record-0001', 2]]); // 'record-0001 twice'
/// ```
fn at_most(names: &[(String, usize)]) -> String {
    if names.is_empty() {
        return String::from("no record was opened more than once");
    }
    // The names this line prints, which is the first eight of them.
    let mut shown: Vec<String> = Vec::new();
    for (name, times) in names.iter().take(8) {
        shown.push(format!("{name} {times} times"));
    }
    let left: usize = names.len().saturating_sub(8);
    if left == 0 {
        return shown.join(", ");
    }
    return format!("{}, and {left} more", shown.join(", "));
}

/// What:
///  `#[test] fn a_start_that_takes_a_lock_lists_nothing_of_the_rerere_cache_and_lists_the_record_folder_only_as_the_reading_does`
///  requires one lock-taking start of a fixture that holds a record folder and a rerere cache
///  to list nothing under the rerere cache,
///  and to list the record folder in exactly the calls one reading of it makes.
/// Why:
///  The pass walks the Git directory before the invocation is planned,
///  through `walked` (`abandoned_locks.rs`),
///  and a walk that descends into Git's own rerere cache and into the wrapper's record folder
///  pays for both on every start that takes a lock.
///  Issue 6923 measured 4,094 listings under `.git/rr-cache`
///  and 3,432 of a folder holding 1,756,015 records.
///  Neither folder can hold a lock of the worktree's state.
///  Git takes its rerere lock as `MERGE_RR.lock` at the top of the Git directory,
///  through `repo_hold_lock_file_for_update` in `rerere.c` of the Git this machine runs;
///  an `rr-cache` entry holds the conflict's `preimage`,
///  `postimage` and `thisimage`;
///  and the record folder holds the records `lock_holder_records.rs` writes and no lock.
///  So the two names are in the walk's skip list,
///  and this arm is the control of that.
///  The figure under the rerere cache is a count of zero,
///  and the record folder's listings are the reading's own and nothing else.
///  The arm is the counterpart of `a_start_that_takes_no_lock_reads_no_record_and_lists_no_rerere_entry`:
///  that one holds a start that takes no lock to nothing at all,
///  and this one holds a start that does take one to the pass's own work and no more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('walks no folder that holds no lock', () => { const c = counts(addTrace); expect(c.rerereListings).toBe(0); expect(c.recordFolderListings).toBe(readingListings(addTrace)); });
/// ```
#[test]
fn a_start_that_takes_a_lock_lists_nothing_of_the_rerere_cache_and_lists_the_record_folder_only_as_the_reading_does()
 {
    // The label a run without `strace` is known by, which names this control's own meaning.
    let label: &str = "a_start_that_takes_a_lock_lists_nothing_of_the_rerere_cache_and_lists_the_record_folder_only_as_the_reading_does";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    // The fixture this arm reads: a record folder far past one reading of it, and the rerere cache the arms above hold
    //  too. Its records name a boot that has ended and no machine, which the proof reads as unknown, so no pass of this
    //  arm sweeps them and the second start would meet the first one's folder.
    let (fixture, repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(label, RECORDS_OF_THE_SMALL_FOLDER);
    // The record folder of the fixture's repository, which the reading lists and the walk must not list again.
    let folder: PathBuf = folder_of(repo.join(".git").as_path());
    // One `git add`, which takes the index lock and so runs the pass whole, traced the way every arm of this file is.
    let trace_text: String =
        lock_taking_starts_trace(&fixture, repo.as_path(), "add-walks-no-folder-trace.txt");
    // Every figure the trace shows of what that start read of the repository.
    let counts: Counts = counted(
        trace_text.as_str(),
        folder.as_path(),
        repo.join(".git").as_path(),
    );
    // The listing calls one reading of the record folder made in this trace, which is the whole of what the folder's
    //  listing may cost a lock-taking start now.
    let reading: usize = reading_listings(trace_text.as_str(), folder.as_path());
    eprintln!(
        "a start that takes a lock: listings under the rerere cache {}, listings of the record folder {}, one reading of it {}; \
         record opens {}",
        counts.rerere_listings, counts.record_folder_listings, reading, counts.record_opens,
    );
    // The positive control: a trace that listed the folder no time would satisfy the equality below with nothing on
    //  either side, so the reading must have listed it.
    assert!(
        reading > 0,
        "one reading of the record folder must list it in this trace, or the equality below holds of a trace that shows nothing"
    );
    assert!(
        counts.rerere_listings == 0 && counts.record_folder_listings == reading,
        "a start that takes a lock must list nothing under Git's rerere cache and list the record folder exactly as one \
         reading of it does: listings under the rerere cache {}, which must be 0, and listings of the record folder {} \
         against the reading's {}",
        counts.rerere_listings,
        counts.record_folder_listings,
        reading,
    );
    // The fixture goes, and its records with it.
    remove_settled(&fixture);
}

/// What:
///  `#[test] fn one_reading_of_the_record_folder_lists_no_more_of_a_large_folder_than_of_a_small_one` requires
///  one lock-taking start to list the record folder in no more calls for a folder of `RECORDS` records
///  than for one of `RECORDS_OF_THE_SMALL_FOLDER`,
///  to read no record of it more than once,
///  and to read no more records of the large folder than of the small one.
/// Why:
///  A reading that listed the folder whole to sort its names costs one call per block of entries the folder holds,
///  which is 3,432 calls for the 1,756,015 records of issue 6923 and grows with every record a person's repository gains.
///  The bound (`lock_holder_record_reads.rs`'s `MOST_ENTRIES_READ`) is what makes the count the bound's and not the
///  folder's,
///  so this arm holds the count of the large folder to the small one's,
///  and the printed line gives both counts for a reader of the report.
///  Both folders are far past the bound,
///  so a reading that stopped short of it would show the same calls at either size only by reading nothing.
///  The count is the reading's own run of listing calls and not every listing of the folder:
///  until this round a pass also walked the Git directory,
///  which read the folder's entries to its own bound
///  (`abandoned_locks.rs`,
///  `MOST_ENTRIES`),
///  and that reading is gone:
///  the folder's name is in the walk's skip list (`SKIPPED_FOLDERS`),
///  so every listing of it a lock-taking start makes is the reading's
///  (`reading_listings` says how a run of listing calls is told from the calls around it).
///  What the arm does NOT compare is the total of every open inside the folder.
///  That total also holds the record the start writes about itself,
///  which `note` opens once per line it writes
///  (`lock_holder_records.rs`),
///  and the start writes one line per Git it ran:
///  how many Git children a start runs is not a figure the record folder's size decides,
///  so two arms of one command can differ by one open with nothing about the reading changed.
///  Four whole runs of 2026-12-08 failed on exactly that,
///  with `517 against 516` and one record opened 3 and 4 times,
///  and the record both times was the start's own,
///  named by its process number and the digest of its identity.
///  So the arm holds the reads to the small folder's,
///  names any record read twice,
///  and prints the writes without comparing them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('lists a bounded window', () => { expect(readingListings(largeTrace)).toBeLessThanOrEqual(readingListings(smallTrace)); });
/// ```
#[test]
fn one_reading_of_the_record_folder_lists_no_more_of_a_large_folder_than_of_a_small_one() {
    // The label a run without `strace` is known by, which names this control's own meaning.
    let label: &str =
        "one_reading_of_the_record_folder_lists_no_more_of_a_large_folder_than_of_a_small_one";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    // The two folders, made once each, with the small one named apart from the large one.
    let (small_fixture, small_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(
            "record-folder-small",
            RECORDS_OF_THE_SMALL_FOLDER,
        );
    let (large_fixture, large_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(label, RECORDS);
    // The small arm first, then the large one, so each trace holds one arm's own calls.
    let small_trace: String =
        lock_taking_starts_trace(&small_fixture, small_repo.as_path(), "small-trace.txt");
    let large_trace: String =
        lock_taking_starts_trace(&large_fixture, large_repo.as_path(), "large-trace.txt");
    // The small folder's reading, and every count the trace shows of it.
    let small_reading: usize = reading_listings(
        small_trace.as_str(),
        folder_of(small_repo.join(".git").as_path()).as_path(),
    );
    let small: Counts = counted(
        small_trace.as_str(),
        folder_of(small_repo.join(".git").as_path()).as_path(),
        small_repo.join(".git").as_path(),
    );
    // The large folder's reading, and every count the trace shows of it.
    let large_reading: usize = reading_listings(
        large_trace.as_str(),
        folder_of(large_repo.join(".git").as_path()).as_path(),
    );
    let large: Counts = counted(
        large_trace.as_str(),
        folder_of(large_repo.join(".git").as_path()).as_path(),
        large_repo.join(".git").as_path(),
    );
    // What: the record names each arm's start wrote more than once, which is its own record and nothing a fixture wrote.
    // Why:  the start writes its own record once per Git it ran, so printing that name says which record the extra
    //       opens were, and the next red of this control answers the question its own numbers raise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writtenSmall = atMost(namesOpenedMoreThanOnce(smallTrace, smallFolder, 'written'));
    // ```
    let small_written: String = at_most(
        names_opened_more_than_once(
            small_trace.as_str(),
            folder_of(small_repo.join(".git").as_path()).as_path(),
            Opens::Written,
        )
        .as_slice(),
    );
    // What: the same names of the large arm.
    // Why:  a red names both arms, so which record moved is readable without either trace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writtenLarge = atMost(namesOpenedMoreThanOnce(largeTrace, largeFolder, 'written'));
    // ```
    let large_written: String = at_most(
        names_opened_more_than_once(
            large_trace.as_str(),
            folder_of(large_repo.join(".git").as_path()).as_path(),
            Opens::Written,
        )
        .as_slice(),
    );
    eprintln!(
        "record folder listings: the reading made {small_reading} at {} records and {large_reading} at {} records; \
         every listing of the folder: {} and {}; opens of a record: {} and {}; of the records read: {} and {}; \
         of the start's own record written: {} and {}; the records written more than once were, at the small folder, \
         {small_written}; and at the large one, {large_written}",
        RECORDS_OF_THE_SMALL_FOLDER,
        RECORDS,
        small.record_folder_listings,
        large.record_folder_listings,
        small.record_opens,
        large.record_opens,
        small.record_reads,
        large.record_reads,
        small.record_writes,
        large.record_writes,
    );
    // What: every open under the folder is the folder's own, a record read, or a record written,
    //       so the figures above account for the whole trace.
    // Why:  a flag `strace` printed in a shape this file does not read would otherwise shrink the reads
    //       and the control would hold a count that left opens out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(small.recordOpens).toBe(small.folderOpens + small.recordReads + small.recordWrites);
    // ```
    assert_eq!(
        small.record_opens,
        small.folder_opens + small.record_reads + small.record_writes,
        "every open of the small folder must be the folder's own, a record read or a record written: {small:?}"
    );
    assert_eq!(
        large.record_opens,
        large.folder_opens + large.record_reads + large.record_writes,
        "every open of the large folder must be the folder's own, a record read or a record written: {large:?}"
    );
    assert!(
        small_reading > 0 && small.record_reads > 0,
        "the small arm must list the folder and read a record, or a count of zero would prove nothing: {small:?}"
    );
    assert!(
        large_reading <= small_reading,
        "one reading of a folder of {RECORDS} records must list it in no more calls than one of \
         {RECORDS_OF_THE_SMALL_FOLDER}: {large_reading} against {small_reading}"
    );
    // What: the two arms' opens that READ a record, held to the small arm's.
    // Why:  this is the promise the control is about: one reading opens the records it listed and no others,
    //       so a folder five times larger is read in no more opens.
    //       The total of every open inside the folder is printed above and is NOT this figure:
    //       it also holds the start's own record, which `note` opens once per Git the start ran
    //       (`lock_holder_records.rs`),
    //       so it moves by one whenever one arm's start runs one Git more than the other's,
    //       which is what the four reds of 2026-12-08 met.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(large.recordReads).toBeLessThanOrEqual(small.recordReads);
    // ```
    assert!(
        large.record_reads <= small.record_reads,
        "the records a reading opens to read are the records it listed, so a folder of {RECORDS} records must be read \
         in no more opens than one of {RECORDS_OF_THE_SMALL_FOLDER}: {} against {}; {}",
        large.record_reads,
        small.record_reads,
        // What: the record names each arm read more than once, read only because this assertion failed.
        // Why:  a count alone cannot say whether one record was read twice or one more record was read,
        //       and these names say which record it was; a green run reads the traces it already holds and nothing else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // an argument of the failing assertion only
        // ```
        repeated_names_sentence(
            small_trace.as_str(),
            folder_of(small_repo.join(".git").as_path()).as_path(),
            large_trace.as_str(),
            folder_of(large_repo.join(".git").as_path()).as_path(),
            Opens::Read,
        ),
    );
    // What: no record either arm read was read a second time, which is the guard of issue 6923 itself.
    // Why:  a reading that read one listed record twice would cost a person the record's read on every start
    //       and would show in the count above only as one open too many, with nothing saying which record;
    //       this assertion names it, and it is the one the four reds of 2026-12-08 could not answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(namesOpenedMoreThanOnce(smallTrace, smallFolder, 'read')).toEqual([]);
    // ```
    assert!(
        names_opened_more_than_once(
            small_trace.as_str(),
            folder_of(small_repo.join(".git").as_path()).as_path(),
            Opens::Read,
        )
        .is_empty()
            && names_opened_more_than_once(
                large_trace.as_str(),
                folder_of(large_repo.join(".git").as_path()).as_path(),
                Opens::Read,
            )
            .is_empty(),
        "one reading opens each record it listed exactly once; {}",
        repeated_names_sentence(
            small_trace.as_str(),
            folder_of(small_repo.join(".git").as_path()).as_path(),
            large_trace.as_str(),
            folder_of(large_repo.join(".git").as_path()).as_path(),
            Opens::Read,
        ),
    );
    // The fixtures go, and their records with them.
    remove_settled(&small_fixture);
    remove_settled(&large_fixture);
}

/// What:
///  Count the same record through its absolute name and a name relative to an open folder.
/// Why:
///  The holder reader now opens records at the verified folder descriptor.
///  A trace losing those calls reported no reads and could overlook a repeated read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(repeatedReads(trace, folder)).toEqual([['holder', 2]]);
/// ```
#[test]
fn relative_and_absolute_record_names_share_the_read_and_write_counters() {
    // The open of "." is the folder itself. The last call shares its name prefix but opens a sibling.
    let trace: &str = concat!(
        "1 openat(3</repo/.git/holders>, \".\", O_RDONLY|O_DIRECTORY) = 4</repo/.git/holders>\n",
        "1 openat(3</repo/.git/holders>, \"holder\", O_RDONLY|O_NOFOLLOW) = 4</repo/.git/holders/holder>\n",
        "1 openat(AT_FDCWD, \"/repo/.git/holders/holder\", O_RDONLY) = 4</repo/.git/holders/holder>\n",
        "1 openat2(3</repo/.git/holders>, \"holder\", {flags=O_WRONLY|O_CREAT}, 24) = 4</repo/.git/holders/holder>\n",
        "1 openat(AT_FDCWD</repo/.git/holders>, \"holder\", O_WRONLY) = 4</repo/.git/holders/holder>\n",
        "1 openat(AT_FDCWD, \"/repo/.git/holders-copy/other\", O_RDONLY) = 4</repo/.git/holders-copy/other>\n",
    );
    // Compare the totals and the names so a folder or sibling cannot stand in for a missing record.
    let folder: &Path = Path::new("/repo/.git/holders");
    let counts: Counts = counted(trace, folder, Path::new("/repo/.git"));
    let repeated: [(String, usize); 1] = [("holder".to_owned(), 2)];
    assert_eq!(counts.folder_opens, 1);
    assert_eq!(counts.record_reads, 2);
    assert_eq!(counts.record_writes, 2);
    assert_eq!(
        names_opened_more_than_once(trace, folder, Opens::Read),
        repeated
    );
    assert_eq!(
        names_opened_more_than_once(trace, folder, Opens::Written),
        repeated
    );
}

/// What:
///  `#[test] fn a_reading_command_reads_no_worktree_record_or_drawn_copy_and_leaves_a_dead_reference_lock`
///  runs `diff`,
///  `log`,
///  `show`,
///  `status`,
///  `grep` and `blame` under the trace against a small and a large fixture,
///  and requires each to read no record window,
///  no worktree registration,
///  no worktree-clone record and no drawn copy,
///  at either size,
///  and to leave a dead holder's reference lock alone.
/// Why:
///  Agents run `git diff` thousands of times a day,
///  and a reading command takes no reference lock,
///  so looking for a leftover reference lock before it starts costs seconds and protects nothing.
///  The large fixture holds many worktrees,
///  many holder records,
///  many worktree-clone records and many drawn copies;
///  a start whose reads grow with any of them is the walk this change removes.
///  The lock is one `git update-ref` was killed holding,
///  with a record of its dead holder,
///  which a reading command must leave to the command that writes a reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const args of reading) { const small = tracedCounts(smallFixture, smallRepo, args); const large = tracedCounts(largeFixture, largeRepo, args); expect(large.gitOpens).toBe(small.gitOpens); expect(large.recordFolderListings).toBe(0); expect(deadLock).toExist(); }
/// ```
#[test]
fn a_reading_command_reads_no_worktree_record_or_drawn_copy_and_leaves_a_dead_reference_lock() {
    // The label a run without `strace` is known by, which names this control's own meaning.
    let label: &str =
        "a_reading_command_reads_no_worktree_record_or_drawn_copy_and_leaves_a_dead_reference_lock";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    // The two fixtures: a small repository and one with many worktrees, records and drawn copies.
    let (small_fixture, small_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(
            "reading-small-shape",
            RECORDS_OF_THE_SMALL_FOLDER,
        );
    plant_references_and_worktrees(small_repo.as_path(), SMALL_REFERENCES, SMALL_WORKTREES);
    plant_worktree_records_and_drawn_trees(
        small_repo.as_path(),
        FEW_WORKTREE_RECORDS,
        FEW_DRAWN_TREES,
    );
    let (large_fixture, large_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(label, RECORDS);
    plant_references_and_worktrees(large_repo.as_path(), SMALL_REFERENCES, LARGE_WORKTREES);
    plant_worktree_records_and_drawn_trees(
        large_repo.as_path(),
        MANY_WORKTREE_RECORDS,
        MANY_DRAWN_TREES,
    );
    // A tracked file whose refresh makes Git take its optional index lock, so the commands that may take one do.
    a_tracked_file_whose_refresh_writes_the_index(&small_fixture, small_repo.as_path());
    a_tracked_file_whose_refresh_writes_the_index(&large_fixture, large_repo.as_path());
    // A reference lock of a dead holder at the common directory's reference, which no reading command meets.
    let (pid, identity): (i64, String) = a_dead_holder();
    plant_lock(
        large_repo.as_path(),
        "refs/heads/topic.lock",
        pid,
        Some(&identity),
        "0-reading-dead-ref-lock",
    );
    let dead_lock: PathBuf = large_repo.join(".git/refs/heads/topic.lock");
    // Every reading command this change names, each in a shape a person types.
    let commands: &[&[&str]] = &[
        &["diff"],
        &["diff", "HEAD"],
        &["log", "--oneline", "-1"],
        &["show", "--stat", "HEAD"],
        &["status", "--short"],
        &["grep", "tracked"],
        &["blame", "tracked.txt"],
    ];
    for arguments in commands {
        let small: Counts = traced_counts(&small_fixture, small_repo.as_path(), arguments, None);
        let large: Counts = traced_counts(&large_fixture, large_repo.as_path(), arguments, None);
        for (name, counts) in [("small", &small), ("large", &large)] {
            assert_eq!(
                counts.record_folder_listings,
                0,
                "'git {}': {name}: no record folder listing: {counts:?}",
                arguments.join(" ")
            );
            assert_eq!(
                counts.record_reads,
                0,
                "'git {}': {name}: no record read: {counts:?}",
                arguments.join(" ")
            );
            assert_eq!(
                counts.rerere_listings,
                0,
                "'git {}': {name}: no rerere listing: {counts:?}",
                arguments.join(" ")
            );
            assert_eq!(
                counts.worktrees_listings,
                0,
                "'git {}': {name}: no worktrees listing: {counts:?}",
                arguments.join(" ")
            );
            assert_eq!(
                counts.worktrees_opens,
                0,
                "'git {}': {name}: no worktree registration open: {counts:?}",
                arguments.join(" ")
            );
            assert_eq!(
                counts.clone_record_listings,
                0,
                "'git {}': {name}: no worktree-clone record listing: {counts:?}",
                arguments.join(" ")
            );
            assert_eq!(
                counts.clone_record_opens,
                0,
                "'git {}': {name}: no worktree-clone record open: {counts:?}",
                arguments.join(" ")
            );
            assert_eq!(
                counts.drawn_listings,
                0,
                "'git {}': {name}: no drawn-copy listing: {counts:?}",
                arguments.join(" ")
            );
            assert_eq!(
                counts.drawn_opens,
                0,
                "'git {}': {name}: no drawn-copy open: {counts:?}",
                arguments.join(" ")
            );
        }
        assert_eq!(
            large.git_opens,
            small.git_opens,
            "'git {}': a reading start opens the same number of paths inside the Git directory at the large shape as at the small one",
            arguments.join(" ")
        );
        assert_eq!(
            large.refs_listings,
            small.refs_listings,
            "'git {}': a reading start lists refs as often at the large shape as at the small one",
            arguments.join(" ")
        );
        assert!(
            dead_lock.exists(),
            "'git {}' must leave a dead holder's reference lock to the command that writes a reference",
            arguments.join(" ")
        );
    }
    // Both fixtures go, and their records with them.
    remove_settled(&small_fixture);
    remove_settled(&large_fixture);
}

/// What:
///  `#[test] fn a_reference_writing_start_reads_only_where_a_lock_can_stand` runs `git update-ref` under the trace
///  against a small and a large fixture,
///  and requires the walk to read no drawn copy,
///  no worktree registration and no worktree-clone record,
///  to keep its count of Git-directory opens the same at either size,
///  and still to look below `refs` and clear a dead holder's reference lock there.
/// Why:
///  A command that writes a reference meets a lock only beside a reference or beside the file it writes at the Git
///  directory's top level.
///  The wrapper's record folders,
///  its hidden drawn copies and the folders of other worktrees hold no lock that can stop the command,
///  and walking them cost about 560 folders on this repository before the first Git program started.
///  The large fixture holds many worktrees,
///  many worktree-clone records and many drawn copies;
///  the two arms therefore have the same number of opens only when the walk reads none of those counts.
///  Holder records are the one count neither arm holds:
///  a pass reads one bounded window of the record folder,
///  and `SPEC.md` says a record outside the window explains no lock of that pass:
///  a folder of filler records can leave the planted dead holder's record outside the window
///  in the file system's own listing order,
///  and the lock then stays for the folder's order and not for the proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const small = tracedCounts(smallFixture, smallRepo, ['update-ref', 'refs/heads/topic', 'HEAD']); const large = tracedCounts(largeFixture, largeRepo, ['update-ref', 'refs/heads/topic', 'HEAD']); expect(large.gitOpens).toBe(small.gitOpens); expect(large.recordReads).toBeGreaterThan(0); expect(large.refsListings).toBeGreaterThan(0); expect(deadLock).not.toExist();
/// ```
#[test]
fn a_reference_writing_start_reads_only_where_a_lock_can_stand() {
    // The label a run without `strace` is known by, which names this control's own meaning.
    let label: &str = "a_reference_writing_start_reads_only_where_a_lock_can_stand";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    // The two fixtures: a small repository and one with many worktrees, worktree-clone records and drawn copies.
    // Neither holds filler holder records, so one reading of the record folder holds the planted dead holder's
    //  record: a reading lists a bounded window of the folder's names in the file system's own order, and a record
    //  outside that window explains no lock of the pass (`SPEC.md`).
    let (small_fixture, small_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache("writer-small-shape", NO_FILLER_RECORDS);
    plant_references_and_worktrees(small_repo.as_path(), SMALL_REFERENCES, SMALL_WORKTREES);
    plant_worktree_records_and_drawn_trees(
        small_repo.as_path(),
        FEW_WORKTREE_RECORDS,
        FEW_DRAWN_TREES,
    );
    let (large_fixture, large_repo): (Fixture, PathBuf) =
        fixture_holding_records_and_a_rerere_cache(label, NO_FILLER_RECORDS);
    plant_references_and_worktrees(large_repo.as_path(), SMALL_REFERENCES, LARGE_WORKTREES);
    plant_worktree_records_and_drawn_trees(
        large_repo.as_path(),
        MANY_WORKTREE_RECORDS,
        MANY_DRAWN_TREES,
    );
    // A reference lock of a dead holder below `refs` in both fixtures,
    // which each reference-writing command meets and clears,
    // so clearing it adds the same opens to both arms.
    let (pid, identity): (i64, String) = a_dead_holder();
    for repo in [small_repo.as_path(), large_repo.as_path()] {
        plant_lock(
            repo,
            "refs/heads/other.lock",
            pid,
            Some(&identity),
            "0-writer-dead-ref-lock",
        );
    }
    let small_dead_ref_lock: PathBuf = small_repo.join(".git/refs/heads/other.lock");
    let dead_ref_lock: PathBuf = large_repo.join(".git/refs/heads/other.lock");
    // One command that writes a reference and takes no other lock of the repository.
    let command: &[&str] = &["update-ref", "refs/heads/topic", "HEAD"];
    let (small, small_said): (Counts, String) =
        traced_counts_and_stderr(&small_fixture, small_repo.as_path(), command, None);
    let (large, large_said): (Counts, String) =
        traced_counts_and_stderr(&large_fixture, large_repo.as_path(), command, None);
    for (name, counts) in [("small", &small), ("large", &large)] {
        assert!(
            counts.record_folder_listings > 0 && counts.record_reads > 0,
            "{name}: the full pass lists the record folder and reads a record: {counts:?}"
        );
        assert!(
            counts.refs_listings > 0,
            "{name}: the pass looks where a reference lock can stand: {counts:?}"
        );
        assert_eq!(
            counts.drawn_listings, 0,
            "{name}: no drawn-copy listing: {counts:?}"
        );
        assert_eq!(
            counts.drawn_opens, 0,
            "{name}: no drawn-copy open: {counts:?}"
        );
        assert_eq!(
            counts.worktrees_listings, 0,
            "{name}: no worktrees listing: {counts:?}"
        );
        assert_eq!(
            counts.worktrees_opens, 0,
            "{name}: no worktree registration open: {counts:?}"
        );
        assert_eq!(
            counts.clone_record_listings, 0,
            "{name}: no worktree-clone record listing: {counts:?}"
        );
        assert_eq!(
            counts.clone_record_opens, 0,
            "{name}: no worktree-clone record open: {counts:?}"
        );
    }
    assert_eq!(
        large.git_opens, small.git_opens,
        "a reference-writing start opens the same number of paths inside the Git directory at the large shape as at the small one"
    );
    assert!(
        !small_dead_ref_lock.exists(),
        "small: the reference-writing start must still clear a dead holder's reference lock below refs; the start said: {small_said}"
    );
    assert!(
        !dead_ref_lock.exists(),
        "large: the reference-writing start must still clear a dead holder's reference lock below refs; the start said: {large_said}"
    );
    assert!(
        large_repo.join(".git/refs/heads/topic").is_file(),
        "the update-ref wrote the reference it was asked to write"
    );
    // Both fixtures go, and their records with them.
    remove_settled(&small_fixture);
    remove_settled(&large_fixture);
}

/// What:
///  The median and the two ends of a list of measured times.
/// Why:
///  One timing on this host is noise:
///  another session's build moves it by more than the cost measured,
///  so an arm is reported as the median of its pairs with the range it moved in
///  (`AGENTS.md` rules `NQB` and `TVC`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function medianAndRange(times: Duration[]): { median: Duration; low: Duration; high: Duration };
/// ```
fn median_and_range(times: &[Duration]) -> (Duration, Duration, Duration) {
    // A copy of the list in the order of the clock, which the median is read from.
    let mut sorted: Vec<Duration> = times.to_vec();
    sorted.sort();
    // The middle measurement: the median of an odd count, and the later of the two middles of an even one.
    let median: Duration = sorted[sorted.len() / 2];
    return (median, sorted[0], sorted[sorted.len() - 1]);
}

/// What:
///  `#[test] fn issue_6923s_four_commands_measured_against_real_git` runs the four commands of issue 6923
///  through the wrapper and through real Git in the same fixture,
///  one pair at a time,
///  and requires each arm to have run and prints the ratio of the two medians with the range of the pairs.
/// Why:
///  The counts above say what the started process read;
///  this says what that reading cost against the program the wrapper stands in front of,
///  which is the figure the issue states and the only one a person feels.
///  The arms are taken in turn so both meet the same host load,
///  and nothing is asserted about the ratio itself:
///  this fixture holds 20,000 records where the main checkout held 1,756,015,
///  so a ratio here is a fraction of the issue's and a bound on it would be a bound on the fixture,
///  not on the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('measures the four commands', () => { for (const args of four) { for (const pair of pairs) { wrappedTimed(); gitTimed(); } print(ratio); } });
/// ```
#[test]
fn issue_6923s_four_commands_measured_against_real_git() {
    // The four commands the issue took, in the shape it took them.
    let commands: &[&[&str]] = &[
        &["--version"],
        &["rev-parse", "HEAD"],
        &["rev-list", "--count", "HEAD..HEAD"],
        &["status", "--short", "--untracked-files=no"],
    ];
    // The fixture every arm of this run reads, holding the records and the rerere cache of the issue's state.
    let (fixture, repo): (Fixture, PathBuf) = fixture_holding_records_and_a_rerere_cache(
        "issue_6923s_four_commands_measured_against_real_git",
        RECORDS,
    );
    for arguments in commands {
        // What the wrapper's own starts took, one per pair.
        let mut wrapped_times: Vec<Duration> = Vec::new();
        // What real Git's starts took, one per pair, taken after the wrapper's of the same pair.
        let mut git_times: Vec<Duration> = Vec::new();
        for _pair in 0..PAIRS {
            // The wrapper's own bounded command, which is the start a person types.
            let mut inner: Command = wrapped(&fixture);
            inner.current_dir(repo.as_path()).args(*arguments);
            // The clock's reading before the wrapper starts.
            let began: Instant = Instant::now();
            // The wrapper's start, whose output is read for the failure the assertion below would show.
            let observed: Observed = observe(&mut inner, b"");
            wrapped_times.push(began.elapsed());
            assert_eq!(
                observed.code,
                Some(0),
                "'git {}' through the wrapper failed: {}",
                arguments.join(" "),
                stderr_of(&observed)
            );
            // The clock's reading before real Git starts, which is the second arm of this pair.
            let began_real: Instant = Instant::now();
            // Real Git's own start, under the same bound and in the same directory.
            let output: Output = native_git(&fixture, repo.as_path(), *arguments);
            git_times.push(began_real.elapsed());
            assert!(
                output.status.success(),
                "real Git '{}' failed: {}",
                arguments.join(" "),
                String::from_utf8_lossy(output.stderr.as_slice())
            );
        }
        // The wrapper's median and the range it moved in.
        let (wrapped_median, wrapped_low, wrapped_high) =
            median_and_range(wrapped_times.as_slice());
        // Real Git's median and the range it moved in.
        let (git_median, git_low, git_high) = median_and_range(git_times.as_slice());
        // The ratio of the two medians, which is the figure the issue states.
        let ratio: f64 = wrapped_median.as_secs_f64() / git_median.as_secs_f64();
        // The lowest a pair's own ratio can be: the wrapper's fastest start against real Git's slowest.
        let pair_low: f64 = wrapped_low.as_secs_f64() / git_high.as_secs_f64();
        // The highest: the wrapper's slowest start against real Git's fastest.
        let pair_high: f64 = wrapped_high.as_secs_f64() / git_low.as_secs_f64();
        eprintln!(
            "git {}: wrapper {wrapped_median:?} ({wrapped_low:?} to {wrapped_high:?}), \
             real Git {git_median:?} ({git_low:?} to {git_high:?}), \
             ratio {ratio:.2} ({pair_low:.2} to {pair_high:.2}) over {PAIRS} pairs taken in turn",
            arguments.join(" "),
        );
    }
    // The fixture goes, and its records with it.
    remove_settled(&fixture);
}

//! What:
//!  Controls of which lock-holder records a sweep of the whole folder removes and which it keeps,
//!  one planted record for each kind of holder issue 7276 names,
//!  each with and without a person's statement that its boot is over,
//!  and of the note that spaces sweeps out.
//! Why:
//!  A record removed while its holder can still run can let that holder's lock be cleared.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! plant(records); state(boots); sweepWhole(); expect(left()).toEqual(expected);
//! ```

use super::{
    LockSearch,
    MOST_ENTRIES_OF_ONE_GIT_DIRECTORY,
    Slice,
    WholeFolderSweep,
    locks_of_the_repository,
};
use super::super::the_note_that_lets_one_sweep_run_at_a_time::{
    SWEEP_NOTE_FILE,
    sweep_is_due,
};
use super::super::abandoned_locks::{
    Outcome,
    clear_abandoned_locks,
    walked,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::boots_a_person_says_are_over::ENDED_BOOTS_FILE;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::SMALL_FILE_LIMIT;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    open_entry_for_reading,
    open_folder,
    read_entry_bytes,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::{
    HolderState,
    holder_state,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::{
    SELF_KIND,
    folder_of,
    identity_of_process,
    record_text,
};
use crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_names::pid_file_beside;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
    spawn_owned_quiet,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::{
    current_boot_id,
    current_machine_id,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
};
use std::time::{
    Duration,
    SystemTime,
};

/// A boot that is not this computer's running one,
/// of a holder the person will state is over.
const STATED_BOOT: &str = "11111111111111111111111111111111";

/// Another boot,
/// which nobody states.
const OTHER_BOOT: &str = "22222222222222222222222222222222";

/// A machine ID that is not the reader's.
const ID_OF_ANOTHER_HOST: &str = "33333333333333333333333333333333";

/// A process namespace number that is not the reader's.
const OTHER_SCOPE: &str = "7";

/// The birth a planted holder of another computer or boot names.
const PLANTED_BIRTH: &str = "linux:4242";

/// A process number no Linux gives:
/// it lies above the kernel's largest.
const UNGIVEN_PID: i64 = 99_000_000;

/// How long a control waits for a helper it ended to be collected.
const CEILING: Duration = Duration::from_secs(30);

/// The identity a writer of another computer or boot leaves.
fn elsewhere(boot: &str) -> String {
    return format!("{PLANTED_BIRTH}#{boot}#{OTHER_SCOPE}#{ID_OF_ANOTHER_HOST}");
}

/// Write one record naming `pid` by `identity` and give its path.
fn plant(
    common: &Path,
    name: &str,
    pid: i64,
    identity: &str,
) -> PathBuf {
    let folder: PathBuf = folder_of(common);
    std::fs::create_dir_all(folder.as_path()).expect("the record folder");
    let path: PathBuf = folder.join(name);
    std::fs::write(
        path.as_path(),
        record_text(&[(SELF_KIND, pid, identity.to_owned())]).as_bytes(),
    )
    .expect("a planted record");
    return path;
}

/// State the boots that are over.
fn state(
    common: &Path,
    text: &str,
) {
    std::fs::write(common.join(ENDED_BOOTS_FILE), text).expect("the file of stated boots");
}

/// Sweep the whole folder in slices of `limit`,
/// and give how many records went and the boots kept unjudged.
fn sweep_whole(
    common: &Path,
    limit: usize,
) -> (usize, Vec<String>) {
    let mut sweep: WholeFolderSweep = WholeFolderSweep::begin(common).expect("a folder to sweep");
    let mut removed: usize = 0;
    let mut unjudged: Vec<String> = Vec::new();
    loop {
        let slice: Slice = sweep.slice(limit);
        removed += slice.removed;
        unjudged.extend(slice.unjudged);
        if slice.ended {
            return (removed, unjudged);
        }
    }
}

/// The identity of a process that ran on this computer in this boot and has ended,
/// with its number.
fn ended_process() -> (i64, String) {
    let mut helper: Child =
        spawn_owned_quiet(Command::new("sleep").arg("300")).expect("a helper starts");
    let number: i64 = i64::from(helper.id());
    let identity: String =
        identity_of_process(number).expect("the helper's identity while it waits");
    helper.kill().expect("the helper ends");
    let _status = wait_within(helper, CEILING);
    return (number, identity);
}

/// Each kind of holder of issue 7276 with nothing stated,
/// and again with its boot stated to be over.
#[test]
fn a_record_of_another_boot_or_machine_goes_only_when_its_boot_is_stated_over() {
    let root: PathBuf = fixture("holder-sweep-stated-boots");
    let common: &Path = root.as_path();
    let (dead_pid, dead) = ended_process();
    let here_boot: &str = current_boot_id();
    // Stays whatever is stated about another boot.
    let container: PathBuf = plant(
        common,
        "container-of-the-running-boot",
        UNGIVEN_PID,
        format!("{PLANTED_BIRTH}#{here_boot}#{OTHER_SCOPE}#{ID_OF_ANOTHER_HOST}").as_str(),
    );
    let namespace: PathBuf = plant(
        common,
        "another-namespace-of-the-running-boot",
        UNGIVEN_PID,
        format!(
            "{PLANTED_BIRTH}#{here_boot}#{OTHER_SCOPE}#{}",
            current_machine_id()
        )
        .as_str(),
    );
    let sharing: PathBuf = plant(
        common,
        "a-computer-that-mounts-the-same-file-system",
        UNGIVEN_PID,
        elsewhere(OTHER_BOOT).as_str(),
    );
    // Goes only once stated.
    let guest: PathBuf = plant(
        common,
        "a-guest-writing-through-a-shared-folder",
        UNGIVEN_PID,
        elsewhere(STATED_BOOT).as_str(),
    );
    let earlier_machine: PathBuf = plant(
        common,
        "this-computer-under-an-earlier-machine-id",
        dead_pid,
        elsewhere(STATED_BOOT).as_str(),
    );
    // Goes with nothing stated, as before.
    let ended: PathBuf = plant(common, "ended-in-this-boot", dead_pid, dead.as_str());
    let kept: [&PathBuf; 3] = [&container, &namespace, &sharing];

    let (removed, unjudged) = sweep_whole(common, 2);
    assert_eq!(removed, 1, "only the process that ended here goes");
    assert!(!ended.exists());
    for path in kept {
        assert!(path.exists(), "{} stays", path.display());
    }
    assert!(
        guest.exists() && earlier_machine.exists(),
        "nothing is stated yet"
    );
    assert!(unjudged.iter().any(|boot| return boot == STATED_BOOT));

    // The running boot is stated too, as a person could by mistake: it is judged as before.
    state(common, format!("{STATED_BOOT}\n{here_boot}\n").as_str());
    let (removed_after, unjudged_after) = sweep_whole(common, 2);
    assert_eq!(removed_after, 2, "the two records of the stated boot go");
    assert!(!guest.exists() && !earlier_machine.exists());
    for path in kept {
        assert!(path.exists(), "{} stays", path.display());
    }
    assert!(!unjudged_after.iter().any(|boot| return boot == STATED_BOOT));
    remove(root.as_path());
}

/// A running program of this boot stays even when its boot is stated.
#[test]
fn a_running_program_of_this_boot_stays_though_its_boot_is_stated() {
    let root: PathBuf = fixture("holder-sweep-running");
    let common: &Path = root.as_path();
    let own: i64 = i64::from(std::process::id());
    let identity: String = identity_of_process(own).expect("this process's identity");
    let running: PathBuf = plant(common, "this-test", own, identity.as_str());
    state(common, current_boot_id());
    let (removed, _unjudged) = sweep_whole(common, 8);
    assert_eq!(removed, 0);
    assert!(running.exists());
    remove(root.as_path());
}

/// The times of a record decide nothing:
/// a clock set back,
/// and a copy or a restore that keeps times.
#[test]
fn a_records_times_change_nothing_about_whether_it_goes() {
    let root: PathBuf = fixture("holder-sweep-times");
    let common: &Path = root.as_path();
    let long_ago: SystemTime = SystemTime::UNIX_EPOCH + Duration::from_secs(1);
    let far_ahead: SystemTime = SystemTime::now() + Duration::from_secs(10 * 365 * 24 * 60 * 60);
    let mut unstated: Vec<PathBuf> = Vec::new();
    let mut stated: Vec<PathBuf> = Vec::new();
    for (name, when) in [("long-ago", long_ago), ("far-ahead", far_ahead)] {
        for (boot, into) in [(OTHER_BOOT, &mut unstated), (STATED_BOOT, &mut stated)] {
            let path: PathBuf = plant(
                common,
                format!("{name}-{boot}").as_str(),
                UNGIVEN_PID,
                elsewhere(boot).as_str(),
            );
            std::fs::File::options()
                .write(true)
                .open(path.as_path())
                .expect("the record opens")
                .set_modified(when)
                .expect("its time is set");
            into.push(path);
        }
    }
    state(common, STATED_BOOT);
    let (removed, _unjudged) = sweep_whole(common, 8);
    assert_eq!(removed, stated.len());
    assert!(stated.iter().all(|path| return !path.exists()));
    assert!(unstated.iter().all(|path| return path.exists()));
    remove(root.as_path());
}

/// The file takes a boot ID as records or the kernel spell it,
/// and nothing else;
/// a link is not read.
#[test]
fn only_a_whole_boot_id_in_a_plain_file_states_anything() {
    let root: PathBuf = fixture("holder-sweep-statement");
    let common: &Path = root.as_path();
    let record: PathBuf = plant(common, "one", UNGIVEN_PID, elsewhere(STATED_BOOT).as_str());
    state(common, "# a note\n1111111\nnot-a-boot\n");
    assert_eq!(sweep_whole(common, 8).0, 0);
    let elsewhere_file: PathBuf = common.join("a-file-a-link-names");
    std::fs::write(elsewhere_file.as_path(), STATED_BOOT).expect("the linked file");
    std::fs::remove_file(common.join(ENDED_BOOTS_FILE)).expect("the plain file goes");
    std::os::unix::fs::symlink(elsewhere_file.as_path(), common.join(ENDED_BOOTS_FILE))
        .expect("a link at the name");
    assert_eq!(sweep_whole(common, 8).0, 0);
    assert!(record.exists());
    std::fs::remove_file(common.join(ENDED_BOOTS_FILE)).expect("the link goes");
    // The kernel's spelling, with a dash between its groups, and a note after it.
    let (head, tail) = STATED_BOOT.split_at(8);
    state(
        common,
        format!("{head}-{tail} before the reinstall\n").as_str(),
    );
    assert_eq!(sweep_whole(common, 8).0, 1);
    assert!(!record.exists());
    remove(root.as_path());
}

/// A record whose number stands beside a lock stays,
/// in the main checkout and in a linked worktree.
#[test]
fn a_record_that_can_explain_a_standing_lock_of_any_worktree_stays() {
    let root: PathBuf = fixture("holder-sweep-standing");
    let common: &Path = root.as_path();
    let linked: PathBuf = common.join("worktrees").join("topic");
    std::fs::create_dir_all(linked.as_path()).expect("a linked worktree's Git directory");
    let lock: PathBuf = linked.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("a lock");
    std::fs::write(
        pid_file_beside(lock.as_path()).as_path(),
        format!("pid {UNGIVEN_PID}\n"),
    )
    .expect("its PID file");
    let explains: PathBuf = plant(
        common,
        "names-the-lock",
        UNGIVEN_PID,
        elsewhere(STATED_BOOT).as_str(),
    );
    let other: PathBuf = plant(
        common,
        "names-nothing",
        UNGIVEN_PID + 1,
        elsewhere(STATED_BOOT).as_str(),
    );
    state(common, STATED_BOOT);
    assert_eq!(sweep_whole(common, 8).0, 1);
    assert!(explains.exists() && !other.exists() && lock.exists());
    remove(root.as_path());
}

/// How many entries this repository's common Git directory held on 2026-12-24,
/// which is more than a command's pass reads.
const ENTRIES_OF_A_LARGE_COMMON_DIRECTORY: usize = 10_480;

/// Write `count` empty files into `folder`,
/// which is made first.
fn fill(
    folder: &Path,
    count: usize,
) {
    std::fs::create_dir_all(folder).expect("a folder to fill");
    for number in 0..count {
        std::fs::write(folder.join(format!("filler-{number}")), b"").expect("a filler file");
    }
}

/// A lock in the Git directory `git_dir` whose PID file names `pid`.
fn planted_lock(
    git_dir: &Path,
    pid: i64,
) -> PathBuf {
    std::fs::create_dir_all(git_dir).expect("a Git directory");
    let lock: PathBuf = git_dir.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("a lock");
    std::fs::write(
        pid_file_beside(lock.as_path()).as_path(),
        format!("pid {pid}\n"),
    )
    .expect("its PID file");
    return lock;
}

/// A common Git directory too large for a command's pass does not hide the locks of a linked worktree.
#[test]
fn a_large_common_directory_hides_no_lock_of_a_linked_worktree() {
    let root: PathBuf = fixture("holder-sweep-large-common");
    let common: &Path = root.as_path();
    fill(common, ENTRIES_OF_A_LARGE_COMMON_DIRECTORY);
    assert!(
        !walked(std::slice::from_ref(&root)).complete,
        "the control needs a directory above the bound of a command's pass"
    );
    let _lock: PathBuf = planted_lock(
        common.join("worktrees").join("topic").as_path(),
        UNGIVEN_PID,
    );
    let explains: PathBuf = plant(
        common,
        "names-the-lock",
        UNGIVEN_PID,
        elsewhere(STATED_BOOT).as_str(),
    );
    let other: PathBuf = plant(
        common,
        "names-nothing",
        UNGIVEN_PID + 1,
        elsewhere(STATED_BOOT).as_str(),
    );
    state(common, STATED_BOOT);
    assert_eq!(sweep_whole(common, 8).0, 1);
    assert!(explains.exists() && !other.exists());
    remove(root.as_path());
}

/// A Git directory with more entries than the search reads keeps every record,
/// and the same folder within the bound lets the record go.
#[test]
fn a_git_directory_not_seen_whole_keeps_every_record() {
    let root: PathBuf = fixture("holder-sweep-not-whole");
    let common: &Path = root.as_path();
    let linked: PathBuf = common.join("worktrees").join("topic");
    let bound: usize = 16;
    fill(linked.as_path(), bound + 1);
    let record: PathBuf = plant(
        common,
        "names-nothing",
        UNGIVEN_PID,
        elsewhere(STATED_BOOT).as_str(),
    );
    state(common, STATED_BOOT);
    let mut sweep: WholeFolderSweep = WholeFolderSweep::begin(common).expect("a folder to sweep");
    assert_eq!(sweep.most_entries, MOST_ENTRIES_OF_ONE_GIT_DIRECTORY);
    sweep.most_entries = bound;
    let slice: Slice = sweep.slice(8);
    assert_eq!(slice.removed, 0);
    assert!(slice.ended && record.exists());
    drop(sweep);
    assert_eq!(sweep_whole(common, 8).0, 1);
    remove(root.as_path());
}

/// A linked worktree's directory,
/// and the folder of them,
/// that cannot be listed keep every record.
/// A link that names itself cannot be listed by any account,
/// root included.
#[test]
fn a_git_directory_that_cannot_be_listed_keeps_every_record() {
    let root: PathBuf = fixture("holder-sweep-unlistable");
    let common: &Path = root.as_path();
    let linked: PathBuf = common.join("worktrees");
    std::fs::create_dir_all(linked.as_path()).expect("the folder of linked worktrees");
    let looped: PathBuf = linked.join("looped");
    std::os::unix::fs::symlink(looped.as_path(), looped.as_path()).expect("a link to itself");
    let record: PathBuf = plant(
        common,
        "names-nothing",
        UNGIVEN_PID,
        elsewhere(STATED_BOOT).as_str(),
    );
    state(common, STATED_BOOT);
    assert_eq!(sweep_whole(common, 8).0, 0);
    assert!(record.exists());
    std::fs::remove_file(looped.as_path()).expect("the link goes");
    std::fs::remove_dir(linked.as_path()).expect("the folder goes");
    std::os::unix::fs::symlink(linked.as_path(), linked.as_path()).expect("a link to itself");
    assert_eq!(sweep_whole(common, 8).0, 0);
    assert!(record.exists());
    std::fs::remove_file(linked.as_path()).expect("the link goes");
    assert_eq!(sweep_whole(common, 8).0, 1);
    remove(root.as_path());
}

/// One search lists the common directory and its branches,
/// the folder of linked worktrees,
/// and for each worktree its own directory and its references.
/// The object store,
/// the reflogs,
/// the record folder and this program's data are not listed.
#[test]
fn a_search_of_a_hundred_worktrees_lists_two_folders_for_each() {
    let root: PathBuf = fixture("holder-sweep-reads");
    let common: &Path = root.as_path();
    let worktrees: usize = 100;
    // The common directory, `refs`, `refs/heads` and the folder of linked worktrees.
    let folders_of_the_common_directory: usize = 4;
    // A worktree's own directory and its `refs`.
    let folders_of_one_worktree: usize = 2;
    let skipped: [&str; 4] = [
        "objects/ab",
        "logs/refs",
        "cli-git-lock-holders",
        "monochromatic-git-policy-cli/work",
    ];
    std::fs::create_dir_all(common.join("refs").join("heads")).expect("the branches");
    for folder in skipped {
        std::fs::create_dir_all(common.join(folder)).expect("a folder the search passes over");
    }
    for number in 0..worktrees {
        let linked: PathBuf = common.join("worktrees").join(format!("topic-{number}"));
        for folder in ["refs", "logs/refs", "monochromatic-git-policy-cli/work"] {
            std::fs::create_dir_all(linked.join(folder)).expect("a worktree's folder");
        }
    }
    let search: LockSearch = locks_of_the_repository(common, MOST_ENTRIES_OF_ONE_GIT_DIRECTORY);
    assert!(search.whole && search.locks.is_empty());
    assert_eq!(
        search.folders_read,
        folders_of_the_common_directory + worktrees * folders_of_one_worktree
    );
    remove(root.as_path());
}

/// A lock whose number a record of an unjudged holder names stays;
/// once that boot is stated over it is cleared.
#[test]
fn an_unjudged_record_keeps_a_lock_until_its_boot_is_stated_over() {
    let root: PathBuf = fixture("holder-sweep-lock");
    let common: PathBuf = root.join("git");
    std::fs::create_dir_all(common.as_path()).expect("a Git directory");
    let (dead_pid, dead) = ended_process();
    let _ours: PathBuf = plant(common.as_path(), "ended-here", dead_pid, dead.as_str());
    let _theirs: PathBuf = plant(
        common.as_path(),
        "a-guest-with-the-same-number",
        dead_pid,
        elsewhere(STATED_BOOT).as_str(),
    );
    let lock: PathBuf = common.join("index.lock");
    std::fs::write(lock.as_path(), b"").expect("a lock");
    std::fs::write(
        pid_file_beside(lock.as_path()).as_path(),
        format!("pid {dead_pid}\n"),
    )
    .expect("its PID file");
    let kept: Outcome = clear_abandoned_locks(std::slice::from_ref(&common));
    assert!(
        lock.exists(),
        "the guest may be the writer: {}",
        kept.notice()
    );
    state(common.as_path(), STATED_BOOT);
    let cleared: Outcome = clear_abandoned_locks(std::slice::from_ref(&common));
    assert!(
        !lock.exists(),
        "both holders are over: {}",
        cleared.notice()
    );
    remove(root.as_path());
}

/// A sweep is due with no note,
/// not while one runs,
/// not soon after one finished,
/// and again once a boot is stated.
#[test]
fn a_sweep_is_spaced_out_by_its_note_and_due_again_when_a_boot_is_stated() {
    let root: PathBuf = fixture("holder-sweep-due");
    let common: &Path = root.as_path();
    let _record: PathBuf = plant(common, "one", UNGIVEN_PID, elsewhere(OTHER_BOOT).as_str());
    let day: Duration = Duration::from_secs(24 * 60 * 60);
    assert!(sweep_is_due(common, day, day), "no note");
    let sweep: WholeFolderSweep = WholeFolderSweep::begin(common).expect("a folder");
    sweep.note_running();
    assert!(!sweep_is_due(common, day, day), "one runs");
    assert!(
        sweep_is_due(common, day, Duration::ZERO),
        "its service is taken to have ended"
    );
    sweep.note_done();
    assert!(!sweep_is_due(common, day, day), "just done");
    assert!(sweep_is_due(common, Duration::ZERO, day), "long enough ago");
    state(common, STATED_BOOT);
    assert!(sweep_is_due(common, day, day), "a boot was stated since");
    std::fs::write(common.join(SWEEP_NOTE_FILE), "torn").expect("a damaged note");
    assert!(sweep_is_due(common, day, day), "a damaged note");
    remove(root.as_path());
}

/// How many records the controls of what one sweep reads plant.
const MANY_RECORDS: usize = 200;

/// How many entries one slice reads in those controls:
/// several slices for the records planted.
const A_SLICE: usize = MANY_RECORDS / 5;

/// The read calls this thread has made so far,
/// as the kernel counts them.
fn read_calls() -> u64 {
    let counts: String =
        std::fs::read_to_string("/proc/thread-self/io").expect("this thread's I/O counts");
    for line in counts.lines() {
        if let Some(count) = line.strip_prefix("syscr: ") {
            return count.parse::<u64>().expect("a count of read calls");
        }
    }
    panic!("the kernel gave no count of read calls: {counts}");
}

/// One sweep over many records of a running holder reads each record once
/// and asks the process table about each holder once.
/// Asking is measured here as reading is,
/// so the bound is the cost of one question a record and no number of its own.
#[test]
fn one_sweep_reads_each_record_and_asks_about_its_holder_once() {
    let root: PathBuf = fixture("holder-sweep-read-calls");
    let common: &Path = root.as_path();
    let own_pid: i64 = i64::from(std::process::id());
    let own: String = identity_of_process(own_pid).expect("own identity");
    let holder: (i64, String) = (own_pid, own.clone());
    let mut names: Vec<std::ffi::OsString> = Vec::new();
    for number in 0..MANY_RECORDS {
        let name: String = format!("running-{number}");
        let _record: PathBuf = plant(common, name.as_str(), own_pid, own.as_str());
        names.push(std::ffi::OsString::from(name));
    }
    // What the reader learns about itself is read once a process, so it is read before anything is counted.
    assert_eq!(holder_state(Some(&holder)), HolderState::Running);
    let folder: std::fs::File =
        open_folder(folder_of(common).as_path()).expect("the record folder");
    let before_reading: u64 = read_calls();
    for name in &names {
        let mut file: std::fs::File =
            open_entry_for_reading(&folder, name.as_os_str()).expect("a record opens");
        let _bytes: Vec<u8> =
            read_entry_bytes(&mut file, SMALL_FILE_LIMIT).expect("a record reads");
    }
    let reading: u64 = read_calls() - before_reading;
    let before_asking: u64 = read_calls();
    for _name in &names {
        assert_eq!(holder_state(Some(&holder)), HolderState::Running);
    }
    let asking: u64 = read_calls() - before_asking;
    let before_sweep: u64 = read_calls();
    assert_eq!(sweep_whole(common, A_SLICE).0, 0);
    let swept: u64 = read_calls() - before_sweep;
    assert!(
        swept < reading + asking + asking / 2,
        "a sweep made {swept} read calls; reading each record once is {reading} and asking about each holder once is {asking}"
    );
    remove(root.as_path());
}

/// While one sweep of a repository runs,
/// no other one is begun.
#[test]
fn a_sweep_is_not_begun_while_another_one_of_the_repository_runs() {
    let root: PathBuf = fixture("holder-sweep-one-at-a-time");
    let common: &Path = root.as_path();
    let _record: PathBuf = plant(common, "one", UNGIVEN_PID, elsewhere(OTHER_BOOT).as_str());
    let running: WholeFolderSweep = WholeFolderSweep::begin(common).expect("a folder to sweep");
    assert!(
        WholeFolderSweep::begin(common).is_none(),
        "a second sweep began beside the first"
    );
    drop(running);
    assert!(
        WholeFolderSweep::begin(common).is_some(),
        "the next sweep begins once the first is gone"
    );
    remove(root.as_path());
}

/// One sweep over many records reads each of them once,
/// no slice more than it was given:
/// the listing goes on where the slice before stopped.
#[test]
fn one_sweep_reads_each_record_once_a_slice_at_a_time() {
    let root: PathBuf = fixture("holder-sweep-records-read");
    let common: &Path = root.as_path();
    let (dead_pid, dead) = ended_process();
    for number in 0..MANY_RECORDS {
        // Half go as the sweep passes them, so the listing changes under it.
        let identity: String = if number % 2 == 0 {
            dead.clone()
        } else {
            elsewhere(OTHER_BOOT)
        };
        let _record: PathBuf = plant(
            common,
            format!("record-{number}").as_str(),
            dead_pid,
            identity.as_str(),
        );
    }
    let mut sweep: WholeFolderSweep = WholeFolderSweep::begin(common).expect("a folder to sweep");
    let mut read: usize = 0;
    loop {
        let slice: Slice = sweep.slice(A_SLICE);
        assert!(slice.read <= A_SLICE, "a slice read {}", slice.read);
        read += slice.read;
        assert!(read <= MANY_RECORDS, "a record was read again");
        if slice.ended {
            break;
        }
    }
    assert_eq!(read, MANY_RECORDS);
    remove(root.as_path());
}

/// Services that all ask for a sweep before any of them has said that one runs make one sweep between them,
/// which reads each record once.
#[test]
fn of_several_services_that_ask_together_one_reads_the_folder() {
    let root: PathBuf = fixture("holder-sweep-several-services");
    let common: &Path = root.as_path();
    for number in 0..MANY_RECORDS {
        let _record: PathBuf = plant(
            common,
            format!("unjudged-{number}").as_str(),
            UNGIVEN_PID,
            elsewhere(OTHER_BOOT).as_str(),
        );
    }
    let services: usize = 8;
    let day: Duration = Duration::from_secs(24 * 60 * 60);
    // Every answer is kept, so no sweep gives up its hold before all have asked.
    let mut answers: Vec<Option<WholeFolderSweep>> = Vec::new();
    for _service in 0..services {
        answers.push(WholeFolderSweep::begin_if_due(common, day, day));
    }
    let mut read_by_each_sweep: Vec<usize> = Vec::new();
    for mut sweep in answers.into_iter().flatten() {
        let mut read: usize = 0;
        loop {
            let slice: Slice = sweep.slice(A_SLICE);
            read += slice.read;
            if slice.ended {
                break;
            }
        }
        read_by_each_sweep.push(read);
    }
    assert_eq!(
        read_by_each_sweep,
        vec![MANY_RECORDS],
        "the records each sweep read"
    );
    remove(root.as_path());
}

/// A note that has grown old starts no second sweep while its writer holds it.
/// Once the holder is gone,
/// the words decide as before,
/// for a service of an earlier release holds nothing.
#[test]
fn a_held_note_is_left_alone_however_old_its_words_are() {
    let root: PathBuf = fixture("holder-sweep-held-note");
    let common: &Path = root.as_path();
    let _record: PathBuf = plant(common, "one", UNGIVEN_PID, elsewhere(OTHER_BOOT).as_str());
    let day: Duration = Duration::from_secs(24 * 60 * 60);
    let running: WholeFolderSweep =
        WholeFolderSweep::begin_if_due(common, day, day).expect("no note: a sweep is due");
    running.note_running();
    assert!(
        WholeFolderSweep::begin_if_due(common, day, Duration::ZERO).is_none(),
        "a sweep began beside one that still runs"
    );
    drop(running);
    assert!(
        WholeFolderSweep::begin_if_due(common, day, day).is_none(),
        "words this fresh may be of a service that holds nothing"
    );
    assert!(
        WholeFolderSweep::begin_if_due(common, day, Duration::ZERO).is_some(),
        "old words nobody holds are of a service that ended"
    );
    remove(root.as_path());
}

/// A sweep that goes lets its hold go,
/// though another handle still has the note open,
/// as a child program has for the moment before it has started.
#[test]
fn a_sweep_that_goes_lets_its_hold_go_though_the_note_is_still_open() {
    let root: PathBuf = fixture("holder-sweep-hold-let-go");
    let common: &Path = root.as_path();
    let _record: PathBuf = plant(common, "one", UNGIVEN_PID, elsewhere(OTHER_BOOT).as_str());
    let running: WholeFolderSweep = WholeFolderSweep::begin(common).expect("a folder to sweep");
    let still_open: std::fs::File = running.hold.try_clone().expect("a second handle");
    drop(running);
    assert!(
        WholeFolderSweep::begin(common).is_some(),
        "the hold stayed with a handle that sweeps nothing"
    );
    drop(still_open);
    remove(root.as_path());
}

/// A note that cannot be held,
/// here a folder at its name,
/// starts no sweep,
/// since nothing would keep the services from sweeping side by side.
#[test]
fn a_note_that_cannot_be_held_starts_no_sweep() {
    let root: PathBuf = fixture("holder-sweep-note-not-held");
    let common: &Path = root.as_path();
    let record: PathBuf = plant(common, "one", UNGIVEN_PID, elsewhere(OTHER_BOOT).as_str());
    std::fs::create_dir(common.join(SWEEP_NOTE_FILE)).expect("a folder at the note's name");
    assert!(WholeFolderSweep::begin(common).is_none());
    assert!(record.exists());
    remove(root.as_path());
}

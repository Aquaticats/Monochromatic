//! Controls for the fill's restore with the conversion fence read beside it:
//! both Git reads are asked while the restore is held open,
//! a refusing restore leaves no read child and says its own words,
//! and a failing read refuses as the serial fence does after the restore finished.
//! Why:
//!  The restore holds the clone's tree and the empty .git until the exchange;
//!  a read left running beside a refused restore or after the answer is the defect these controls hold out.
//!  A real Git and a fixture repository are needed and no ZFS is,
//!  so these controls run on any filesystem.

use super::*;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::source_or_dirty;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence_attributes::fence_the_attributes_however_many_convert;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::{
    commit_all,
    main_identity,
    plan_to,
    tracked,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture::{
    Capture,
    CaptureInput,
    capture_the_source,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_index::{
    index_for_the_fill,
    write_the_private_index,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_leaves_out::PackageLeaveOuts;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_stage_prefix::STAGE_PREFIX;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_fill_leave_outs::{
    clone_questions,
    leave_out_the_clone,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_fill_restore_clone_changes::clone_changed_since_questions;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::io::Write;
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::time::{
    Duration,
    Instant,
};

/// The longest a control waits for the state its subject must reach.
/// Why:
///  The reads and the reset answer in milliseconds,
///  and the bound ends a red control instead of holding the run.
const CONTROL_WAIT: Duration = Duration::from_secs(10);
/// How long a control waits between two looks at its subject's state.
/// Why:
///  A short look keeps the control about the order of the events.
const CONTROL_POLL: Duration = Duration::from_millis(5);

/// The plain file's bytes in the target commit.
/// Why:
///  The bytes differ in length from the source's,
///  so no stat-data shortcut can leave the target commit with the source's old blob.
const TARGET_PLAIN: &[u8] = b"new content\n";

/// What:
///  One clone of a clean main checkout at a commit whose target commit differs.
/// Why:
///  The restore must run its reset on this clone,
///  and the fence read needs a conversion rule to ask both Git reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ACloneTwoCommitsApart = { source; plan; capture; nonce; slot; commonDir; adminPath; home; pointer };
/// ```
struct ACloneTwoCommitsApart {
    /// The fixture folder the control removes at its end.
    root: PathBuf,
    /// The clean source the preflight proved at the source commit.
    source: SnapshotSource,
    /// The add's plan for the slot.
    plan: AddPlan,
    /// The frozen capture of the source clone.
    capture: Capture,
    /// The add's nonce.
    nonce: RequestNonce,
    /// The candidate worktree's slot path.
    slot: PathBuf,
    /// The repository's common Git directory.
    common_dir: PathBuf,
    /// The new worktree's administrative directory.
    admin_path: PathBuf,
    /// The wrapper's record home.
    home: PathBuf,
    /// The bytes Git wrote into the slot's pointer before the fill replaced it.
    pointer: Vec<u8>,
}

/// What:
///  Build a clean source at one commit and a clone whose target commit differs.
/// Why:
///  The restore has work to do only when the target tree differs from the snapshot's source tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const f = aCloneTwoCommitsApart(root);
/// ```
fn a_clone_two_commits_apart(root: &Path) -> ACloneTwoCommitsApart {
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(repo.join(".git/info/exclude"), b".claude/\n")
        .expect("the trash place is ignored");
    tracked(
        repo.as_path(),
        ".gitattributes",
        b"notes.txt text eol=crlf\n",
    );
    tracked(repo.as_path(), "plain.txt", b"old\n");
    tracked(repo.as_path(), "notes.txt", b"one\ntwo\n");
    commit_all(repo.as_path(), "first");
    let source_head: String = text_of(
        git(repo.as_path(), &["rev-parse", "HEAD"])
            .stdout
            .as_slice(),
    );
    let source: SnapshotSource =
        source_or_dirty(&git_context(), &main_identity(repo.as_path())).expect("a clean source");
    let common_dir: PathBuf = repo.join(".git");
    let index_bytes: Vec<u8> = std::fs::read(common_dir.join("index")).expect("the source index");
    let index_meta: std::fs::Metadata =
        std::fs::metadata(common_dir.join("index")).expect("the index metadata");
    git(
        repo.as_path(),
        &["switch", "--quiet", "-c", "target-branch"],
    );
    tracked(repo.as_path(), "plain.txt", TARGET_PLAIN);
    tracked(repo.as_path(), "added.txt", b"added\n");
    commit_all(repo.as_path(), "second");
    let target_head: String = text_of(
        git(repo.as_path(), &["rev-parse", "HEAD"])
            .stdout
            .as_slice(),
    );
    git(repo.as_path(), &["switch", "--quiet", "main"]);
    let slot: PathBuf = root.join("topic");
    let slot_text: &str = slot.to_str().expect("a text slot path");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "-b",
            "topic",
            slot_text,
            target_head.as_str(),
        ],
    );
    let pointer: Vec<u8> = std::fs::read(slot.join(".git")).expect("the saved pointer");
    std::fs::remove_file(slot.join(".git")).expect("the pointer goes from the copied slot");
    std::fs::create_dir_all(slot.join(".git")).expect("the copied administration directory");
    std::fs::write(slot.join(".git").join("index"), index_bytes.as_slice())
        .expect("the copied index");
    for name in [".gitattributes", "plain.txt", "notes.txt"] {
        std::fs::copy(repo.join(name), slot.join(name)).expect("a copied source file");
    }
    let nonce: RequestNonce =
        RequestNonce::parse("0123456789abcdef0123456789abcdef").expect("the nonce");
    let capture_input: CaptureInput<'_> = CaptureInput {
        source_root: slot.as_path(),
        repository: common_dir.as_path(),
        index_bytes: index_bytes.as_slice(),
        index_mtime: (index_meta.mtime(), index_meta.mtime_nsec() as u32),
        hash_length: 20,
        nonce: &nonce,
        head: target_head.clone(),
        source_head: source_head.clone(),
        checkout_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid::parse("1").expect("the guid"),
    };
    let capture: Capture = capture_the_source(&capture_input).expect("the capture");
    let admin_path: PathBuf = common_dir.join("worktrees").join("topic");
    let admin: std::fs::File = open_root(admin_path.as_path()).expect("the registration opens");
    let seed: Vec<u8> = index_bytes.clone();
    let private: Vec<u8> = index_for_the_fill(seed.as_slice(), 20).expect("the private index");
    write_the_private_index(&admin, private.as_slice()).expect("the private index is written");
    let home: PathBuf = root.join("records");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let plan: AddPlan = plan_to(slot.clone());
    return ACloneTwoCommitsApart {
        root: root.to_path_buf(),
        source,
        plan,
        capture,
        nonce,
        slot,
        common_dir,
        admin_path,
        home,
        pointer,
    };
}

/// The text of one Git answer with its trailing newline removed.
/// Why:
///  The fixture names commits from Git's printed lines.
fn text_of(stdout: &[u8]) -> String {
    return String::from_utf8_lossy(stdout).trim().to_string();
}

/// What:
///  Write one executable Git stand-in script and answer its path.
/// Why:
///  The restore and the fence read run real Git by path,
///  so a script there logs or refuses one command without changing its answer.
fn a_git_script(
    root: &Path,
    name: &str,
    text: &str,
) -> PathBuf {
    let script: PathBuf = root.join(name);
    std::fs::write(script.as_path(), text).expect("the script is written");
    std::fs::set_permissions(script.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the script is executable");
    return script;
}

/// What:
///  A context that runs `script` in place of the real Git.
/// Why:
///  Both the restore's questions and the fence read take their real Git from the context.
fn a_context_running(script: &Path) -> GitContext {
    let mut context: GitContext = git_context();
    context.real_git = script.to_path_buf();
    return context;
}

/// What:
///  The fill input one control hands the restore.
/// Why:
///  Every control reads the same clone and capture,
///  differing only in the script its Git calls run and the hold it arms.
fn input_of<'a>(
    f: &'a ACloneTwoCommitsApart,
    context: &'a GitContext,
    script: &'a Path,
    stops: &'a Stops,
) -> FillInput<'a> {
    return FillInput {
        source: &f.source,
        plan: &f.plan,
        slot: "topic",
        clone_root: f.slot.as_path(),
        inherited_from: &[],
        common_dir: f.common_dir.as_path(),
        capture: &f.capture,
        hash_length: 20,
        pointer: f.pointer.as_slice(),
        nonce: &f.nonce,
        home: f.home.as_path(),
        admin_path: f.admin_path.as_path(),
        context,
        real_git: script,
        overlay: context.overlay.as_slice(),
        quiet: true,
        stops,
    };
}

/// What:
///  Wait for `condition` under a deadline.
/// Why:
///  A control waits for the state its subject must reach and fails at the bound,
///  never without an end.
fn wait_until(condition: impl Fn() -> bool) -> bool {
    let began: Instant = Instant::now();
    loop {
        if condition() {
            return true;
        }
        if began.elapsed() >= CONTROL_WAIT {
            return false;
        }
        std::thread::sleep(CONTROL_POLL);
    }
}

/// What:
///  The position of the first log line holding `needle`.
/// Why:
///  A control compares positions in the log to prove one Git call came before another.
fn line_position(
    log: &str,
    needle: &str,
) -> Option<usize> {
    return log.lines().position(|line| return line.contains(needle));
}

/// What:
///  Append one line of the control's own to the log.
/// Why:
///  The line marks when the control released the restore,
///  so the log orders the reads against that release.
fn append_line(
    path: &Path,
    line: &str,
) {
    let mut file: std::fs::File = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("the log opens for the control's line");
    file.write_all(format!("{line}\n").as_bytes())
        .expect("the control's line is written");
}

/// What:
///  Let the read child that waits on `fifo` end.
/// Why:
///  The child is held on the pipe until the control has seen the restore refuse,
///  and the write end is opened without blocking so a failed read child cannot hold the control.
fn release_the_fifo(fifo: &Path) {
    let began: Instant = Instant::now();
    loop {
        match std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(fifo)
        {
            Ok(mut writer) => {
                writer
                    .write_all(b"release\n")
                    .expect("the read child's pipe takes the release");
                return;
            }
            Err(error)
                if error.raw_os_error() == Some(libc::ENXIO) && began.elapsed() < CONTROL_WAIT =>
            {
                std::thread::sleep(CONTROL_POLL);
            }
            Err(error) => panic!("the read child's pipe cannot be released: {error}"),
        }
    }
}

/// What:
///  The process id in `path`,
///  when the whole id is there.
/// Why:
///  The stand-in writes its id through a rename,
///  so a reader never takes a partial file for an id.
fn a_process_id_in(path: &Path) -> Option<i32> {
    let text: String = std::fs::read_to_string(path).ok()?;
    return text.trim().parse().ok();
}

/// What:
///  Whether the process `pid` still exists.
/// Why:
///  A child that ended is a fact the kernel answers without a signal reaching anyone.
fn process_is_alive(pid: i32) -> bool {
    return unsafe { libc::kill(pid, 0) } == 0;
}

/// Both fence reads are asked while the restore is held open.
/// Why:
///  The restore waits at its hold hook until the control releases it,
///  and the control asserts both Git reads were logged before that release.
#[test]
fn both_reads_are_asked_while_the_restore_is_held_open() {
    let root: PathBuf = fixture("fill-restore-order");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    let log: PathBuf = root.join("git-calls.log");
    let release: PathBuf = root.join("restore-release");
    let script: PathBuf = a_git_script(
        root.as_path(),
        "git-logging-calls",
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nexec {REAL_GIT} \"$@\"\n",
            log = log.display()
        )
        .as_str(),
    );
    let context: GitContext = a_context_running(script.as_path());
    let stops: Stops = Stops::holding("restore", release.as_path());
    let input: FillInput<'_> = input_of(&f, &context, script.as_path(), &stops);
    let (asked, restored, said) = std::thread::scope(|scope| {
        let restore = scope.spawn(|| return restore_the_clone(&input, false, None, None));
        let asked: bool = wait_until(|| {
            let said: String = std::fs::read_to_string(log.as_path()).unwrap_or_default();
            return line_position(said.as_str(), "check-attr").is_some()
                && line_position(said.as_str(), "ls-tree").is_some();
        });
        append_line(log.as_path(), "restore-released");
        std::fs::write(release.as_path(), b"release\n").expect("the release");
        let restored = restore.join().expect("the restore's thread ends");
        let said: String = std::fs::read_to_string(log.as_path()).expect("the log");
        return (asked, restored, said);
    });
    let _with_kept = restored.expect("the restore completes");
    assert!(
        asked,
        "both reads are asked while the restore is held open: {said}"
    );
    let attributes_at: Option<usize> = line_position(said.as_str(), "check-attr");
    let sizes_at: Option<usize> = line_position(said.as_str(), "ls-tree");
    let released_at: Option<usize> = line_position(said.as_str(), "restore-released");
    assert!(attributes_at.is_some(), "check-attr was asked: {said}");
    assert!(sizes_at.is_some(), "ls-tree was asked: {said}");
    assert!(
        released_at.is_some(),
        "the control recorded its release: {said}"
    );
    assert!(
        attributes_at < released_at && sizes_at < released_at,
        "both reads are asked before the restore is released: {said}"
    );
    remove(f.root.as_path());
}

/// A restore that refuses ends after the read child it started and keeps its own words.
/// Why:
///  A child left running after a refused restore is the defect the scope closes;
///  the stand-in holds the read child on a pipe until the restore has written its refusal marker,
///  and the control releases it only then and reads the refusal.
#[test]
fn a_refusing_restore_leaves_no_child_and_says_its_own_words() {
    let root: PathBuf = fixture("fill-restore-refusal-child");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    let pid_file: PathBuf = root.join("read-child.pid");
    let fifo: PathBuf = root.join("read-child.fifo");
    make_fifo(fifo.as_path(), 0o600).expect("the read child's pipe");
    let failed: PathBuf = root.join("restore-failed");
    let release: PathBuf = root.join("restore-release");
    let script: PathBuf = a_git_script(
        root.as_path(),
        "git-holding-read-then-refusing-restore",
        format!(
            "#!/bin/sh\nfor arg in \"$@\"; do\n  if [ \"$arg\" = \"check-attr\" ]; then\n    printf '%s' \"$$\" > '{pid}.tmp'\n    mv '{pid}.tmp' '{pid}'\n    cat '{fifo}' > /dev/null\n    exit 3\n  fi\ndone\nfor arg in \"$@\"; do\n  if [ \"$arg\" = \"read-tree\" ]; then\n    printf '%s\\n' refused > '{failed}'\n    exit 3\n  fi\ndone\nexec {REAL_GIT} \"$@\"\n",
            pid = pid_file.display(),
            fifo = fifo.display(),
            failed = failed.display()
        )
        .as_str(),
    );
    let context: GitContext = a_context_running(script.as_path());
    let stops: Stops = Stops::holding("restore", release.as_path());
    let input: FillInput<'_> = input_of(&f, &context, script.as_path(), &stops);
    let (read_started, restore_refused, child_alive, restored) = std::thread::scope(|scope| {
        let restore = scope.spawn(|| return restore_the_clone(&input, false, None, None));
        let read_started: bool = wait_until(|| return pid_file.exists());
        let mut restore_refused: bool = false;
        let mut child_alive: bool = false;
        if read_started {
            std::fs::write(release.as_path(), b"release\n").expect("the release");
            restore_refused = wait_until(|| return failed.exists());
            child_alive = a_process_id_in(pid_file.as_path()).is_some_and(process_is_alive);
            release_the_fifo(fifo.as_path());
        } else {
            std::fs::write(release.as_path(), b"release\n").expect("the release");
            if wait_until(|| return pid_file.exists()) {
                release_the_fifo(fifo.as_path());
            }
        }
        let restored = restore.join().expect("the restore's thread ends");
        return (read_started, restore_refused, child_alive, restored);
    });
    assert!(
        read_started,
        "the read child starts while the restore is held open"
    );
    assert!(
        restore_refused,
        "the restore writes its refusal while the read child waits"
    );
    assert!(
        child_alive,
        "the read child still runs when the restore refuses"
    );
    let refusal: String = restored.expect_err("the restore refuses its reset");
    assert!(
        refusal.contains("`git read-tree --reset -u` ended with"),
        "{refusal}"
    );
    let pid: i32 = a_process_id_in(pid_file.as_path()).expect("the read child's pid");
    assert!(
        !process_is_alive(pid),
        "the refused restore ended and waited for the read child {pid}"
    );
    remove(f.root.as_path());
}

/// A read that fails refuses with the sentence the serial fence gives after the restore finished.
/// Why:
///  A failure moved earlier must not change the refusal or leave the restore half done,
///  and the log proves the failing read was asked while the restore still waited.
#[test]
fn a_read_that_fails_refuses_as_today() {
    let root: PathBuf = fixture("fill-restore-read-failure");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    let log: PathBuf = root.join("git-calls.log");
    let asked: PathBuf = root.join("read-asked");
    let release: PathBuf = root.join("restore-release");
    let serial_script: PathBuf = a_git_script(
        root.as_path(),
        "git-refusing-check-attr-serial",
        "#!/bin/sh\nfor arg in \"$@\"; do\n  if [ \"$arg\" = \"check-attr\" ]; then\n    printf '%s\\n' \"read refused\" >&2\n    exit 3\n  fi\ndone\nexec {REAL_GIT} \"$@\"\n",
    );
    let serial_context: GitContext = a_context_running(serial_script.as_path());
    let today: String = match fence_the_attributes_however_many_convert(&f.source, &serial_context)
    {
        Ok(_) => panic!("the serial fence accepts the failed attributes read"),
        Err(reason) => reason,
    };
    let script: PathBuf = a_git_script(
        root.as_path(),
        "git-refusing-check-attr",
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nfor arg in \"$@\"; do\n  if [ \"$arg\" = \"check-attr\" ]; then\n    printf '%s\\n' asked >> '{asked}'\n    printf '%s\\n' \"read refused\" >&2\n    exit 3\n  fi\ndone\nexec {REAL_GIT} \"$@\"\n",
            log = log.display(),
            asked = asked.display()
        )
        .as_str(),
    );
    let context: GitContext = a_context_running(script.as_path());
    let stops: Stops = Stops::holding("restore", release.as_path());
    let input: FillInput<'_> = input_of(&f, &context, script.as_path(), &stops);
    let (asked_while_held, restored, said) = std::thread::scope(|scope| {
        let restore = scope.spawn(|| return restore_the_clone(&input, false, None, None));
        let asked_while_held: bool = wait_until(|| return asked.exists());
        append_line(log.as_path(), "restore-released");
        std::fs::write(release.as_path(), b"release\n").expect("the release");
        let restored = restore.join().expect("the restore's thread ends");
        let said: String = std::fs::read_to_string(log.as_path()).expect("the log");
        return (asked_while_held, restored, said);
    });
    assert!(
        asked_while_held,
        "the failing read was asked while the restore was held open: {said}"
    );
    let refusal: String = restored.expect_err("the early read refuses the add");
    assert_eq!(
        refusal, today,
        "the failed early read gives the same refusal as the serial fence: {said}"
    );
    assert!(
        said.contains("read-tree --reset -u"),
        "the restore ran its reset before the read refusal returned: {said}"
    );
    assert_eq!(
        std::fs::read(f.slot.join("plain.txt")).expect("the restored plain file"),
        TARGET_PLAIN,
        "the restore wrote the target commit before the read refusal returned: {said}"
    );
    assert_eq!(
        std::fs::read(f.slot.join("added.txt")).expect("the added file"),
        b"added\n",
        "the restore wrote the added file before the read refusal returned"
    );
    let asked_at: Option<usize> = line_position(said.as_str(), "check-attr");
    let released_at: Option<usize> = line_position(said.as_str(), "restore-released");
    assert!(asked_at.is_some(), "check-attr was asked: {said}");
    assert!(
        released_at.is_some(),
        "the control recorded its release: {said}"
    );
    assert!(
        asked_at < released_at,
        "the failing read was asked before the restore was released: {said}"
    );
    remove(f.root.as_path());
}

/// What:
///  The restore's untracked listing and its status run are asked at the same time.
/// Why:
///  Neither answer is an input of the other,
///  and both read the stage before the clean and the reset write;
///  a restore that holds the untracked listing until the control releases it still asks the status.
///  The untracked listing is held on a pipe,
///  and the control asserts the status started before it releases the pipe:
///  with the sequential restore the status starts only after the release,
///  so the control is red.
#[test]
fn the_stage_untracked_listing_and_status_are_asked_at_the_same_time() {
    let root: PathBuf = fixture("fill-restore-stage-listings-together");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    let untracked_started: PathBuf = root.join("untracked-started");
    let status_started: PathBuf = root.join("status-started");
    let fifo: PathBuf = root.join("untracked-hold.fifo");
    make_fifo(fifo.as_path(), 0o600).expect("the untracked listing's pipe");
    let script: PathBuf = a_git_script(
        root.as_path(),
        "git-holding-untracked-stage-listing",
        format!(
            "#!/bin/sh\no=0\ns=0\ni=0\ne=0\nfor arg in \"$@\"; do\n  if [ \"$arg\" = \"--others\" ]; then o=1; fi\n  if [ \"$arg\" = \"status\" ]; then s=1; fi\n  if [ \"$arg\" = \"--ignored\" ]; then i=1; fi\n  if [ \"$arg\" = \"--no-empty-directory\" ]; then e=1; fi\ndone\nif [ \"$s\" = 1 ]; then\n  printf 'status\\n' > '{status}'\nelif [ \"$o\" = 1 ] && [ \"$i\" = 0 ] && [ \"$e\" = 0 ]; then\n  printf 'untracked\\n' > '{untracked}'\n  cat '{fifo}' > /dev/null\nfi\nexec {real} \"$@\"\n",
            status = status_started.display(),
            untracked = untracked_started.display(),
            fifo = fifo.display(),
            real = REAL_GIT,
        )
        .as_str(),
    );
    let context: GitContext = a_context_running(script.as_path());
    let stops: Stops = Stops::none();
    let input: FillInput<'_> = input_of(&f, &context, script.as_path(), &stops);
    let (asked_while_held, restored) = std::thread::scope(|scope| {
        let restore = scope.spawn(|| return restore_the_clone(&input, false, None, None));
        let asked_while_held: bool = wait_until(|| return status_started.exists());
        release_the_fifo(fifo.as_path());
        let restored = restore.join().expect("the restore's thread ends");
        return (asked_while_held, restored);
    });
    assert!(
        asked_while_held,
        "the status is asked while the untracked listing waits: untracked={} status={}",
        untracked_started.exists(),
        status_started.exists()
    );
    assert!(
        restored.is_ok(),
        "the restore completes after both runs: {restored:?}"
    );
    remove(root.as_path());
}

/// What:
///  When both stage runs fail,
///  the refusal is the untracked listing's,
///  as a sequential restore gives it.
/// Why:
///  The untracked listing is parsed first,
///  so its refusal is the one a person reads;
///  the status fails quickly while the untracked listing is still held,
///  and the control releases it only then.
///  The sequential restore starts the status only after the release,
///  so the control is red without the change.
#[test]
fn a_failed_status_does_not_replace_the_failed_untracked_listing() {
    let root: PathBuf = fixture("fill-restore-stage-listings-both-fail");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    let untracked_started: PathBuf = root.join("untracked-started");
    let status_started: PathBuf = root.join("status-started");
    let fifo: PathBuf = root.join("untracked-hold.fifo");
    make_fifo(fifo.as_path(), 0o600).expect("the untracked listing's pipe");
    let script: PathBuf = a_git_script(
        root.as_path(),
        "git-refusing-both-stage-runs",
        format!(
            "#!/bin/sh\no=0\ns=0\ni=0\nfor arg in \"$@\"; do\n  if [ \"$arg\" = \"--others\" ]; then o=1; fi\n  if [ \"$arg\" = \"status\" ]; then s=1; fi\n  if [ \"$arg\" = \"--ignored\" ]; then i=1; fi\ndone\nif [ \"$s\" = 1 ]; then\n  printf 'status\\n' > '{status}'\n  printf 'status refused\\n' >&2\n  exit 3\nelif [ \"$o\" = 1 ] && [ \"$i\" = 0 ]; then\n  printf 'untracked\\n' > '{untracked}'\n  cat '{fifo}' > /dev/null\n  printf 'untracked listing refused\\n' >&2\n  exit 3\nfi\nexec {real} \"$@\"\n",
            status = status_started.display(),
            untracked = untracked_started.display(),
            fifo = fifo.display(),
            real = REAL_GIT,
        )
        .as_str(),
    );
    let context: GitContext = a_context_running(script.as_path());
    let stops: Stops = Stops::none();
    let input: FillInput<'_> = input_of(&f, &context, script.as_path(), &stops);
    let (asked_while_held, restored) = std::thread::scope(|scope| {
        let restore = scope.spawn(|| return restore_the_clone(&input, false, None, None));
        let started: bool = wait_until(|| return untracked_started.exists());
        let asked: bool = started && wait_until(|| return status_started.exists());
        release_the_fifo(fifo.as_path());
        let restored = restore.join().expect("the restore's thread ends");
        return (asked, restored);
    });
    assert!(
        asked_while_held,
        "both runs are asked before the untracked listing is released"
    );
    let refusal: String = restored.expect_err("the untracked listing refuses the restore");
    assert_eq!(
        refusal, "Git could not list the untracked files of the snapshot",
        "the first refusal in today's order is the one returned"
    );
    remove(root.as_path());
}

/// What:
///  A failing status is the refusal when the untracked listing succeeds.
/// Why:
///  The status starts while the untracked listing is held and fails;
///  the untracked listing succeeds when released,
///  and the restore reports the status failure in its own words.
///  The sequential restore starts the status only after the release,
///  so the control is red without the change.
#[test]
fn a_failed_status_refuses_when_the_untracked_listing_succeeds() {
    let root: PathBuf = fixture("fill-restore-stage-listings-status-fails");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    let untracked_started: PathBuf = root.join("untracked-started");
    let status_started: PathBuf = root.join("status-started");
    let fifo: PathBuf = root.join("untracked-hold.fifo");
    make_fifo(fifo.as_path(), 0o600).expect("the untracked listing's pipe");
    let script: PathBuf = a_git_script(
        root.as_path(),
        "git-refusing-the-stage-status",
        format!(
            "#!/bin/sh\no=0\ns=0\ni=0\nfor arg in \"$@\"; do\n  if [ \"$arg\" = \"--others\" ]; then o=1; fi\n  if [ \"$arg\" = \"status\" ]; then s=1; fi\n  if [ \"$arg\" = \"--ignored\" ]; then i=1; fi\ndone\nif [ \"$s\" = 1 ]; then\n  printf 'status\\n' > '{status}'\n  printf 'status refused\\n' >&2\n  exit 3\nelif [ \"$o\" = 1 ] && [ \"$i\" = 0 ]; then\n  printf 'untracked\\n' > '{untracked}'\n  cat '{fifo}' > /dev/null\nfi\nexec {real} \"$@\"\n",
            status = status_started.display(),
            untracked = untracked_started.display(),
            fifo = fifo.display(),
            real = REAL_GIT,
        )
        .as_str(),
    );
    let context: GitContext = a_context_running(script.as_path());
    let stops: Stops = Stops::none();
    let input: FillInput<'_> = input_of(&f, &context, script.as_path(), &stops);
    let (asked_while_held, restored) = std::thread::scope(|scope| {
        let restore = scope.spawn(|| return restore_the_clone(&input, false, None, None));
        let started: bool = wait_until(|| return untracked_started.exists());
        let asked: bool = started && wait_until(|| return status_started.exists());
        release_the_fifo(fifo.as_path());
        let restored = restore.join().expect("the restore's thread ends");
        return (asked, restored);
    });
    assert!(
        asked_while_held,
        "the status is asked while the untracked listing is held"
    );
    let refusal: String = restored.expect_err("the status refuses the restore");
    assert_eq!(
        refusal, "Git could not read the status of the snapshot's ignored files",
        "the status's refusal is the one returned"
    );
    remove(root.as_path());
}

/// What:
///  One restore asks the stage's untracked paths with one `git ls-files --others` run
///  and its ignored paths and tracked-file answer with one `git status` run.
/// Why:
///  The three questions read the clone's directories once instead of twice;
///  a count of the Git starts in the restore's log holds that saving.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = log.split('\n');
/// expect(count(lines, 'status')).toBe(1);
/// expect(count(lines, 'ls-files --others')).toBe(2);
/// ```
#[test]
fn the_stage_answers_its_listings_with_one_status_run() {
    let root: PathBuf = fixture("fill-restore-one-status");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    std::fs::create_dir_all(f.slot.join(".claude")).expect("the ignored folder");
    std::fs::write(f.slot.join(".claude/kept.txt"), b"kept\n").expect("the ignored file");
    std::fs::write(f.slot.join("untracked-notes.txt"), b"notes\n").expect("the untracked file");
    let log: PathBuf = root.join("git-calls.log");
    let script: PathBuf = a_git_script(
        root.as_path(),
        "git-logging-the-restore",
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nexec {REAL_GIT} \"$@\"\n",
            log = log.display()
        )
        .as_str(),
    );
    let context: GitContext = a_context_running(script.as_path());
    let stops: Stops = Stops::none();
    let input: FillInput<'_> = input_of(&f, &context, script.as_path(), &stops);
    let restored = restore_the_clone(&input, false, None, None);
    assert!(restored.is_ok(), "{restored:?}");
    let said: String = std::fs::read_to_string(log.as_path()).expect("the log");
    let lines: Vec<&str> = said.lines().collect();
    let counts = |subcommand: &str, word: Option<&str>| -> usize {
        return lines
            .iter()
            .filter(|line| {
                let words: Vec<&str> = line.split(' ').collect();
                return words.contains(&subcommand)
                    && word.is_none_or(|wanted| return words.contains(&wanted));
            })
            .count();
    };
    assert_eq!(
        counts("status", Some("--porcelain=v2")),
        1,
        "one status run answers the stage's ignored and tracked questions: {said}"
    );
    assert_eq!(
        counts("ls-files", Some("--others")),
        2,
        "the stage's untracked listing and the proof list untracked paths once each: {said}"
    );
    assert_eq!(
        counts("ls-files", Some("--ignored")),
        0,
        "no ignored listing runs in the stage: {said}"
    );
    assert!(
        lines.iter().any(|line| {
            let words: Vec<&str> = line.split(' ').collect();
            return words.contains(&"--ignored=matching")
                && words.contains(&"--untracked-files=normal")
                && words.contains(&"--ignore-submodules=untracked");
        }),
        "the status run names the ignored, untracked and submodule choices: {said}"
    );
    remove(root.as_path());
}

/// What:
///  A folder holding only `*.log` files is named by `ls-files` as the folder and each file,
///  by `status` as each file alone;
///  with the status answer a file a writer adds to that folder is moved to the trash,
///  where the folder entry made the whole folder look ignored.
/// Why:
///  The status list carries the ignored file,
///  not its folder,
///  so the writer set-aside walk does not treat every later path below the folder as ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lsFiles).toEqual('logs/\0logs/a.log\0');
/// expect(status).toEqual('! logs/a.log\0');
/// const kept = restore(); expect(kept.entries).toHaveLength(1);
/// ```
#[test]
fn a_file_rule_ignored_folder_keeps_its_file_and_moves_a_new_file() {
    let root: PathBuf = fixture("fill-restore-file-rule-ignored-folder");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    let repo: PathBuf = root.join("repo");
    let mut exclude: Vec<u8> =
        std::fs::read(repo.join(".git/info/exclude")).expect("the exclude file");
    exclude.extend_from_slice(b"*.log\n");
    std::fs::write(repo.join(".git/info/exclude"), exclude.as_slice()).expect("the file rule");
    std::fs::create_dir_all(repo.join("logs")).expect("the ignored folder");
    std::fs::write(repo.join("logs/a.log"), b"log\n").expect("the ignored file");
    std::fs::create_dir_all(f.slot.join("logs")).expect("the clone's ignored folder");
    std::fs::write(f.slot.join("logs/a.log"), b"log\n").expect("the clone's ignored file");
    let listed: Vec<u8> = git(
        repo.as_path(),
        &[
            "ls-files",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
            "-z",
        ],
    )
    .stdout;
    assert_eq!(
        listed,
        b"logs/\0logs/a.log\0".as_slice(),
        "ls-files names the ignored folder and the file"
    );
    let status: Vec<u8> = git(
        repo.as_path(),
        &[
            "--no-optional-locks",
            "status",
            "--porcelain=v2",
            "-z",
            "--no-renames",
            "--untracked-files=normal",
            "--ignored=matching",
            "--ignore-submodules=untracked",
        ],
    )
    .stdout;
    assert_eq!(
        status,
        b"! logs/a.log\0".as_slice(),
        "status names the ignored file alone"
    );
    let script: PathBuf = a_git_script(
        root.as_path(),
        "git-writing-a-file-after-the-listing",
        format!(
            "#!/bin/sh\ns=0\nfor arg in \"$@\"; do\n  if [ \"$arg\" = \"status\" ]; then s=1; fi\n  if [ \"$arg\" = \"--ignored\" ]; then s=1; fi\ndone\n{REAL_GIT} \"$@\"\ncode=$?\nif [ \"$s\" = 1 ]; then\n  mkdir --parents '{folder}'\n  printf 'notes\\n' > '{notes}'\nfi\nexit $code\n",
            folder = f.slot.join("logs").display(),
            notes = f.slot.join("logs/notes.txt").display(),
        )
        .as_str(),
    );
    let context: GitContext = a_context_running(script.as_path());
    let stops: Stops = Stops::none();
    let input: FillInput<'_> = input_of(&f, &context, script.as_path(), &stops);
    let restored = restore_the_clone(&input, false, None, None).expect("the restore completes");
    let kept: TrashManifest = restored.expect("the new file is set aside in a trash");
    assert_eq!(kept.entries.len(), 1, "one writer file is moved");
    let kept_path: PathBuf = f
        .slot
        .join(".claude/cli-git-trash")
        .join(kept.name.as_str())
        .join(crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::entry_name(0));
    assert_eq!(
        std::fs::read(kept_path.as_path()).expect("the moved file's bytes"),
        b"notes\n"
    );
    assert!(
        !f.slot.join("logs/notes.txt").exists(),
        "the clean removed the new file after it was set aside"
    );
    assert_eq!(
        std::fs::read(f.slot.join("logs/a.log")).expect("the ignored file stays"),
        b"log\n"
    );
    remove(root.as_path());
}

/// What:
///  The restore works with the clone's questions asked before the leave-out moved any folder:
///  a path the leave-out took is not recorded as one the clean removes,
///  and an untracked path the leave-out did not take is still recorded and removed.
/// Why:
///  The questions are taken before the leave-out so Git is asked once;
///  the clean record must still name only what the clean removes,
///  and the trash record must be what explains the left-out path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const questions = cloneQuestions(input);
/// const leftOut = leaveOutTheClone(input, questions);
/// restoreTheClone(input, questions);
/// expect(await readCleanRemoves(home, slot, nonce)).not.toContain('other');
/// expect(await readCleanRemoves(home, slot, nonce)).toContain('untracked-notes.txt');
/// ```
#[test]
fn the_restore_does_not_record_a_path_the_leave_outs_took() {
    let root: PathBuf = fixture("fill-restore-questions-before-leave-outs");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    std::fs::create_dir_all(f.slot.join("other")).expect("the other checkout");
    std::fs::write(f.slot.join("other/.git"), b"gitdir: elsewhere\n").expect("its marker");
    std::fs::write(f.slot.join("other/file"), b"another checkout\n").expect("its file");
    let stage: PathBuf = f
        .slot
        .join(".claude/worktrees")
        .join(format!("{STAGE_PREFIX}abc"));
    std::fs::create_dir_all(stage.join("payload")).expect("the stage container");
    std::fs::write(stage.join("payload/file"), b"another worktree\n").expect("its payload");
    std::fs::write(f.slot.join("untracked-notes.txt"), b"notes\n").expect("an untracked file");
    std::fs::create_dir_all(f.slot.join("empty-folder")).expect("an empty folder");
    let context: GitContext = git_context();
    let stops: Stops = Stops::none();
    let inherited = [f.slot.as_path()];
    let mut input: FillInput<'_> = input_of(&f, &context, context.real_git.as_path(), &stops);
    input.inherited_from = &inherited;
    let questions: StageQuestions = clone_questions(&input).expect("the clone's questions");
    let left_out: Option<TrashManifest> =
        leave_out_the_clone(&input, Arc::new(PackageLeaveOuts::none()), Some(&questions))
            .expect("the leave-out");
    let trash: TrashManifest = left_out.expect("the leave-out made a trash");
    let moved: usize = trash.entries.len();
    assert!(
        !f.slot.join("other").exists(),
        "the other checkout is left out"
    );
    assert!(!stage.exists(), "the stage container is left out");
    let restored: Option<TrashManifest> =
        restore_the_clone(&input, true, Some(trash), Some(questions))
            .expect("the restore completes");
    let kept_manifest: TrashManifest = restored.expect("the leave-out trash stays");
    assert_eq!(
        kept_manifest.entries.len(),
        moved,
        "the restore set aside no path the leave-out already took"
    );
    let recorded: Vec<Vec<u8>> =
        crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_clean_removes_record::read_clean_removes(
            f.home.as_path(),
            "topic",
            &f.nonce,
        )
        .expect("the clean record reads");
    assert!(
        !recorded.contains(&b"other".to_vec()),
        "the left-out checkout is not recorded twice: {recorded:?}"
    );
    assert!(
        recorded.contains(&b"untracked-notes.txt".to_vec()),
        "the untracked file the clean removes is recorded: {recorded:?}"
    );
    assert!(
        recorded.contains(&b"empty-folder".to_vec()),
        "the empty folder the clean removes is recorded: {recorded:?}"
    );
    assert!(
        !f.slot.join("untracked-notes.txt").exists(),
        "the clean removed the untracked file"
    );
    assert!(
        !f.slot.join("empty-folder").exists(),
        "the clean removed the empty folder"
    );
    remove(root.as_path());
}

/// What:
///  A file,
///  a folder and a file inside an untracked folder the earlier questions named,
///  each written after those questions and before the clean,
///  are set aside with their bytes and named.
/// Why:
///  The ZFS restore reuses the clone's earlier questions;
///  a writer during the later restore step is still the person's work
///  and must not be removed by the clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const questions = cloneQuestions(input);
/// holdAtRestore(() => {
///   writeFileSync(join(slot, 'late-file.txt'), 'late file\n');
///   mkdirSync(join(slot, 'late-folder'));
///   writeFileSync(join(slot, 'late-folder/notes.txt'), 'folder file\n');
///   writeFileSync(join(slot, 'inherited-folder/late.txt'), 'late inside\n');
/// });
/// const kept = restoreTheClone(input, questions);
/// expect(kept.entries).toHaveLength(3);
/// ```
#[test]
fn writes_after_the_clone_questions_are_set_aside_and_named() {
    let root: PathBuf = fixture("fill-restore-late-writes");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    let origin_file: PathBuf = f.source.root.join("inherited-folder/from-source.txt");
    std::fs::create_dir_all(origin_file.parent().expect("the inherited folder's parent"))
        .expect("the origin inherited folder");
    std::fs::write(origin_file.as_path(), b"from source\n").expect("the origin file");
    std::fs::create_dir_all(f.slot.join("inherited-folder")).expect("the clone inherited folder");
    std::fs::hard_link(
        origin_file.as_path(),
        f.slot.join("inherited-folder/from-source.txt"),
    )
    .expect("the inherited file shares its origin's inode");
    let context: GitContext = git_context();
    let release: PathBuf = root.join("restore-release");
    let stops: Stops = Stops::holding("restore", release.as_path());
    let inherited = [f.source.root.as_path()];
    let mut input: FillInput<'_> = input_of(&f, &context, context.real_git.as_path(), &stops);
    input.inherited_from = &inherited;
    let questions: StageQuestions = clone_questions(&input).expect("the clone's questions");
    let restored: Result<Option<TrashManifest>, String> = std::thread::scope(|scope| {
        let restore = scope.spawn(|| {
            return restore_the_clone(&input, false, None, Some(questions));
        });
        let held: bool = wait_until(|| return release.with_extension("waiting").exists());
        assert!(held, "the restore waits at its hold");
        std::fs::write(f.slot.join("late-file.txt"), b"late file\n").expect("the late file");
        std::fs::create_dir_all(f.slot.join("late-folder")).expect("the late folder");
        std::fs::write(f.slot.join("late-folder/notes.txt"), b"folder file\n")
            .expect("the late folder's file");
        std::fs::write(f.slot.join("inherited-folder/late.txt"), b"late inside\n")
            .expect("the late file in the listed folder");
        std::fs::write(release.as_path(), b"release\n").expect("the release");
        return restore.join().expect("the restore's thread ends");
    });
    let kept: TrashManifest = restored
        .expect("the restore completes")
        .expect("the three late paths are set aside");
    assert_eq!(kept.entries.len(), 3, "three late paths are moved");
    let trash: PathBuf = f
        .slot
        .join(".claude/cli-git-trash")
        .join(kept.name.as_str());
    fn kept_bytes(
        path: &Path,
        into: &mut Vec<Vec<u8>>,
    ) {
        if path.is_dir() {
            for listed in std::fs::read_dir(path).expect("a kept folder lists") {
                kept_bytes(listed.expect("a kept entry").path().as_path(), into);
            }
        } else if path.is_file() {
            into.push(std::fs::read(path).expect("a kept file reads"));
        }
    }
    let mut bytes: Vec<Vec<u8>> = Vec::new();
    for index in 0..kept.entries.len() {
        kept_bytes(
            trash
                .join(
                    crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::entry_name(index),
                )
                .as_path(),
            &mut bytes,
        );
    }
    for expected in [
        b"late file\n".as_slice(),
        b"folder file\n".as_slice(),
        b"late inside\n".as_slice(),
    ] {
        assert!(
            bytes
                .iter()
                .any(|found| return found.as_slice() == expected),
            "the trash holds {:?}: {bytes:?}",
            String::from_utf8_lossy(expected)
        );
    }
    assert!(
        !f.slot.join("late-file.txt").exists(),
        "the late file is moved"
    );
    assert!(
        !f.slot.join("late-folder").exists(),
        "the late folder is moved"
    );
    assert!(
        !f.slot.join("inherited-folder/late.txt").exists(),
        "the late file in the listed folder is moved"
    );
    assert_eq!(
        std::fs::read(origin_file.as_path()).expect("the source file stays"),
        b"from source\n"
    );
    remove(root.as_path());
}

/// What:
///  A link that stands where the earlier questions named a folder makes the restore ask Git again,
///  and the restore ends well.
/// Why:
///  The look for changed folders follows no link,
///  so it fails there,
///  and a failed look may not refuse the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// questions.untracked.push('linked/inner/file');
/// symlinkSync(elsewhere, join(slot, 'linked'));
/// await expect(restoreTheClone(input, questions)).resolves.toBeDefined();
/// ```
#[test]
fn a_link_in_place_of_a_folder_the_questions_named_asks_git_again() {
    let root: PathBuf = fixture("fill-restore-link-for-a-folder");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir_all(elsewhere.join("inner")).expect("the folder the link leads to");
    std::fs::write(elsewhere.join("inner/file"), b"elsewhere\n").expect("its file");
    let context: GitContext = git_context();
    let stops: Stops = Stops::none();
    let input: FillInput<'_> = input_of(&f, &context, context.real_git.as_path(), &stops);
    let mut questions: StageQuestions = clone_questions(&input).expect("the clone's questions");
    questions.untracked.push(b"linked/inner/file".to_vec());
    std::os::unix::fs::symlink(elsewhere.as_path(), f.slot.join("linked")).expect("the link");
    let restored = restore_the_clone(&input, false, None, Some(questions));
    assert!(restored.is_ok(), "{restored:?}");
    assert_eq!(
        std::fs::read(elsewhere.join("inner/file")).expect("the file behind the link stays"),
        b"elsewhere\n"
    );
    remove(root.as_path());
}

/// What:
///  A tracked file deleted after Git answered that every tracked file agrees is written again by the restore.
/// Why:
///  The deletion is no write,
///  so nothing is set aside for it,
///  and with the earlier answer alone the reset would be left out and the file would be missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const questions = { ...cloneQuestions(input), trackedAgrees: true };
/// rmSync(join(slot, 'plain.txt'));
/// await restoreTheClone(input, questions);
/// expect(readFileSync(join(slot, 'plain.txt'))).toEqual(TARGET_PLAIN);
/// ```
#[test]
fn a_tracked_file_deleted_after_the_questions_is_written_again() {
    let root: PathBuf = fixture("fill-restore-deleted-tracked-file");
    let f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    let context: GitContext = git_context();
    let stops: Stops = Stops::none();
    let input: FillInput<'_> = input_of(&f, &context, context.real_git.as_path(), &stops);
    let mut questions: StageQuestions = clone_questions(&input).expect("the clone's questions");
    questions.tracked_agrees = true;
    std::fs::remove_file(f.slot.join("plain.txt")).expect("the tracked file goes");
    let restored = restore_the_clone(&input, false, None, Some(questions));
    assert!(restored.is_ok(), "{restored:?}");
    assert_eq!(
        std::fs::read(f.slot.join("plain.txt")).expect("the tracked file stands again"),
        TARGET_PLAIN
    );
    remove(root.as_path());
}

/// What:
///  A tracked folder whose name also begins a sibling sorts before the paths below it,
///  and the restore still asks Git only once for the clone's questions.
/// Why:
///  `package/pack-old/y.txt` sorts between `package/pack` and `package/pack/x.txt`,
///  so a lookup for `package/pack` alone finds the sibling;
///  the move of `package/.cache` changes `package`'s time and asks whether `package/pack` is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const questions = cloneQuestions(input);
/// leaveOutTheClone(input, questions);
/// expect(cloneChangedSinceQuestions(input, questions)).toBe(false);
/// expect(counts(log).status).toBe(1);
/// expect(counts(log).lsFilesOthers).toBe(2);
/// ```
#[test]
fn clone_questions_with_a_prefixed_sibling_are_reused() {
    let root: PathBuf = fixture("fill-restore-prefixed-sibling");
    let mut f: ACloneTwoCommitsApart = a_clone_two_commits_apart(root.as_path());
    let repo: PathBuf = root.join("repo");
    let mut exclude: Vec<u8> =
        std::fs::read(repo.join(".git/info/exclude")).expect("the exclude file");
    exclude.extend_from_slice(b".cache/\n");
    std::fs::write(repo.join(".git/info/exclude"), exclude.as_slice()).expect("the cache rule");
    let template = f.capture.entries[0].clone();
    for path in ["package/pack-old/y.txt", "package/pack/x.txt"] {
        let mut entry = template.clone();
        entry.path = path.as_bytes().to_vec();
        f.capture.entries.push(entry);
    }
    f.capture
        .entries
        .sort_by(|left, right| return left.path.cmp(&right.path));
    for path in ["package/pack-old/y.txt", "package/pack/x.txt"] {
        let full: PathBuf = f.slot.join(path);
        std::fs::create_dir_all(full.parent().expect("the file's folder"))
            .expect("the tracked folder");
        std::fs::write(full.as_path(), b"old\n").expect("the tracked file");
    }
    std::fs::create_dir_all(f.slot.join("package/.cache")).expect("the ignored cache");
    std::fs::write(f.slot.join("package/.cache/state"), b"cache\n").expect("the cache file");
    let log: PathBuf = root.join("git-calls.log");
    let script: PathBuf = a_git_script(
        root.as_path(),
        "git-logging-the-prefixed-sibling",
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nexec {REAL_GIT} \"$@\"\n",
            log = log.display()
        )
        .as_str(),
    );
    let context: GitContext = a_context_running(script.as_path());
    let stops: Stops = Stops::none();
    let input: FillInput<'_> = input_of(&f, &context, script.as_path(), &stops);
    let questions: StageQuestions = clone_questions(&input).expect("the clone's questions");
    let left_out: Option<TrashManifest> =
        leave_out_the_clone(&input, Arc::new(PackageLeaveOuts::none()), Some(&questions))
            .expect("the leave-out");
    let changed: bool = clone_changed_since_questions(&input, &questions).expect("the look");
    assert!(
        changed == false,
        "the questions still hold after the leave-out"
    );
    let restored = restore_the_clone(&input, false, left_out, Some(questions));
    assert!(restored.is_ok(), "{restored:?}");
    let said: String = std::fs::read_to_string(log.as_path()).expect("the log");
    let lines: Vec<&str> = said.lines().collect();
    let counts = |subcommand: &str, word: Option<&str>| -> usize {
        return lines
            .iter()
            .filter(|line| {
                let words: Vec<&str> = line.split(' ').collect();
                return words.contains(&subcommand)
                    && word.is_none_or(|wanted| return words.contains(&wanted));
            })
            .count();
    };
    assert_eq!(
        counts("status", Some("--porcelain=v2")),
        1,
        "only the clone's one status run asks the tracked and ignored questions: {said}"
    );
    assert_eq!(
        counts("ls-files", Some("--others")),
        2,
        "the clone's untracked listing and the proof list untracked paths once each: {said}"
    );
    remove(root.as_path());
}

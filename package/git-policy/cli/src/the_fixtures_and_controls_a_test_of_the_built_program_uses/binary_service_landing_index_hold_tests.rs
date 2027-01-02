//! What:
//!  How many opens,
//!  stats and reads the commit service makes while it holds the index lock for a commit of one file,
//!  counted by `strace` in a small repository and in one with many more files.
//! Why:
//!  Every other commit of a worktree waits for that lock,
//!  and a call made under it costs what a busy disk makes it cost,
//!  so its count may follow what the commit changes and never how many files the repository has.
//!  A count says it where a time cannot:
//!  a fast disk hides a walk of every file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(underTheLock(repositoryOf(400))).toBeCloseTo(underTheLock(repositoryOf(40)));
//! ```

use super::commit::{
    git_text,
    remove_settled,
    wrapped_commit,
};
use super::service_commit::runtime_for;
use super::service_landing_support_the_record_a_landing_writes::{
    await_the_finished_record,
    finished,
};
use super::strace::{
    strace_available_or_acknowledged,
    strace_program,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
};
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_for;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::ffi::OsStr;
use std::os::unix::net::UnixStream;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// How long the traced service is given to listen,
///  and to end once it is killed.
const PATIENCE: Duration = Duration::from_secs(60);

/// The files of the two repositories compared.
///  Both are past the size from which a landing of one file proves that file's stat data by reading it,
///  rather than reading the index the commit was staged through
///  (`INDEX_ENTRIES_PER_PROVEN_PATH` in `index_reset_worktree_stat_carried.rs`),
///  so the two landings go the same way and differ in size alone.
const FEW_FILES: usize = 200;

/// The larger of the two.
const MANY_FILES: usize = 1000;

/// How many calls the two counts may differ by:
///  the service's other threads go on beside a landing,
///  and a walk of the files would differ by the whole difference of the two repositories.
const SLACK: usize = (MANY_FILES - FEW_FILES) / 8;

/// The traced service,
///  killed with its tracer when the control ends.
struct Traced(Option<Child>);

impl Drop for Traced {
    fn drop(&mut self) {
        let Some(mut child) = self.0.take() else {
            return;
        };
        // `--kill-on-exit` has the tracer take the service with it.
        let _killed = child.kill();
        let _waited = wait_within(child, PATIENCE);
    }
}

/// What was counted between the placement of the index lock and its release.
#[derive(Debug)]
struct UnderTheLock {
    /// Opens and stats of any path.
    opens_and_stats: usize,
    /// Those of a tracked file of the repository.
    of_tracked_files: usize,
    /// Reads of any file but an index.
    other_reads: usize,
    /// Opens,
    ///  stats and reads of `/proc` and `/sys`,
    ///  which are counted apart from the two totals:
    ///  the service looks at the processes of the machine while a Git it waits for is slow,
    ///  so their number follows the machine and its load and never the repository.
    of_the_machine: usize,
    /// Starts of a Git command that writes an index.
    ///  The branch move and a question about settings are Git's too and are not counted.
    git_starts_on_the_index: usize,
}

/// A repository with `files` tracked files,
///  old enough that the index Git writes is not racy,
///  and one of them changed and not staged,
///  so the service has an entry whose stat data is stale.
fn repository_of(
    fixture: &Fixture,
    files: usize,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    for number in 0..files {
        let folder: PathBuf = repo.join(format!("many/{}", number / 100));
        std::fs::create_dir_all(folder.as_path()).expect("a folder");
        let path: PathBuf = folder.join(format!("{number}.txt"));
        std::fs::write(path.as_path(), format!("{number}\n")).expect("a tracked file");
        age(path.as_path());
    }
    git(fixture, &repo, &["add", "--", "many"]);
    git(fixture, &repo, &["commit", "--quiet", "--message=base"]);
    std::fs::write(repo.join("many/0/1.txt"), "changed and not staged\n").expect("a change");
    return repo;
}

/// A linked worktree of `main` on a branch of its own,
///  with one file changed and not staged as in the main one,
///  and its files old enough that the index Git writes is not racy.
fn linked_worktree_of(
    fixture: &Fixture,
    main: &Path,
) -> PathBuf {
    let linked: PathBuf = fixture.root.join("linked");
    git(
        fixture,
        main,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "linked",
            linked.to_str().expect("UTF-8"),
        ],
    );
    for folder in std::fs::read_dir(linked.join("many")).expect("the folders") {
        for file in std::fs::read_dir(folder.expect("a folder").path()).expect("the files") {
            age(file.expect("a file").path().as_path());
        }
    }
    git(fixture, &linked, &["update-index", "--refresh"]);
    std::fs::write(linked.join("many/0/1.txt"), "changed and not staged\n").expect("a change");
    return linked;
}

/// The service of the worktree whose Git directory is `git_dir`,
///  under `strace`,
///  writing its file calls to `trace`.
fn traced_service(
    fixture: &Fixture,
    git_dir: &Path,
    runtime: &Path,
    trace: &Path,
) -> Traced {
    std::fs::create_dir_all(runtime.join("monochromatic-git-policy-cli")).expect("socket folder");
    let socket: PathBuf = socket_for(runtime, git_dir);
    let inner: Command = crate::support_fixture_service_start::service_command();
    let mut outer: Command = Command::new(strace_program().expect("strace is installed"));
    outer
        .arg("--follow-forks")
        .arg("--quiet=all")
        .arg("--kill-on-exit")
        .arg("--string-limit=4096")
        .arg("--decode-fds=path")
        .arg(format!("--output={}", trace.display()))
        .arg("--trace=openat,openat2,statx,newfstatat,read,pread64,rename,renameat,renameat2,unlink,unlinkat,execve")
        .arg(inner.get_program())
        .args(inner.get_args())
        .args([
            OsStr::new("--journal"),
            fixture.root.join("journal").as_os_str(),
            OsStr::new("--path"),
            socket.as_os_str(),
            OsStr::new("--instance"),
            OsStr::new(instance_of(git_dir).as_str()),
        ])
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", fixture.root.join("home"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG)
        .env(
            git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
            crate::support_fixture_service_start::journal_nobody_listens_at(),
        )
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let traced: Traced = Traced(Some(
        crate::support_fixture_service_start::spawn_for_the_process_lifetime(outer)
            .expect("the traced service starts"),
    ));
    let began: Instant = Instant::now();
    while UnixStream::connect(&socket).is_err() {
        assert!(
            began.elapsed() < PATIENCE,
            "the traced service never listened on {}",
            socket.display()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    return traced;
}

/// The counts of the trace between the rename that places `lock` and the call that removes it.
fn counted(
    trace: &str,
    lock: &str,
) -> UnderTheLock {
    let placed: String = format!("\"{lock}\", RENAME");
    let mut held: bool = false;
    let mut counts: UnderTheLock = UnderTheLock {
        opens_and_stats: 0,
        of_tracked_files: 0,
        other_reads: 0,
        of_the_machine: 0,
        git_starts_on_the_index: 0,
    };
    for line in trace.lines() {
        // Each line starts with the thread's number; what follows it names the call.
        let call: &str = line.split_once(' ').map_or("", |(_thread, rest)| {
            return rest.trim_start();
        });
        if !held {
            held = call.starts_with("renameat2(") && call.contains(placed.as_str());
            continue;
        }
        if call.starts_with("unlink") && call.contains(format!("\"{lock}\"").as_str()) {
            return counts;
        }
        // A call names its path in quotes, and the folder or file it is made on between angle brackets.
        if ["\"/proc", "</proc", "\"/sys/", "</sys/"]
            .iter()
            .any(|start| return call.contains(start))
        {
            counts.of_the_machine += 1;
            continue;
        }
        if call.starts_with("openat")
            || call.starts_with("statx(")
            || call.starts_with("newfstatat(")
        {
            counts.opens_and_stats += 1;
            if call.contains("/repo/many/") || call.contains("/linked/many/") {
                counts.of_tracked_files += 1;
            }
        }
        if call.starts_with("execve(")
            && call.contains("/git\"")
            && (call.contains("\"update-index\"")
                || call.contains("\"add\"")
                || call.contains("\"reset\""))
        {
            counts.git_starts_on_the_index += 1;
        }
        if (call.starts_with("read(") || call.starts_with("pread64(")) && !call.contains("/index") {
            counts.other_reads += 1;
        }
    }
    panic!("the trace shows no placement and release of {lock}: {held}");
}

/// The counts of one traced commit's whole landing and its time under the index lock.
#[derive(Debug)]
struct LandingCounts {
    /// The counts between the placement of the index lock and its release.
    under_the_lock: UnderTheLock,
    /// Opens and stats of tracked files during the whole landing,
    ///  by the service and by every Git process it starts.
    tracked_files_asked: usize,
}

/// The distinct tracked files asked about in the whole trace,
///  by the service and by every Git process it starts.
fn tracked_files_asked_in(trace: &str) -> usize {
    let mut files: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for line in trace.lines() {
        // Each line starts with the thread's number; what follows it names the call.
        let call: &str = line.split_once(' ').map_or("", |(_thread, rest)| {
            return rest.trim_start();
        });
        if !(call.starts_with("openat")
            || call.starts_with("statx(")
            || call.starts_with("newfstatat("))
        {
            continue;
        }
        // A tracked file's path under `many/` ends `.txt`, whether the call names it directly or through a descriptor.
        let mut rest: &str = call;
        while let Some(at) = rest.find("many/") {
            let tail: &str = &rest[at + "many/".len()..];
            let end: usize = tail
                .find(|c: char| {
                    return !(c.is_ascii_alphanumeric()
                        || c == '/'
                        || c == '.'
                        || c == '-'
                        || c == '_');
                })
                .unwrap_or(tail.len());
            let path: &str = &tail[..end];
            if path.ends_with(".txt") {
                files.insert(format!("many/{path}"));
            }
            rest = &tail[end..];
        }
    }
    return files.len();
}

/// The counts under the lock and during the whole landing for one wrapped commit of `repo` through a traced service of
///  its own,
///  named `name`,
///  which leaves the worktree's status as `landed_status`.
fn counts_of_a_commit(
    fixture: &Fixture,
    repo: &Path,
    git_dir: &Path,
    name: &str,
    arguments: &[&str],
    landed_status: &str,
) -> LandingCounts {
    let runtime: PathBuf = runtime_for(name);
    let trace: PathBuf = fixture.root.join(format!("{name}-trace.txt"));
    let service: Traced = traced_service(fixture, git_dir, runtime.as_path(), trace.as_path());
    let mut command: Command = wrapped_commit(fixture, repo, arguments);
    command.env("XDG_RUNTIME_DIR", runtime.as_path());
    let before: usize = finished(fixture);
    let observed: Observed = observe(&mut command, b"");
    assert_eq!(
        observed.code,
        Some(0),
        "the commit lands: {}",
        String::from_utf8_lossy(observed.stderr.as_slice())
    );
    await_the_finished_record(fixture, before, "the traced commit", &observed);
    drop(service);
    assert_eq!(
        git_text(fixture, repo, &["status", "--short"]).trim(),
        landed_status,
        "the index shows the landing and the worktree's changes"
    );
    let text: String = std::fs::read_to_string(trace.as_path()).expect("the trace");
    let lock: PathBuf = git_dir.join("index.lock");
    let counts: LandingCounts = LandingCounts {
        under_the_lock: counted(text.as_str(), lock.to_str().expect("UTF-8")),
        tracked_files_asked: tracked_files_asked_in(text.as_str()),
    };
    let _cleared = std::fs::remove_dir_all(runtime.as_path());
    return counts;
}

/// The counts for a commit that changes no path,
///  made by `arguments` in a repository of `files` tracked files whose index records stale stat data for each,
///  as after a move to another disk.
fn counts_for_a_commit_of_no_path(
    files: usize,
    label: &str,
    arguments: &[&str],
) -> UnderTheLock {
    let fixture: Fixture = fixture(format!("landing-index-hold-{label}-{files}").as_str());
    let repo: PathBuf = repository_of(&fixture, files);
    // Every file is given another modification time, so no entry's record describes its file.
    let moved: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(600);
    for number in 0..files {
        std::fs::File::options()
            .write(true)
            .open(repo.join(format!("many/{}/{number}.txt", number / 100)))
            .expect("a tracked file")
            .set_times(std::fs::FileTimes::new().set_modified(moved))
            .expect("its time");
    }
    let git_dir: PathBuf = repo.join(".git");
    let counts: UnderTheLock = counts_of_a_commit(
        &fixture,
        repo.as_path(),
        git_dir.as_path(),
        format!("index-hold-{label}-{files}-{}", std::process::id()).as_str(),
        arguments,
        "M many/0/1.txt",
    )
    .under_the_lock;
    remove_settled(&fixture);
    return counts;
}

/// A commit that changes no path asks the file system about no tracked file under the lock
///  and starts no Git on the index there,
///  however stale the index is:
///  the service writes the records it learned itself.
fn assert_no_path_costs_no_walk(
    label: &str,
    arguments: &[&str],
) {
    for files in [FEW_FILES, MANY_FILES] {
        let counts: UnderTheLock = counts_for_a_commit_of_no_path(files, label, arguments);
        eprintln!("under the lock, {label}: {files} files {counts:?}");
        assert_eq!(
            (counts.of_tracked_files, counts.git_starts_on_the_index),
            (0, 0),
            "tracked files asked about and Git started on the index under the lock: {counts:?}"
        );
    }
}

/// An amend of the message alone.
#[test]
fn an_amend_of_the_message_does_not_refresh_the_index_under_the_lock() {
    let label: &str = "an_amend_of_the_message_does_not_refresh_the_index_under_the_lock";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    assert_no_path_costs_no_walk(
        "amend",
        &[
            "commit",
            "--no-enforce-only",
            "--quiet",
            "--amend",
            "--message=again",
        ],
    );
}

/// An empty commit.
#[test]
fn an_empty_commit_does_not_refresh_the_index_under_the_lock() {
    let label: &str = "an_empty_commit_does_not_refresh_the_index_under_the_lock";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    assert_no_path_costs_no_walk(
        "empty",
        &[
            "commit",
            "--no-enforce-only",
            "--quiet",
            "--allow-empty",
            "--message=nothing",
        ],
    );
}

/// The counts for one commit of one file through a traced service,
///  in a repository of `files` tracked files.
fn counts_for(
    files: usize,
    linked: bool,
) -> UnderTheLock {
    let fixture: Fixture = fixture(format!("landing-index-hold-{files}-{linked}").as_str());
    let main: PathBuf = repository_of(&fixture, files);
    // A linked worktree keeps its index and its lock in a folder of its own under the main Git directory.
    let repo: PathBuf = if linked {
        linked_worktree_of(&fixture, main.as_path())
    } else {
        main.clone()
    };
    let git_dir: PathBuf =
        PathBuf::from(git_text(&fixture, &repo, &["rev-parse", "--absolute-git-dir"]).trim());
    std::fs::write(repo.join("many/0/0.txt"), "committed\n").expect("a change");
    let counts: UnderTheLock = counts_of_a_commit(
        &fixture,
        repo.as_path(),
        git_dir.as_path(),
        format!("index-hold-{files}-{linked}-{}", std::process::id()).as_str(),
        &["commit", "--quiet", "--message=one", "many/0/0.txt"],
        "M many/0/1.txt",
    )
    .under_the_lock;
    remove_settled(&fixture);
    return counts;
}

/// Fails where the counts of the larger repository follow its number of files.
fn assert_the_counts_do_not_grow(linked: bool) {
    let few: UnderTheLock = counts_for(FEW_FILES, linked);
    let many: UnderTheLock = counts_for(MANY_FILES, linked);
    eprintln!("under the lock: {FEW_FILES} files {few:?}, {MANY_FILES} files {many:?}");
    assert_eq!(
        many.of_tracked_files, few.of_tracked_files,
        "opens and stats of tracked files under the lock: {few:?} against {many:?}"
    );
    assert!(
        many.opens_and_stats <= few.opens_and_stats + SLACK,
        "opens and stats under the lock grow with the repository: {few:?} against {many:?}"
    );
    assert!(
        many.other_reads <= few.other_reads + SLACK,
        "reads under the lock grow with the repository: {few:?} against {many:?}"
    );
}

/// The counts under the index lock do not follow the number of files.
#[test]
fn the_index_lock_is_not_held_for_one_call_per_file_of_the_repository() {
    let label: &str = "the_index_lock_is_not_held_for_one_call_per_file_of_the_repository";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    assert_the_counts_do_not_grow(false);
}

/// The same in a linked worktree,
///  where most of the slow landings of this repository were.
#[test]
fn the_index_lock_of_a_linked_worktree_is_not_held_for_one_call_per_file() {
    let label: &str = "the_index_lock_of_a_linked_worktree_is_not_held_for_one_call_per_file";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    assert_the_counts_do_not_grow(true);
}

/// How many tracked files the small repository of the whole-landing count control holds.
const TEN_TRACKED_FILES: usize = 10;

/// How many tracked files the large repository of the whole-landing count control holds.
const THOUSAND_TRACKED_FILES: usize = 1_000;

/// The tracked-file asks during the whole landing of one commit of `many/0/1.txt`,
///  the one file changed and not staged,
///  in a repository of `files` tracked files.
fn tracked_files_asked_for(files: usize) -> usize {
    let fixture: Fixture = fixture(format!("landing-whole-count-{files}").as_str());
    let repo: PathBuf = repository_of(&fixture, files);
    let git_dir: PathBuf = repo.join(".git");
    let counts: LandingCounts = counts_of_a_commit(
        &fixture,
        repo.as_path(),
        git_dir.as_path(),
        format!("landing-whole-count-{files}-{}", std::process::id()).as_str(),
        &["commit", "--quiet", "--message=one", "many/0/1.txt"],
        "",
    );
    remove_settled(&fixture);
    return counts.tracked_files_asked;
}

/// A landing asks the file system about only the files the landed commit changes:
///  the whole landing counts the same tracked-file asks with ten and with a thousand tracked files.
#[test]
fn the_landing_asks_about_only_the_files_the_landed_commit_changes() {
    let label: &str = "the_landing_asks_about_only_the_files_the_landed_commit_changes";
    if !strace_available_or_acknowledged(label) {
        return;
    }
    let few: usize = tracked_files_asked_for(TEN_TRACKED_FILES);
    let many: usize = tracked_files_asked_for(THOUSAND_TRACKED_FILES);
    eprintln!(
        "during the landing: {TEN_TRACKED_FILES} files asked about {few}, {THOUSAND_TRACKED_FILES} files asked about {many}"
    );
    assert_eq!(
        many, few,
        "tracked files asked about during the landing grow with the repository: {few} against {many}"
    );
}

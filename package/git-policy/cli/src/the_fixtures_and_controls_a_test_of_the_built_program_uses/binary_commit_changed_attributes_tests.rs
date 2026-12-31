//! What:
//!  A named commit takes every named file whose content the rules of this commit rewrite:
//!  a `.gitattributes` file the commit brings,
//!  or one changed in the worktree above a named path.
//! Why:
//!  A file whose stat data still matches its index entry is not re-read by `git add` when the rules that
//!  produce its stored bytes change,
//!  so a join of new rules and old entries landed bytes older than the rules with exit 0 and no word.
//!  These controls use a throwaway repository,
//!  a plain `filter.<name>.clean` (not Git LFS),
//!  and the built executable as `git`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = runCommit(fixture, repo, ['commit', '-m', 'changed', '--', '.gitattributes', 'a.txt']);
//! expect(blob('HEAD:a.txt')).toBe('ONE\n');
//! ```

use super::commit::{
    assert_nothing_left,
    git_text,
    keep_maintenance_in_the_foreground,
    remove_settled,
    run_commit,
    wrapped_commit,
};
use super::hold_at_prepare::{
    Ended,
    Hold,
    held_commit,
    marker_directory,
    release,
    wait_held,
};
use super::service_commit::{
    Running,
    start,
    through_service,
};
use super::strace::{
    strace_available_or_acknowledged,
    strace_program,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct_held;
use crate::support_observation::Observed;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::OsStr;
/// The two times one file of a fixture is given,
/// which `set_times` takes as one value.
use std::fs::FileTimes;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// The oldest time a fixture file holds before its base entry is recorded:
/// older than any index file this run writes,
/// so Git's racy rule leaves the recorded stat data trusted.
const OLD_FILE_TIME_SECONDS: u64 = 1_000_000_000;

/// The longest one small fixture step of this file may take.
const STEP_PATIENCE: Duration = Duration::from_secs(60);

/// The longest the traced ordinary commit may take under strace.
const TRACED_COMMIT_CEILING: Duration = Duration::from_secs(240);

/// How many times the old rules stored each file before the new rules were written.
const OLD_RULES: &str = "*.bin binary\n";

/// The rules that make every named `.txt` file run the clean filter.
const NEW_RULES: &str = "*.txt filter=upper\n";

/// What:
///  A throwaway repository whose base commit stored plain lowercase bytes for three text files,
///  under old rules that filter none of them.
/// Why:
///  The base index entry's stat data matches its worktree file,
///  so a staging step that trusts it skips the file after new rules make a clean filter rewrite it.
fn base_repository(
    fixture: &Fixture,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new(name));
    git(
        fixture,
        repo.as_path(),
        &["config", "filter.upper.clean", "tr a-z A-Z"],
    );
    git(
        fixture,
        repo.as_path(),
        &["config", "filter.upper.smudge", "cat"],
    );
    std::fs::write(repo.join(".gitattributes"), OLD_RULES).expect("old rules");
    std::fs::write(repo.join("a.txt"), "one\n").expect("a");
    std::fs::write(repo.join("b.txt"), "two\n").expect("b");
    std::fs::write(repo.join("other.txt"), "other\n").expect("other");
    for path in [".gitattributes", "a.txt", "b.txt", "other.txt"] {
        stamp_old(repo.join(path).as_path());
    }
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitattributes", "a.txt", "b.txt", "other.txt"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    keep_maintenance_in_the_foreground(fixture, repo.as_path());
    return repo;
}

/// Give `path` the oldest fixture time,
/// before the index that records it is written.
fn stamp_old(path: &Path) {
    let moment: SystemTime = UNIX_EPOCH + Duration::from_secs(OLD_FILE_TIME_SECONDS);
    let opened: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("the file whose times the control writes");
    opened
        .set_times(FileTimes::new().set_accessed(moment).set_modified(moment))
        .expect("the times the control writes");
}

/// Write the new rules into the worktree,
/// leaving every data file's stat data as the base index recorded it.
fn write_new_rules(repo: &Path) {
    std::fs::write(repo.join(".gitattributes"), NEW_RULES).expect("new rules");
}

/// The text of the blob `HEAD` records at `path`.
fn blob(
    fixture: &Fixture,
    repo: &Path,
    path: &str,
) -> String {
    return git_text(fixture, repo, &["show", format!("HEAD:{path}").as_str()]);
}

/// What:
///  Assert standard error carries one line naming `count` affected unnamed files and the command that takes them.
/// Why:
///  The warning is how a person is told about affected files the commit did not name without re-reading those files.
fn assert_renormalize_notice(
    stderr: &str,
    count: usize,
    paths: &[&str],
) {
    let lines: Vec<&str> = stderr
        .lines()
        .filter(|line| return line.contains("git add --renormalize"))
        .collect();
    assert_eq!(lines.len(), 1, "one renormalize line: {stderr}");
    let line: &str = lines[0];
    assert!(
        line.contains(&format!("{count} ")),
        "the line names the number {count} of affected unnamed files: {line}"
    );
    for path in paths {
        assert!(line.contains(path), "the line names `{path}`: {line}");
    }
}

/// What:
///  Commit the named paths through the wrapper,
///  optionally after a native `git add --renormalize` has already staged them,
///  from the command line or a pathspec file.
/// Why:
///  Both selection spellings and both pre-staged states meet the same changed rules,
///  and the bug left files out after an add as well as without one.
fn named_commit(
    fixture: &Fixture,
    repo: &Path,
    via_file: bool,
    renormalized_before: bool,
) -> Observed {
    if renormalized_before {
        git(
            fixture,
            repo,
            &[
                "add",
                "--renormalize",
                "--",
                ".gitattributes",
                "a.txt",
                "b.txt",
            ],
        );
    }
    if via_file {
        let list: PathBuf = fixture.root.join("named-paths.txt");
        std::fs::write(list.as_path(), ".gitattributes\na.txt\nb.txt\n").expect("pathspec list");
        let option: String = format!("--pathspec-from-file={}", list.display());
        return run_commit(
            fixture,
            repo,
            &["commit", "--quiet", "--message=changed", option.as_str()],
        );
    }
    return run_commit(
        fixture,
        repo,
        &[
            "commit",
            "--quiet",
            "--message=changed",
            "--",
            ".gitattributes",
            "a.txt",
            "b.txt",
        ],
    );
}

/// A named commit takes every named file the changed `.gitattributes` it brings rewrites,
/// with and without `git add --renormalize` before it,
/// from the command line and from a pathspec file.
#[test]
fn a_named_commit_takes_the_files_the_changed_attributes_it_brings() {
    for (label, via_file, renormalized_before) in [
        ("cli-without-add", false, false),
        ("file-without-add", true, false),
        ("cli-after-add", false, true),
        ("file-after-add", true, true),
    ] {
        let fixture: Fixture = fixture(format!("attrs-named-{label}").as_str());
        let repo: PathBuf = base_repository(&fixture, "repo");
        write_new_rules(repo.as_path());
        let result: Observed =
            named_commit(&fixture, repo.as_path(), via_file, renormalized_before);
        let said: String = stderr_of(&result);
        assert_eq!(result.code, Some(0), "{label}: {said}");
        assert_eq!(
            blob(&fixture, repo.as_path(), "a.txt"),
            "ONE\n",
            "{label}: a.txt"
        );
        assert_eq!(
            blob(&fixture, repo.as_path(), "b.txt"),
            "TWO\n",
            "{label}: b.txt"
        );
        assert_eq!(
            blob(&fixture, repo.as_path(), "other.txt"),
            "other\n",
            "{label}: an unnamed file stays as the base stored it"
        );
        assert_renormalize_notice(said.as_str(), 1, &["other.txt"]);
        assert_nothing_left(&fixture, repo.as_path());
        remove_settled(&fixture);
    }
}

/// A named commit takes the files whose rules come in a `.gitattributes` the base commit does not hold,
/// at the top and in a folder,
/// after the `git add` a new file needs.
#[test]
fn a_named_commit_takes_the_files_of_a_new_attributes_file() {
    for (label, rules_file, text_file) in [
        ("top", ".gitattributes", "a.txt"),
        ("folder", "folder/.gitattributes", "folder/a.txt"),
    ] {
        let fixture: Fixture = fixture(format!("attrs-new-file-{label}").as_str());
        let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
        git(
            &fixture,
            repo.as_path(),
            &["config", "filter.upper.clean", "tr a-z A-Z"],
        );
        git(
            &fixture,
            repo.as_path(),
            &["config", "filter.upper.smudge", "cat"],
        );
        std::fs::create_dir_all(repo.join("folder")).expect("folder");
        std::fs::write(repo.join(text_file), "one\n").expect("text file");
        stamp_old(repo.join(text_file).as_path());
        git(&fixture, repo.as_path(), &["add", "--", text_file]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=base"],
        );
        keep_maintenance_in_the_foreground(&fixture, repo.as_path());
        std::fs::write(repo.join(rules_file), NEW_RULES).expect("new rules file");
        git(&fixture, repo.as_path(), &["add", "--", rules_file]);
        let result: Observed = run_commit(
            &fixture,
            repo.as_path(),
            &[
                "commit",
                "--quiet",
                "--message=rules",
                "--",
                rules_file,
                text_file,
            ],
        );
        let said: String = stderr_of(&result);
        assert_eq!(result.code, Some(0), "{label}: {said}");
        assert_eq!(
            blob(&fixture, repo.as_path(), text_file),
            "ONE\n",
            "{label}: the stored bytes follow the new rules"
        );
        assert_nothing_left(&fixture, repo.as_path());
        remove_settled(&fixture);
    }
}

/// A changed `.gitattributes` counts only tracked files whose rules differ from the base commit's,
/// and prints no line when every tracked file's rules stay the same.
#[test]
fn a_changed_attributes_file_counts_only_files_whose_rules_differ() {
    let fixture: Fixture = fixture("attrs-rules-differ");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    git(
        &fixture,
        repo.as_path(),
        &["config", "filter.upper.clean", "tr a-z A-Z"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "filter.upper.smudge", "cat"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "filter.lower.clean", "tr A-Z a-z"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "filter.lower.smudge", "cat"],
    );
    std::fs::write(repo.join(".gitattributes"), NEW_RULES).expect("rules");
    std::fs::write(repo.join("a.txt"), "one\n").expect("a");
    std::fs::write(repo.join("b.txt"), "two\n").expect("b");
    for path in [".gitattributes", "a.txt", "b.txt"] {
        stamp_old(repo.join(path).as_path());
    }
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", ".gitattributes", "a.txt", "b.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    keep_maintenance_in_the_foreground(&fixture, repo.as_path());
    std::fs::write(
        repo.join(".gitattributes"),
        format!("{NEW_RULES}*.dat binary\n"),
    )
    .expect("unrelated rule");
    let unrelated: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=unrelated",
            "--",
            ".gitattributes",
        ],
    );
    let unrelated_said: String = stderr_of(&unrelated);
    assert_eq!(unrelated.code, Some(0), "{unrelated_said}");
    assert!(
        !unrelated_said.contains("git add --renormalize"),
        "rules that stay the same earn no line: {unrelated_said}"
    );
    std::fs::write(repo.join(".gitattributes"), "*.txt filter=lower\n").expect("changed filter");
    let changed: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=changed-filter",
            "--",
            ".gitattributes",
        ],
    );
    let changed_said: String = stderr_of(&changed);
    assert_eq!(changed.code, Some(0), "{changed_said}");
    assert_renormalize_notice(changed_said.as_str(), 2, &["a.txt", "b.txt"]);
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A `.gitattributes` file changed in the worktree above a named path rewrites that named file,
/// and the warning names the affected tracked files the commit did not name.
#[test]
fn a_changed_worktree_attributes_file_rewrites_the_named_files() {
    let fixture: Fixture = fixture("attrs-worktree-only");
    let repo: PathBuf = base_repository(&fixture, "repo");
    write_new_rules(repo.as_path());
    let result: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=changed", "--", "a.txt"],
    );
    let said: String = stderr_of(&result);
    assert_eq!(result.code, Some(0), "{said}");
    assert_eq!(blob(&fixture, repo.as_path(), "a.txt"), "ONE\n");
    assert_eq!(blob(&fixture, repo.as_path(), "b.txt"), "two\n");
    assert_renormalize_notice(said.as_str(), 2, &["b.txt", "other.txt"]);
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// What:
///  Start a real `git add --renormalize` whose clean filter waits for `gate` after touching `started`.
/// Why:
///  The add holds `index.lock` with the real index still old while the filter runs,
///  which is the state a wrapped commit meets when it starts while that add is still running.
fn start_slow_renormalizing_add(
    fixture: &Fixture,
    repo: &Path,
    started: &Path,
    gate: &Path,
) -> Child {
    let slow: String = format!(
        "touch '{}'; while [ ! -f '{}' ]; do sleep 0.01; done; tr a-z A-Z",
        started.display(),
        gate.display()
    );
    let setting: String = format!("filter.upper.clean={slow}");
    let mut command: Command = direct_held(fixture);
    command
        .current_dir(repo)
        .args([
            "-c",
            setting.as_str(),
            "add",
            "--renormalize",
            "--",
            ".gitattributes",
            "a.txt",
            "b.txt",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child: Child = spawn_owned(&mut command).expect("the add starts");
    let began: Instant = Instant::now();
    while !started.exists() {
        if let Some(status) = child.try_wait().expect("the add can be asked") {
            panic!("the add ended before its filter started: {status:?}");
        }
        assert!(began.elapsed() < STEP_PATIENCE, "the add filter started");
        std::thread::sleep(Duration::from_millis(5));
    }
    return child;
}

/// A commit prepared while `git add --renormalize` is still running takes the named files under the new rules,
/// and lands once the add has finished.
#[test]
fn a_commit_while_a_renormalizing_add_runs_takes_the_named_files() {
    let fixture: Fixture = fixture("attrs-add-running");
    let repo: PathBuf = base_repository(&fixture, "repo");
    write_new_rules(repo.as_path());
    let started: PathBuf = fixture.root.join("filter-started");
    let gate: PathBuf = fixture.root.join("filter-gate");
    let mut add_child: Child =
        start_slow_renormalizing_add(&fixture, repo.as_path(), started.as_path(), gate.as_path());
    let name: String = format!("attrs-add-{}", std::process::id());
    let mut service: Running = start(&fixture, name.as_str());
    let markers: PathBuf = marker_directory(&fixture);
    let mut held = held_commit(
        &fixture,
        repo.as_path(),
        name.as_str(),
        markers.as_path(),
        &Hold {
            arguments: &[
                "commit",
                "--message=changed",
                "--",
                ".gitattributes",
                "a.txt",
                "b.txt",
            ],
            stdin: None,
            environment: &[],
        },
    );
    wait_held(&mut held);
    assert!(
        add_child
            .try_wait()
            .expect("the add can be asked")
            .is_none(),
        "the add still runs while the commit is prepared"
    );
    std::fs::write(gate.as_path(), b"go").expect("the gate opens");
    let _status = wait_within(add_child, STEP_PATIENCE).expect("the add ends after the gate opens");
    let ended: Ended = release(held);
    assert_eq!(ended.code, Some(0), "{}", ended.stderr);
    assert_eq!(blob(&fixture, repo.as_path(), "a.txt"), "ONE\n");
    assert_eq!(blob(&fixture, repo.as_path(), "b.txt"), "TWO\n");
    assert_renormalize_notice(ended.stderr.as_str(), 1, &["other.txt"]);
    let _killed = service.kill();
    drop(service);
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// The whole-index commit shows the changed `.gitattributes` as a difference from its base,
/// leaves unstaged files as the index holds them,
/// and warns with the number and command for the affected files it did not name;
/// files normalized into the index before it are committed as they are,
/// with no warning.
#[test]
fn an_unscoped_commit_warns_for_the_unnamed_files_a_changed_attributes_file_rewrites() {
    let fixture: Fixture = fixture("attrs-unscoped");
    let repo: PathBuf = base_repository(&fixture, "repo");
    write_new_rules(repo.as_path());
    git(&fixture, repo.as_path(), &["add", "--", ".gitattributes"]);
    let result: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--no-only", "--quiet", "--message=attrs"],
    );
    let said: String = stderr_of(&result);
    assert_eq!(result.code, Some(0), "{said}");
    assert_eq!(blob(&fixture, repo.as_path(), "a.txt"), "one\n");
    assert_renormalize_notice(said.as_str(), 3, &["a.txt", "b.txt", "other.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["add", "--renormalize", "--", "a.txt", "b.txt", "other.txt"],
    );
    let second: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--no-only", "--quiet", "--message=renormalized"],
    );
    let second_said: String = stderr_of(&second);
    assert_eq!(second.code, Some(0), "{second_said}");
    assert_eq!(blob(&fixture, repo.as_path(), "a.txt"), "ONE\n");
    assert!(
        !second_said.contains("git add --renormalize"),
        "staged renormalized files earn no warning: {second_said}"
    );
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// An amending named commit takes every named file under the changed attributes as well.
#[test]
fn an_amending_commit_takes_the_files_the_changed_attributes_it_brings() {
    let fixture: Fixture = fixture("attrs-amend");
    let repo: PathBuf = base_repository(&fixture, "repo");
    write_new_rules(repo.as_path());
    std::fs::write(repo.join("a.txt"), "amenda\n").expect("edited a");
    let result: Observed = run_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--amend",
            "--quiet",
            "--message=amended",
            "--",
            ".gitattributes",
            "a.txt",
            "b.txt",
        ],
    );
    let said: String = stderr_of(&result);
    assert_eq!(result.code, Some(0), "{said}");
    assert_eq!(blob(&fixture, repo.as_path(), "a.txt"), "AMENDA\n");
    assert_eq!(blob(&fixture, repo.as_path(), "b.txt"), "TWO\n");
    assert_renormalize_notice(said.as_str(), 1, &["other.txt"]);
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// A commit prepared before another session moved the branch lands the changed-attribute bytes again on replay.
#[test]
fn a_commit_landed_after_the_branch_moved_keeps_its_changed_attribute_bytes() {
    let fixture: Fixture = fixture("attrs-replayed");
    let repo: PathBuf = base_repository(&fixture, "repo");
    write_new_rules(repo.as_path());
    let name: String = format!("attrs-replay-{}", std::process::id());
    let mut service: Running = start(&fixture, name.as_str());
    let markers: PathBuf = marker_directory(&fixture);
    let mut held = held_commit(
        &fixture,
        repo.as_path(),
        name.as_str(),
        markers.as_path(),
        &Hold {
            arguments: &[
                "commit",
                "--message=replayed",
                "--",
                ".gitattributes",
                "a.txt",
                "b.txt",
            ],
            stdin: None,
            environment: &[],
        },
    );
    wait_held(&mut held);
    std::fs::write(repo.join("y.dat"), "theirs\n").expect("another session's file");
    let landed: Output = through_service(
        &fixture,
        repo.as_path(),
        name.as_str(),
        &["commit", "--message=other", "--", "y.dat"],
    );
    assert_eq!(
        landed.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(landed.stderr.as_slice())
    );
    let ended: Ended = release(held);
    assert_eq!(ended.code, Some(0), "{}", ended.stderr);
    assert_eq!(blob(&fixture, repo.as_path(), "a.txt"), "ONE\n");
    assert_eq!(blob(&fixture, repo.as_path(), "b.txt"), "TWO\n");
    assert_eq!(blob(&fixture, repo.as_path(), "y.dat"), "theirs\n");
    assert_renormalize_notice(ended.stderr.as_str(), 1, &["other.txt"]);
    let _killed = service.kill();
    drop(service);
    assert_nothing_left(&fixture, repo.as_path());
    remove_settled(&fixture);
}

/// Trace one ordinary commit and return the trace text.
fn trace_ordinary_commit(
    fixture: &Fixture,
    repo: &Path,
    trace: &Path,
) -> String {
    let inner: Command = wrapped_commit(
        fixture,
        repo,
        &["commit", "--quiet", "--message=second", "--", "a.txt"],
    );
    let mut outer: Command = Command::new(strace_program().expect("strace is installed"));
    outer
        .arg("--follow-forks")
        .arg("--quiet")
        .arg("--string-limit=4096")
        .arg("--no-abbrev")
        .arg("--decode-fds=path")
        .arg(format!("--output={}", trace.display()))
        .arg("--trace=openat,openat2")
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
    let run: Output = output_of_within_bound(&mut outer, TRACED_COMMIT_CEILING)
        .expect("strace starts the commit and ends within its ceiling");
    assert_eq!(
        run.status.code(),
        Some(0),
        "the traced commit succeeded: {}",
        String::from_utf8_lossy(run.stderr.as_slice())
    );
    return std::fs::read_to_string(trace).expect("the trace");
}

/// An ordinary commit opens its named file as many times as before:
/// once without a filter,
/// and twice with an unchanged filter that runs in `git add`.
#[test]
fn an_ordinary_commit_opens_its_named_file_no_more_than_before() {
    for (label, attributed) in [("no-filter", false), ("unchanged-filter", true)] {
        if !strace_available_or_acknowledged(label) {
            return;
        }
        let fixture: Fixture = fixture(format!("attrs-ordinary-{label}").as_str());
        let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
        if attributed {
            git(
                &fixture,
                repo.as_path(),
                &["config", "filter.upper.clean", "tr a-z A-Z"],
            );
            git(
                &fixture,
                repo.as_path(),
                &["config", "filter.upper.smudge", "cat"],
            );
        }
        std::fs::write(
            repo.join(".gitattributes"),
            if attributed { NEW_RULES } else { OLD_RULES },
        )
        .expect("rules");
        std::fs::write(repo.join("a.txt"), "one\n").expect("a");
        stamp_old(repo.join(".gitattributes").as_path());
        stamp_old(repo.join("a.txt").as_path());
        git(
            &fixture,
            repo.as_path(),
            &["add", "--", ".gitattributes", "a.txt"],
        );
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=base"],
        );
        keep_maintenance_in_the_foreground(&fixture, repo.as_path());
        std::fs::write(repo.join("a.txt"), "one\ntwo\n").expect("edit");
        let trace: PathBuf = fixture.root.join("trace.txt");
        let text: String = trace_ordinary_commit(&fixture, repo.as_path(), trace.as_path());
        let full: String = format!("{}/a.txt", repo.display());
        let opens: usize = text
            .lines()
            .filter(|line| {
                return line.contains(" openat(")
                    && (line.contains(full.as_str()) || line.contains("\"a.txt\""));
            })
            .count();
        let expected: usize = if attributed { 2 } else { 1 };
        assert_eq!(
            opens, expected,
            "{label}: the named file is opened as many times as before:\n{text}"
        );
        super::support_observation_waiting_for_the_after_commit_work::settle_service_work(
            repo.as_path(),
        );
        assert_nothing_left(&fixture, repo.as_path());
        remove_settled(&fixture);
    }
}

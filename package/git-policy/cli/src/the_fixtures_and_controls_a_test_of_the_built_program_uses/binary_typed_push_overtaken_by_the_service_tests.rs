//! Binary-level controls for a typed `git push` that another push of the same branch overtakes.
//! The race is made,
//! not waited for:
//! the origin's `pre-receive` hook holds the typed push after the origin told it where the branch stands,
//! a second push (what the commit service does) lands meanwhile,
//! and only then is the typed push let through,
//! so the origin refuses it with `cannot lock ref`.

/// The fixture's wrapped Git command builder,
/// which gives the command a hermetic environment and the wrapper first on `PATH`.
use crate::support::wrapped;
/// The observed ending of a bounded command,
/// and the bounded observer that gives it a time bound and captures both streams.
use crate::support_observation::{
    Observed,
    observe,
};
/// The holding hook of the origin and the bounded wait for it.
use super::push_stacking::{
    install_holding_hook,
    wait_for_the_hook,
};
/// The bound one command's line states,
/// and the wait over a child with two pipes of its own.
use super::support_observation_bound::{
    line_bound_of,
    wait_under_bound,
};
/// The disposable folder of one control.
use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// The fixture's type.
use crate::support_fixture_service::Fixture;
/// What the bounded wait answers with.
use crate::support_observation_bound_what_the_wait_answers_with::Answer;
/// Real Git in the fixture,
/// and a fresh repository.
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
};
/// Starts a child that ends with the test that owns it.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
/// Arguments and paths.
use std::ffi::OsStr;
/// Paths.
use std::path::{
    Path,
    PathBuf,
};

/// The sentence a push ends with when the origin already holds what it asked for.
const HELD_SENTENCE: &str = "already holds everything this push sends";

/// How one overtaken push ended.
struct Overtaken {
    /// The fixture,
    /// kept for the questions asked afterwards.
    fixture: Fixture,
    /// The pushing repository.
    repo: PathBuf,
    /// The bare origin.
    origin: PathBuf,
    /// The status of the typed push.
    code: Option<i32>,
    /// Everything the typed push printed.
    report: String,
}

/// The object `name` names in `repo`,
/// or nothing when it names none.
fn value_of(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
) -> String {
    return String::from_utf8_lossy(
        &git(
            fixture,
            repo,
            &["for-each-ref", "--format=%(objectname)", name],
        )
        .stdout,
    )
    .trim()
    .to_owned();
}

/// The upstream branch `repo` records for `topic`,
/// empty when it records none.
fn upstream_of_topic(overtaken: &Overtaken) -> String {
    return String::from_utf8_lossy(
        &git(
            &overtaken.fixture,
            overtaken.repo.as_path(),
            &["for-each-ref", "--format=%(upstream)", "refs/heads/topic"],
        )
        .stdout,
    )
    .trim()
    .to_owned();
}

/// Run the typed push `typed` in a repository whose branch `topic` is one commit ahead of the origin's,
/// with an annotated tag `v1` on that commit,
/// and run every push of `overtaking` with real Git while the origin holds the typed one.
fn overtaken_push(
    name: &str,
    typed: &[&str],
    overtaking: &[&[&str]],
) -> Overtaken {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let origin: PathBuf = fixture.root.join("origin.git");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            "origin.git",
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["remote", "add", "origin", origin.to_str().expect("utf-8")],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    // No upstream is recorded here, so a control can see whether the typed push recorded one.
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "topic"],
    );
    std::fs::write(repo.join("next.txt"), "next\n").expect("fixture file");
    git(&fixture, repo.as_path(), &["add", "--", "next.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=next", "--", "next.txt"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["tag", "--annotate", "--message=v1", "v1"],
    );
    // A commit the pushing repository holds that is not the one the typed push sends.
    git(&fixture, repo.as_path(), &["branch", "another", "topic"]);
    git(&fixture, repo.as_path(), &["switch", "--quiet", "another"]);
    std::fs::write(repo.join("another.txt"), "another\n").expect("fixture file");
    git(&fixture, repo.as_path(), &["add", "--", "another.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=another",
            "--",
            "another.txt",
        ],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "topic"]);
    let gate: PathBuf = fixture.root.join("gate");
    let started: PathBuf = fixture.root.join("hook-started.txt");
    std::fs::write(&gate, b"").expect("gate");
    // So that a push with a push option gets as far as the reference the origin refuses.
    git(
        &fixture,
        origin.as_path(),
        &["config", "receive.advertisePushOptions", "true"],
    );
    install_holding_hook(origin.as_path(), gate.as_path(), started.as_path());
    let mut command: std::process::Command = super::support::bounded_for(
        &fixture,
        fixture.root.join("bin/git").as_path(),
        super::support::wrapper_first_path(&fixture).as_os_str(),
        "120",
    );
    command
        .current_dir(repo.as_path())
        .args(typed)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let started_push: std::process::Child =
        spawn_owned(&mut command).expect("the wrapped push starts");
    let group: libc::pid_t =
        libc::pid_t::try_from(started_push.id()).expect("a pid fits the pid type");
    let held: std::process::Child = wait_for_the_hook(started.as_path(), started_push, &command);
    for words in overtaking {
        git(&fixture, repo.as_path(), words);
    }
    std::fs::remove_file(&gate).expect("gate released");
    let answer: Answer = wait_under_bound(held, Some(group), line_bound_of(&command), b"");
    let report: String = format!(
        "{}{}",
        String::from_utf8_lossy(answer.stdout.as_slice()),
        String::from_utf8_lossy(answer.stderr.as_slice())
    );
    return Overtaken {
        code: answer.status.code(),
        report,
        fixture,
        repo,
        origin,
    };
}

/// The service's push of the typed push's own commit.
const SAME_COMMIT: &[&str] = &["push", "--quiet", "origin", "topic:refs/heads/topic"];

/// Assert that the typed push ended `0`,
/// said why,
/// and was refused by the origin first,
/// which is what shows the race happened.
fn assert_ends_well(overtaken: &Overtaken) {
    let report: &str = overtaken.report.as_str();
    assert!(
        report.contains("cannot lock ref"),
        "the race was made: {report}"
    );
    assert_eq!(overtaken.code, Some(0), "{report}");
    assert_eq!(report.matches(HELD_SENTENCE).count(), 1, "{report}");
}

/// Assert that the typed push kept Git's refusal and its status.
fn assert_stays_refused(overtaken: &Overtaken) {
    let report: &str = overtaken.report.as_str();
    assert!(
        report.contains("cannot lock ref"),
        "the race was made: {report}"
    );
    assert_eq!(overtaken.code, Some(1), "{report}");
    assert!(!report.contains(HELD_SENTENCE), "{report}");
}

/// A push that records an upstream ends well,
/// and records it,
/// which Git does not do for a refused reference.
#[test]
fn a_set_upstream_push_ends_well_and_records_the_upstream() {
    let overtaken = overtaken_push(
        "overtaken-set-upstream",
        &["push", "--set-upstream", "origin", "topic"],
        &[SAME_COMMIT],
    );
    assert_ends_well(&overtaken);
    assert_eq!(
        upstream_of_topic(&overtaken),
        "refs/remotes/origin/topic",
        "{}",
        overtaken.report
    );
    remove(&overtaken.fixture);
}

/// The same for the upstream Git records by itself under `push.autoSetupRemote`.
#[test]
fn an_automatic_upstream_is_recorded_too() {
    let overtaken = overtaken_push(
        "overtaken-auto-setup-remote",
        &[
            "-c",
            "push.autoSetupRemote=true",
            "-c",
            "push.default=current",
            "push",
        ],
        &[SAME_COMMIT],
    );
    assert_ends_well(&overtaken);
    assert_eq!(
        upstream_of_topic(&overtaken),
        "refs/remotes/origin/topic",
        "{}",
        overtaken.report
    );
    remove(&overtaken.fixture);
}

/// A forced push of the commit the origin already holds has nothing left to force.
#[test]
fn a_forced_push_of_what_the_origin_holds_ends_well() {
    let overtaken = overtaken_push(
        "overtaken-force",
        &["push", "--force-with-lease", "origin", "topic"],
        &[SAME_COMMIT],
    );
    assert_ends_well(&overtaken);
    remove(&overtaken.fixture);
}

/// A push that records an upstream and forces is left to Git:
/// recording the upstream takes a second push,
/// and a forced push is never made twice.
#[test]
fn a_forced_set_upstream_push_keeps_its_refusal() {
    let overtaken = overtaken_push(
        "overtaken-force-set-upstream",
        &["push", "--force", "--set-upstream", "origin", "topic"],
        &[SAME_COMMIT],
    );
    assert_stays_refused(&overtaken);
    assert_eq!(upstream_of_topic(&overtaken), "", "{}", overtaken.report);
    remove(&overtaken.fixture);
}

/// A push of a branch and its tag ends well when the origin holds both.
#[test]
fn a_push_with_tags_ends_well_when_the_origin_holds_them_too() {
    let overtaken = overtaken_push(
        "overtaken-follow-tags",
        &["push", "--atomic", "--follow-tags", "origin", "topic"],
        &[SAME_COMMIT, &["push", "--quiet", "origin", "refs/tags/v1"]],
    );
    assert_ends_well(&overtaken);
    remove(&overtaken.fixture);
}

/// A push of a branch and its tag keeps the refusal when the origin holds the branch alone:
/// the service pushes no tag.
#[test]
fn a_push_with_tags_keeps_its_refusal_while_the_origin_lacks_the_tag() {
    let overtaken = overtaken_push(
        "overtaken-follow-tags-missing",
        &["push", "--atomic", "--follow-tags", "origin", "topic"],
        &[SAME_COMMIT],
    );
    assert_stays_refused(&overtaken);
    assert_eq!(
        value_of(
            &overtaken.fixture,
            overtaken.origin.as_path(),
            "refs/tags/v1"
        ),
        "",
        "the origin has no tag: {}",
        overtaken.report
    );
    remove(&overtaken.fixture);
}

/// A push the origin refused because it holds another commit stays refused.
#[test]
fn a_push_overtaken_by_another_commit_keeps_its_refusal() {
    let overtaken = overtaken_push(
        "overtaken-another-commit",
        &["push", "--set-upstream", "origin", "topic"],
        &[&["push", "--quiet", "origin", "another:refs/heads/topic"]],
    );
    assert_stays_refused(&overtaken);
    assert_eq!(upstream_of_topic(&overtaken), "", "{}", overtaken.report);
    remove(&overtaken.fixture);
}

/// The same for a push that records no upstream,
/// which no second push stands behind.
#[test]
fn a_plain_push_overtaken_by_another_commit_keeps_its_refusal() {
    let overtaken = overtaken_push(
        "overtaken-another-commit-plain",
        &["push", "origin", "topic"],
        &[&["push", "--quiet", "origin", "another:refs/heads/topic"]],
    );
    assert_stays_refused(&overtaken);
    remove(&overtaken.fixture);
}

/// A refused push sent the server no push option to act on,
/// which no reference of the origin can show.
#[test]
fn a_push_with_a_push_option_keeps_its_refusal() {
    let overtaken = overtaken_push(
        "overtaken-push-option",
        &["push", "--push-option=ci.skip", "origin", "topic"],
        &[SAME_COMMIT],
    );
    assert_stays_refused(&overtaken);
    remove(&overtaken.fixture);
}

/// The same when a setting names the push option.
#[test]
fn a_push_whose_settings_name_a_push_option_keeps_its_refusal() {
    let overtaken = overtaken_push(
        "overtaken-push-option-setting",
        &["-c", "push.pushOption=ci.skip", "push", "origin", "topic"],
        &[SAME_COMMIT],
    );
    assert_stays_refused(&overtaken);
    remove(&overtaken.fixture);
}

/// A program that asked for the porcelain report read a refused line in it,
/// so the status stays Git's.
#[test]
fn a_porcelain_push_keeps_its_refusal() {
    let overtaken = overtaken_push(
        "overtaken-porcelain",
        &["push", "--porcelain", "origin", "topic"],
        &[SAME_COMMIT],
    );
    assert_stays_refused(&overtaken);
    remove(&overtaken.fixture);
}

/// A push that also asks about submodules asks for more than the origin of this repository can show.
#[test]
fn a_push_that_asks_for_submodules_keeps_its_refusal() {
    let overtaken = overtaken_push(
        "overtaken-submodules-option",
        &["push", "--recurse-submodules=on-demand", "origin", "topic"],
        &[SAME_COMMIT],
    );
    assert_stays_refused(&overtaken);
    remove(&overtaken.fixture);
}

/// The same when a setting asks for the submodules.
#[test]
fn a_push_whose_settings_ask_for_submodules_keeps_its_refusal() {
    let overtaken = overtaken_push(
        "overtaken-submodules-setting",
        &["-c", "submodule.recurse=true", "push", "origin", "topic"],
        &[SAME_COMMIT],
    );
    assert_stays_refused(&overtaken);
    remove(&overtaken.fixture);
}

/// Commit `text` as file `name` in `repo` with real Git.
fn commit_file(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
    text: &str,
) {
    assert!(std::fs::write(repo.join(name), text).is_ok());
    assert!(git(fixture, repo, &["add", name]).status.success());
    assert!(
        git(fixture, repo, &["commit", "--quiet", "-m", name])
            .status
            .success()
    );
}

/// The object name of `rev` in `repo`.
fn value_at(
    fixture: &Fixture,
    repo: &Path,
    rev: &str,
) -> String {
    let output = git(fixture, repo, &["rev-parse", rev]);
    return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}

/// A fixture with a clone and a bare origin that holds `main` and has `topic`.
fn origin_repository(name: &str) -> (Fixture, PathBuf, PathBuf) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let origin: PathBuf = fixture.root.join("origin.git");
    git(
        &fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--ref-format=files",
            "--initial-branch=main",
            "origin.git",
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["remote", "add", "origin", origin.to_str().expect("utf-8")],
    );
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    return (fixture, repo, origin);
}

/// The same fixture with `topic` pushed and its remote-tracking value noted by a fetch.
fn origin_repository_with_topic(name: &str) -> (Fixture, PathBuf, PathBuf) {
    let (fixture, repo, origin) = origin_repository(name);
    commit_file(&fixture, &repo, "base.txt", "base\n");
    assert!(
        git(&fixture, &repo, &["switch", "--quiet", "-c", "topic"])
            .status
            .success()
    );
    assert!(
        git(&fixture, &repo, &["push", "--quiet", "origin", "topic"])
            .status
            .success()
    );
    assert!(
        git(&fixture, &repo, &["fetch", "--quiet", "origin"])
            .status
            .success()
    );
    return (fixture, repo, origin);
}

/// The shell script text written to `path`.
fn write_executable(
    path: &Path,
    text: &str,
) {
    use std::os::unix::fs::PermissionsExt;
    assert!(std::fs::write(path, text).is_ok());
    assert!(std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).is_ok());
}

/// What the update hook of a moving remote answers once its plan is used up.
#[derive(Clone, Copy)]
enum AfterThePlan {
    /// The push is taken.
    Takes,
    /// The push is declined and the branch stays where it is.
    Declines,
}

/// Install a pre-receive that records each push and an update hook that,
/// for each ref in `plan` and each push count,
/// moves the ref to its listed object and refuses.
fn install_moving_refusal_hooks(
    origin: &Path,
    state: &Path,
    plan: &[(&str, &str)],
    after_the_plan: AfterThePlan,
) {
    assert!(std::fs::create_dir_all(state).is_ok());
    let plan_path: PathBuf = state.join("plan");
    let mut plan_text: String = String::new();
    for (reference, oid) in plan {
        plan_text.push_str(reference);
        plan_text.push(' ');
        plan_text.push_str(oid);
        plan_text.push('\n');
    }
    assert!(std::fs::write(&plan_path, plan_text).is_ok());
    let hooks: PathBuf = origin.join("hooks");
    assert!(std::fs::create_dir_all(&hooks).is_ok());
    let record: PathBuf = state.join("record");
    let pre_receive: String = format!(
        "#!/bin/sh\nprintf 'push\\n' >> '{}'\nexit 0\n",
        record.display()
    );
    write_executable(&hooks.join("pre-receive"), &pre_receive);
    let update: String = format!(
        "#!/bin/sh\nref=\"$1\"\nold=\"$2\"\nprintf 'ref=%s\\n' \"$ref\" >> '{record}'\ncountfile='{state}/count-'\"${{ref##*/}}\"\ncount=0\nif [ -e \"$countfile\" ]; then read -r count < \"$countfile\"; fi\ncount=$((count + 1))\nprintf '%s\\n' \"$count\" > \"$countfile\"\nn=0\nchosen=\"\"\nwhile IFS=' ' read -r r oid; do\n  if [ \"$r\" = \"$ref\" ]; then\n    n=$((n + 1))\n    if [ \"$n\" = \"$count\" ]; then chosen=\"$oid\"; fi\n  fi\ndone < '{plan}'\nif [ -n \"$chosen\" ]; then\n  /usr/bin/git update-ref \"$ref\" \"$chosen\"\n  printf \"error: cannot lock ref '%%s': is at %%s but expected %%s\\n\" \"$ref\" \"$chosen\" \"$old\" >&2\n  exit 1\nfi\nexit {last}\n",
        record = record.display(),
        state = state.display(),
        plan = plan_path.display(),
        last = match after_the_plan {
            AfterThePlan::Takes => 0,
            AfterThePlan::Declines => 1,
        },
    );
    write_executable(&hooks.join("update"), &update);
}

/// Ref updates recorded by the hook,
/// grouped by push.
fn pushes_in_record(record: &Path) -> Vec<Vec<String>> {
    let text: String = std::fs::read_to_string(record).unwrap_or_default();
    let mut pushes: Vec<Vec<String>> = Vec::new();
    for line in text.lines() {
        if line == "push" {
            pushes.push(Vec::new());
        } else if let Some(reference) = line.strip_prefix("ref=")
            && let Some(last) = pushes.last_mut()
        {
            last.push(reference.to_owned());
        }
    }
    return pushes;
}

/// What:
/// a branch refused for a locked ref whose remote value moved to an ancestor is sent again.
/// Why:
///  this is the reported push that the two older repairs do not cover.
#[test]
fn a_branch_refused_by_a_locked_ref_whose_remote_value_moved_to_an_ancestor_is_pushed_again() {
    let (fixture, repo, origin) =
        origin_repository_with_topic("locked-ref-moved-ancestor-is-pushed-again");
    let state: PathBuf = fixture.root.join("hook-state");
    let base: String = value_at(&fixture, &repo, "HEAD");
    commit_file(&fixture, &repo, "one.txt", "one\n");
    let first: String = value_at(&fixture, &repo, "HEAD");
    commit_file(&fixture, &repo, "two.txt", "two\n");
    install_moving_refusal_hooks(
        &origin,
        &state,
        &[("refs/heads/topic", first.as_str())],
        AfterThePlan::Takes,
    );
    let observed = run_wrapped(&fixture, &repo, &["push", "--quiet", "origin", "topic"]);
    assert_eq!(
        observed.code,
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&observed.stderr)
    );
    assert_eq!(
        value_at(&fixture, &origin, "refs/heads/topic"),
        value_at(&fixture, &repo, "HEAD")
    );
    let pushes: Vec<Vec<String>> = pushes_in_record(&state.join("record"));
    assert_eq!(pushes.len(), 2, "pushes: {pushes:?}");
    assert_ne!(base, first);
    remove(&fixture);
}

/// What:
/// a branch refused twice for a locked ref,
/// with the remote moving both times,
/// is sent again.
/// Why:
///  each further repeat must require a new move and still end when the push lands.
#[test]
fn a_branch_refused_twice_for_a_locked_ref_whose_remote_value_moved_each_time_is_pushed_again() {
    let (fixture, repo, origin) =
        origin_repository_with_topic("locked-ref-refused-twice-is-pushed-again");
    let state: PathBuf = fixture.root.join("hook-state");
    commit_file(&fixture, &repo, "one.txt", "one\n");
    let first: String = value_at(&fixture, &repo, "HEAD");
    commit_file(&fixture, &repo, "two.txt", "two\n");
    let second: String = value_at(&fixture, &repo, "HEAD");
    commit_file(&fixture, &repo, "three.txt", "three\n");
    install_moving_refusal_hooks(
        &origin,
        &state,
        &[
            ("refs/heads/topic", first.as_str()),
            ("refs/heads/topic", second.as_str()),
        ],
        AfterThePlan::Takes,
    );
    let observed = run_wrapped(&fixture, &repo, &["push", "--quiet", "origin", "topic"]);
    assert_eq!(
        observed.code,
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&observed.stderr)
    );
    assert_eq!(
        value_at(&fixture, &origin, "refs/heads/topic"),
        value_at(&fixture, &repo, "HEAD")
    );
    let pushes: Vec<Vec<String>> = pushes_in_record(&state.join("record"));
    assert_eq!(pushes.len(), 3, "pushes: {pushes:?}");
    remove(&fixture);
}

/// What:
/// a branch refused once for a locked ref and then declined without a move is repeated once and stays refused.
/// Why:
///  each further repeat needs a move since the look before it,
///  not merely a move since the first note.
#[test]
fn a_branch_refused_once_for_a_locked_ref_then_declined_is_repeated_once_and_then_stays_refused() {
    let (fixture, repo, origin) =
        origin_repository_with_topic("locked-ref-moved-once-then-declined");
    let state: PathBuf = fixture.root.join("hook-state");
    commit_file(&fixture, &repo, "one.txt", "one\n");
    let first: String = value_at(&fixture, &repo, "HEAD");
    commit_file(&fixture, &repo, "two.txt", "two\n");
    install_moving_refusal_hooks(
        &origin,
        &state,
        &[("refs/heads/topic", first.as_str())],
        AfterThePlan::Declines,
    );
    let observed = run_wrapped(&fixture, &repo, &["push", "--quiet", "origin", "topic"]);
    assert_eq!(
        observed.code,
        Some(1),
        "stderr: {}",
        String::from_utf8_lossy(&observed.stderr)
    );
    let pushes: Vec<Vec<String>> = pushes_in_record(&state.join("record"));
    assert_eq!(pushes.len(), 2, "pushes: {pushes:?}");
    assert_eq!(value_at(&fixture, &origin, "refs/heads/topic"), first);
    remove(&fixture);
}

/// What:
/// a branch whose remote moved twice and then declined is repeated twice and then stays refused.
/// Why:
///  the value seen at the second refusal is the one the look before a third repeat compares against.
#[test]
fn a_branch_moved_twice_then_declined_is_repeated_twice_and_then_stays_refused() {
    let (fixture, repo, origin) =
        origin_repository_with_topic("locked-ref-moved-twice-then-declined");
    let state: PathBuf = fixture.root.join("hook-state");
    commit_file(&fixture, &repo, "one.txt", "one\n");
    let first: String = value_at(&fixture, &repo, "HEAD");
    commit_file(&fixture, &repo, "two.txt", "two\n");
    let second: String = value_at(&fixture, &repo, "HEAD");
    commit_file(&fixture, &repo, "three.txt", "three\n");
    install_moving_refusal_hooks(
        &origin,
        &state,
        &[
            ("refs/heads/topic", first.as_str()),
            ("refs/heads/topic", second.as_str()),
        ],
        AfterThePlan::Declines,
    );
    let observed = run_wrapped(&fixture, &repo, &["push", "--quiet", "origin", "topic"]);
    assert_eq!(
        observed.code,
        Some(1),
        "stderr: {}",
        String::from_utf8_lossy(&observed.stderr)
    );
    let pushes: Vec<Vec<String>> = pushes_in_record(&state.join("record"));
    assert_eq!(pushes.len(), 3, "pushes: {pushes:?}");
    assert_eq!(value_at(&fixture, &origin, "refs/heads/topic"), second);
    remove(&fixture);
}

/// What:
/// a two-branch push refused for one locked ref repeats only that branch.
/// Why:
///  repeating the accepted branch would ask the remote to update it again.
#[test]
fn a_two_branch_push_refused_for_one_locked_ref_repeats_only_the_refused_branch() {
    let (fixture, repo, origin) =
        origin_repository_with_topic("locked-ref-two-branch-repeats-only-refused");
    let state: PathBuf = fixture.root.join("hook-state");
    assert!(
        git(&fixture, &repo, &["switch", "--quiet", "-c", "side"])
            .status
            .success()
    );
    assert!(
        git(
            &fixture,
            &repo,
            &["branch", "--quiet", "--force", "topic", "HEAD"]
        )
        .status
        .success()
    );
    commit_file(&fixture, &repo, "side.txt", "side\n");
    let side: String = value_at(&fixture, &repo, "HEAD");
    assert!(
        git(&fixture, &repo, &["push", "--quiet", "origin", "side"])
            .status
            .success()
    );
    assert!(
        git(&fixture, &repo, &["fetch", "--quiet", "origin"])
            .status
            .success()
    );
    assert!(
        git(&fixture, &repo, &["switch", "--quiet", "topic"])
            .status
            .success()
    );
    commit_file(&fixture, &repo, "one.txt", "one\n");
    let first: String = value_at(&fixture, &repo, "HEAD");
    commit_file(&fixture, &repo, "two.txt", "two\n");
    install_moving_refusal_hooks(
        &origin,
        &state,
        &[("refs/heads/topic", first.as_str())],
        AfterThePlan::Takes,
    );
    let observed = run_wrapped(
        &fixture,
        &repo,
        &["push", "--quiet", "origin", "topic", "side"],
    );
    assert_eq!(
        observed.code,
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&observed.stderr)
    );
    let pushes: Vec<Vec<String>> = pushes_in_record(&state.join("record"));
    assert_eq!(pushes.len(), 2, "pushes: {pushes:?}");
    assert_eq!(
        pushes[1],
        vec!["refs/heads/topic".to_owned()],
        "pushes: {pushes:?}"
    );
    let _ = side;
    remove(&fixture);
}

/// What:
/// a branch refused for a locked ref whose remote value moved to no ancestor stays refused.
/// Why:
///  the wrapper never force-pushes over a value that is not behind the push.
#[test]
fn a_branch_refused_by_a_locked_ref_whose_remote_value_moved_to_no_ancestor_stays_refused() {
    let (fixture, repo, origin) =
        origin_repository_with_topic("locked-ref-moved-no-ancestor-stays-refused");
    let state: PathBuf = fixture.root.join("hook-state");
    commit_file(&fixture, &repo, "one.txt", "one\n");
    commit_file(&fixture, &repo, "two.txt", "two\n");
    let second: String = value_at(&fixture, &repo, "HEAD");
    assert!(
        git(&fixture, &repo, &["branch", "--quiet", "ahead", "HEAD"])
            .status
            .success()
    );
    assert!(
        git(&fixture, &repo, &["switch", "--quiet", "ahead"])
            .status
            .success()
    );
    commit_file(&fixture, &repo, "after.txt", "after\n");
    let after: String = value_at(&fixture, &repo, "HEAD");
    assert!(
        git(
            &fixture,
            &repo,
            &["push", "--quiet", "origin", "ahead:refs/heads/stash"]
        )
        .status
        .success()
    );
    assert!(
        git(&fixture, &repo, &["switch", "--quiet", "topic"])
            .status
            .success()
    );
    install_moving_refusal_hooks(
        &origin,
        &state,
        &[("refs/heads/topic", after.as_str())],
        AfterThePlan::Takes,
    );
    let observed = run_wrapped(&fixture, &repo, &["push", "--quiet", "origin", "topic"]);
    assert_eq!(
        observed.code,
        Some(1),
        "stderr: {}",
        String::from_utf8_lossy(&observed.stderr)
    );
    let pushes: Vec<Vec<String>> = pushes_in_record(&state.join("record"));
    assert_eq!(pushes.len(), 1, "pushes: {pushes:?}");
    // Git itself declines a second push here before it reaches the remote's hooks,
    // so only what the command says shows that none was tried.
    let said: String = String::from_utf8_lossy(&observed.stderr).into_owned();
    assert_eq!(
        said.matches("failed to push some refs").count(),
        1,
        "one push only: {said}"
    );
    assert_eq!(value_at(&fixture, &origin, "refs/heads/topic"), after);
    assert_ne!(value_at(&fixture, &repo, "topic"), after);
    let _ = second;
    remove(&fixture);
}

/// What:
/// a push declined by the server's update hook with the remote value unmoved is tried once,
/// with no pause.
/// Why:
///  a deliberate decline must not be repeated five times with the bound's pauses.
#[test]
fn a_push_declined_by_the_update_hook_with_the_value_unmoved_is_tried_once_without_pause() {
    let (fixture, repo, origin) =
        origin_repository_with_topic("update-hook-declined-unmoved-once-no-pause");
    let state: PathBuf = fixture.root.join("hook-state");
    assert!(std::fs::create_dir_all(&state).is_ok());
    let record: PathBuf = state.join("record");
    let hooks: PathBuf = origin.join("hooks");
    assert!(std::fs::create_dir_all(&hooks).is_ok());
    write_executable(
        &hooks.join("pre-receive"),
        &format!(
            "#!/bin/sh\nprintf 'push\\n' >> '{}'\nexit 0\n",
            record.display()
        ),
    );
    write_executable(
        &hooks.join("update"),
        &format!(
            "#!/bin/sh\nprintf 'ref=%s\\n' \"$1\" >> '{}'\nexit 1\n",
            record.display()
        ),
    );
    commit_file(&fixture, &repo, "one.txt", "one\n");
    let observed = run_wrapped(&fixture, &repo, &["push", "--quiet", "origin", "topic"]);
    assert_eq!(
        observed.code,
        Some(1),
        "stderr: {}",
        String::from_utf8_lossy(&observed.stderr)
    );
    let pushes: Vec<Vec<String>> = pushes_in_record(&record);
    assert_eq!(pushes.len(), 1, "pushes: {pushes:?}");
    // The wrapper waits only before it sends the push again,
    // so one push alone shows that it did not wait;
    // a clock would measure the machine.
    let said: String = String::from_utf8_lossy(&observed.stderr).into_owned();
    assert_eq!(
        said.matches("failed to push some refs").count(),
        1,
        "one push only: {said}"
    );
    remove(&fixture);
}

/// How one control names the repository of a push typed from a folder outside it.
enum OutsideNaming {
    /// With one absolute `-C <repository>` option.
    DashCAbsolute,
    /// With one relative `-C repo` option from the fixture folder.
    DashCRelative,
    /// With two relative `-C` options:
    /// `-C .` then `-C repo`.
    TwoDashCOptions,
    /// With `--git-dir <git-dir>` and `--work-tree <repository>`.
    GitDirAndWorkTreeOptions,
    /// With `GIT_DIR` and `GIT_WORK_TREE` in the environment.
    GitDirAndWorkTreeEnvironment,
}

/// Run a typed push of `repo` from the fixture folder outside it,
/// naming the repository in the way `naming` says.
fn run_typed_push_from_outside(
    fixture: &Fixture,
    repo: &Path,
    naming: &OutsideNaming,
    rest: &[&str],
) -> Observed {
    let mut command: std::process::Command = wrapped(fixture);
    command.current_dir(fixture.root.as_path());
    let repo_text: String = repo.to_str().expect("utf-8 repository path").to_owned();
    let git_dir_text: String = repo
        .join(".git")
        .to_str()
        .expect("utf-8 Git directory path")
        .to_owned();
    let mut arguments: Vec<String> = Vec::new();
    match naming {
        OutsideNaming::DashCAbsolute => {
            arguments.push(String::from("-C"));
            arguments.push(repo_text);
        }
        OutsideNaming::DashCRelative => {
            arguments.push(String::from("-C"));
            arguments.push(String::from("repo"));
        }
        OutsideNaming::TwoDashCOptions => {
            arguments.push(String::from("-C"));
            arguments.push(String::from("."));
            arguments.push(String::from("-C"));
            arguments.push(String::from("repo"));
        }
        OutsideNaming::GitDirAndWorkTreeOptions => {
            arguments.push(String::from("--git-dir"));
            arguments.push(git_dir_text);
            arguments.push(String::from("--work-tree"));
            arguments.push(repo_text);
        }
        OutsideNaming::GitDirAndWorkTreeEnvironment => {
            command.env("GIT_DIR", git_dir_text.as_str());
            command.env("GIT_WORK_TREE", repo_text.as_str());
        }
    }
    arguments.extend(rest.iter().map(|word| return (*word).to_owned()));
    command.args(arguments.as_slice());
    return observe(&mut command, b"");
}

/// A typed push from outside with `naming` that meets a locked ref whose remote moved to an ancestor is sent again.
/// The answer is the one a push from inside the repository gets.
fn assert_a_push_from_outside_is_sent_again(
    name: &str,
    naming: OutsideNaming,
) {
    let (fixture, repo, origin) = origin_repository_with_topic(name);
    let state: PathBuf = fixture.root.join("hook-state");
    commit_file(&fixture, &repo, "one.txt", "one\n");
    let first: String = value_at(&fixture, &repo, "HEAD");
    commit_file(&fixture, &repo, "two.txt", "two\n");
    install_moving_refusal_hooks(
        &origin,
        &state,
        &[("refs/heads/topic", first.as_str())],
        AfterThePlan::Takes,
    );
    let observed: Observed = run_typed_push_from_outside(
        &fixture,
        &repo,
        &naming,
        &["push", "--quiet", "origin", "topic"],
    );
    assert_eq!(
        observed.code,
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&observed.stderr)
    );
    assert_eq!(
        value_at(&fixture, &origin, "refs/heads/topic"),
        value_at(&fixture, &repo, "HEAD")
    );
    let pushes: Vec<Vec<String>> = pushes_in_record(&state.join("record"));
    assert_eq!(pushes.len(), 2, "pushes: {pushes:?}");
    remove(&fixture);
}

/// A typed push from outside with `-C` is sent again after the remote moved to an ancestor.
#[test]
fn a_typed_push_with_dash_c_from_outside_asked_again_after_the_remote_moved() {
    assert_a_push_from_outside_is_sent_again(
        "typed-push-outside-dash-c-again",
        OutsideNaming::DashCAbsolute,
    );
}

/// A typed push from outside with a relative `-C` is sent again after the remote moved to an ancestor.
#[test]
fn a_typed_push_with_a_relative_dash_c_from_outside_asked_again_after_the_remote_moved() {
    assert_a_push_from_outside_is_sent_again(
        "typed-push-outside-relative-dash-c-again",
        OutsideNaming::DashCRelative,
    );
}

/// A typed push from outside with two relative `-C` options is sent again after the remote moved to an ancestor.
#[test]
fn a_typed_push_with_two_dash_c_options_from_outside_asked_again_after_the_remote_moved() {
    assert_a_push_from_outside_is_sent_again(
        "typed-push-outside-two-dash-c-again",
        OutsideNaming::TwoDashCOptions,
    );
}

/// A typed push from outside with `--git-dir` and `--work-tree` is sent again after the remote moved to an ancestor.
#[test]
fn a_typed_push_with_git_dir_and_work_tree_from_outside_asked_again_after_the_remote_moved() {
    assert_a_push_from_outside_is_sent_again(
        "typed-push-outside-git-dir-work-tree-again",
        OutsideNaming::GitDirAndWorkTreeOptions,
    );
}

/// A typed push from outside with `GIT_DIR` and `GIT_WORK_TREE` in the environment is sent again after the remote moved to an ancestor.
#[test]
fn a_typed_push_with_git_dir_and_work_tree_in_the_environment_from_outside_asked_again_after_the_remote_moved()
 {
    assert_a_push_from_outside_is_sent_again(
        "typed-push-outside-git-dir-work-tree-env-again",
        OutsideNaming::GitDirAndWorkTreeEnvironment,
    );
}

/// A typed push from outside declined by the server's update hook with the remote value unmoved is tried once,
/// not repeated.
#[test]
fn a_typed_push_with_dash_c_from_outside_declined_by_the_update_hook_is_not_repeated() {
    let (fixture, repo, origin) =
        origin_repository_with_topic("typed-push-outside-declined-unmoved-once");
    let state: PathBuf = fixture.root.join("hook-state");
    assert!(std::fs::create_dir_all(&state).is_ok());
    let record: PathBuf = state.join("record");
    let hooks: PathBuf = origin.join("hooks");
    assert!(std::fs::create_dir_all(&hooks).is_ok());
    write_executable(
        &hooks.join("pre-receive"),
        &format!(
            "#!/bin/sh\nprintf 'push\\n' >> '{}'\nexit 0\n",
            record.display()
        ),
    );
    write_executable(
        &hooks.join("update"),
        &format!(
            "#!/bin/sh\nprintf 'ref=%s\\n' \"$1\" >> '{}'\nexit 1\n",
            record.display()
        ),
    );
    commit_file(&fixture, &repo, "one.txt", "one\n");
    let observed: Observed = run_typed_push_from_outside(
        &fixture,
        &repo,
        &OutsideNaming::DashCAbsolute,
        &["push", "--quiet", "origin", "topic"],
    );
    assert_eq!(
        observed.code,
        Some(1),
        "stderr: {}",
        String::from_utf8_lossy(&observed.stderr)
    );
    let pushes: Vec<Vec<String>> = pushes_in_record(&record);
    assert_eq!(pushes.len(), 1, "pushes: {pushes:?}");
    remove(&fixture);
}

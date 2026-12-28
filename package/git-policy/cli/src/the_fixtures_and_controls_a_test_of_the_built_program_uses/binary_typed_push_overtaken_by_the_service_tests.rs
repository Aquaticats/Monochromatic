//! Binary-level controls for a typed `git push` that another push of the same branch overtakes.
//! The race is made,
//! not waited for:
//! the origin's `pre-receive` hook holds the typed push after the origin told it where the branch stands,
//! a second push (what the commit service does) lands meanwhile,
//! and only then is the typed push let through,
//! so the origin refuses it with `cannot lock ref`.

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
    std::fs::write(repo.join(name), text).expect("fixture file");
    git(fixture, repo, &["add", "--", name]);
    git(
        fixture,
        repo,
        &[
            "commit",
            "--quiet",
            &format!("--message={name}"),
            "--",
            name,
        ],
    );
}

/// A repository whose `main` is on a bare origin,
/// with the fixture,
/// the repository and the origin.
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

/// Start the wrapped push `typed` in `repo` and wait until `origin`'s hook holds it.
fn start_held_push(
    fixture: &Fixture,
    repo: &Path,
    origin: &Path,
    typed: &[&str],
    gate: &Path,
    started: &Path,
) -> (std::process::Child, std::process::Command) {
    install_holding_hook(origin, gate, started);
    let mut command: std::process::Command = super::support::bounded_for(
        fixture,
        fixture.root.join("bin/git").as_path(),
        super::support::wrapper_first_path(fixture).as_os_str(),
        "120",
    );
    command
        .current_dir(repo)
        .args(typed)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let started_push: std::process::Child =
        spawn_owned(&mut command).expect("the wrapped push starts");
    let held: std::process::Child = wait_for_the_hook(started, started_push, &command);
    return (held, command);
}

/// Wait for a held push to end and answer its status and report.
fn held_answer(
    held: std::process::Child,
    command: &std::process::Command,
) -> (Option<i32>, String) {
    let group: libc::pid_t = libc::pid_t::try_from(held.id()).expect("a pid fits the pid type");
    let answer: Answer = wait_under_bound(held, Some(group), line_bound_of(command), b"");
    let report: String = format!(
        "{}{}",
        String::from_utf8_lossy(answer.stdout.as_slice()),
        String::from_utf8_lossy(answer.stderr.as_slice())
    );
    return (answer.status.code(), report);
}

/// A branch the origin refused for a locked reference while its value moved to one of the push's own earlier commits is pushed again.
#[test]
fn a_branch_refused_by_a_locked_ref_whose_remote_value_is_an_ancestor_is_pushed_again() {
    let (fixture, repo, origin) = origin_repository("locked-ref-ancestor");
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "topic"],
    );
    commit_file(&fixture, repo.as_path(), "first.txt", "first\n");
    let first: String = value_of(&fixture, repo.as_path(), "HEAD");
    commit_file(&fixture, repo.as_path(), "second.txt", "second\n");
    let second: String = value_of(&fixture, repo.as_path(), "HEAD");
    let gate: PathBuf = fixture.root.join("gate");
    let started: PathBuf = fixture.root.join("hook-started.txt");
    std::fs::write(&gate, b"").expect("gate");
    let (held, command) = start_held_push(
        &fixture,
        repo.as_path(),
        origin.as_path(),
        &["push", "origin", "topic"],
        gate.as_path(),
        started.as_path(),
    );
    git(
        &fixture,
        repo.as_path(),
        &[
            "push",
            "--quiet",
            "origin",
            format!("{first}:refs/heads/topic").as_str(),
        ],
    );
    std::fs::remove_file(&gate).expect("gate released");
    let (code, report) = held_answer(held, &command);
    assert!(
        report.contains("cannot lock ref"),
        "the race was made: {report}"
    );
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(
        value_of(&fixture, origin.as_path(), "refs/heads/topic"),
        second,
        "{report}"
    );
    remove(&fixture);
}

/// A branch refused for a locked reference whose remote value is not an ancestor stays refused without force.
#[test]
fn a_branch_refused_by_a_locked_ref_whose_remote_value_is_not_an_ancestor_stays_refused() {
    let (fixture, repo, origin) = origin_repository("locked-ref-not-ancestor");
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "topic"],
    );
    commit_file(&fixture, repo.as_path(), "first.txt", "first\n");
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "ahead"],
    );
    commit_file(&fixture, repo.as_path(), "ahead.txt", "ahead\n");
    let ahead: String = value_of(&fixture, repo.as_path(), "HEAD");
    git(&fixture, repo.as_path(), &["switch", "--quiet", "topic"]);
    let gate: PathBuf = fixture.root.join("gate");
    let started: PathBuf = fixture.root.join("hook-started.txt");
    std::fs::write(&gate, b"").expect("gate");
    let (held, command) = start_held_push(
        &fixture,
        repo.as_path(),
        origin.as_path(),
        &["push", "origin", "topic"],
        gate.as_path(),
        started.as_path(),
    );
    git(
        &fixture,
        repo.as_path(),
        &[
            "push",
            "--quiet",
            "origin",
            format!("{ahead}:refs/heads/topic").as_str(),
        ],
    );
    std::fs::remove_file(&gate).expect("gate released");
    let (code, report) = held_answer(held, &command);
    assert!(
        report.contains("cannot lock ref"),
        "the race was made: {report}"
    );
    assert_eq!(code, Some(1), "{report}");
    assert!(!report.contains(HELD_SENTENCE), "{report}");
    assert_eq!(
        value_of(&fixture, origin.as_path(), "refs/heads/topic"),
        ahead,
        "{report}"
    );
    remove(&fixture);
}

/// Install a hook that holds each of the first two pushes in `origin` behind its own gate,
/// and lets every later push through.
fn install_two_hold_hook(
    origin: &Path,
    gate_one: &Path,
    started_one: &Path,
    gate_two: &Path,
    started_two: &Path,
) {
    let hook: PathBuf = origin.join("hooks").join("pre-receive");
    std::fs::write(
        &hook,
        format!(
            "#!/bin/sh\n\
             if [ -e '{gate_one}' ] && mkdir '{first_one}' 2>/dev/null; then\n\
             : > '{started_one}'\n\
             while [ -e '{gate_one}' ]; do sleep 0.01; done\n\
             elif [ -e '{gate_two}' ] && mkdir '{first_two}' 2>/dev/null; then\n\
             : > '{started_two}'\n\
             while [ -e '{gate_two}' ]; do sleep 0.01; done\n\
             fi\n\
             exit 0\n",
            gate_one = gate_one.display(),
            first_one = started_one.with_extension("first").display(),
            started_one = started_one.display(),
            gate_two = gate_two.display(),
            first_two = started_two.with_extension("first").display(),
            started_two = started_two.display(),
        ),
    )
    .expect("hook source");
    std::fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("hook mode");
}

/// A branch refused for a locked reference twice in a row is pushed again until it lands.
#[test]
fn a_branch_refused_twice_for_a_locked_ref_is_pushed_again_until_it_lands() {
    let (fixture, repo, origin) = origin_repository("locked-ref-twice");
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "topic"],
    );
    commit_file(&fixture, repo.as_path(), "first.txt", "first\n");
    let first: String = value_of(&fixture, repo.as_path(), "HEAD");
    commit_file(&fixture, repo.as_path(), "second.txt", "second\n");
    let second: String = value_of(&fixture, repo.as_path(), "HEAD");
    commit_file(&fixture, repo.as_path(), "third.txt", "third\n");
    let third: String = value_of(&fixture, repo.as_path(), "HEAD");
    let gate_one: PathBuf = fixture.root.join("gate-one");
    let gate_two: PathBuf = fixture.root.join("gate-two");
    let started_one: PathBuf = fixture.root.join("hook-started-one.txt");
    let started_two: PathBuf = fixture.root.join("hook-started-two.txt");
    std::fs::write(&gate_one, b"").expect("gate one");
    std::fs::write(&gate_two, b"").expect("gate two");
    install_two_hold_hook(
        origin.as_path(),
        gate_one.as_path(),
        started_one.as_path(),
        gate_two.as_path(),
        started_two.as_path(),
    );
    let mut command: std::process::Command = super::support::bounded_for(
        &fixture,
        fixture.root.join("bin/git").as_path(),
        super::support::wrapper_first_path(&fixture).as_os_str(),
        "120",
    );
    command
        .current_dir(repo.as_path())
        .args(["push", "origin", "topic"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let started_push: std::process::Child =
        spawn_owned(&mut command).expect("the wrapped push starts");
    let held: std::process::Child =
        wait_for_the_hook(started_one.as_path(), started_push, &command);
    git(
        &fixture,
        repo.as_path(),
        &[
            "push",
            "--quiet",
            "origin",
            format!("{first}:refs/heads/topic").as_str(),
        ],
    );
    std::fs::remove_file(&gate_one).expect("gate one released");
    let held_two: std::process::Child = wait_for_the_hook(started_two.as_path(), held, &command);
    git(
        &fixture,
        repo.as_path(),
        &[
            "push",
            "--quiet",
            "origin",
            format!("{second}:refs/heads/topic").as_str(),
        ],
    );
    std::fs::remove_file(&gate_two).expect("gate two released");
    let (code, report) = held_answer(held_two, &command);
    assert!(
        report.matches("cannot lock ref").count() >= 2,
        "both refusals happened: {report}"
    );
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(
        value_of(&fixture, origin.as_path(), "refs/heads/topic"),
        third,
        "{report}"
    );
    remove(&fixture);
}

/// Install a hook that records every ref of every push,
/// and holds the first push in `origin` behind `gate`.
fn install_recording_holding_hook(
    origin: &Path,
    gate: &Path,
    started: &Path,
    record: &Path,
) {
    let hook: PathBuf = origin.join("hooks").join("pre-receive");
    std::fs::write(
        &hook,
        format!(
            "#!/bin/sh\n\
             printf 'push\\n' >> '{record}'\n\
             while read old_oid new_oid ref_name; do printf 'ref=%s\\n' \"$ref_name\" >> '{record}'; done\n\
             if [ -e '{gate}' ] && mkdir '{first}' 2>/dev/null; then\n\
             : > '{started}'\n\
             while [ -e '{gate}' ]; do sleep 0.01; done\n\
             fi\n\
             exit 0\n",
            record = record.display(),
            gate = gate.display(),
            first = started.with_extension("first").display(),
            started = started.display(),
        ),
    )
    .expect("hook source");
    std::fs::set_permissions(&hook, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("hook mode");
}

/// The ref names of each push in the recording hook's file.
fn pushes_in_record(record: &Path) -> Vec<Vec<String>> {
    let text: String = std::fs::read_to_string(record).unwrap_or_default();
    let mut pushes: Vec<Vec<String>> = Vec::new();
    for line in text.lines() {
        if line == "push" {
            pushes.push(Vec::new());
        } else if let Some(name) = line.strip_prefix("ref=")
            && let Some(last) = pushes.last_mut()
        {
            last.push(name.to_owned());
        }
    }
    return pushes;
}

/// A push of two branches where the origin refuses one for a locked reference repeats only the refused branch.
#[test]
fn a_two_branch_push_refused_for_one_locked_ref_repeats_only_the_refused_branch() {
    let (fixture, repo, origin) = origin_repository("locked-ref-two-branches");
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "topic", "side"],
    );
    commit_file(&fixture, repo.as_path(), "side.txt", "side\n");
    let side: String = value_of(&fixture, repo.as_path(), "HEAD");
    git(&fixture, repo.as_path(), &["switch", "--quiet", "topic"]);
    commit_file(&fixture, repo.as_path(), "first.txt", "first\n");
    let first: String = value_of(&fixture, repo.as_path(), "HEAD");
    commit_file(&fixture, repo.as_path(), "second.txt", "second\n");
    let second: String = value_of(&fixture, repo.as_path(), "HEAD");
    let gate: PathBuf = fixture.root.join("gate");
    let started: PathBuf = fixture.root.join("hook-started.txt");
    let record: PathBuf = fixture.root.join("hook-record.txt");
    std::fs::write(&gate, b"").expect("gate");
    install_recording_holding_hook(
        origin.as_path(),
        gate.as_path(),
        started.as_path(),
        record.as_path(),
    );
    let mut command: std::process::Command = super::support::bounded_for(
        &fixture,
        fixture.root.join("bin/git").as_path(),
        super::support::wrapper_first_path(&fixture).as_os_str(),
        "120",
    );
    command
        .current_dir(repo.as_path())
        .args(["push", "origin", "topic", "side"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let started_push: std::process::Child =
        spawn_owned(&mut command).expect("the wrapped push starts");
    let held: std::process::Child = wait_for_the_hook(started.as_path(), started_push, &command);
    git(
        &fixture,
        repo.as_path(),
        &[
            "push",
            "--quiet",
            "origin",
            format!("{first}:refs/heads/topic").as_str(),
        ],
    );
    std::fs::remove_file(&gate).expect("gate released");
    let (code, report) = held_answer(held, &command);
    assert!(
        report.contains("cannot lock ref"),
        "the race was made: {report}"
    );
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(
        value_of(&fixture, origin.as_path(), "refs/heads/topic"),
        second,
        "{report}"
    );
    assert_eq!(
        value_of(&fixture, origin.as_path(), "refs/heads/side"),
        side,
        "{report}"
    );
    let pushes: Vec<Vec<String>> = pushes_in_record(record.as_path());
    assert_eq!(
        pushes.len(),
        2,
        "one refused push and one repeat: {pushes:?}"
    );
    assert!(
        pushes[0].contains(&String::from("refs/heads/topic")),
        "{pushes:?}"
    );
    assert_eq!(
        pushes[1],
        vec![String::from("refs/heads/topic")],
        "the repeat names only the refused branch: {pushes:?}"
    );
    remove(&fixture);
}

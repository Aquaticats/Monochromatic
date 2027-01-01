//! Binary-level controls for a typed `git fetch` that another fetch overtook.
//! The race is made,
//! not waited for:
//! a stand-in for real Git writes the remote-tracking reference and prints the refusal Git prints
//! when its update meets a reference another fetch has already written,
//! and the next try runs real Git.
//! The stand-in is a stand-in:
//! its lines are the shape the reported failure had,
//! and the claims about real Git rest on the fetch that follows it.

use crate::support::bounded_for;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_observation_bound::{
    line_bound_of,
    wait_under_bound,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::MAX_RECONCILE_ATTEMPTS;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The remote-tracking reference the first fetch meets another fetch having written.
const TOPIC_REF: &str = "refs/remotes/origin/topic";

/// The branch the second try creates a remote-tracking reference for.
const LATER_BRANCH: &str = "later";

/// A fixture whose `topic` stands at `old` locally and at `new` on the origin,
/// with a second origin branch `later` the local repository has no remote-tracking reference for.
struct Stage {
    /// The fixture.
    fixture: Fixture,
    /// The repository the typed fetch runs in.
    repo: PathBuf,
    /// The origin's path.
    origin: PathBuf,
    /// The commit the local `topic` tracking reference names.
    old_topic: String,
    /// The commit the origin's `topic` names.
    new_topic: String,
    /// The commit the origin's `later` names.
    later: String,
}

/// How the stand-in answers the first fetch.
struct FirstAnswer<'a> {
    /// The lines the child prints on standard error.
    lines: &'a [String],
    /// The lines the child prints on standard output.
    stdout_lines: &'a [String],
    /// The status the first fetch exits with.
    status: i32,
    /// Whether the stand-in writes the new value into the tracking reference.
    moves_reference: bool,
    /// Whether every fetch is answered this way instead of only the first.
    always: bool,
    /// Whether the refusal's reference name carries the attempt number.
    numbered: bool,
    /// Progress written before the stand-in waits for the release file,
    /// with the marker it writes first.
    progress_gate: Option<(&'a Path, &'a Path)>,
}

/// The commit `name` names in `repo`.
fn rev_parse(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
) -> String {
    return String::from_utf8_lossy(&git(fixture, repo, &["rev-parse", name]).stdout)
        .trim()
        .to_owned();
}

/// Commit a file in `repo`.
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

/// Build the stage described above.
fn stage(name: &str) -> Stage {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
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
        &["push", "--quiet", "origin", "main"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    commit_file(&fixture, repo.as_path(), "one.txt", "one\n");
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "topic"],
    );
    git(&fixture, repo.as_path(), &["fetch", "--quiet", "origin"]);
    let old_topic: String = rev_parse(&fixture, repo.as_path(), TOPIC_REF);
    commit_file(&fixture, repo.as_path(), "two.txt", "two\n");
    let new_topic: String = rev_parse(&fixture, repo.as_path(), "HEAD");
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", "topic"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", TOPIC_REF, old_topic.as_str()],
    );
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", LATER_BRANCH, "main"],
    );
    commit_file(&fixture, repo.as_path(), "later.txt", "later\n");
    let later: String = rev_parse(&fixture, repo.as_path(), "HEAD");
    git(
        &fixture,
        repo.as_path(),
        &["push", "--quiet", "origin", LATER_BRANCH],
    );
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "-d", "refs/remotes/origin/later"],
    );
    let ssh_command: PathBuf = fixture.root.join("ssh-command");
    write_executable(
        ssh_command.as_path(),
        "#!/bin/sh\nfor last; do :; done\nexec /bin/sh -c \"/usr/bin/git-upload-pack ${last#git-upload-pack }\"\n",
    );
    git(
        &fixture,
        repo.as_path(),
        &[
            "remote",
            "set-url",
            "origin",
            format!("ssh://git@example.invalid{}", origin.display()).as_str(),
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &[
            "config",
            "core.sshCommand",
            ssh_command.to_str().expect("utf-8 ssh command"),
        ],
    );
    return Stage {
        fixture,
        repo,
        origin,
        old_topic,
        new_topic,
        later,
    };
}

/// Write an executable shim at `path`.
fn write_executable(
    path: &Path,
    text: &str,
) {
    std::fs::write(path, text).expect("shim source");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).expect("shim mode");
}

/// The shell word a path travels as inside the shim's double-quoted messages.
fn double_quoted(text: &str) -> String {
    return text.replace('\\', "\\\\").replace('"', "\\\"");
}

/// Install a stand-in at `fixture/shim/git` that answers fetches as `answer` says,
/// and answer the file counting its fetch runs.
fn install_shim(
    stage: &Stage,
    answer: &FirstAnswer<'_>,
) -> PathBuf {
    let shim_folder: PathBuf = stage.fixture.root.join("shim");
    std::fs::create_dir_all(shim_folder.as_path()).expect("shim folder");
    let count: PathBuf = stage.fixture.root.join("fetch-count");
    let condition: &str = if answer.always {
        r#"[ "$count" -ge 1 ]"#
    } else {
        r#"[ "$count" = 1 ]"#
    };
    let mut script: String = format!(
        "#!/bin/sh\nfor argument in \"$@\"; do\n  if [ \"$argument\" = fetch ]; then\n    count=0\n    if [ -e '{count}' ]; then IFS= read -r count < '{count}'; fi\n    count=$((count + 1))\n    printf '%s\\n' \"$count\" > '{count}'\n    if {condition}; then\n",
        count = count.display(),
    );
    if let Some((written, release)) = answer.progress_gate {
        script.push_str(
            format!(
                "      printf 'Receiving objects: 1%%\\r' >&2\n      : > '{written}'\n      n=0\n      while [ ! -e '{release}' ] && [ \"$n\" -lt 1200 ]; do /usr/bin/sleep 0.05; n=$((n + 1)); done\n",
                written = written.display(),
                release = release.display(),
            )
            .as_str(),
        );
    }
    for line in answer.stdout_lines {
        script.push_str(format!("      printf '%s\\n' \"{}\"\n", double_quoted(line)).as_str());
    }
    if answer.moves_reference {
        script.push_str(
            format!(
                "      /usr/bin/git -C '{repo}' update-ref '{reference}' '{value}'\n",
                repo = stage.repo.display(),
                reference = TOPIC_REF,
                value = stage.new_topic,
            )
            .as_str(),
        );
    }
    if answer.numbered {
        script.push_str(
            format!(
                "      printf '%s\\n' \"error: cannot lock ref 'refs/remotes/origin/topic-$count': is at {new} but expected {old}\" >&2\n      printf '%s\\n' \" ! {old_short}...{new_short} topic-$count -> origin/topic-$count (unable to update local ref)\" >&2\n",
                new = stage.new_topic,
                old = stage.old_topic,
                old_short = &stage.old_topic[..11],
                new_short = &stage.new_topic[..11],
            )
            .as_str(),
        );
    } else {
        for line in answer.lines {
            script.push_str(
                format!("      printf '%s\\n' \"{}\" >&2\n", double_quoted(line)).as_str(),
            );
        }
    }
    if answer.always {
        script.push_str("      exit \"$count\"\n");
    } else {
        script.push_str(format!("      exit {}\n", answer.status).as_str());
    }
    script.push_str("    fi\n    break\n  fi\ndone\nexec /usr/bin/git \"$@\"\n");
    write_executable(shim_folder.join("git").as_path(), script.as_str());
    return count;
}

/// Run the typed command through the built wrapper with the shim as its real Git.
fn run_with_shim(
    stage: &Stage,
    arguments: &[&str],
) -> Observed {
    let mut path: OsString = stage.fixture.root.join("bin").into_os_string();
    path.push(":");
    path.push(stage.fixture.root.join("shim"));
    let mut command: Command = bounded_for(
        &stage.fixture,
        stage.fixture.root.join("bin/git").as_path(),
        path.as_os_str(),
        crate::support_program_names_and_time_bound::TIME_BOUND_SECONDS,
    );
    command
        .current_dir(stage.repo.as_path())
        .args(arguments)
        .stdin(std::process::Stdio::null());
    return observe(&mut command, b"");
}

/// How many fetch runs the shim counted.
fn fetch_runs(count: &Path) -> usize {
    return std::fs::read_to_string(count)
        .unwrap_or_default()
        .trim()
        .parse()
        .unwrap_or(0);
}

/// The two lines Git prints when its update meets a reference another fetch already wrote.
fn the_moved_reference_lines(stage: &Stage) -> Vec<String> {
    return vec![
        format!(
            "error: cannot lock ref '{TOPIC_REF}': is at {} but expected {}",
            stage.new_topic, stage.old_topic
        ),
        format!(
            " ! {}...{} topic -> origin/topic (unable to update local ref)",
            &stage.old_topic[..11],
            &stage.new_topic[..11]
        ),
    ];
}

/// The lines Git prints when another live fetch holds the reference's lock.
fn the_held_lock_lines(stage: &Stage) -> Vec<String> {
    return vec![
        format!(
            "error: cannot lock ref '{TOPIC_REF}': Unable to create '{}/.git/{TOPIC_REF}.lock': File exists.",
            stage.repo.display()
        ),
        String::from(
            "Another git process seems to be running in this repository, or the lock file may be stale",
        ),
    ];
}

/// A fetch that met another fetch's write asks again and ends with Git's own success.
#[test]
fn a_fetch_overtaken_by_another_fetch_asks_again_and_ends_well() {
    let stage: Stage = stage("fetch-overtaken-moved-reference");
    let lines: Vec<String> = the_moved_reference_lines(&stage);
    let count: PathBuf = install_shim(
        &stage,
        &FirstAnswer {
            lines: lines.as_slice(),
            stdout_lines: &[],
            status: 1,
            moves_reference: true,
            always: false,
            numbered: false,
            progress_gate: None,
        },
    );
    let seen: Observed = run_with_shim(&stage, &["fetch", "origin"]);
    let stderr: String = stderr_of(&seen);
    assert_eq!(seen.code, Some(0), "{stderr}");
    assert!(
        !stderr.contains("cannot lock ref"),
        "the successful fetch kept the first attempt's error: {stderr}"
    );
    assert_eq!(fetch_runs(count.as_path()), 2, "{stderr}");
    assert_eq!(
        rev_parse(&stage.fixture, stage.repo.as_path(), TOPIC_REF),
        stage.new_topic,
        "{stderr}"
    );
    assert_eq!(
        rev_parse(
            &stage.fixture,
            stage.repo.as_path(),
            "refs/remotes/origin/later"
        ),
        stage.later,
        "{stderr}"
    );
    remove(&stage.fixture);
}

/// A porcelain fetch is not asked again and keeps Git's own output and status.
#[test]
fn a_porcelain_fetch_is_not_asked_again_and_keeps_gits_own_answer() {
    let stage: Stage = stage("fetch-overtaken-porcelain");
    let lines: Vec<String> = the_moved_reference_lines(&stage);
    let stdout_line: String = format!(
        "! {} {} refs/remotes/origin/topic",
        stage.old_topic, stage.new_topic
    );
    let count: PathBuf = install_shim(
        &stage,
        &FirstAnswer {
            lines: lines.as_slice(),
            stdout_lines: &[stdout_line.clone()],
            status: 1,
            moves_reference: false,
            always: false,
            numbered: false,
            progress_gate: None,
        },
    );
    let seen: Observed = run_with_shim(&stage, &["fetch", "--porcelain", "origin"]);
    let stdout: String = String::from_utf8_lossy(seen.stdout.as_slice()).into_owned();
    let stderr: String = stderr_of(&seen);
    assert_eq!(seen.code, Some(1), "{stderr}");
    assert_eq!(fetch_runs(count.as_path()), 1, "{stderr}");
    assert_eq!(stdout, format!("{stdout_line}\n"), "{stdout}");
    assert_eq!(stderr, format!("{}\n", lines.join("\n")), "{stderr}");
    remove(&stage.fixture);
}

/// A verbose fetch whose first try was overtaken reads only the successful try's report.
#[test]
fn a_verbose_fetch_overtaken_by_another_fetch_prints_only_the_successful_attempt() {
    let stage: Stage = stage("fetch-overtaken-verbose");
    let lines: Vec<String> = the_moved_reference_lines(&stage);
    let count: PathBuf = install_shim(
        &stage,
        &FirstAnswer {
            lines: lines.as_slice(),
            stdout_lines: &[],
            status: 1,
            moves_reference: true,
            always: false,
            numbered: false,
            progress_gate: None,
        },
    );
    let seen: Observed = run_with_shim(&stage, &["fetch", "--verbose", "origin"]);
    let stderr: String = stderr_of(&seen);
    assert_eq!(seen.code, Some(0), "{stderr}");
    assert_eq!(fetch_runs(count.as_path()), 2, "{stderr}");
    assert!(
        stderr.contains("later"),
        "the successful verbose report is there: {stderr}"
    );
    assert!(
        !stderr.contains("cannot lock ref") && !stderr.contains("unable to update local ref"),
        "the first attempt's failure is not printed: {stderr}"
    );
    remove(&stage.fixture);
}

/// A fetch that met another live fetch's reference lock asks again and ends well.
#[test]
fn a_fetch_meeting_another_fetch_s_lock_asks_again_and_ends_well() {
    let stage: Stage = stage("fetch-overtaken-held-lock");
    let lines: Vec<String> = the_held_lock_lines(&stage);
    let count: PathBuf = install_shim(
        &stage,
        &FirstAnswer {
            lines: lines.as_slice(),
            stdout_lines: &[],
            status: 1,
            moves_reference: false,
            always: false,
            numbered: false,
            progress_gate: None,
        },
    );
    let seen: Observed = run_with_shim(&stage, &["fetch", "origin"]);
    let stderr: String = stderr_of(&seen);
    assert_eq!(seen.code, Some(0), "{stderr}");
    assert!(
        !stderr.contains("cannot lock ref"),
        "the successful fetch kept the first attempt's error: {stderr}"
    );
    assert_eq!(fetch_runs(count.as_path()), 2, "{stderr}");
    assert_eq!(
        rev_parse(&stage.fixture, stage.repo.as_path(), TOPIC_REF),
        stage.new_topic,
        "{stderr}"
    );
    remove(&stage.fixture);
}

/// A failure that is not only this race keeps Git's own output,
/// order and status and is not asked again.
#[test]
fn a_fetch_with_another_failure_keeps_gits_own_answer_and_is_not_asked_again() {
    let stage: Stage = stage("fetch-overtaken-mixed-failure");
    let mut lines: Vec<String> = the_moved_reference_lines(&stage);
    lines.push(String::from("fatal: simulated other failure"));
    let count: PathBuf = install_shim(
        &stage,
        &FirstAnswer {
            lines: lines.as_slice(),
            stdout_lines: &[],
            status: 5,
            moves_reference: false,
            always: false,
            numbered: false,
            progress_gate: None,
        },
    );
    let seen: Observed = run_with_shim(&stage, &["fetch", "origin"]);
    let stderr: String = stderr_of(&seen);
    assert_eq!(seen.code, Some(5), "{stderr}");
    assert_eq!(fetch_runs(count.as_path()), 1, "{stderr}");
    assert_eq!(stderr, format!("{}\n", lines.join("\n")), "{stderr}");
    remove(&stage.fixture);
}

/// A fetch that meets the same race every time stops at the automatic push's reconcile bound
/// and keeps the last answer's status and output.
#[test]
fn a_fetch_that_keeps_meeting_the_race_stops_at_the_push_s_bound() {
    let stage: Stage = stage("fetch-overtaken-always");
    let count: PathBuf = install_shim(
        &stage,
        &FirstAnswer {
            lines: &[],
            stdout_lines: &[],
            status: 1,
            moves_reference: false,
            always: true,
            numbered: true,
            progress_gate: None,
        },
    );
    let seen: Observed = run_with_shim(&stage, &["fetch", "origin"]);
    let stderr: String = stderr_of(&seen);
    assert_eq!(
        fetch_runs(count.as_path()),
        usize::try_from(MAX_RECONCILE_ATTEMPTS).expect("the bound fits usize"),
        "{stderr}"
    );
    assert_eq!(
        seen.code,
        Some(i32::try_from(MAX_RECONCILE_ATTEMPTS).expect("the bound fits i32")),
        "{stderr}"
    );
    assert!(
        stderr.contains(format!("refs/remotes/origin/topic-{MAX_RECONCILE_ATTEMPTS}':").as_str()),
        "the last answer is the one printed: {stderr}"
    );
    assert!(
        !stderr.contains("refs/remotes/origin/topic-1':"),
        "an earlier answer is not printed: {stderr}"
    );
    remove(&stage.fixture);
}

/// A stand-in's progress is on the screen before the stand-in ends.
#[test]
fn a_fetch_s_progress_arrives_before_the_child_ends() {
    let stage: Stage = stage("fetch-overtaken-progress");
    let lines: Vec<String> = the_moved_reference_lines(&stage);
    let written: PathBuf = stage.fixture.root.join("progress-written");
    let release: PathBuf = stage.fixture.root.join("progress-release");
    let count: PathBuf = install_shim(
        &stage,
        &FirstAnswer {
            lines: lines.as_slice(),
            stdout_lines: &[],
            status: 1,
            moves_reference: true,
            always: false,
            numbered: false,
            progress_gate: Some((written.as_path(), release.as_path())),
        },
    );
    let error_file_path: PathBuf = stage.fixture.root.join("progress-stderr");
    let error_file: std::fs::File =
        std::fs::File::create(error_file_path.as_path()).expect("stderr file");
    let mut path: OsString = stage.fixture.root.join("bin").into_os_string();
    path.push(":");
    path.push(stage.fixture.root.join("shim"));
    let mut command: Command = bounded_for(
        &stage.fixture,
        stage.fixture.root.join("bin/git").as_path(),
        path.as_os_str(),
        crate::support_program_names_and_time_bound::TIME_BOUND_SECONDS,
    );
    command
        .current_dir(stage.repo.as_path())
        .args(["fetch", "origin"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(error_file));
    let child = spawn_owned(&mut command).expect("the wrapped fetch starts");
    let group: libc::pid_t = libc::pid_t::try_from(child.id()).expect("a pid fits the pid type");
    let started: Instant = Instant::now();
    let mut seen_progress: bool = false;
    while started.elapsed() < Duration::from_secs(30) {
        let text: String = std::fs::read_to_string(error_file_path.as_path()).unwrap_or_default();
        if text.contains("Receiving objects: 1%") {
            seen_progress = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    std::fs::write(release.as_path(), b"").expect("release file");
    let answer = wait_under_bound(child, Some(group), line_bound_of(&command), b"");
    let text: String = std::fs::read_to_string(error_file_path.as_path()).unwrap_or_default();
    assert!(
        seen_progress,
        "the stand-in's progress was not shown before it ended: {text}"
    );
    assert_eq!(answer.status.code(), Some(0), "{text}");
    assert_eq!(fetch_runs(count.as_path()), 2, "{text}");
    assert!(!text.contains("cannot lock ref"), "{text}");
    remove(&stage.fixture);
}

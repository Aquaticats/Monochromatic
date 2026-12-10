//! What:
//!  The fixture a control of the commit whose prepared content was removed stages its loss in,
//!  the two ways such a control takes the content away while the wrapper waits at a phase marker,
//!  and the assertion that the person met the plain failure.
//! Why:
//!  The controls of `binary_service_pruned_tests.rs` read one fixture and one assertion,
//!  and a loss staged one way in one control and another way in the next would make them prove different states.
//!  The controls sit in the file beside this one because one file of both passed the code-line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const staged = case('pruned-staged'); const [seen, removed] = commitPausedIntoAPruningCleanup(staged, 'service-staged'); assertPlainFailure(staged, seen);
//! ```

use super::super::commit::{
    git_text,
    wrapped_commit,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::{
    Fixture,
    FixtureService,
};
use crate::support_fixture_service_start::start_fixture_service;
use crate::support_native_git_command::native_git;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::git;
use git_policy_cli::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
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

/// The longest a control waits for the paused wrapper to arrive,
/// far beyond a healthy run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATIENCE = 60_000; // ms
/// ```
pub(super) const PATIENCE: Duration = Duration::from_secs(60);

/// The commit most controls of this module run:
/// an ordinary commit of the one edited file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PLAIN_COMMIT = ['commit', '--quiet', '-m', 'more', '--', 'a.txt'];
/// ```
pub(super) const THE_PLAIN_COMMIT: &[&str] = &["commit", "--quiet", "-m", "more", "--", "a.txt"];

/// The amend a control of the tree question runs:
/// it embeds the whole tree and names no list of blobs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AN_AMEND = ['commit', '--quiet', '--amend', '-m', 'amended', '--', 'a.txt'];
/// ```
pub(super) const AN_AMEND: &[&str] = &[
    "commit", "--quiet", "--amend", "-m", "amended", "--", "a.txt",
];

/// An editor commit Git builds in the shadow,
/// whose request names the built commit and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_COMMIT_GIT_BUILDS = ['commit', '--quiet', '--', 'a.txt'];
/// ```
pub(super) const A_COMMIT_GIT_BUILDS: &[&str] = &["commit", "--quiet", "--", "a.txt"];

/// A repository with one tracked file and an edit to it that the next commit names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Case = { fixture: Fixture; repo: string; service: FixtureService; blob: string; underTheTree: string; markers: string };
/// ```
pub(super) struct Case {
    /// The fixture every command of the control runs in.
    pub(super) fixture: Fixture,
    /// The repository the commit is made in.
    pub(super) repo: PathBuf,
    /// The commit service the fixture starts,
    /// whose runtime directory the wrapper finds it by.
    pub(super) service: FixtureService,
    /// The name of the blob of the edited file's new content,
    /// which the commit writes and a pruning cleanup would delete.
    pub(super) blob: String,
    /// The name of the blob of a file below a directory,
    /// which no commit of a control changes and a pruning cleanup would delete.
    pub(super) under_the_tree: String,
    /// Where the paused wrapper leaves its markers and waits for its release files.
    pub(super) markers: PathBuf,
}

/// What:
///  The plain `case` below,
///  in the ref store `format` names,
/// with a replace ref where `replace` asks for one.
/// Why:
///  A reftable store and a files store holding a replace ref are the two stores the landing's in-process
///  object reader declines,
///  so the arms that show the declined reader's cost live where each of them stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function caseIn(name: string, format: string[], replace: boolean): Case;
/// ```
pub(super) fn case_in(
    name: &str,
    format: &[&str],
    replace: bool,
) -> Case {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    let mut init: Vec<&str> = vec!["init", "--quiet", "--initial-branch=main"];
    init.extend_from_slice(format);
    git(&fixture, &repo, init.as_slice());
    git(
        &fixture,
        &repo,
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    std::fs::write(repo.join("a.txt"), "base\n").expect("a");
    std::fs::create_dir(repo.join("dir")).expect("directory");
    std::fs::write(repo.join("dir").join("gone.txt"), "gone\n").expect("gone");
    git(&fixture, &repo, &["add", "a.txt", "dir/gone.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=base"]);
    if replace {
        let older: String = git_text(&fixture, &repo, &["rev-parse", "HEAD~1"])
            .trim()
            .to_string();
        let head: String = git_text(&fixture, &repo, &["rev-parse", "HEAD"])
            .trim()
            .to_string();
        git(&fixture, &repo, &["replace", older.as_str(), head.as_str()]);
    }
    // The commit a control makes must not start Git's own detached maintenance, whose pack and lock appear and go
    //  while a control reads the object store.
    git(
        &fixture,
        &repo,
        &["config", "maintenance.autoDetach", "false"],
    );
    std::fs::write(repo.join("a.txt"), "base\nmore\n").expect("edit");
    let blob: String = git_text(&fixture, &repo, &["hash-object", "a.txt"])
        .trim()
        .to_string();
    let under_the_tree: String = git_text(&fixture, &repo, &["rev-parse", "HEAD:dir/gone.txt"])
        .trim()
        .to_string();
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(&markers).expect("markers");
    let service: FixtureService = start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    return Case {
        fixture,
        repo,
        service,
        blob,
        under_the_tree,
        markers,
    };
}

/// The plain case:
/// the files ref store and no replace ref.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const case = (name: string) => caseIn(name, [], false);
/// ```
pub(super) fn case(name: &str) -> Case {
    return case_in(name, &[], false);
}

/// What:
///  Removes the loose file of the commit's blob,
///  as a cleanup of one object would.
/// Why:
///  A blob that a policy never wrote and that a staging Git did itself wrote is a loose file,
///  and removing that file is all such a control's loss needs;
/// a packed or absent object is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeBlob(repo: string, blob: string) { try { unlinkSync(join(repo, '.git/objects', blob.slice(0,2), blob.slice(2))); } catch {} }
/// ```
fn remove_blob(
    repo: &Path,
    blob: &str,
) {
    let _removed =
        std::fs::remove_file(repo.join(".git/objects").join(&blob[..2]).join(&blob[2..]));
}

/// What:
///  Whether the wrapper has arrived at `phase` for the `number`th time,
///  waiting no longer than `PATIENCE`.
/// Why:
///  A control's answering thread waits for the instant it stages its loss at,
///  and the wrapper may finish before a later arrival:
///  a commit that landed needs no further answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWrapperArrived(markers: string, phase: string, number: number): boolean;
/// ```
fn the_wrapper_arrived(
    markers: &Path,
    phase: &str,
    number: usize,
) -> bool {
    let reached: PathBuf = markers.join(format!("{phase}-{number}.reached"));
    let began: Instant = Instant::now();
    while !reached.exists() {
        if began.elapsed() > PATIENCE || markers.join("finished").exists() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    return true;
}

/// What:
///  Writes the release file that ends the wrapper's pause at `phase` for the `number`th time.
/// Why:
///  A marker written before the loss is made would release the wrapper too early,
///  so every control writes it once its own write is done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function releaseTheWrapper(markers: string, phase: string, number: number) { writeFileSync(join(markers, `${phase}-${number}.release`), ''); }
/// ```
fn release_the_wrapper(
    markers: &Path,
    phase: &str,
    number: usize,
) {
    std::fs::write(markers.join(format!("{phase}-{number}.release")), "").expect("release");
}

/// What:
///  Answers the paused wrapper at `phase` for each of `occurrences` times in turn,
///  on a thread of its own,
/// removing the loose file of `doomed`'s object where `remove` asks for that arrival.
/// Why:
///  A control that holds nothing of the fixture in its thread takes the one loss an absent or policy-written object
///  needs,
///  and the thread outlives the call that started it so the wrapper's own run holds the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerPhase(c: Case, phase: string, occurrences: number, remove: (n: number) => boolean, doomed: (c: Case) => string): Promise<boolean[]>;
/// ```
pub(super) fn answer_phase(
    case: &Case,
    phase: &'static str,
    occurrences: usize,
    remove: fn(usize) -> bool,
    doomed: fn(&Case) -> String,
) -> std::thread::JoinHandle<Vec<bool>> {
    let markers: PathBuf = case.markers.clone();
    let repo: PathBuf = case.repo.clone();
    let name: String = doomed(case);
    return std::thread::spawn(move || {
        let mut removed: Vec<bool> = Vec::new();
        for number in 1..=occurrences {
            if !the_wrapper_arrived(markers.as_path(), phase, number) {
                return removed;
            }
            let blot_out: bool = remove(number);
            if blot_out {
                remove_blob(repo.as_path(), name.as_str());
            }
            removed.push(blot_out);
            release_the_wrapper(markers.as_path(), phase, number);
        }
        return removed;
    });
}

/// What:
///  Removes every object no reference names from the repository,
///  as `git gc --prune=now` does.
/// Why:
///  This is the cleanup `SPEC.md`'s "Private preparation" names:
///  the objects a commit prepares are unreferenced until the branch moves,
///  so a pruning cleanup takes them,
///  and a later write cannot bring them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pruneEverythingNoReferenceNames = (c: Case) => run('git', ['gc', '--prune=now'], { cwd: c.repo, env: hermetic(c.fixture) });
/// ```
fn prune_everything_no_reference_names(case: &Case) {
    git(&case.fixture, &case.repo, &["gc", "--prune=now"]);
}

/// What:
///  Answers the wrapper paused at `phase` by removing every object no reference names,
///  for each of `occurrences` arrivals,
///  on a thread that borrows the fixture.
/// Why:
///  The preparation writes the blob of the content it captured into a pack before it reaches this phase,
///  so a removal that names one loose file would take nothing:
///  the cleanup has to be the repository's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerPhaseIntoAPruningCleanup(c: Case, phase: string, occurrences: number): boolean[];
/// ```
fn answer_phase_into_a_pruning_cleanup(
    case: &Case,
    phase: &str,
    occurrences: usize,
) -> Vec<bool> {
    let mut removed: Vec<bool> = Vec::new();
    for number in 1..=occurrences {
        if !the_wrapper_arrived(case.markers.as_path(), phase, number) {
            return removed;
        }
        prune_everything_no_reference_names(case);
        removed.push(true);
        release_the_wrapper(case.markers.as_path(), phase, number);
    }
    return removed;
}

/// What:
///  Runs the commit of `arguments` with the wrapper paused at `phase`,
///  and returns what the caller saw.
/// Why:
///  The pause is what lets a control take the content away between two steps of one commit,
///  and the marker file that says the command ended is what releases an answering thread that waits for an arrival
///  the commit never makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheWrapperPaused(c: Case, phase: string, arguments: string[]): Observed { ... }
/// ```
fn run_the_wrapper_paused(
    case: &Case,
    phase: &str,
    arguments: &[&str],
) -> Observed {
    let mut command: Command = wrapped_commit(&case.fixture, &case.repo, arguments);
    command.env("XDG_RUNTIME_DIR", &case.service.runtime);
    command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("{phase}:pause:{}", case.markers.display()),
    );
    let seen: Observed = observe(&mut command, b"");
    std::fs::write(case.markers.join("finished"), "").expect("finished");
    return seen;
}

/// What:
///  Runs the commit of `arguments` with the wrapper paused at `phase`,
///  answered by a thread the caller started,
///  and returns what the caller saw and which arrivals took the content.
/// Why:
///  A control that takes one loose file needs nothing of the fixture on its answering thread,
///  so that thread is the caller's to start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function commitPaused(c: Case, phase: string, args: string[], answer: Promise<boolean[]>): [Observed, boolean[]];
/// ```
pub(super) fn commit_paused(
    case: &Case,
    phase: &str,
    arguments: &[&str],
    answer: std::thread::JoinHandle<Vec<bool>>,
) -> (Observed, Vec<bool>) {
    let seen: Observed = run_the_wrapper_paused(case, phase, arguments);
    let removed: Vec<bool> = answer.join().expect("the answering thread");
    return (seen, removed);
}

/// What:
///  Runs the plain commit with the wrapper paused at `phase`,
///  answered by a pruning cleanup that runs while it waits,
///  and returns what the caller saw and which arrivals took the content.
/// Why:
///  A cleanup needs the fixture its Git runs in,
///  so the answering thread borrows it and ends with this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function commitPausedIntoAPruningCleanup(c: Case, phase: string): [Observed, boolean[]];
/// ```
pub(super) fn commit_paused_into_a_pruning_cleanup(
    case: &Case,
    phase: &str,
) -> (Observed, Vec<bool>) {
    return std::thread::scope(|scope| {
        let answering = scope.spawn(|| {
            return answer_phase_into_a_pruning_cleanup(case, phase, 2);
        });
        let seen: Observed = run_the_wrapper_paused(case, phase, THE_PLAIN_COMMIT);
        let removed: Vec<bool> = answering.join().expect("the answering thread");
        return (seen, removed);
    });
}

/// What:
///  Whether the repository's object store still holds the named object,
///  asked of Git,
/// which answers for a packed object as well as for a loose file.
/// Why:
///  A control's premise is that the content the commit prepared is gone when the landing meets it,
///  and a removal that names only the loose file stages no loss where the preparation wrote the object into a pack:
///  the landing then meets content that is there,
///  and lands the commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contentIsStored = (c: Case, name: string) => run('git', ['cat-file', '-e', name], { cwd: c.repo }).status === 0;
/// ```
pub(super) fn content_is_stored(
    case: &Case,
    name: &str,
) -> bool {
    let asked: Output = native_git(
        &case.fixture,
        case.repo.as_path(),
        &["cat-file", "-e", name],
    );
    return asked.status.success();
}

fn stderr_text(seen: &Observed) -> String {
    return String::from_utf8_lossy(seen.stderr.as_slice()).into_owned();
}

/// The branch tip's subject,
/// which says whether the commit landed.
fn tip_subject(case: &Case) -> String {
    return git_text(&case.fixture, &case.repo, &["log", "-1", "--format=%s"])
        .trim()
        .to_string();
}

/// The crash reports a failed import leaves in the Git directory,
/// which a failure that says what happened never leaves.
fn crash_reports(case: &Case) -> Vec<String> {
    return std::fs::read_dir(case.repo.join(".git"))
        .expect("git dir")
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().into_owned();
        })
        .filter(|name| {
            return name.contains("crash");
        })
        .collect();
}

/// What a person must be able to read when the content stays gone:
/// no machine event,
/// no internal failure,
/// and no crash report left behind.
/// Why:
///  A crash report is what an import that died on a missing blob leaves,
///  and the person who meets the plain words must not find one either.
pub(super) fn assert_plain_failure(
    case: &Case,
    seen: &Observed,
) {
    assert_eq!(
        crash_reports(case),
        Vec::<String>::new(),
        "the failed import left its crash report behind"
    );
    let all: String = stderr_text(seen);
    // The phase marker a test arms logs its own warning lines; they are not part of what the wrapper tells the person.
    let text: String = all
        .lines()
        .filter(|line| {
            return !line.starts_with("[warn] ");
        })
        .collect::<Vec<&str>>()
        .join("\n");
    assert_eq!(seen.code, Some(1), "{text}");
    assert_eq!(
        text.trim_end(),
        render(&ClientFailure::ContentPruned),
        "{text}"
    );
    for leaked in ["schemaVersion", "engine-failure", "{\""] {
        assert!(
            !text.contains(leaked),
            "{leaked} reached the person: {text}"
        );
    }
    assert!(
        text.contains("--prune=now") && text.contains("Nothing in the repository changed"),
        "{text}"
    );
    assert_eq!(
        tip_subject(case),
        "base",
        "a failed commit changed the branch"
    );
    assert_eq!(
        std::fs::read_to_string(case.repo.join("a.txt")).expect("a"),
        "base\nmore\n",
        "the person's edit is intact"
    );
}

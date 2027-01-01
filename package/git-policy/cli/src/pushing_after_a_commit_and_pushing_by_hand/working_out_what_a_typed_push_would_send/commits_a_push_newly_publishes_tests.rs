//! Controls for the manual-push published set and range against real repositories.
//! The corpus is `package/git-policy/cli/src/policy-engine/manual-push-scope.unit.test.ts`,
//! deleted on 2026-10-13 in `642b6d72cb` with the TypeScript wrapper,
//! so `git show 642b6d72cb^` holds it.
//! The cases that apply to commit pushes are reproduced here (tag,
//! tree and blob targets are not ported and fail closed).

use super::*;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::{
    CandidateRequest,
    PushedScope,
    prepare_candidates,
};
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::manual_push_range_published_tips::*;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::one_pushed_ref_and_query_limits::PushUpdate;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::one_pushed_ref_and_query_limits::{
    InputWriteEnd,
    ManualPushRangeError,
    run_git_bytes,
    write_within,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};
/// How long a query waits for what its writer reports.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query_input::WRITER_SETTLE_CEILING;
use std::time::Duration;
use std::time::Instant;

/// Environment of every Git child of these fixtures.
fn fixture_environment() -> Vec<(OsString, OsString)> {
    let mut environment: Vec<(OsString, OsString)> = [
        ("PATH", "/usr/bin:/bin"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ("GIT_AUTHOR_NAME", "Fixture"),
        ("GIT_AUTHOR_EMAIL", "fixture@example.invalid"),
        ("GIT_COMMITTER_NAME", "Fixture"),
        ("GIT_COMMITTER_EMAIL", "fixture@example.invalid"),
    ]
    .iter()
    .map(|(name, value)| {
        return (OsString::from(name), OsString::from(value));
    })
    .collect();
    // The per-user scratch directory of the child runners is made under a home beside the fixtures.
    environment.extend(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::scratch_environment());
    return environment;
}

/// Coordinator Git for a fixture repository.
fn git_for(root: &Path) -> PushGit {
    return PushGit {
        global_prefix: Vec::new(),
        real_git: PathBuf::from("/usr/bin/git"),
        cwd: root.to_path_buf(),
        environment: fixture_environment(),
        lfs: false,
    };
}

/// The commit `HEAD` names.
fn head_of(root: &Path) -> String {
    return String::from_utf8_lossy(&git(root, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_owned();
}

/// A repository with a commit on `main` and a bare origin that has it published.
fn published_repository(name: &str) -> (PathBuf, String) {
    let root = fixture(name);
    let origin = root.join("origin.git");
    let repo = root.join("repo");
    git(
        &root,
        &["init", "--quiet", "--bare", origin.to_str().expect("utf-8")],
    );
    std::fs::create_dir_all(&repo).expect("repo");
    git(&repo, &["init", "--quiet", "--initial-branch=main"]);
    git(&repo, &["config", "user.email", "cli-git@example.invalid"]);
    git(
        &repo,
        &[
            "config",
            "user.name",
            "monochromatic-git-policy-cli fixture",
        ],
    );
    git(
        &repo,
        &["commit", "--quiet", "--allow-empty", "--message=base"],
    );
    git(
        &repo,
        &["remote", "add", "origin", origin.to_str().expect("utf-8")],
    );
    git(
        &repo,
        &["push", "--quiet", "origin", "HEAD:refs/heads/main"],
    );
    let base = head_of(&repo);
    return (repo, base);
}

/// An update to `origin`'s `main` from `local` over `prior`.
fn update(
    local: Option<&str>,
    prior: Option<&str>,
) -> PushUpdate {
    return PushUpdate {
        local_ref: String::from("refs/heads/main"),
        local_oid: local.map(str::to_owned),
        remote_oid: prior.map(str::to_owned),
        remote_name: "origin".to_owned(),
        remote_ref: "refs/heads/main".to_owned(),
    };
}

/// Object names are peeled only when Git has them locally and they are commits.
#[test]
fn only_locally_present_commits_are_peeled() {
    let (repo, base) = published_repository("mp-range-peel");
    let missing = "f".repeat(40);
    let peeled = peel_commits(&git_for(&repo), &[base.clone(), missing.clone()]).expect("peels");
    assert_eq!(peeled.get(&base), Some(&base));
    assert!(!peeled.contains_key(&missing));
    remove(repo.parent().expect("root"));
}

/// Tracking refs count only in their own remote's namespace,
/// matched literally.
#[test]
fn tracking_refs_are_matched_per_remote_literally() {
    let (repo, base) = published_repository("mp-range-tracking");
    git(&repo, &["update-ref", "refs/remotes/origin/main", &base]);
    git(&repo, &["update-ref", "refs/remotes/other/main", &base]);
    let tracked = tracking_commits(&git_for(&repo), &["origin".to_owned(), "ori*".to_owned()])
        .expect("lists");
    assert_eq!(tracked.get("origin"), Some(&vec![base.clone()]));
    assert_eq!(tracked.get("ori*"), Some(&Vec::new()));
    remove(repo.parent().expect("root"));
}

/// A prior destination value joins the published tips when it is a locally present commit.
#[test]
fn prior_destination_values_join_the_published_tips() {
    let (repo, base) = published_repository("mp-range-prior");
    let mut prior: BTreeMap<String, String> = BTreeMap::new();
    prior.insert(base.clone(), base.clone());
    let tracking: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let tips = published_tips(&[update(Some(&base), Some(&base))], &prior, &tracking);
    assert_eq!(tips.get("origin"), Some(&vec![base.clone()]));
    remove(repo.parent().expect("root"));
}

/// What:
///  Collecting the published tips looks at one collected name per update.
/// Why:
///  `AGENTS.md` `RG2`:
///  the updates of one push have no cap,
///  and asking the accumulated list whether it already holds each prior commit is quadratic in that list,
///  which an input of distinct prior commits reaches.
///  The seam counts the collected names a question looked at,
///  which is one per update when a set answers and every earlier name when a scan does
///  (`foundation/collected_elements_looked_at_tests.rs` proves the count separates the two).
#[test]
fn collecting_the_published_tips_looks_at_each_name_once() {
    let count: usize = 4096;
    let mut prior: BTreeMap<String, String> = BTreeMap::new();
    let mut updates: Vec<PushUpdate> = Vec::new();
    let mut expected: Vec<String> = Vec::new();
    for number in 0..count {
        // Each update names a different prior value, and each prior value is a different commit.
        let prior_value: String = format!("{number:040x}");
        let commit: String = format!("{:040x}", number + count);
        prior.insert(prior_value.clone(), commit.clone());
        updates.push(update(Some(&commit), Some(&prior_value)));
        expected.push(commit);
    }
    let tracking: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let before: u64 = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::collected_elements_looked_at::looked_at();
    let tips: BTreeMap<String, Vec<String>> = published_tips(updates.as_slice(), &prior, &tracking);
    let looked: u64 = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::collected_elements_looked_at::looked_at() - before;
    assert_eq!(
        tips.get("origin"),
        Some(&expected),
        "every distinct prior commit once, in the order the updates came"
    );
    assert_eq!(
        looked,
        updates.len() as u64,
        "{looked} collected names looked at for {} updates; one per update is linear",
        updates.len()
    );
}

/// A commit whose base is published scans only the commits the remote lacks.
#[test]
fn a_known_base_scans_only_the_new_commits() {
    let (repo, base) = published_repository("mp-range-new");
    git(
        &repo,
        &["commit", "--quiet", "--allow-empty", "--message=one"],
    );
    let one = head_of(&repo);
    git(
        &repo,
        &["commit", "--quiet", "--allow-empty", "--message=two"],
    );
    let two = head_of(&repo);
    let scope = update_scope(
        &git_for(&repo),
        &update(Some(&two), Some(&base)),
        std::slice::from_ref(&base),
    )
    .expect("scopes");
    assert_eq!(scope, UpdateScope::Commits(vec![two.clone(), one.clone()]));
    remove(repo.parent().expect("root"));
}

/// With no published base,
/// the pushed tip's whole tree is the scope.
#[test]
fn an_unknown_base_scans_the_final_tree() {
    let (repo, _base) = published_repository("mp-range-final");
    git(
        &repo,
        &["commit", "--quiet", "--allow-empty", "--message=one"],
    );
    let tip = head_of(&repo);
    let scope = update_scope(&git_for(&repo), &update(Some(&tip), None), &[]).expect("scopes");
    assert_eq!(scope, UpdateScope::FinalTree(tip.clone()));
    remove(repo.parent().expect("root"));
}

/// A deletion publishes nothing and has no scope.
#[test]
fn a_deletion_has_no_scope() {
    let (repo, base) = published_repository("mp-range-delete");
    let scope = update_scope(
        &git_for(&repo),
        &update(None, Some(&base)),
        std::slice::from_ref(&base),
    )
    .expect("scopes");
    assert_eq!(scope, UpdateScope::None);
    remove(repo.parent().expect("root"));
}

/// A pushed object that is not a commit fails closed,
/// never an empty scope.
#[test]
fn a_non_commit_target_fails_closed() {
    let (repo, _base) = published_repository("mp-range-tree");
    let tree = String::from_utf8_lossy(&git(&repo, &["rev-parse", "HEAD^{tree}"]).stdout)
        .trim()
        .to_owned();
    let error = update_scope(&git_for(&repo), &update(Some(&tree), None), &[])
        .expect_err("a tree is not a commit");
    assert_eq!(error.cause, ManualPushCause::UnsupportedObject, "{error}");
    remove(repo.parent().expect("root"));
}

/// The pushed scope lists each new commit's own delta and each tip tree's blobs,
/// with no staged state.
#[test]
fn the_pushed_scope_lists_commit_deltas_and_tree_blobs() {
    let (repo, base) = published_repository("mp-range-candidates");
    git(
        &repo,
        &["commit", "--quiet", "--allow-empty", "--message=empty"],
    );
    std::fs::write(repo.join("pushed.txt"), "pushed content\n").expect("pushed file");
    git(&repo, &["add", "pushed.txt"]);
    git(&repo, &["commit", "--quiet", "-m", "pushed"]);
    let tip = head_of(&repo);
    let real_git = PathBuf::from("/usr/bin/git");
    let prefix: Vec<OsString> = vec![OsString::from("-C"), repo.as_os_str().to_os_string()];
    let overlay = fixture_environment();
    let commit_scope = PushedScope {
        commits: vec![
            crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::parse_object_id(tip.as_bytes())
                .expect("object name"),
        ],
        trees: Vec::new(),
    };
    let prepared = prepare_candidates(
        &real_git,
        &prefix,
        &overlay,
        &CandidateRequest::Pushed(commit_scope),
    )
    .expect("commit candidates");
    let paths: Vec<String> = prepared
        .version
        .candidates()
        .iter()
        .map(|candidate| {
            return String::from_utf8_lossy(&candidate.path).into_owned();
        })
        .collect();
    assert_eq!(paths, vec!["pushed.txt".to_owned()], "{paths:?}");
    let tree_scope = PushedScope {
        commits: Vec::new(),
        trees: vec![
            crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::parse_object_id(tip.as_bytes())
                .expect("object name"),
        ],
    };
    let whole = prepare_candidates(
        &real_git,
        &prefix,
        &overlay,
        &CandidateRequest::Pushed(tree_scope),
    )
    .expect("tree candidates");
    let mut all: Vec<String> = whole
        .version
        .candidates()
        .iter()
        .map(|candidate| {
            return String::from_utf8_lossy(&candidate.path).into_owned();
        })
        .collect();
    all.sort();
    assert_eq!(all, vec!["pushed.txt".to_owned()], "{all:?}");
    assert!(!base.is_empty());
    remove(repo.parent().expect("root"));
}

/// The range error prints as its diagnostic,
/// so a refused push names the failed query.
#[test]
fn the_range_error_displays_its_message() {
    let error = ManualPushRangeError {
        message: String::from("the range query failed"),
        cause: ManualPushCause::SelfExplained,
    };
    assert_eq!(error.to_string(), "the range query failed");
}

/// What:
///  A request list larger than a pipe is written while the answers are read,
/// so the query returns.
/// Why:
///   Git reads its requests and answers in one loop.
/// The wrapper wrote the whole list before it read anything,
/// so a reply pipe that filled stopped Git reading the list,
/// and the write waited for the reply for good
/// (`doc/planning/cli-git-process-and-child-lifetime-route-findings-on-main.md`,
/// finding 9).
/// The stand-in fills its reply pipe and only then reads its requests,
/// which is what a Git answering a large batch does;
/// the list is larger than a pipe,
/// and the wait is bounded,
/// so a deadlock is reported rather than hanging the run.
#[test]
fn a_request_list_larger_than_a_pipe_is_written_while_the_answers_are_read() {
    let root: PathBuf = fixture("manual-push-range-pipes");
    let program: PathBuf = root.join("stand-in-git");
    // The stand-in answers more than a pipe holds before it reads a request; it then reads the whole list and answers once. The
    //  read is bounded by a count larger than the list, so the stand-in ends by itself whatever happens: a control that killed it
    //  by a number it read from a file would kill an unrelated process once the stand-in had been reaped and its number reused.
    std::fs::write(
        &program,
        "#!/bin/sh\nprintf '%300000s' ''\nhead -c 200000 > /dev/null\nprintf 'answered\\n'\n",
    )
    .expect("the stand-in");
    let mut mode = std::fs::metadata(&program)
        .expect("the stand-in's metadata")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&program, mode).expect("the stand-in runs");
    let git: PushGit = PushGit {
        global_prefix: Vec::new(),
        real_git: program.clone(),
        cwd: root.clone(),
        environment: fixture_environment(),
        lfs: false,
    };
    // One line per destination, far more than a pipe of 64 KiB holds.
    let requests: String =
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\n".repeat(2000);
    let (sender, receiver) = std::sync::mpsc::channel::<Result<Vec<u8>, ManualPushRangeError>>();
    // The query runs on a thread of its own, so a deadlock is reported by this control rather than hanging it.
    let querying = {
        let for_the_query: PushGit = git.clone();
        let list: String = requests;
        std::thread::Builder::new()
            .name(String::from("manual-push-range-control"))
            .spawn(move || {
                let arguments: Vec<OsString> = ["cat-file", "--batch-check"]
                    .iter()
                    .map(OsString::from)
                    .collect();
                let _abandoned = sender.send(run_git_bytes(
                    &for_the_query,
                    arguments.as_slice(),
                    Some(list.as_str()),
                ));
            })
            .expect("the control's thread")
    };
    let answer: Result<Result<Vec<u8>, ManualPushRangeError>, std::sync::mpsc::RecvTimeoutError> =
        receiver.recv_timeout(Duration::from_secs(20));
    remove(root.as_path());
    // The answer is asserted before the join: the thread sends it and then ends, so the join is bounded once it arrived, while a
    //  query that never answered is reported here instead of hanging the run.
    let returned = answer.expect("the query returned; a full request pipe deadlocked it");
    let _joined = querying.join();
    let bytes: Vec<u8> = returned.expect("the query answers");
    // The stand-in's answer is what it wrote before it read the list, and the line it wrote after it.
    assert_eq!(
        bytes.len(),
        300_000 + "answered\n".len(),
        "the query read every byte the stand-in wrote"
    );
    assert!(
        bytes.ends_with(b"answered\n"),
        "the query read the answer that came after the request list: {} bytes",
        bytes.len()
    );
}

/// What:
///  A query whose request list a program holds without reading it is not waited for,
/// and its partial answer is not returned as an answer.
/// Why:
///  The request list goes in from a thread of its own;
/// a helper that inherited the query's input and never reads it keeps
///  that thread in its write for as long as it lives,
/// so waiting for the write after the answer arrived would outlast `RANGE_QUERY_CEILING`.
/// What Git answered covers only the part of the list that went in,
/// so the query fails and says the list was cut short (the fourth review's finding 7),
/// rather than answering with the replies to part of it.
/// The helper ends by itself (`sleep 8`),
/// so the control kills nothing.
#[test]
fn a_query_whose_request_list_a_program_holds_is_not_answered() {
    let root: PathBuf = fixture("manual-push-range-held-input");
    let program: PathBuf = root.join("stand-in-git");
    // The helper holds a copy of the query's input and reads none of it. A plain background job of a non-interactive shell
    //  gets `/dev/null` as its input (measured: writing 200 KB to one returned at once, and to this form after the helper's
    //  three seconds), so the input is duplicated to another number first and the helper takes that copy.
    std::fs::write(
        &program,
        "#!/bin/sh\nexec 9<&0\nsleep 8 <&9 9<&- >/dev/null 2>&1 &\nprintf 'answered\\n'\n",
    )
    .expect("the stand-in");
    let mut mode = std::fs::metadata(&program)
        .expect("the stand-in's metadata")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&program, mode).expect("the stand-in runs");
    let git: PushGit = PushGit {
        global_prefix: Vec::new(),
        real_git: program.clone(),
        cwd: root.clone(),
        environment: fixture_environment(),
        lfs: false,
    };
    let requests: String = "0123456789abcdef\n".repeat(8000);
    let arguments: Vec<OsString> = ["cat-file", "--batch-check"]
        .iter()
        .map(OsString::from)
        .collect();
    let (sender, receiver) = std::sync::mpsc::channel::<Result<Vec<u8>, ManualPushRangeError>>();
    let querying = {
        let for_the_query: PushGit = git.clone();
        let list: String = requests;
        std::thread::Builder::new()
            .name(String::from("manual-push-held-input-control"))
            .spawn(move || {
                let _abandoned = sender.send(run_git_bytes(
                    &for_the_query,
                    arguments.as_slice(),
                    Some(list.as_str()),
                ));
            })
            .expect("the control's thread")
    };
    let began: Instant = Instant::now();
    let answer: Result<Result<Vec<u8>, ManualPushRangeError>, std::sync::mpsc::RecvTimeoutError> =
        receiver.recv_timeout(Duration::from_secs(15));
    let waited: Duration = began.elapsed();
    remove(root.as_path());
    let returned: Result<Vec<u8>, ManualPushRangeError> =
        answer.expect("the query returned; a helper that never reads its input held it up");
    let _joined = querying.join();
    let failure: ManualPushRangeError =
        returned.expect_err("a list that was cut short is not this query's answer");
    assert!(
        failure
            .message
            .contains("request list this command wrote was cut short"),
        "{}",
        failure.message
    );
    assert!(
        waited < Duration::from_secs(3),
        "the answer was held up for {waited:?} by a helper that never reads the input"
    );
}

/// What:
///  No control of this module signals a process by a number,
/// and none reads a process number from a file in order to signal it.
/// Why:
///  A number names a process only until that process is reaped,
/// and a control that ended a stand-in by the number the stand-in wrote to a file
///  killed whatever process held that number by then;
/// that cleanup ran on the successful path of the control as well,
///  not only when a stand-in stayed blocked.
/// The stand-ins end by themselves instead:
/// a bounded read,
/// a bounded `sleep`.
#[test]
fn no_control_of_the_range_signals_a_process_by_its_number() {
    let code: String = include_str!("commits_a_push_newly_publishes_tests.rs")
        .lines()
        .filter(|line| {
            return !line.trim_start().starts_with("//");
        })
        .collect::<Vec<&str>>()
        .join("\n");
    // The needle is built at run time, so this control's own text does not contain it.
    let kill: String = format!("libc::{}", "kill");
    let recorded: String = format!("pid{}", "file");
    assert!(
        !code.contains(kill.as_str()),
        "a control of the range still signals a process by its number"
    );
    assert!(
        !code.contains(recorded.as_str()),
        "a control of the range still reads a process number to signal it"
    );
}

/// What:
///  A command that closes its input and exits zero did not read the whole list,
///  so the query is refused with how much of the list it took.
/// Why:
///  A status zero after a prefix of a batch list would send or skip objects by half a list.
#[test]
fn a_request_list_a_command_closes_its_input_early_and_answers_zero_is_refused() {
    let root: PathBuf = fixture("manual-push-range-input-closed-zero");
    let program: PathBuf = root.join("stand-in-git");
    std::fs::write(
        &program,
        "#!/bin/sh\nhead -c 10 > /dev/null\nexec 0<&-\necho answer\nexit 0\n",
    )
    .expect("the stand-in");
    let mut mode = std::fs::metadata(&program)
        .expect("the stand-in's metadata")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&program, mode).expect("the stand-in runs");
    let git: PushGit = PushGit {
        global_prefix: Vec::new(),
        real_git: program.clone(),
        cwd: root.clone(),
        environment: fixture_environment(),
        lfs: false,
    };
    let requests: String = "0123456789abcdef\\n".repeat(16000);
    let arguments: Vec<OsString> = ["cat-file", "--batch-check"]
        .iter()
        .map(OsString::from)
        .collect();
    let failure: ManualPushRangeError =
        run_git_bytes(&git, arguments.as_slice(), Some(requests.as_str())).expect_err(
            "a status zero after closing its input early is not the whole list's answer",
        );
    remove(root.as_path());
    assert!(
        failure
            .message
            .contains("ended without reading the whole list"),
        "the sentence names the list it did not read: {}",
        failure.message
    );
    assert!(
        !failure.message.contains("deadline"),
        "no deadline ran out, so none is named: {}",
        failure.message
    );
    assert!(
        failure.message.contains("bytes"),
        "the sentence says how many bytes it took: {}",
        failure.message
    );
}

/// What:
///  A command that closes its input and ends with its own refusal answers with its status and words,
///  and the broken pipe is only noted.
/// Why:
///  A refusal such as `fatal: cannot lock ref` arrives before any byte of a long list is read;
///  the caller must read the command's own words rather than a sentence about a cut request list.
#[test]
fn a_request_list_a_command_closes_its_input_for_answers_with_its_own_words() {
    let root: PathBuf = fixture("manual-push-range-input-closed");
    let program: PathBuf = root.join("stand-in-git");
    std::fs::write(
        &program,
        "#!/bin/sh\nexec 0<&-\nprintf '%s\\n' 'fatal: cannot lock ref: the stand-in refuses every input' >&2\nexit 1\n",
    )
    .expect("the stand-in");
    let mut mode = std::fs::metadata(&program)
        .expect("the stand-in's metadata")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
    std::fs::set_permissions(&program, mode).expect("the stand-in runs");
    let git: PushGit = PushGit {
        global_prefix: Vec::new(),
        real_git: program.clone(),
        cwd: root.clone(),
        environment: fixture_environment(),
        lfs: false,
    };
    let requests: String = "0123456789abcdef\\n".repeat(16000);
    let arguments: Vec<OsString> = ["cat-file", "--batch-check"]
        .iter()
        .map(OsString::from)
        .collect();
    let failure: ManualPushRangeError =
        run_git_bytes(&git, arguments.as_slice(), Some(requests.as_str())).expect_err(
            "the command refused the request, so its own words and status are the error",
        );
    remove(root.as_path());
    assert!(
        failure.message.contains("cannot lock ref"),
        "the command's own words are kept: {}",
        failure.message
    );
    assert!(
        !failure.message.contains("cut short"),
        "the broken pipe is only noted, not the reason: {}",
        failure.message
    );
}

/// What:
///  A write whose reader never reads ends at its own deadline,
/// and says that not all of it went.
/// Why:
///  The request list of a batch query goes in on a thread of its own,
/// and a program the query started can hold the read end of that input without ever reading it:
/// one `write_all` then outlived the query by as long as that program lived,
/// and the handle was dropped with the write still blocked in the kernel.
/// The deadline is the query's own ceiling,
/// so the thread ends with the query it serves.
/// The write runs on a thread of its own and is taken with a deadline,
/// so a write that never ends is reported here rather than hanging the run.
#[test]
fn a_write_no_one_reads_ends_at_its_deadline() {
    let (reading, mut writing) = std::io::pipe().expect("a pipe");
    let (sender, receiver) = std::sync::mpsc::channel::<InputWriteEnd>();
    let began: Instant = Instant::now();
    let writing_thread = std::thread::Builder::new()
        .name(String::from("manual-push-write-control"))
        .spawn(move || {
            let _abandoned = sender.send(write_within(
                &mut writing,
                &[b'x'; 1_000_000],
                Duration::from_millis(200),
            ));
        })
        .expect("the control's thread");
    let answer: Result<InputWriteEnd, std::sync::mpsc::RecvTimeoutError> =
        receiver.recv_timeout(Duration::from_secs(5));
    let waited: Duration = began.elapsed();
    // Closing the read end releases the write whatever happened, so the control leaves nothing blocked behind it.
    drop(reading);
    let _joined = writing_thread.join();
    let ended: InputWriteEnd =
        answer.expect("the write returned; a write nothing read blocked for good");
    assert_ne!(
        ended,
        InputWriteEnd::All,
        "a write nothing read was reported as complete"
    );
    assert!(
        waited < Duration::from_secs(3),
        "the write outlasted its deadline by {waited:?}"
    );
}

/// What:
///  A query with no request list does not wait for the report of a writer it never started.
/// Why:
///  A typed push asks several such queries,
///  and each one waited the whole settling time of a writer.
///  The fastest of a few runs is judged:
///  the wait would lengthen every run,
///  while a busy machine lengthens only some.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Math.min(...durations)).toBeLessThan(WRITER_SETTLE_CEILING);
/// ```
#[test]
fn a_query_without_a_request_list_waits_for_no_writer() {
    let root: PathBuf = fixture("manual-push-no-input-no-wait");
    git(root.as_path(), &["init", "--quiet"]);
    let context: PushGit = git_for(root.as_path());
    let arguments: Vec<OsString> = vec![OsString::from("rev-parse"), OsString::from("--git-dir")];
    let mut fastest: Duration = Duration::MAX;
    for _run in 0..5 {
        let began: Instant = Instant::now();
        run_git_bytes(&context, arguments.as_slice(), None).expect("Git names its directory");
        fastest = fastest.min(began.elapsed());
    }
    remove(root.as_path());
    assert!(
        fastest < WRITER_SETTLE_CEILING,
        "the fastest of the runs still took {fastest:?}"
    );
}

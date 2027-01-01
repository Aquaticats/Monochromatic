//! Controls for finding the pointers a push introduces,
//! against repositories built by real Git.

use super::*;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::from_hex;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use std::path::{
    Path,
    PathBuf,
};

/// The object name that the `n`-th fixture pointer names:
/// 64 hexadecimal digits.
fn oid(n: u8) -> String {
    return format!("{n:02x}").repeat(32);
}

/// The text of a pointer file for the `n`-th fixture object.
fn pointer(n: u8) -> String {
    return format!(
        "version https://git-lfs.github.com/spec/v1\noid sha256:{}\nsize {}\n",
        oid(n),
        100 + u32::from(n)
    );
}

/// Write `files` (path,
/// text) into the repository and commit them;
/// the commit's name.
fn commit(
    repo: &Path,
    files: &[(&str, &str)],
    message: &str,
) -> String {
    for (path, text) in files {
        let target: PathBuf = repo.join(path);
        std::fs::create_dir_all(target.parent().expect("a parent")).expect("directories");
        std::fs::write(target, text).expect("file");
    }
    git(repo, &["add", "--all"]);
    git(
        repo,
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            &format!("--message={message}"),
        ],
    );
    return name_of(repo, "HEAD");
}

/// The object name `revision` stands for.
fn name_of(
    repo: &Path,
    revision: &str,
) -> String {
    return String::from_utf8(git_output(repo, &["rev-parse", revision]).stdout)
        .expect("UTF-8")
        .trim()
        .to_owned();
}

/// A repository with the commits `base` (a pointer 1 and plain text),
/// `added` (pointer 2 beside it),
/// `removed` (pointer 2 gone again,
/// a plain edit) and a plain `tip`;
/// their names in that order.
fn history(root: &Path) -> (PathBuf, [String; 4]) {
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(&repo).expect("dir");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    let base: String = commit(
        repo.as_path(),
        &[
            ("docs/readme.txt", "one\n"),
            ("assets/one.bin", pointer(1).as_str()),
        ],
        "base",
    );
    let added: String = commit(
        repo.as_path(),
        &[("assets/two.bin", pointer(2).as_str())],
        "added",
    );
    std::fs::remove_file(repo.join("assets/two.bin")).expect("remove");
    let removed: String = commit(repo.as_path(), &[("docs/readme.txt", "two\n")], "removed");
    let tip: String = commit(repo.as_path(), &[("docs/other.txt", "three\n")], "tip");
    return (repo, [base, added, removed, tip]);
}

/// The scan from `include` tips and `stop` tips,
/// in the repository's own format.
fn scan(
    repo: &Path,
    include: &[&str],
    stop: &[&str],
) -> Option<Vec<String>> {
    let format = ObjectFormat::Sha1;
    let database =
        ObjectDatabase::open(repo.join(".git").as_path(), None, format).expect("plain database");
    let names = |tips: &[&str]| -> Vec<Vec<u8>> {
        return tips
            .iter()
            .map(|tip| {
                return from_hex(tip.as_bytes(), format).expect("name");
            })
            .collect();
    };
    return new_pointer_objects(
        &database,
        format,
        names(include).as_slice(),
        names(stop).as_slice(),
        SCAN_BUDGET,
    );
}

/// Commits that touch no pointer introduce none,
/// whatever pointers the history behind them holds.
#[test]
fn commits_without_a_pointer_introduce_none() {
    let root = fixture("lfs-scan-none");
    let (repo, [base, _added, removed, tip]) = history(root.as_path());
    assert_eq!(
        scan(repo.as_path(), &[tip.as_str()], &[removed.as_str()]),
        Some(Vec::new())
    );
    assert_eq!(
        scan(repo.as_path(), &[tip.as_str()], &[tip.as_str()]),
        Some(Vec::new()),
        "nothing is ahead of itself"
    );
    assert_eq!(
        scan(repo.as_path(), &[removed.as_str()], &[base.as_str()]).map(|found| {
            return found.len();
        }),
        Some(1),
        "the control: the range holding the intermediate commit finds one"
    );
    remove(root.as_path());
}

/// A push that adds one pointer names exactly that object,
/// and not the ones the destination already has.
#[test]
fn a_new_pointer_is_named_and_a_known_one_is_not() {
    let root = fixture("lfs-scan-one");
    let (repo, [base, added, _removed, _tip]) = history(root.as_path());
    assert_eq!(
        scan(repo.as_path(), &[added.as_str()], &[base.as_str()]),
        Some(vec![oid(2)])
    );
    remove(root.as_path());
}

/// A pointer that one commit adds and the next removes is still uploaded:
/// the destination will receive both commits.
#[test]
fn a_pointer_added_and_removed_inside_the_range_is_still_named() {
    let root = fixture("lfs-scan-transient");
    let (repo, [base, _added, _removed, tip]) = history(root.as_path());
    assert_eq!(
        scan(repo.as_path(), &[tip.as_str()], &[base.as_str()]),
        Some(vec![oid(2)])
    );
    remove(root.as_path());
}

/// With nothing known to the destination the whole history is read and every pointer in it is named,
/// once.
#[test]
fn without_known_tips_the_whole_history_is_scanned() {
    let root = fixture("lfs-scan-all");
    let (repo, [_base, _added, _removed, tip]) = history(root.as_path());
    assert_eq!(
        scan(repo.as_path(), &[tip.as_str()], &[]),
        Some(vec![oid(1), oid(2)])
    );
    remove(root.as_path());
}

/// A confirmed tip this clone does not have as an object is still known to the destination
/// and bounds nothing;
/// it is not read,
/// so the scan answers instead of declining.
#[test]
fn a_known_tip_not_stored_locally_does_not_decline_the_scan() {
    let root = fixture("lfs-scan-missing-stop");
    let (repo, [_base, _added, _removed, tip]) = history(root.as_path());
    let missing: String = "f".repeat(40);
    assert_eq!(
        scan(repo.as_path(), &[tip.as_str()], &[missing.as_str()]),
        Some(vec![oid(1), oid(2)]),
        "the local history is still read; the missing tracking commit is never opened"
    );
    remove(root.as_path());
}

/// A merge of an old side branch names only the side branch's own pointer:
/// the history behind the known tip is known.
#[test]
fn a_merge_names_what_neither_parent_holds_and_each_object_once() {
    let root = fixture("lfs-scan-merge");
    let (repo, [base, _added, _removed, tip]) = history(root.as_path());
    git(
        repo.as_path(),
        &["checkout", "--quiet", "-b", "side", base.as_str()],
    );
    let side: String = commit(
        repo.as_path(),
        &[("assets/three.bin", pointer(3).as_str())],
        "side",
    );
    git(repo.as_path(), &["checkout", "--quiet", "main"]);
    git(
        repo.as_path(),
        &["merge", "--quiet", "--no-ff", "--message=merge", "side"],
    );
    let merge: String = name_of(repo.as_path(), "HEAD");
    assert_eq!(
        scan(repo.as_path(), &[merge.as_str()], &[tip.as_str()]),
        Some(vec![oid(3)]),
        "pointer 1 sits behind the known tip and is not dragged in"
    );
    assert_eq!(
        scan(
            repo.as_path(),
            &[merge.as_str()],
            &[tip.as_str(), side.as_str()]
        ),
        Some(Vec::new()),
        "both parents known: the merge adds nothing"
    );
    remove(root.as_path());
}

/// The longest one fixture Git query of these controls runs before the bound ends it.
/// Why:
///  Every query here is one fixture Git command:
///  a commit,
///  a checkout,
///  or a merge.
///  The crate's own bound for one such query is `FIXTURE_GIT_BOUND`:
///  sixty seconds,
///  more than ten times the longest disk stall one `fsync` of a trivial command showed on this host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LFS_FIXTURE_GIT_BOUND = FIXTURE_GIT_BOUND;
/// ```
const LFS_FIXTURE_GIT_BOUND: std::time::Duration =
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;

/// Run Git in `repo` with the author and committer dates fixed to `date` (a raw Unix time and zone).
fn dated(
    repo: &Path,
    arguments: &[&str],
    date: &str,
) {
    // What: a `Command` is the description of a program to start: the program, its directory, its environment and its
    //       arguments, all put in before it runs.
    // Why: the bounded helper below starts a command it is handed, so the fixture query is built first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(REAL_GIT, { cwd: repo, args: arguments });
    // ```
    let mut command: std::process::Command =
        std::process::Command::new(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT);
    command
        .current_dir(repo)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG)
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .env("GIT_AUTHOR_DATE", date)
        .env("GIT_COMMITTER_DATE", date)
        .args(arguments);
    // What: `output_of_within_bound` starts the command and waits for its output on this thread; at the bound it ends
    //       the child and names the program and the bound it waited for.
    // Why: `Command::output` waits with no end, and a fixture Git that hung would hold the whole run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputOfWithinBound(command, LFS_FIXTURE_GIT_BOUND);
    // ```
    let output = monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
        &mut command,
        LFS_FIXTURE_GIT_BOUND,
    )
    .expect("git starts");
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// A side branch cut from an old commit and merged after a long known chain:
/// the history behind the known tip is not read as new.
/// The committer times order the walk so that the known chain reaches the shared ancestor before the walk
///  decides it is done;
/// the chain is longer than the few extra pops the walk allows for clock skew.
#[test]
fn an_old_side_branch_merged_late_drags_no_known_history() {
    let root = fixture("lfs-scan-order");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(&repo).expect("dir");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::create_dir_all(repo.join("assets")).expect("assets");
    std::fs::write(repo.join("assets/one.bin"), pointer(1)).expect("pointer");
    git(repo.as_path(), &["add", "--all"]);
    dated(
        repo.as_path(),
        &["commit", "--quiet", "--message=old"],
        "1000000000 +0000",
    );
    dated(
        repo.as_path(),
        &["checkout", "--quiet", "-b", "side"],
        "1000000000 +0000",
    );
    std::fs::write(repo.join("side.txt"), "side\n").expect("side");
    git(repo.as_path(), &["add", "--all"]);
    dated(
        repo.as_path(),
        &["commit", "--quiet", "--message=side"],
        "1000001000 +0000",
    );
    dated(
        repo.as_path(),
        &["checkout", "--quiet", "main"],
        "1000000000 +0000",
    );
    for step in 0..8 {
        dated(
            repo.as_path(),
            &[
                "commit",
                "--quiet",
                "--allow-empty",
                &format!("--message=chain {step}"),
            ],
            &format!("{} +0000", 1_000_002_000 + step),
        );
    }
    let known: String = name_of(repo.as_path(), "HEAD");
    dated(
        repo.as_path(),
        &["merge", "--quiet", "--no-ff", "--no-edit", "side"],
        "1000003000 +0000",
    );
    let merge: String = name_of(repo.as_path(), "HEAD");
    assert_eq!(
        scan(repo.as_path(), &[merge.as_str()], &[known.as_str()]),
        Some(Vec::new()),
        "the old pointer is behind the known tip"
    );
    assert_eq!(
        scan(repo.as_path(), &[merge.as_str()], &[]),
        Some(vec![oid(1)]),
        "the control: with nothing known it is found"
    );
    remove(root.as_path());
}

/// The walk goes newest first and stops soon after the new commits are done,
/// so the history far behind the known tip is never read:
/// a commit deep in that history is deleted from the store (as a shallow clone lacks it),
/// and the scan of what lies above the tip still answers.
/// A walk that read oldest first would reach the hole and decline.
#[test]
fn history_far_behind_the_known_tip_is_never_read() {
    let root = fixture("lfs-scan-deep");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(&repo).expect("dir");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::create_dir_all(repo.join("assets")).expect("assets");
    std::fs::write(repo.join("assets/one.bin"), pointer(1)).expect("pointer");
    git(repo.as_path(), &["add", "--all"]);
    let mut names: Vec<String> = Vec::new();
    for step in 0..30_u32 {
        let date: String = format!("{} +0000", 1_000_000_000 + step * 10);
        dated(
            repo.as_path(),
            &[
                "commit",
                "--quiet",
                "--allow-empty",
                &format!("--message=known {step}"),
            ],
            &date,
        );
        names.push(name_of(repo.as_path(), "HEAD"));
    }
    let hole: &String = &names[3];
    std::fs::remove_file(repo.join(".git/objects").join(&hole[..2]).join(&hole[2..]))
        .expect("the commit is stored loose");
    let known: &String = names.last().expect("a tip");
    std::fs::write(repo.join("docs.txt"), "new\n").expect("file");
    git(repo.as_path(), &["add", "--all"]);
    dated(
        repo.as_path(),
        &["commit", "--quiet", "--message=new"],
        "1000001000 +0000",
    );
    let top: String = name_of(repo.as_path(), "HEAD");
    assert_eq!(
        scan(repo.as_path(), &[top.as_str()], &[known.as_str()]),
        Some(Vec::new())
    );
    remove(root.as_path());
}

/// Blobs that are not pointers (large,
/// or lookalikes) are never named,
/// whatever their path.
#[test]
fn lookalikes_and_large_files_are_not_named() {
    let root = fixture("lfs-scan-lookalike");
    let (repo, [_base, _added, _removed, tip]) = history(root.as_path());
    let lookalike: String = pointer(9).replace("size", "length");
    let large: String = format!("{}{}", pointer(8), "x".repeat(2000));
    let top: String = commit(
        repo.as_path(),
        &[
            ("notes/mention.txt", "see git-lfs docs\n"),
            ("lookalike.bin", lookalike.as_str()),
            ("large.bin", large.as_str()),
        ],
        "lookalikes",
    );
    assert_eq!(
        scan(repo.as_path(), &[top.as_str()], &[tip.as_str()]),
        Some(Vec::new())
    );
    remove(root.as_path());
}

/// Whatever the readers cannot answer declines instead of guessing:
/// an unknown tip and a pointer with an extension line.
/// A scan past its budget goes on to its end and finds the same objects.
#[test]
fn what_the_readers_cannot_answer_declines() {
    let root = fixture("lfs-scan-decline");
    let (repo, [_base, _added, _removed, tip]) = history(root.as_path());
    let missing: String = "ab".repeat(20);
    assert_eq!(
        scan(repo.as_path(), &[missing.as_str()], &[]),
        None,
        "an unknown tip"
    );
    let format = ObjectFormat::Sha1;
    let database =
        ObjectDatabase::open(repo.join(".git").as_path(), None, format).expect("database");
    let tip_name: Vec<Vec<u8>> = vec![from_hex(tip.as_bytes(), format).expect("name")];
    let mut spent: Duration = Duration::ZERO;
    let (found, ran_past_budget) = new_pointer_objects_measured(
        &database,
        format,
        tip_name.as_slice(),
        &[],
        SCAN_BUDGET,
        &mut || {
            spent += SCAN_BUDGET;
            return spent;
        },
    );
    assert_eq!(
        found,
        Some(vec![oid(1), oid(2)]),
        "past its budget the scan still reads to its end"
    );
    assert!(ran_past_budget, "the budget was spent");
    let extended: String = format!(
        "version https://git-lfs.github.com/spec/v1\next-0-foo sha256:{}\noid sha256:{}\nsize 9\n",
        oid(4),
        oid(5)
    );
    let top: String = commit(
        repo.as_path(),
        &[("ext.bin", extended.as_str())],
        "extension",
    );
    assert_eq!(
        scan(repo.as_path(), &[top.as_str()], &[tip.as_str()]),
        None,
        "an extension line"
    );
    remove(root.as_path());
}

/// The variable that marks the child of the over-budget words control.
const OVER_BUDGET_CHILD_VARIABLE: &str = "CLI_GIT_OVER_BUDGET_WORDS_CHILD";

/// The exact test path libtest answers to for this module's `test_name`.
fn a_child_runs(test_name: &str) -> String {
    let module: &str = module_path!();
    return format!(
        "{}::{test_name}",
        module
            .split_once("::")
            .map_or(module, |(_, rest)| return rest)
    );
}

/// The child body:
/// one scan goes past its budget and says the line once.
#[test]
fn child_scans_past_the_budget() {
    if std::env::var_os(OVER_BUDGET_CHILD_VARIABLE).is_none() {
        return;
    }
    let root = fixture("lfs-scan-words");
    let (repo, [_base, _added, _removed, tip]) = history(root.as_path());
    let format = ObjectFormat::Sha1;
    let database =
        ObjectDatabase::open(repo.join(".git").as_path(), None, format).expect("database");
    let tip_name: Vec<Vec<u8>> = vec![from_hex(tip.as_bytes(), format).expect("name")];
    let mut spent: Duration = Duration::ZERO;
    let (found, ran_past_budget) = new_pointer_objects_measured(
        &database,
        format,
        tip_name.as_slice(),
        &[],
        SCAN_BUDGET,
        &mut || {
            spent += SCAN_BUDGET;
            return spent;
        },
    );
    assert!(found.is_some());
    assert!(ran_past_budget);
    assert!(
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::write_what_waits(
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WARNING_WRITE_CEILING
        ),
        "the over-budget line reached the stream"
    );
    remove(root.as_path());
}

/// Past its budget one scan says the plain sentence once:
/// seconds so far,
/// commits still to look at.
#[test]
fn a_scan_past_its_budget_says_the_plain_sentence_once() {
    let path: String = a_child_runs("child_scans_past_the_budget");
    let output: std::process::Output =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
                exact_test: path.as_str(),
                environment: &[(
                    OVER_BUDGET_CHILD_VARIABLE,
                    std::ffi::OsStr::new("1"),
                )],
                cleared_environment: &["MONOCHROMATIC_WARN", "MONOCHROMATIC_VERBOSE"],
                ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
            },
        );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let sentence: &str = "looking for large files in the commits to push takes longer than usual:";
    assert_eq!(
        stderr.matches(sentence).count(),
        1,
        "one plain sentence in one scan: {stderr}"
    );
    assert!(stderr.contains("seconds so far"), "{stderr}");
    assert!(stderr.contains("commits still to look at"), "{stderr}");
    assert!(!stderr.contains("pointer scan has spent"), "{stderr}");
}

/// Slow one scan down when a control armed `LFS_SCAN_MILLISECONDS_SWITCH`,
/// marking the window for the ticker.
pub(super) fn slow_down_for_a_control() {
    let Some(text) = crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(
        super::LFS_SCAN_MILLISECONDS_SWITCH,
    ) else {
        return;
    };
    let Ok(milliseconds) = text.parse::<u64>() else {
        return;
    };
    super::SCAN_IS_SLOW.store(true, std::sync::atomic::Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(milliseconds));
    super::SCAN_IS_SLOW.store(false, std::sync::atomic::Ordering::SeqCst);
}

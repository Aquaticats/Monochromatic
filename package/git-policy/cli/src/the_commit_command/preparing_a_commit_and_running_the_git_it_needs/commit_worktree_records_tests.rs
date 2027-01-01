//! Controls for the worktree completion records of hook changes and selected corrections.

use super::*;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use crate::reading_what_a_commit_would_save::the_records_a_correction_install_hands_between_its_steps::direct_fix_install_records::InstallChange;
/// The wait of a child this control started,
///  ended at a ceiling of its own.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// The object format a repository hashes its blobs under.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::bounded_query::real_git_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_answer::QueryAnswer;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_ending::QueryEnding;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;
/// `Duration` is a length of time (siblings:
/// `Instant`,
/// a point on the clock;
/// `SystemTime`,
/// a point a file records).
use std::time::Duration;

/// The bound every query of real Git and every wait on one in this file's controls runs under.
/// Why `FIXTURE_GIT_BOUND`:
///  it is this crate's own bound for one real-Git query of a control,
///  sixty seconds sized from the longest `fsync` stall a trivial command showed on this host (4.74 s,
///  `doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`),
///  so this file names the crate's own constant rather than a number of its own.
const REAL_GIT_BOUND: Duration = FIXTURE_GIT_BOUND;

/// A context that runs the host's Git with no global options.
fn context() -> GitContext {
    return GitContext {
        real_git: PathBuf::from(REAL_GIT),
        overlay: vec![
            (OsString::from("GIT_AUTHOR_NAME"), OsString::from("Fixture")),
            (
                OsString::from("GIT_AUTHOR_EMAIL"),
                OsString::from("fixture@example.invalid"),
            ),
        ],
        global_prefix: Vec::new(),
        // The context names no repository, so input files are made in the scratch directory beside the fixtures.
        common_dir: Some(
            monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root(),
        ),
        step_record: CurrentStepRecord::nothing(),
    };
}

/// The object name Git gives `bytes` once it writes the blob into `repo`'s object database,
/// under `REAL_GIT_BOUND`.
/// Why `real_git_within`:
///  it feeds the query's standard input from a thread of its own and ends the query at the bound,
///  so a Git that never answers fails the control instead of holding the suite,
///  and a writer that still holds the pipe cannot turn the answer into a panic.
///  The two variables it is given make the query hermetic:
///  no system or global configuration reaches it,
///  so the object name is the same on every machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hashObject(repo, bytes) { const answer = realGitWithin(REAL_GIT, repo, HERMETIC, ['hash-object', '-w', '--stdin'], bytes, REAL_GIT_BOUND); assert(answer.ending === 'Itself'); return text(answer.output.stdout).trim(); }
/// ```
fn hash_object(
    repo: &Path,
    bytes: &[u8],
) -> String {
    // What: the two variables the query is given, which keep the host's own Git configuration out of the hash.
    // Why:  `real_git_within` starts the query with an empty environment, so every variable it needs stands here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = [['GIT_CONFIG_NOSYSTEM', '1'], ['GIT_CONFIG_GLOBAL', FIXTURE_GLOBAL_CONFIG]];
    // ```
    let environment: Vec<(OsString, OsString)> = vec![
        (OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1")),
        (
            OsString::from("GIT_CONFIG_GLOBAL"),
            OsString::from(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG),
        ),
    ];
    // What: the words `git hash-object` is run with, as owned operating-system text.
    // Why:  `real_git_within` takes its arguments as `&[OsString]` and reads the blob from standard input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = ['hash-object', '-w', '--stdin'];
    // ```
    let arguments: Vec<OsString> = vec![
        OsString::from("hash-object"),
        OsString::from("-w"),
        OsString::from("--stdin"),
    ];
    // What: the answer of that one query, which the helper ends at `REAL_GIT_BOUND`.
    // Why:  `Some(bytes)` hands the blob to the query's standard input on a thread of the helper's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = realGitWithin(REAL_GIT, repo, environment, arguments, bytes, REAL_GIT_BOUND);
    // ```
    let answer: QueryAnswer = real_git_within(
        Path::new(REAL_GIT),
        Some(repo),
        environment.as_slice(),
        arguments.as_slice(),
        Some(bytes),
        REAL_GIT_BOUND,
    );
    // What: the status that says the query ended on its own rather than at the bound.
    // Why:  a query the bound ended printed no object name, and this control must fail naming that rather than on
    //       an empty answer.
    assert_eq!(
        answer.ending,
        QueryEnding::Itself,
        "`git hash-object` did not answer within its bound"
    );
    return String::from_utf8_lossy(answer.output.stdout.as_slice())
        .trim()
        .to_string();
}

/// A corrected file whose worktree copy still holds the original bytes is recorded with both blob names;
///  a copy that changed since,
/// a missing copy and a symbolic link are not,
/// so a copy already different before the commit is not announced as a change.
#[test]
fn selected_corrections_are_recorded_only_while_the_worktree_holds_the_original() {
    let root: PathBuf = fixture("worktree-records-selected");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"one").expect("a");
    std::fs::write(repo.join("b.txt"), b"two").expect("b");
    std::fs::write(repo.join("c.txt"), b"three").expect("c");
    git(repo.as_path(), &["add", "--", "a.txt", "b.txt", "c.txt"]);
    let index: PathBuf = repo.join(".git/index");
    // The private index holds the corrected blobs.
    let corrected = |name: &str, bytes: &[u8]| {
        // What: the object name Git gives `bytes` once it writes the blob into the repository.
        // Why:  `hash_object` runs that one query under `REAL_GIT_BOUND`, so a Git that never answers fails here
        //       instead of holding the suite.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const blob = hashObject(repo, bytes);
        // ```
        let blob: String = hash_object(repo.as_path(), bytes);
        git(
            repo.as_path(),
            &["update-index", "--cacheinfo", "100644", blob.as_str(), name],
        );
    };
    corrected("a.txt", b"one\n");
    corrected("b.txt", b"two\n");
    corrected("c.txt", b"three\n");
    std::fs::write(repo.join("b.txt"), b"two edited").expect("edited since");
    std::fs::remove_file(repo.join("c.txt")).expect("removed since");
    let change = |name: &str, original: &[u8], replacement: &[u8]| {
        return InstallChange {
            path: name.as_bytes().to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(original),
            replacement: Rc::from(replacement),
        };
    };
    let records: Vec<AddedPath> = selected_worktree_records(
        &context(),
        repo.as_path(),
        repo.as_path(),
        index.as_path(),
        ObjectFormat::Sha1,
        &[
            change("a.txt", b"one", b"one\n"),
            change("b.txt", b"two", b"two\n"),
            change("c.txt", b"three", b"three\n"),
        ],
    )
    .expect("records");
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].path, b"a.txt");
    assert_eq!(records[0].git_mode, "100644");
    assert_eq!(records[0].original.as_ref(), b"one");
    assert_eq!(records[0].intended.as_ref(), b"one\n");
    remove(root.as_path());
}

/// The entry is asked about by its repository-relative name,
/// and `git ls-files` answers relative to the working directory unless it is told otherwise:
/// a selected correction below the top is recorded only while the listing names the path it was asked about.
#[test]
fn a_correction_below_the_top_is_recorded_by_its_repository_relative_name() {
    let root: PathBuf = fixture("worktree-records-nested-cwd");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::create_dir(repo.join("sub")).expect("sub directory");
    std::fs::write(repo.join("sub/a.txt"), b"old").expect("a");
    git(repo.as_path(), &["add", "--", "sub/a.txt"]);
    let index: PathBuf = repo.join(".git/index");
    // The private index holds the corrected bytes, and the worktree copy still holds the original.
    // What: the object name Git gives the corrected bytes once it writes the blob into the repository.
    // Why:  `hash_object` runs that one query under `REAL_GIT_BOUND`, so a Git that never answers fails here
    //       instead of holding the suite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const corrected = hashObject(repo, Buffer.from('old\n'));
    // ```
    let corrected: String = hash_object(repo.as_path(), b"old\n");
    git(
        repo.as_path(),
        &[
            "update-index",
            "--cacheinfo",
            "100644",
            corrected.as_str(),
            "sub/a.txt",
        ],
    );
    let records: Vec<AddedPath> = selected_worktree_records(
        &context(),
        repo.join("sub").as_path(),
        repo.as_path(),
        index.as_path(),
        ObjectFormat::Sha1,
        &[InstallChange {
            path: b"sub/a.txt".to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(b"old".as_slice()),
            replacement: Rc::from(b"old\n".as_slice()),
        }],
    )
    .expect("records");
    assert_eq!(
        records.len(),
        1,
        "the selected correction is recorded: {records:?}"
    );
    assert_eq!(
        records[0].path, b"sub/a.txt",
        "the record names the path it was asked about"
    );
    remove(root.as_path());
}

/// A caller whose two glob modes disagree makes Git refuse every pathspec it is given,
/// and the completion-record step still reads the corrected entry:
/// its pathspec is the wrapper's own,
/// so it runs without the caller's modes.
#[test]
fn a_completion_record_reads_its_entry_under_the_callers_conflicting_glob_modes() {
    let root: PathBuf = fixture("worktree-records-glob-modes");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"old").expect("a");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    let index: PathBuf = repo.join(".git/index");
    // What: the object name Git gives the corrected bytes once it writes the blob into the repository.
    // Why:  `hash_object` runs that one query under `REAL_GIT_BOUND`, so a Git that never answers fails here
    //       instead of holding the suite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const corrected = hashObject(repo, Buffer.from('old\n'));
    // ```
    let corrected: String = hash_object(repo.as_path(), b"old\n");
    git(
        repo.as_path(),
        &[
            "update-index",
            "--cacheinfo",
            "100644",
            corrected.as_str(),
            "a.txt",
        ],
    );
    let mut inherited: GitContext = context();
    inherited
        .overlay
        .push((OsString::from("GIT_GLOB_PATHSPECS"), OsString::from("1")));
    inherited
        .overlay
        .push((OsString::from("GIT_NOGLOB_PATHSPECS"), OsString::from("1")));
    let records: Vec<AddedPath> = selected_worktree_records(
        &inherited,
        repo.as_path(),
        repo.as_path(),
        index.as_path(),
        ObjectFormat::Sha1,
        &[InstallChange {
            path: b"a.txt".to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(b"old".as_slice()),
            replacement: Rc::from(b"old\n".as_slice()),
        }],
    )
    .expect("the corrected entry is read despite the caller's modes");
    assert_eq!(records.len(), 1, "the correction is recorded: {records:?}");
    assert_eq!(records[0].path, b"a.txt");
    remove(root.as_path());
}

/// A symbolic link or submodule correction is never recorded.
#[test]
fn non_ordinary_modes_get_no_completion() {
    assert_eq!(ordinary_git_mode(CandidateMode::Regular), Some("100644"));
    assert_eq!(ordinary_git_mode(CandidateMode::Executable), Some("100755"));
    assert_eq!(ordinary_git_mode(CandidateMode::Symlink), None);
    assert_eq!(ordinary_git_mode(CandidateMode::Gitlink), None);
}

/// A correction whose index entry changed mode,
/// or whose bytes equal the original,
/// is not recorded.
#[test]
fn a_changed_mode_or_an_unchanged_blob_gets_no_completion() {
    let root: PathBuf = fixture("worktree-records-skips");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("same.txt"), b"same").expect("same");
    std::fs::write(repo.join("moded.txt"), b"moded").expect("moded");
    git(repo.as_path(), &["add", "--", "same.txt", "moded.txt"]);
    // `same.txt` keeps its bytes in the index; `moded.txt` gets other bytes and an executable mode.
    let blob = |bytes: &[u8]| -> String {
        // What: the object name Git gives `bytes` once it writes the blob into the repository.
        // Why:  `hash_object` runs that one query under `REAL_GIT_BOUND`, so a Git that never answers fails here
        //       instead of holding the suite.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return hashObject(repo, bytes);
        // ```
        return hash_object(repo.as_path(), bytes);
    };
    git(
        repo.as_path(),
        &[
            "update-index",
            "--cacheinfo",
            "100755",
            blob(b"moded\n").as_str(),
            "moded.txt",
        ],
    );
    let change = |name: &str, original: &[u8], replacement: &[u8]| {
        return InstallChange {
            path: name.as_bytes().to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(original),
            replacement: Rc::from(replacement),
        };
    };
    let records: Vec<AddedPath> = selected_worktree_records(
        &context(),
        repo.as_path(),
        repo.as_path(),
        repo.join(".git/index").as_path(),
        ObjectFormat::Sha1,
        &[
            change("same.txt", b"same", b"same\n"),
            change("moded.txt", b"moded", b"moded\n"),
        ],
    )
    .expect("records");
    assert_eq!(records, Vec::<AddedPath>::new());
    remove(root.as_path());
}

/// Another file whose name differs only in case is never taken for the corrected path:
/// `GIT_ICASE_PATHSPECS=1` makes Git list both entries,
/// and the first one it lists is not the one asked about.
#[test]
fn a_case_insensitive_lookup_records_the_path_it_asked_about() {
    let root: PathBuf = fixture("worktree-records-icase");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("A.txt"), b"upper\n").expect("A");
    std::fs::write(repo.join("a.txt"), b"old").expect("a");
    git(repo.as_path(), &["add", "--", "A.txt", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=both"]);
    // What: the object name Git gives the corrected bytes once it writes the blob into the repository.
    // Why:  `hash_object` runs that one query under `REAL_GIT_BOUND`, so a Git that never answers fails here
    //       instead of holding the suite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const corrected = hashObject(repo, Buffer.from('old\n'));
    // ```
    let corrected: String = hash_object(repo.as_path(), b"old\n");
    // The private index holds the corrected bytes of `a.txt`, and the worktree copy still holds the original.
    git(
        repo.as_path(),
        &[
            "update-index",
            "--cacheinfo",
            "100644",
            corrected.as_str(),
            "a.txt",
        ],
    );
    // What: `A.txt`'s entry names the blob `a.txt` held before the correction.
    // Why:  a lookup that resolved the case-variant entry would then see the original's own blob,
    //       record nothing, and fail the count below, so the control keeps its teeth whatever the listing's order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // git(['update-index', '--cacheinfo', '100644', original_blob, 'A.txt']);
    // ```
    let original: String = String::from_utf8_lossy(
        git(repo.as_path(), &["rev-parse", "HEAD:a.txt"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_string();
    git(
        repo.as_path(),
        &[
            "update-index",
            "--cacheinfo",
            "100644",
            original.as_str(),
            "A.txt",
        ],
    );
    let mut icase: GitContext = context();
    icase
        .overlay
        .push((OsString::from("GIT_ICASE_PATHSPECS"), OsString::from("1")));
    let records: Vec<AddedPath> = selected_worktree_records(
        &icase,
        repo.as_path(),
        repo.as_path(),
        repo.join(".git/index").as_path(),
        ObjectFormat::Sha1,
        &[InstallChange {
            path: b"a.txt".to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(b"old".as_slice()),
            replacement: Rc::from(b"old\n".as_slice()),
        }],
    )
    .expect("records");
    assert_eq!(
        records.len(),
        1,
        "the record is made for the path it asked about: {records:?}"
    );
    assert_eq!(records[0].path, b"a.txt");
    assert_eq!(
        records[0].intended.as_ref(),
        b"old\n",
        "the record carries the bytes the correction made for a.txt"
    );
    remove(root.as_path());
}

/// A path whose index entries are all unmerged has no settled entry,
/// and a stage-zero entry reports its mode and object.
#[test]
fn only_a_stage_zero_entry_is_settled() {
    let root: PathBuf = fixture("worktree-records-settled");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"settled").expect("a");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    let blob: String = String::from_utf8_lossy(
        git(repo.as_path(), &["rev-parse", ":a.txt"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_string();
    let entries: String =
        format!("100644 {blob} 1\tu.txt\n100644 {blob} 2\tu.txt\n100644 {blob} 3\tu.txt\n");
    let mut command: std::process::Command = std::process::Command::new(REAL_GIT);
    command
        .current_dir(&repo)
        .args(["update-index", "--index-info"])
        .stdin(std::process::Stdio::piped());
    let mut child: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("update-index");
    std::io::Write::write_all(&mut child.stdin.take().expect("stdin"), entries.as_bytes())
        .expect("write");
    // What: the status of the `git update-index` that was fed the entry list, waited for under `REAL_GIT_BOUND`.
    // Why:  a Git that never answers fails this control at the bound instead of holding the suite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(waitWithin(child, REAL_GIT_BOUND).expect('wait').success());
    // ```
    assert!(wait_within(child, REAL_GIT_BOUND).expect("wait").success());
    let index: PathBuf = repo.join(".git/index");
    let settled =
        settled_entry(&context(), repo.as_path(), index.as_path(), b"a.txt").expect("settled");
    assert_eq!(settled, Some((String::from("100644"), blob.clone())));
    let unmerged =
        settled_entry(&context(), repo.as_path(), index.as_path(), b"u.txt").expect("unmerged");
    assert_eq!(unmerged, None);
    remove(root.as_path());
}

/// The corrections of one pass are read in one index listing and hashed in process,
/// not one Git start for each of them.
/// Why:
///  A final-newline pass corrects thousands of files,
/// and a pass that started Git for every path cost a process per file
/// (issue 6358).
///  The recording must still answer as it did,
/// so the same call is checked for the records it makes and for the starts it did not make.
#[test]
fn a_pass_of_corrections_reads_one_listing_and_starts_no_other_git() {
    let root: PathBuf = fixture("worktree-records-one-listing");
    let repo: PathBuf = repository(root.as_path(), "repo");
    // Three corrected files: one start per path would show as three listings and three hashes.
    let names: [&str; 3] = ["a.txt", "b.txt", "c.txt"];
    for name in names {
        std::fs::write(repo.join(name), format!("{name} without a newline")).expect("file");
    }
    git(repo.as_path(), &["add", "--", "a.txt", "b.txt", "c.txt"]);
    // The private index holds every corrected blob, which is what a policy pass leaves there.
    let index: PathBuf = repo.join(".git/index");
    let mut corrected: Vec<String> = Vec::new();
    for name in names {
        let blob: String =
            crate::the_real_git_and_the_stand_ins_a_control_starts::a_blob_name_the_host_git_gives::blob_name_the_host_git_gives(
                repo.as_path(),
                // The scratch file this one name is read from, per path so no read races another.
                root.join(format!("corrected-{name}")).as_path(),
                format!("{name} without a newline\n").as_bytes(),
            );
        git(
            repo.as_path(),
            &["update-index", "--cacheinfo", "100644", blob.as_str(), name],
        );
        corrected.push(blob);
    }
    // The context whose Git logs every start and then runs the real Git, so a start per path shows in the log.
    let (recording, log): (GitContext, PathBuf) =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recording_context(
            root.as_path(),
        );
    // The worktree copies still hold the bytes the policy read.
    let mut changes: Vec<InstallChange> = Vec::new();
    for name in names {
        changes.push(InstallChange {
            path: name.as_bytes().to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(format!("{name} without a newline").into_bytes()),
            replacement: Rc::from(format!("{name} without a newline\n").into_bytes()),
        });
    }
    let records: Vec<AddedPath> = selected_worktree_records(
        &recording,
        repo.as_path(),
        repo.as_path(),
        index.as_path(),
        ObjectFormat::Sha1,
        changes.as_slice(),
    )
    .expect("records");
    assert_eq!(records.len(), names.len(), "{records:?}");
    let starts: Vec<String> =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recorded_starts(
            log.as_path(),
        );
    assert_eq!(
        starts.len(),
        1,
        "one listing answers every corrected path, not one listing and one hash for each: {starts:?}"
    );
    assert!(
        starts[0].starts_with("ls-files --stage -z --full-name -- "),
        "the one start is the index listing: {starts:?}"
    );
    // Every path is still answered: the record the completion step reads carries both byte strings of each correction.
    for (position, name) in names.iter().enumerate() {
        assert_eq!(records[position].path, name.as_bytes());
        assert_eq!(records[position].git_mode, "100644");
        assert_eq!(
            records[position].intended.as_ref(),
            format!("{name} without a newline\n").as_bytes(),
            "the record carries the bytes the index holds for {name}"
        );
        assert_eq!(
            records[position].original_oid,
            crate::the_real_git_and_the_stand_ins_a_control_starts::a_blob_name_the_host_git_gives::blob_name_the_host_git_gives(
                repo.as_path(),
                root.join(format!("original-{name}")).as_path(),
                format!("{name} without a newline").as_bytes(),
            ),
            "the record names the blob of the bytes the worktree holds for {name}"
        );
    }
    remove(root.as_path());
}

/// A path whose index entry is settled below a repository that hashes with SHA-256 is recorded too,
/// so the blob a record names is framed in the format the repository's own names are.
/// Why:
///  The original blob is computed from its bytes here,
///  and a SHA-1 name of a SHA-256 repository matches no entry it is compared with,
///  which would leave every correction of such a repository out of the worktree silently.
#[test]
fn a_sha256_repository_records_its_corrections_with_its_own_object_names() {
    let root: PathBuf = fixture("worktree-records-sha256");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("repo directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--object-format=sha256"],
    );
    std::fs::write(repo.join("a.txt"), b"old").expect("a");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    let index: PathBuf = repo.join(".git/index");
    let corrected: String =
        crate::the_real_git_and_the_stand_ins_a_control_starts::a_blob_name_the_host_git_gives::blob_name_the_host_git_gives(
            repo.as_path(),
            root.join("corrected-a.txt").as_path(),
            b"old\n",
        );
    git(
        repo.as_path(),
        &[
            "update-index",
            "--cacheinfo",
            "100644",
            corrected.as_str(),
            "a.txt",
        ],
    );
    let records: Vec<AddedPath> = selected_worktree_records(
        &context(),
        repo.as_path(),
        repo.as_path(),
        index.as_path(),
        ObjectFormat::Sha256,
        &[InstallChange {
            path: b"a.txt".to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(b"old".as_slice()),
            replacement: Rc::from(b"old\n".as_slice()),
        }],
    )
    .expect("records");
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(
        records[0].original_oid,
        crate::the_real_git_and_the_stand_ins_a_control_starts::a_blob_name_the_host_git_gives::blob_name_the_host_git_gives(
            repo.as_path(),
            root.join("original-a.txt").as_path(),
            b"old",
        ),
        "the original blob is named in the repository's own format"
    );
    assert_eq!(
        records[0].original_oid.len(),
        ObjectFormat::Sha256.hex_length(),
        "a SHA-256 repository's record names a SHA-256 blob"
    );
    remove(root.as_path());
}

/// A carried record whose path this retry does not correct still reaches the install,
/// even when the worktree copy holds a concurrent edit,
/// so the install can keep and report it.
#[test]
fn a_carried_record_still_reaches_the_install_after_a_concurrent_edit() {
    let root: PathBuf = fixture("worktree-records-carried-edit");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"one").expect("a");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    let index: PathBuf = repo.join(".git/index");
    let corrected: String = hash_object(repo.as_path(), b"one\n");
    git(
        repo.as_path(),
        &[
            "update-index",
            "--cacheinfo",
            "100644",
            corrected.as_str(),
            "a.txt",
        ],
    );
    let original_oid: String = hash_object(repo.as_path(), b"one");
    let carried: AddedPath = AddedPath {
        path: b"a.txt".to_vec(),
        git_mode: String::from("100644"),
        original_oid: original_oid.clone(),
        original: Rc::from(b"one".as_slice()),
        intended: Rc::from(b"one\n".as_slice()),
    };
    std::fs::write(repo.join("a.txt"), b"edited").expect("the concurrent edit");
    let records: Vec<AddedPath> = selected_worktree_records_after_a_retry(
        &context(),
        repo.as_path(),
        repo.as_path(),
        index.as_path(),
        ObjectFormat::Sha1,
        &[],
        &[carried],
    )
    .expect("records");
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].original_oid, original_oid);
    assert_eq!(records[0].original.as_ref(), b"one");
    assert_eq!(records[0].intended.as_ref(), b"one\n");
    remove(root.as_path());
}

/// A carried record whose winning committed blob changed gets the committed bytes,
/// while its original stays the bytes the first bump was computed against.
#[test]
fn a_carried_record_reads_the_winning_committed_bytes() {
    let root: PathBuf = fixture("worktree-records-carried-winning");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"one").expect("a");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    let index: PathBuf = repo.join(".git/index");
    let winning: String = hash_object(repo.as_path(), b"two\n");
    git(
        repo.as_path(),
        &[
            "update-index",
            "--cacheinfo",
            "100644",
            winning.as_str(),
            "a.txt",
        ],
    );
    let original_oid: String = hash_object(repo.as_path(), b"one");
    let carried: AddedPath = AddedPath {
        path: b"a.txt".to_vec(),
        git_mode: String::from("100644"),
        original_oid: original_oid.clone(),
        original: Rc::from(b"one".as_slice()),
        intended: Rc::from(b"one\n".as_slice()),
    };
    let records: Vec<AddedPath> = selected_worktree_records_after_a_retry(
        &context(),
        repo.as_path(),
        repo.as_path(),
        index.as_path(),
        ObjectFormat::Sha1,
        &[],
        &[carried],
    )
    .expect("records");
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].original_oid, original_oid);
    assert_eq!(records[0].original.as_ref(), b"one");
    assert_eq!(records[0].intended.as_ref(), b"two\n");
    remove(root.as_path());
}

/// A retry whose policy corrects a carried path again keeps the earlier original bytes
/// and takes this pass's winning replacement.
#[test]
fn a_retry_correction_keeps_the_earlier_original_bytes() {
    let root: PathBuf = fixture("worktree-records-carried-recorrected");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("a.txt"), b"one").expect("a");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    let index: PathBuf = repo.join(".git/index");
    let corrected: String = hash_object(repo.as_path(), b"one\n\n");
    git(
        repo.as_path(),
        &[
            "update-index",
            "--cacheinfo",
            "100644",
            corrected.as_str(),
            "a.txt",
        ],
    );
    let original_oid: String = hash_object(repo.as_path(), b"one");
    let carried: AddedPath = AddedPath {
        path: b"a.txt".to_vec(),
        git_mode: String::from("100644"),
        original_oid: original_oid.clone(),
        original: Rc::from(b"one".as_slice()),
        intended: Rc::from(b"one\n".as_slice()),
    };
    let records: Vec<AddedPath> = selected_worktree_records_after_a_retry(
        &context(),
        repo.as_path(),
        repo.as_path(),
        index.as_path(),
        ObjectFormat::Sha1,
        &[InstallChange {
            path: b"a.txt".to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(b"one\n".as_slice()),
            replacement: Rc::from(b"one\n\n".as_slice()),
        }],
        &[carried],
    )
    .expect("records");
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].original_oid, original_oid);
    assert_eq!(records[0].original.as_ref(), b"one");
    assert_eq!(records[0].intended.as_ref(), b"one\n\n");
    remove(root.as_path());
}

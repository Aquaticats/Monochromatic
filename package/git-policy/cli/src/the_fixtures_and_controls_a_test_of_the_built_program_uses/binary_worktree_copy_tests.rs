//! What:
//!  The linked-worktree ignored-state copy through the built executable:
//!  `git worktree add` from the main checkout and from a linked worktree brings the generated forbidden-strings
//!  rules file into the new worktree,
//! and the scanner there finds its rules.
//! Why:
//!  The user decision of 2026-10-12 is that a fresh worktree must get `.cache/forbidden-strings.rules.txt` when the
//!  wrapper creates it;
//! a source without the file copies nothing,
//! so the scanner fails closed instead of scanning with fewer rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run(wrappedGit, ['worktree', 'add', ...]); expect(run(wrappedGit, ['monochromatic-git-policy-cli', 'check', '--all']).status).toBe(1);
//! ```

/// What:
///  `on_btrfs_or_acknowledged` answers whether the fixture folder is on btrfs,
///  and fails a run elsewhere that did not state it has none.
/// Why:
///   The snapshot control needs btrfs and must not pass quietly without it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { onBtrfsOrAcknowledged } from './binary_support_btrfs_controls';
/// ```
use crate::support_btrfs_controls::on_btrfs_or_acknowledged;
use super::support::{
    dead_copy_owner,
    wrapped,
};
use crate::support_fixture_directories::{
    fixture,
    remove,
};
/// Import the shared fixtures and the bounded process helpers.
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
    stderr_without_wait_notices,
};
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::{
    create_journal_for,
    read_pending_journals,
};
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::CopySelection;
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage::{
    new_stage_container,
    stage_ignored_snapshot,
};
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::{
    claim_stage_for,
    stage_claims_exist,
};
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_snapshot::StagedSnapshot;
use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Duration` is a length of time and `SystemTime` a moment on the machine's clock,
///  both from the standard library (the sibling `Instant` is a clock that cannot be written to a file).
/// Why:
///   A file's modification time is a `SystemTime`,
///  and a control sets the index's relative to the files'.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds and a `Date`.
/// ```
use std::time::{
    Duration,
    SystemTime,
};

/// Where the generated rules file lives,
/// as the configuration's `rulesFile` names it.
const RULES_FILE: &str = ".cache/forbidden-strings.rules.txt";

/// The text the rules file forbids and the tracked file `a.txt` contains.
pub(super) fn needle() -> String {
    return ["PLANTED", "COPY", "NEEDLE"].join("_");
}

/// A repository whose committed configuration names the rules file,
/// with `a.txt` holding the forbidden text.
/// The rules file and a second ignored directory exist only when `with_rules` is set.
pub(super) fn repository_with_rules(
    fixture: &Fixture,
    with_rules: bool,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        format!(
            "{{ \"policies\": {{ \"security/forbidden-strings\": [\"error\", {{ \"builtinRules\": false, \"rulesFile\": \"{RULES_FILE}\" }}] }} }}\n"
        ),
    )
    .expect("configuration");
    std::fs::write(repo.join(".gitignore"), b".cache/\nheavy/\n").expect("gitignore");
    std::fs::write(repo.join("a.txt"), format!("first\n{}\n", needle())).expect("needle file");
    git(
        fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            "monochromatic-git-policy-cli.config.jsonc",
            ".gitignore",
            "a.txt",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=configuration"],
    );
    if with_rules {
        std::fs::create_dir_all(repo.join(".cache")).expect("cache directory");
        std::fs::write(repo.join(RULES_FILE), format!("{}\n", needle())).expect("rules");
        std::fs::write(repo.join(".cache/other.txt"), b"other\n").expect("other cache file");
        std::fs::create_dir_all(repo.join("heavy")).expect("heavy directory");
        std::fs::write(repo.join("heavy/data"), b"payload\n").expect("heavy data");
    }
    return repo;
}

/// Run the forbidden-strings check over every file of a worktree.
fn check_all(
    fixture: &Fixture,
    worktree: &Path,
) -> Observed {
    return run_wrapped(
        fixture,
        worktree,
        &[
            "monochromatic-git-policy-cli",
            "check",
            "--policy",
            "security/forbidden-strings",
            "--all",
        ],
    );
}

/// The check found the forbidden text with the copied rules.
fn assert_scanner_has_rules(observed: &Observed) {
    let stdout: String = String::from_utf8_lossy(&observed.stdout).into_owned();
    assert_eq!(observed.code, Some(1), "{stdout} {}", stderr_of(observed));
    assert!(
        stdout.contains("security/forbidden-strings/forbidden-string"),
        "{stdout}"
    );
}

/// The check could not load rules and scanned nothing;
/// the message names the missing path.
fn assert_scanner_failed_closed(
    observed: &Observed,
    worktree: &Path,
) {
    let stdout: String = String::from_utf8_lossy(&observed.stdout).into_owned();
    assert_eq!(observed.code, Some(2), "{stdout}");
    assert!(
        stdout.contains("\"code\":\"policy-incomplete\""),
        "{stdout}"
    );
    assert!(
        stdout.contains(worktree.join(RULES_FILE).to_string_lossy().as_ref()),
        "{stdout}"
    );
}

/// A worktree added from the main checkout receives everything the checkout ignores (the rules file,
/// its sibling and the heavy tree),
/// and the scanner there finds its rules;
///  the same add with the opt-out leaves the scanner without rules.
#[test]
fn worktree_added_from_the_main_checkout_receives_its_ignored_state() {
    let fixture: Fixture = fixture("copy-main");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    let created: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "one", "../one"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let summary: String = stderr_without_wait_notices(&created);
    assert!(
        summary.starts_with("monochromatic-git-policy-cli: copied ")
            && summary.contains(
                format!(
                    " ignored filesystem entries from \"{}\" into 1 new worktree.\n",
                    repo.display()
                )
                .as_str()
            ),
        "{summary}"
    );
    let one: PathBuf = fixture.root.join("one");
    assert_eq!(
        std::fs::read(one.join(RULES_FILE)).expect("copied rules"),
        format!("{}\n", needle()).into_bytes()
    );
    assert_eq!(
        std::fs::read(one.join(".cache/other.txt")).expect("sibling"),
        b"other\n",
        "the whole ignored state arrives"
    );
    assert_eq!(
        std::fs::read(one.join("heavy/data")).expect("heavy tree"),
        b"payload\n"
    );
    assert_scanner_has_rules(&check_all(&fixture, one.as_path()));
    // Control: the opt-out copies nothing, and then the scanner has no rules and fails closed.
    let opted_out: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--no-worktree-copy",
            "--quiet",
            "-b",
            "two",
            "../two",
        ],
    );
    assert_eq!(opted_out.code, Some(0), "{}", stderr_of(&opted_out));
    assert!(opted_out.stderr.is_empty(), "{}", stderr_of(&opted_out));
    let two: PathBuf = fixture.root.join("two");
    assert!(!two.join(".cache").exists());
    assert_scanner_failed_closed(&check_all(&fixture, two.as_path()), two.as_path());
    remove(&fixture);
}

/// A configuration naming several rules files,
/// one optional and present,
/// one optional and absent,
///  copies every ignored file the main checkout has,
///  and the scanner in the new worktree reads both present files.
#[test]
fn worktree_added_from_the_main_checkout_receives_every_listed_rules_file() {
    let fixture: Fixture = fixture("copy-listed");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(
        repo.join("monochromatic-git-policy-cli.config.jsonc"),
        format!(
            "{{ \"policies\": {{ \"security/forbidden-strings\": [\"error\", {{ \"builtinRules\": false, \"rulesFile\": [\"{RULES_FILE}\", {{ \"path\": \".cache/local-rules.txt\", \"optional\": true }}, {{ \"path\": \".cache/never.txt\", \"optional\": true }}] }}] }} }}\n"
        ),
    )
    .expect("configuration");
    std::fs::write(repo.join(".gitignore"), b".cache/\n").expect("gitignore");
    std::fs::write(repo.join("a.txt"), format!("first\n{}\n", needle()))
        .expect("shared needle file");
    std::fs::write(repo.join("b.txt"), b"first\nLISTED_LOCAL_COPY_NEEDLE\n")
        .expect("local needle file");
    git(
        &fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            "monochromatic-git-policy-cli.config.jsonc",
            ".gitignore",
            "a.txt",
            "b.txt",
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=configuration"],
    );
    std::fs::create_dir_all(repo.join(".cache")).expect("cache directory");
    std::fs::write(repo.join(RULES_FILE), format!("{}\n", needle())).expect("shared rules");
    std::fs::write(
        repo.join(".cache/local-rules.txt"),
        b"LISTED_LOCAL_COPY_NEEDLE\n",
    )
    .expect("local rules");
    let created: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "one", "../one"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let one: PathBuf = fixture.root.join("one");
    assert!(one.join(RULES_FILE).exists(), "the required file is copied");
    assert!(
        one.join(".cache/local-rules.txt").exists(),
        "the present optional file is copied"
    );
    assert!(
        !one.join(".cache/never.txt").exists(),
        "an absent optional file is not invented"
    );
    let checked: Observed = check_all(&fixture, one.as_path());
    let stdout: String = String::from_utf8_lossy(&checked.stdout).into_owned();
    assert_eq!(checked.code, Some(1), "{stdout} {}", stderr_of(&checked));
    assert!(
        stdout.contains("a.txt") && stdout.contains("b.txt"),
        "both rules files apply: {stdout}"
    );
    remove(&fixture);
}

/// What:
///  The ignored state the copy's own selection reads for one worktree,
///  as one line of repository paths with how many there are.
///  It starts real Git in that worktree,
///  so it is read only when a control has already failed.
/// Why:
///  A red of `worktree_added_from_a_linked_worktree_receives_all_ignored_state` met an empty standard error,
///  which says neither that nothing was copied nor that the copy's line was not printed;
///  the listing the wrapper itself finds in the source is the fact that tells those two apart,
///  and every path in it is one this control's own fixture made.
///  A green run gathers nothing it did not gather on `main`:
///  the call stands among an assertion's format arguments,
///  which are evaluated only once that assertion fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listing = ignoredStateTheWrapperFinds(one); // '.cache, heavy (2)'
/// ```
fn ignored_state_the_wrapper_finds(worktree: &Path) -> String {
    // What: the context every Git question of this crate is asked with: the host's own Git and the request's words.
    // Why:  the selection below runs real Git in that worktree, and this control asks it nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = { realGit: REAL_GIT, overlay: [], globalPrefix: [], commonDir: undefined, step: nothing };
    // ```
    let context: GitContext = GitContext {
        real_git: PathBuf::from(crate::support_program_names_and_time_bound::REAL_GIT),
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    // What: the roots of the ignored state that the copy's own selection answered, or the reason it could not answer.
    // Why:  a listing that cannot be read is a fact of this fixture and not a failure of the message that carries it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing: { ok: true; roots: Uint8Array[] } | { ok: false; error: WorktreeCopyError } = readIgnoredRoots(context, worktree, []);
    // ```
    let listing: Result<Vec<Vec<u8>>, WorktreeCopyError> =
        git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::read_ignored_roots(
            &context,
            worktree,
            &[],
        );
    return match listing {
        Ok(roots) => {
            // The paths of one answer as text, which is how the line a person reads spells them.
            let mut shown: Vec<String> = Vec::new();
            for root in roots {
                shown.push(String::from_utf8_lossy(root.as_slice()).into_owned());
            }
            format!("{} ({} of them)", shown.join(", "), shown.len())
        }
        Err(error) => format!("the wrapper's own selection could not read it ({error:?})"),
    };
}

/// What:
///  A linked worktree named `one`,
///  made from a repository that has the rules file,
///  with a heavy tree of its own.
///  `PathBuf` is an owned path (its sibling `&Path` only borrows one),
///  and `(PathBuf, PathBuf)` is a pair:
///  the repository first and the linked worktree second.
/// Why:
///  Both controls of an add from a linked worktree start from this state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkedSource(fixture: Fixture): [repo: string, one: string];
/// ```
fn linked_source(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository_with_rules(fixture, true);
    assert_eq!(
        run_wrapped(
            fixture,
            repo.as_path(),
            &["worktree", "add", "--quiet", "-b", "one", "../one"],
        )
        .code,
        Some(0)
    );
    let one: PathBuf = fixture.root.join("one");
    std::fs::create_dir_all(one.join("heavy")).expect("heavy in the source");
    std::fs::write(one.join("heavy/data"), b"payload\n").expect("heavy data");
    // The pair is the tail expression, so it is what the function returns.
    return (repo, one);
}

/// What:
///  Sets the modification time of `one`'s index to that of its newest tracked file plus `later`.
///  `Duration` is a length of time (its sibling `SystemTime` is a moment).
/// Why:
///  Git cannot trust the recorded times of a file that is as new as the index,
///  and the wrapper then has Git check the new worktree out and copies the ignored files afterwards.
///  An index newer than every file lets a btrfs snapshot serve the add instead.
///  Left alone,
///  which of the two happens depends on whether the file system's clock ticked between two writes of one checkout,
///  so each control states the order it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dateTheIndex(repo: string, one: string, laterMs: number): void;
/// ```
fn date_the_index(
    repo: &Path,
    one: &Path,
    later: Duration,
) {
    // What: the Unix epoch is the oldest moment a file is given here, so any real file replaces it.
    // Why:  a start value for the search of the newest one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let newest = 0;
    // ```
    let mut newest: SystemTime = SystemTime::UNIX_EPOCH;
    for tracked in [
        ".gitignore",
        "a.txt",
        "monochromatic-git-policy-cli.config.jsonc",
    ] {
        let written: SystemTime = std::fs::metadata(one.join(tracked))
            .expect("a tracked file")
            .modified()
            .expect("its modification time");
        newest = newest.max(written);
    }
    // What: opens the index for writing without changing its bytes, then sets only its modification time.
    // Why:  the racy rule compares exactly this time with the files' times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // utimesSync(index, atime, new Date(newest + laterMs));
    // ```
    std::fs::File::options()
        .write(true)
        .open(repo.join(".git/worktrees/one/index"))
        .expect("the index of one")
        .set_modified(newest + later)
        .expect("dated index");
}

/// A worktree added from a linked worktree receives every ignored path of that worktree,
/// when Git checks it out and the copy brings the ignored files.
#[test]
fn worktree_added_from_a_linked_worktree_receives_all_ignored_state() {
    let fixture: Fixture = fixture("copy-linked");
    let (repo, one): (PathBuf, PathBuf) = linked_source(&fixture);
    // An index no newer than the newest file: no snapshot can vouch for the source.
    date_the_index(repo.as_path(), one.as_path(), Duration::ZERO);
    let created: Observed = run_wrapped(
        &fixture,
        one.as_path(),
        &["worktree", "add", "--quiet", "-b", "two", "../two"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    // The main checkout's `.cache` (directory, rules file, sibling) and `heavy` (directory, data) arrived in `one`, which
    // `two` copies in turn.
    assert_eq!(
        stderr_of(&created),
        format!(
            "monochromatic-git-policy-cli: copied 5 ignored filesystem entries from \"{}\" into 1 new worktree.\n",
            one.display()
        ),
        // What: the copy's own listing of the source's ignored state, read only because this assertion failed.
        // Why:  it starts real Git, and a green run must start no process it did not start on `main`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // an argument of the failing assertion only
        // ```
        "the source worktree's ignored state, as the wrapper's own selection lists it: {}",
        ignored_state_the_wrapper_finds(one.as_path())
    );
    let two: PathBuf = fixture.root.join("two");
    assert!(two.join(RULES_FILE).exists());
    assert_eq!(
        std::fs::read(two.join("heavy/data")).expect("heavy copied"),
        b"payload\n"
    );
    assert_scanner_has_rules(&check_all(&fixture, two.as_path()));
    remove(&fixture);
}

/// The same add,
/// when a btrfs snapshot of the source serves it:
/// the ignored files arrive with the snapshot,
/// and the add still says so.
#[test]
fn worktree_added_by_a_snapshot_of_a_linked_worktree_says_its_ignored_state_arrived() {
    let fixture: Fixture = fixture("copy-linked-snapshot");
    // Only btrfs can snapshot; a run elsewhere states that it has none.
    if !on_btrfs_or_acknowledged(&fixture, "copy-linked-snapshot") {
        remove(&fixture);
        return;
    }
    let (repo, one): (PathBuf, PathBuf) = linked_source(&fixture);
    // An index newer than every file: the source can be proven clean, so the snapshot serves.
    date_the_index(repo.as_path(), one.as_path(), Duration::from_secs(1));
    let created: Observed = run_wrapped(
        &fixture,
        one.as_path(),
        &["worktree", "add", "--quiet", "-b", "two", "../two"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let two: PathBuf = fixture.root.join("two");
    assert_eq!(
        std::fs::read(two.join("heavy/data")).expect("heavy arrived"),
        b"payload\n"
    );
    assert!(two.join(RULES_FILE).exists());
    assert_eq!(
        stderr_of(&created),
        format!(
            "monochromatic-git-policy-cli: copied the ignored files of \"{}\" into 1 new worktree with a snapshot of it.\n",
            one.display()
        )
    );
    remove(&fixture);
}

/// A main checkout without a rules file copies nothing,
/// and the scanner in the new worktree fails closed.
#[test]
fn a_source_without_the_rules_file_copies_nothing_and_the_scanner_fails_closed() {
    let fixture: Fixture = fixture("copy-absent");
    let repo: PathBuf = repository_with_rules(&fixture, false);
    let created: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "one", "../one"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let one: PathBuf = fixture.root.join("one");
    assert!(!one.join(".cache").exists());
    assert_scanner_failed_closed(&check_all(&fixture, one.as_path()), one.as_path());
    remove(&fixture);
}

/// A main checkout whose configuration names no rules file still hands over its ignored state:
/// the copy reads no configuration.
#[test]
fn a_main_checkout_without_a_configured_rules_file_still_copies_its_ignored_state() {
    let fixture: Fixture = fixture("copy-unconfigured");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b".cache/\n").expect("gitignore");
    std::fs::create_dir_all(repo.join(".cache")).expect("cache");
    std::fs::write(repo.join(RULES_FILE), b"rules\n").expect("rules");
    let created: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "one", "../one"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    assert!(
        stderr_without_wait_notices(&created).starts_with("monochromatic-git-policy-cli: copied "),
        "{}",
        stderr_of(&created)
    );
    assert_eq!(
        std::fs::read(fixture.root.join("one").join(RULES_FILE)).expect("copied"),
        b"rules\n"
    );
    remove(&fixture);
}

/// A worktree Git registers with relative paths (the option,
/// or the user's `worktree.useRelativePaths`) is copied into like any other.
#[test]
fn a_worktree_registered_with_relative_paths_is_copied_into() {
    let fixture: Fixture = fixture("copy-relative-paths");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    let option: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--relative-paths",
            "-b",
            "one",
            "../one",
        ],
    );
    assert_eq!(option.code, Some(0), "{}", stderr_of(&option));
    assert!(
        stderr_without_wait_notices(&option).starts_with("monochromatic-git-policy-cli: copied "),
        "{}",
        stderr_of(&option)
    );
    assert_eq!(
        std::fs::read(fixture.root.join("one").join(RULES_FILE)).expect("copied"),
        format!("{}\n", needle()).into_bytes()
    );
    let configured: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "-c",
            "worktree.useRelativePaths=true",
            "worktree",
            "add",
            "--quiet",
            "-b",
            "two",
            "../two",
        ],
    );
    assert_eq!(configured.code, Some(0), "{}", stderr_of(&configured));
    assert!(
        stderr_without_wait_notices(&configured)
            .starts_with("monochromatic-git-policy-cli: copied "),
        "{}",
        stderr_of(&configured)
    );
    assert_eq!(
        std::fs::read(fixture.root.join("two").join(RULES_FILE)).expect("copied"),
        format!("{}\n", needle()).into_bytes()
    );
    remove(&fixture);
}

/// A command Git expands from an alias into `worktree add` is copied too,
/// and a failed Git keeps its own status.
#[test]
fn an_aliased_worktree_add_is_copied_and_git_failures_keep_their_status() {
    let fixture: Fixture = fixture("copy-alias");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    let aliased: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "-c",
            "alias.wta=worktree add",
            "wta",
            "--quiet",
            "-b",
            "one",
            "../one",
        ],
    );
    assert_eq!(aliased.code, Some(0), "{}", stderr_of(&aliased));
    assert!(fixture.root.join("one").join(RULES_FILE).exists());
    // Git refuses a branch that exists: its status is kept and nothing is copied or summarized.
    let refused: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "one", "../again"],
    );
    assert_eq!(refused.code, Some(255), "{}", stderr_of(&refused));
    assert!(!stderr_of(&refused).contains("monochromatic-git-policy-cli: copied"));
    // Nothing was copied into the destination Git refused. What may stand there is the wrapper's own reservation of it:
    //  an empty subvolume Git's failure leaves to the ladder to remove on btrfs, and an empty directory elsewhere, which
    //  Git fills when the same add is asked for again.
    let again: PathBuf = fixture.root.join("again");
    match std::fs::read_dir(&again) {
        Ok(listing) => assert_eq!(
            listing.count(),
            0,
            "the destination holds nothing but the wrapper's empty reservation"
        ),
        Err(error) => assert_eq!(
            error.kind(),
            std::io::ErrorKind::NotFound,
            "the destination is absent or empty: {error}"
        ),
    }
    remove(&fixture);
}

/// A copy interrupted before it finished is recovered by the next command run from a linked worktree:
/// the staged files are installed,
/// the recovery is reported,
/// and the scanner then finds its rules.
#[test]
fn an_interrupted_copy_is_recovered_by_the_next_command() {
    let fixture: Fixture = fixture("copy-recovery");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    let opted_out: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--no-worktree-copy",
            "--quiet",
            "-b",
            "one",
            "../one",
        ],
    );
    assert_eq!(opted_out.code, Some(0));
    let one: PathBuf = std::fs::canonicalize(fixture.root.join("one")).expect("canonical worktree");
    assert!(!one.join(RULES_FILE).exists());
    // The state an interrupted copy leaves: a staged journal for the registered worktree, nothing installed.
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let context: GitContext = GitContext {
        real_git: PathBuf::from(crate::support_program_names_and_time_bound::REAL_GIT),
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let snapshot: StagedSnapshot = stage_ignored_snapshot(
        &context,
        std::fs::canonicalize(repo.as_path())
            .expect("canonical source")
            .as_path(),
        new_stage_container(one.as_path())
            .expect("container")
            .as_path(),
        &[],
        &CopySelection::MainCheckout,
    )
    .expect("staged");
    create_journal_for(
        common.as_path(),
        one.as_path(),
        &snapshot,
        &dead_copy_owner(),
    )
    .expect("journal");
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1
    );
    // A read-only command from the linked worktree recovers it before Git runs.
    let status: Observed = run_wrapped(
        &fixture,
        one.as_path(),
        &["rev-parse", "--is-inside-work-tree"],
    );
    assert_eq!(status.code, Some(0), "{}", stderr_of(&status));
    assert_eq!(status.stdout, b"true\n");
    assert_eq!(
        stderr_of(&status),
        "monochromatic-git-policy-cli: recovered ignored-state copies for 1 worktree transaction.\n"
    );
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty()
    );
    assert!(one.join(RULES_FILE).exists());
    assert_scanner_has_rules(&check_all(&fixture, one.as_path()));
    // Recovery is not repeated.
    let again: Observed = run_wrapped(
        &fixture,
        one.as_path(),
        &["rev-parse", "--is-inside-work-tree"],
    );
    assert!(again.stderr.is_empty(), "{}", stderr_of(&again));
    remove(&fixture);
}

/// A copy killed while it was still staging,
/// before any journal existed,
/// leaves a stage that the next command removes:
/// the stage is reported once,
/// its claim goes,
/// and the command then runs as usual.
#[test]
fn a_stage_abandoned_before_its_journal_is_removed_by_the_next_command() {
    let fixture: Fixture = fixture("copy-abandoned-stage");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    let opted_out: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--no-worktree-copy",
            "--quiet",
            "-b",
            "one",
            "../one",
        ],
    );
    assert_eq!(opted_out.code, Some(0));
    let one: PathBuf = std::fs::canonicalize(fixture.root.join("one")).expect("canonical worktree");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    // The state a killed copy leaves: the claim, and a half-filled private stage that no journal names.
    let claim =
        claim_stage_for(common.as_path(), one.as_path(), &dead_copy_owner()).expect("claim");
    let stage: PathBuf = claim.container().to_path_buf();
    std::fs::create_dir(stage.as_path()).expect("stage");
    std::fs::set_permissions(stage.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("private");
    std::fs::create_dir(stage.join("payload")).expect("payload");
    std::fs::write(stage.join("payload/partial"), b"copied so far").expect("partial copy");
    let status: Observed = run_wrapped(
        &fixture,
        one.as_path(),
        &["rev-parse", "--is-inside-work-tree"],
    );
    assert_eq!(status.code, Some(0), "{}", stderr_of(&status));
    assert_eq!(status.stdout, b"true\n");
    assert!(
        stderr_of(&status).starts_with("monochromatic-git-policy-cli: removed the stage "),
        "{}",
        stderr_of(&status)
    );
    assert!(!stage.exists());
    assert!(!stage_claims_exist(common.as_path()).expect("claims"));
    // Removal is not repeated.
    let again: Observed = run_wrapped(
        &fixture,
        one.as_path(),
        &["rev-parse", "--is-inside-work-tree"],
    );
    assert!(again.stderr.is_empty(), "{}", stderr_of(&again));
    remove(&fixture);
}

/// Git runs a smudge filter while it checks out the new worktree;
/// a worktree that filter creates through the wrapper is an add of its own:
/// it settles itself from its own source,
/// with its own summary,
/// and the outer add copies into its own worktree only.
/// No lock or lease is passed to the filter,
/// so nothing waits.
/// (A hook used to play this part;
/// the wrapper supports no external hook program,
/// and a filter is a program Git starts with the same environment.)
#[test]
fn a_filter_that_creates_a_worktree_through_the_wrapper_settles_it_itself() {
    let fixture: Fixture = fixture("copy-filter-nested");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    let filter: PathBuf = fixture.root.join("smudge-filter");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        filter.as_path(),
        b"#!/bin/sh\ncat\nif [ ! -e ../nested ]; then\n  printf 'ran' > ../filter-ran\n  \"$CLI_GIT_TEST_WRAPPER\" worktree add --quiet -b nested ../nested >&2 || exit 1\nfi\n",
    );
    std::fs::write(repo.join(".gitattributes"), b"*.probe filter=probe\n").expect("attributes");
    std::fs::write(repo.join("x.probe"), b"probe\n").expect("probe file");
    crate::support_running_a_command_and_reading_the_answer::git(
        &fixture,
        repo.as_path(),
        &["add", "--", ".gitattributes", "x.probe"],
    );
    crate::support_running_a_command_and_reading_the_answer::git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=probe"],
    );
    crate::support_running_a_command_and_reading_the_answer::git(
        &fixture,
        repo.as_path(),
        &[
            "config",
            "filter.probe.smudge",
            filter.to_str().expect("UTF-8"),
        ],
    );
    // A source whose tracked files are all older than its index is cloned or snapshotted by the worktree ladder, and then
    //  Git checks nothing out and runs no filter. Whether the files are older depends on whether a second boundary fell
    //  between writing them and committing, so an untracked file that no ignore rule covers makes the source dirty on
    //  every host and leaves the checkout, which is what this control is about, to Git.
    std::fs::write(repo.join("untracked-so-git-checks-out.txt"), b"u\n").expect("untracked file");
    // Git puts its own directory first on a child's PATH, so the filter names the wrapper explicitly.
    let created: Observed = observe(
        wrapped(&fixture)
            .current_dir(&repo)
            .env("CLI_GIT_TEST_WRAPPER", fixture.root.join("bin/git"))
            .args(["worktree", "add", "--quiet", "-b", "one", "../one"]),
        b"",
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    assert_eq!(
        std::fs::read(fixture.root.join("filter-ran")).expect("the filter ran"),
        b"ran"
    );
    assert!(
        fixture.root.join("nested/.git").exists(),
        "the nested creation ran"
    );
    assert!(
        fixture.root.join("one").join(RULES_FILE).exists(),
        "the outer copy finished"
    );
    // The outer add copies into its own worktree only; the nested add's source is the half-made `one`, which the outer add
    //  is still filling, so the nested add copies nothing, says why, and writes no summary, while the outer add wrote one.
    assert!(!fixture.root.join("nested").join(RULES_FILE).exists());
    let said: String = stderr_of(&created);
    assert!(
        said.contains("was made, but it received no ignored-state copy")
            && said.contains("is itself being filled by another `git worktree add`"),
        "the nested add says why it copied nothing: {said}"
    );
    assert_eq!(said.matches(" into 1 new worktree.\n").count(), 1, "{said}");
    remove(&fixture);
}

/// What:
///  A copy interrupted from the main checkout is made by the first command run in the worktree whose files it fills,
///  and a command in another worktree leaves it there and says which worktree makes it.
/// Why:
///  The copy is that worktree's own work:
/// staging and installing the main checkout's ignored state costs what that tree costs,
/// and a command in another worktree gains nothing from it
/// (`doc/planning/cli-git-owed-copy-off-other-commands-path.md`).
/// The copy must still be made,
/// and the first command run in the worktree is what makes it.
#[test]
fn an_interrupted_main_checkout_copy_is_made_by_the_first_command_in_its_worktree() {
    let fixture: Fixture = fixture("copy-recovery-main");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    // `one` stands as a kill between Git's checkout and the copy leaves it: registered, with a whole checkout and no
    // ignored state of its own.
    assert_eq!(
        run_wrapped(
            &fixture,
            repo.as_path(),
            &[
                "worktree",
                "add",
                "--no-worktree-copy",
                "--quiet",
                "-b",
                "one",
                "../one"
            ],
        )
        .code,
        Some(0)
    );
    let one: PathBuf = std::fs::canonicalize(fixture.root.join("one")).expect("canonical worktree");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let context: GitContext = GitContext {
        real_git: PathBuf::from(crate::support_program_names_and_time_bound::REAL_GIT),
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let snapshot: StagedSnapshot = stage_ignored_snapshot(
        &context,
        std::fs::canonicalize(repo.as_path())
            .expect("canonical source")
            .as_path(),
        new_stage_container(one.as_path())
            .expect("container")
            .as_path(),
        &[],
        &CopySelection::MainCheckout,
    )
    .expect("staged");
    create_journal_for(
        common.as_path(),
        one.as_path(),
        &snapshot,
        &dead_copy_owner(),
    )
    .expect("journal");
    // A creation in the main checkout is a command in another worktree: it says nothing of the worktree whose files are
    // missing, writes nothing there, and copies the main checkout's state into its own new worktree only.
    let elsewhere: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "two", "../two"],
    );
    assert_eq!(elsewhere.code, Some(0), "{}", stderr_of(&elsewhere));
    assert!(
        !one.join(RULES_FILE).exists(),
        "no command in another worktree fills it: {}",
        stderr_of(&elsewhere)
    );
    assert!(
        !one.join("heavy/data").exists(),
        "{}",
        stderr_of(&elsewhere)
    );
    let said_elsewhere: String = stderr_of(&elsewhere);
    assert!(
        !said_elsewhere.contains(one.to_string_lossy().as_ref())
            && !said_elsewhere.contains("is still owed"),
        "a command in another worktree says nothing of the copy owed there: {said_elsewhere}"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "the journal stays for the worktree whose command makes the copy"
    );
    assert!(
        fixture.root.join("two").join(RULES_FILE).exists(),
        "the creating command still copies into its own worktree"
    );
    assert!(fixture.root.join("two").join("heavy/data").exists());
    let diagnosed: Observed = run_wrapped(
        &fixture,
        fixture.root.join("two").as_path(),
        &["monochromatic-git-policy-cli", "doctor"],
    );
    let diagnosis: String = stderr_of(&diagnosed);
    assert_eq!(diagnosed.code, Some(0), "{diagnosis}");
    assert!(
        diagnosis.contains(one.to_string_lossy().as_ref()),
        "doctor names the worktree whose copy is owed: {diagnosis}"
    );
    assert!(
        diagnosis.contains("the first command run in that worktree makes it"),
        "doctor names the way on: {diagnosis}"
    );
    // The first command run in `one` makes the copy that worktree owes, before it does anything of its own.
    let made: Observed = run_wrapped(
        &fixture,
        one.as_path(),
        &["rev-parse", "--is-inside-work-tree"],
    );
    assert_eq!(made.code, Some(0), "{}", stderr_of(&made));
    assert!(
        stderr_of(&made).starts_with("monochromatic-git-policy-cli: recovered ignored-state copies for 1 worktree transaction.\n"),
        "{}",
        stderr_of(&made)
    );
    assert_eq!(
        std::fs::read(one.join(RULES_FILE)).expect("the recovered copy carries the rules file"),
        format!("{}\n", needle()).into_bytes()
    );
    assert!(
        one.join("heavy/data").exists(),
        "the recovered copy carries the whole ignored state of the main checkout"
    );
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty(),
        "a finished copy takes its journal with it"
    );
    remove(&fixture);
}

/// Moving a worktree registers nothing new,
/// so it succeeds from either kind of source and prints no summary.
#[test]
fn moving_a_worktree_is_forwarded_and_prints_no_summary() {
    let fixture: Fixture = fixture("copy-move");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    assert_eq!(
        run_wrapped(
            &fixture,
            repo.as_path(),
            &["worktree", "add", "--quiet", "-b", "one", "../one"],
        )
        .code,
        Some(0)
    );
    let moved: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "move", "../one", "../moved"],
    );
    assert_eq!(moved.code, Some(0), "{}", stderr_of(&moved));
    assert!(moved.stderr.is_empty(), "{}", stderr_of(&moved));
    assert!(fixture.root.join("moved").join(RULES_FILE).exists());
    let moved_again: Observed = run_wrapped(
        &fixture,
        fixture.root.join("moved").as_path(),
        &["worktree", "move", "../moved", "../final"],
    );
    assert_eq!(moved_again.code, Some(0), "{}", stderr_of(&moved_again));
    assert!(moved_again.stderr.is_empty(), "{}", stderr_of(&moved_again));
    remove(&fixture);
}

/// A named pipe in the ignored state cannot be copied into a worktree:
/// the copy leaves it out,
/// says so once with the system's own name for it,
/// and copies the rest of the ignored state.
#[test]
fn a_fifo_in_the_ignored_state_is_left_out_and_the_rest_is_copied() {
    let fixture: Fixture = fixture("copy-fifo-left-out");
    let repo: PathBuf = repository_with_rules(&fixture, true);
    // The rules file becomes a named pipe; every other ignored entry of the source must reach the new worktree.
    std::fs::remove_file(repo.join(RULES_FILE)).expect("rules file goes away");
    let pipe = std::ffi::CString::new(repo.join(RULES_FILE).as_os_str().as_encoded_bytes())
        .expect("pipe path");
    // SAFETY: `pipe` is a NUL-terminated path that outlives the call.
    assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0, "mkfifo");
    let created: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "one", "../one"],
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    assert!(
        stderr_of(&created)
            .contains("left out 1 ignored entry that cannot be copied into a worktree from "),
        "{}",
        stderr_of(&created)
    );
    assert!(
        stderr_of(&created).contains(RULES_FILE),
        "the notice names the entry: {}",
        stderr_of(&created)
    );
    let one: PathBuf = fixture.root.join("one");
    assert!(
        one.join(".cache/other.txt").exists(),
        "the rest of the cache arrived"
    );
    assert!(
        one.join("heavy/data").exists(),
        "the other ignored directory arrived"
    );
    assert!(
        !one.join(RULES_FILE).exists(),
        "the pipe is no file of the new worktree"
    );
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty()
    );
    remove(&fixture);
}

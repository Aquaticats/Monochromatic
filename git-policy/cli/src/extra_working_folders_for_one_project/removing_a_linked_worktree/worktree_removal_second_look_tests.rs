//! What:
//!  Controls of the proof a removal makes again immediately before it destroys anything.
//! Why:
//!   Every reading the proof takes must be shown to keep a worktree when it fails,
//!  and the reading that lets the removal go must be shown to exist,
//!  or a proof that always answered "keep" would pass every control but the last one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const why = whyTheWorktreeStays(look, worktree, admin); expect(why).toContain('process 4242 is working in it');
//! ```

use super::{
    FileComparisonControls,
    SecondLook,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_compare_entry_match::{
    COMPARE_BUFFER_BYTES,
    LIVE_REGULAR_FILE_OPENER,
    OpensRegularFiles,
};
use crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_file_memory::ComparisonMemory;
/// Where the records of a worktree about to go are copied.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::SNAPSHOT_DIRECTORY;
/// How a push ended.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::PushOutcome;
/// The record of a failed push nobody has seen.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::record_push_failure;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  The proof's answer for one fixture.
/// Why:
///  Every control here asks what keeps a worktree or what lets it go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const why = whyTheWorktreeStays(look, worktree, admin); // string | undefined
/// ```
fn why_the_worktree_stays(
    look: &SecondLook<'_>,
    worktree: &Path,
    admin: &Path,
) -> Option<String> {
    return super::why_the_worktree_stays(
        look,
        worktree,
        admin,
        &super::Creation::Ordinary,
        &mut None,
    );
}

/// A repository and one linked worktree of it,
/// with the ignore rules a control writes in its first commit.
struct Fixture {
    /// The fixture directory that holds both.
    root: PathBuf,
    /// The main checkout,
    /// which is also the worktree the ignored files are compared with.
    main: PathBuf,
    /// The common Git directory.
    common: PathBuf,
    /// The linked worktree.
    worktree: PathBuf,
}

impl Fixture {
    /// The registration of the linked worktree.
    fn admin(&self) -> PathBuf {
        return self.common.join("worktrees").join("topic");
    }
}

/// What:
///  The repository every control here works on.
/// Why:
///  The proof reads the registrations,
///  the worktree's own Git directory and its ignored files,
///  so a control needs all three in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aRepositoryWithAWorktree('.claude/\n*.log\n');
/// ```
fn a_repository_with_a_worktree(
    name: &str,
    rules: &str,
) -> Fixture {
    return a_repository_with_a_worktree_added_after(name, rules, Duration::ZERO);
}

/// What:
///  That repository,
///  with the worktree's own folder made `made_before` ahead of the add.
/// Why:
///   Git makes the folder as it adds a worktree,
///  and writes the registration a moment later,
///  so the folder is always the older of the two.
///  A control that reads what a folder's birth time decides needs that window wide enough to place a process inside it,
///  and a directory that exists and is empty is a path Git adds into,
///  which is the shape `git worktree add` answers the same way as for one that does not exist yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aRepositoryWithAWorktreeAddedAfter('folder-first', '.claude/\n', 1200);
/// ```
fn a_repository_with_a_worktree_added_after(
    name: &str,
    rules: &str,
    made_before: Duration,
) -> Fixture {
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "main");
    let tracked: PathBuf = main.join("README.md");
    std::fs::write(tracked.as_path(), b"# fixture\n").expect("a tracked file");
    let ignored: PathBuf = main.join(".gitignore");
    std::fs::write(ignored.as_path(), rules.as_bytes()).expect("the ignore rules");
    age(tracked.as_path());
    age(ignored.as_path());
    git(main.as_path(), &["add", "--", "README.md", ".gitignore"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=a tracked file"],
    );
    let worktree: PathBuf = root.join("topic");
    if made_before > Duration::ZERO {
        std::fs::create_dir(worktree.as_path()).expect("the folder the worktree is added into");
        std::thread::sleep(made_before);
    }
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let common: PathBuf =
        std::fs::canonicalize(main.join(".git")).expect("the common Git directory");
    return Fixture {
        root,
        main,
        common,
        worktree: std::fs::canonicalize(worktree.as_path()).expect("the worktree's real path"),
    };
}

/// What:
///  A process table holding one process whose working folder is `working`,
///  and the machine's uptime beside it.
/// Why:
///  The proof reads a process table the caller names,
///  so a control gives its own and its answer never depends on the machine's programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWithOneProcess(root, 4242, worktree);
/// ```
fn a_table_with_one_process(
    root: &Path,
    pid: u32,
    working: &Path,
) -> PathBuf {
    let table: PathBuf = root.join("proc");
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    std::os::unix::fs::symlink(working, entry.join("cwd"))
        .expect("the working folder of the process");
    std::fs::write(table.join("uptime"), b"1000.00 0.00\n").expect("the machine's uptime");
    let mut fields: Vec<String> = vec![String::from("R")];
    for _unused in 0..18 {
        fields.push(String::from("0"));
    }
    fields.push(String::from("100"));
    std::fs::write(
        entry.join("stat"),
        format!("{pid} (a helper) {}\n", fields.join(" ")),
    )
    .expect("the process's own row");
    return table;
}

/// What:
///  A process table holding one hidden process,
///  with a readable command line when this control gives one.
/// Why:
///  The proof reads a process table the caller names,
///  and a process that hides its working folder keeps nothing by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWithAHiddenProcess(root, 4242, undefined);
/// ```
fn a_table_with_a_hidden_process(
    root: &Path,
    pid: u32,
    command_line: Option<&[u8]>,
) -> PathBuf {
    let table: PathBuf = root.join("proc");
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    std::fs::write(
        entry.join("cwd"),
        b"not a link, so nothing can be read from it",
    )
    .expect("a working folder that cannot be read");
    if let Some(bytes) = command_line {
        std::fs::write(entry.join("cmdline"), bytes).expect("a readable command line");
    }
    return table;
}

/// What:
///  A hidden process keeps no worktree on the second look,
///  whichever mount namespace it stands in.
/// Why:
///  Only readable evidence keeps a worktree,
///  and a hidden process that shows none keeps nothing.
#[test]
fn a_hidden_process_with_no_evidence_does_not_stop_the_second_look() {
    for name in ["second-look-hidden-elsewhere", "second-look-hidden-here"] {
        let fixture: Fixture = a_repository_with_a_worktree(name, ".claude/\n");
        let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
            git_context();
        let table: PathBuf = a_table_with_a_hidden_process(fixture.root.as_path(), 4242, None);
        let look: SecondLook<'_> = SecondLook {
            context: &context,
            common_dir: fixture.common.as_path(),
            proc_root: table.as_path(),
            landed_on: None,
            source: Some(fixture.main.as_path()),
            file_comparison: None,
        };
        assert_eq!(
            why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path()),
            None,
            "a hidden process with no evidence does not keep the worktree"
        );
    }
}

/// What:
///  A hidden process whose readable command line names a path in the worktree stops the second look.
/// Why:
///  A path its command line names there is readable evidence that it works in the worktree.
#[test]
fn a_hidden_process_naming_the_worktree_on_its_command_line_stops_the_second_look() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-hidden-command-line", ".claude/\n");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let named_file: PathBuf = fixture.worktree.join("README.md");
    let mut line: Vec<u8> = b"a-tool\0".to_vec();
    line.extend_from_slice(named_file.to_string_lossy().as_bytes());
    line.push(0);
    let table: PathBuf =
        a_table_with_a_hidden_process(fixture.root.as_path(), 4242, Some(line.as_slice()));
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: table.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: None,
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    let said: String = why.expect("a hidden process naming a path in the worktree keeps it");
    assert!(
        said.contains("process 4242 names a path in it on its command line"),
        "the reason names the evidence: {said}"
    );
}

/// What:
///  A proof nobody stands in the way of answers nothing,
///  which is what lets a removal go.
/// Why:
///   Every other control here proves a worktree stays,
///  and a proof that answered "keep" for ever would pass all of them:
///  this is the one that says the question can be answered "go".
#[test]
fn nothing_in_the_way_of_a_clean_worktree_is_no_reason_to_keep_it() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-clean", ".claude/\n");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: None,
    };
    assert_eq!(
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path()),
        None,
        "a clean worktree with nothing inside it may go"
    );
}

/// What:
///  A worktree a process is working in stays,
///  and the reason names the process.
/// Why:
///   A process whose working folder is the worktree is a person's shell or a build,
///  and removing it pulls the files out from under them.
///  The service reads the machine's process table,
///  which is the same reading this control makes with a table of its own.
#[test]
fn a_worktree_a_process_is_working_in_stays_on_the_second_look() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-busy", ".claude/\n");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf =
        a_table_with_one_process(fixture.root.as_path(), 4242, fixture.worktree.as_path());
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: table.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: None,
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    assert_eq!(
        why,
        Some(String::from(
            "process 4242 is working in it; `ps --pid 4242 --format lstart=,args=` shows its program and when it started to a person"
        ))
    );
}

/// What:
///  A worktree holding another registered worktree inside it stays,
///  and the reason names the nested one.
/// Why:
///  The nested checkout is a directory of the outer worktree,
///  usually under a name Git ignores,
///  so a removal of the outer one takes the nested worktree's files and its own record with it.
#[test]
fn a_worktree_another_worktree_was_added_inside_stays_on_the_second_look() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-nested", ".claude/\n");
    let inside: PathBuf = fixture.worktree.join(".claude/worktrees/b");
    git(
        fixture.worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "sub",
            inside.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: None,
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    let said: String = why.expect("a worktree holding another registered worktree stays");
    assert!(
        said.contains("another worktree this repository registers is inside it"),
        "{said}"
    );
    assert!(
        said.contains(inside.display().to_string().as_str()),
        "the reason names the nested worktree: {said}"
    );
}

/// What:
///  A worktree holding another worktree on a detached `HEAD` inside it stays as well,
///  and the reason names the nested one.
/// Why:
///  A worktree Git registers with no branch is a state Git makes itself,
///  and the files it holds exist nowhere else:
///  an edit to a tracked file there,
///  and a commit only its own `HEAD` names.
///  A registration reader that keeps only branch-bearing registrations cannot see it,
///  so a removal of the outer worktree takes those files and that record with it.
#[test]
fn a_worktree_a_detached_worktree_was_added_inside_stays_on_the_second_look() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-nested-detached", ".claude/\n");
    let inside: PathBuf = fixture.worktree.join(".claude/worktrees/detached");
    git(
        fixture.worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            inside.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    std::fs::write(
        inside.join("README.md"),
        b"# an edit that exists nowhere else\n",
    )
    .expect("an edit in the nested worktree");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: None,
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    let said: String = why.expect("a worktree holding a detached worktree stays");
    assert!(
        said.contains("another worktree this repository registers is inside it"),
        "{said}"
    );
    assert!(
        said.contains(inside.display().to_string().as_str()),
        "the reason names the nested worktree: {said}"
    );
}

/// What:
///  A worktree whose path holds a byte that is not UTF-8 keeps the worktree around it too.
/// Why:
///  The registration's `gitdir` record names its worktree by bytes,
///  and a reader that turned those bytes into text put a replacement character where the byte was,
///  so the path it then canonicalized named nothing,
///  the registration was skipped as one to read,
///  and a removal of the worktree around it took that worktree's files and its own record with it.
///  Nothing forces such a name and nothing prevents one,
///  so the reading has to keep every byte it was given.
#[test]
fn a_worktree_inside_one_whose_path_is_not_text_stays_on_the_second_look() {
    if !in_a_fixture_root_taking_any_name(
        "extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_second_look::tests::a_worktree_inside_one_whose_path_is_not_text_stays_on_the_second_look",
    ) {
        return;
    }
    use std::os::unix::ffi::OsStringExt;
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-nested-not-text", ".claude/\n");
    let inside: PathBuf = fixture.worktree.join(OsString::from_vec(
        b".claude/worktrees/det\xffached".to_vec(),
    ));
    git(
        fixture.worktree.as_path(),
        &[
            OsString::from("worktree"),
            OsString::from("add"),
            OsString::from("--quiet"),
            OsString::from("--detach"),
            inside.as_os_str().to_os_string(),
        ],
    );
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: None,
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    let said: String = why.expect("a worktree holding one whose path is not text stays");
    assert!(
        said.contains("another worktree this repository registers is inside it"),
        "{said}"
    );
}

/// What:
///  A worktree holding an ignored file the worktree the proof was made from does not hold stays,
///  and the reason names the file.
/// Why:
///  Git deletes what it ignores without a word,
///  so the ignored files are the one hole Git's own refusal leaves.
#[test]
fn a_worktree_holding_an_ignored_file_the_compared_worktree_does_not_hold_stays() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-ignored", "*.log\n");
    std::fs::write(
        fixture.worktree.join("person.log").as_path(),
        b"what the person wrote\n",
    )
    .expect("an ignored file");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: None,
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    let said: String = why.expect("an ignored file nothing else holds keeps the worktree");
    assert!(
        said.contains("person.log"),
        "the reason names the file: {said}"
    );
}

/// What:
///  A worktree its own files keep leaves no removal snapshot of its failed push,
///  and the look that lets it go takes one.
/// Why:
///  The snapshot is told to the next command as pushes that failed,
///  once the worktree is gone;
///  one of a worktree that stayed would tell a notice the person had read there long before.
#[test]
fn a_worktree_its_files_keep_leaves_no_removal_snapshot() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-no-snapshot", "*.log\n");
    record_push_failure(
        fixture.admin().as_path(),
        "refs/heads/topic",
        "0123456789abcdef0123456789abcdef01234567",
        PushOutcome::Refused,
        "refused by test policy",
    )
    .expect("a push failure nobody has seen");
    let own_file: PathBuf = fixture.worktree.join("person.log");
    std::fs::write(own_file.as_path(), b"what the person wrote\n").expect("an ignored file");
    let snapshots: PathBuf = fixture.common.join(SNAPSHOT_DIRECTORY);
    let kept: String = the_second_look_names(&fixture).expect("the ignored file keeps it");
    assert!(kept.contains("person.log"), "{kept}");
    assert!(
        !snapshots.exists(),
        "a worktree that stays has nothing to tell after it is gone"
    );
    std::fs::remove_file(own_file.as_path()).expect("the person takes the file away");
    assert_eq!(the_second_look_names(&fixture), None);
    assert!(
        snapshots.exists(),
        "the failure is copied before the worktree goes"
    );
    remove(fixture.root.as_path());
}

/// What:
///  An ordinary add's ignored file the compared checkout changed after the add goes,
///  and a sibling that joined its folder after the add does not keep it.
/// Why:
///  The ordinary add dates its copied files by the record it writes after the copy;
///  a relink or a sibling after it moves the folder's times and leaves the file as the add gave it.
#[test]
fn an_ordinary_add_ignored_file_main_changed_after_the_add_goes() {
    use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::ADDED_RECORD_NAME;
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-ordinary-main-changed", "*.secret\n");
    let folder: PathBuf = fixture.worktree.join("local");
    std::fs::create_dir_all(folder.as_path()).expect("the folder");
    std::fs::write(
        folder.join("draft.secret").as_path(),
        b"as the add gave it\n",
    )
    .expect("the add's copied file");
    std::fs::write(
        fixture.admin().join(ADDED_RECORD_NAME).as_path(),
        fixture.worktree.to_str().expect("a text path").as_bytes(),
    )
    .expect("the add's record");
    std::fs::write(
        folder.join("sibling.secret").as_path(),
        b"a later sibling\n",
    )
    .expect("the worktree's sibling");
    std::fs::create_dir_all(fixture.main.join("local").as_path()).expect("main's folder");
    std::fs::write(
        fixture.main.join("local/sibling.secret").as_path(),
        b"a later sibling\n",
    )
    .expect("main's sibling");
    std::fs::write(
        fixture.main.join("local/draft.secret").as_path(),
        b"main's newer bytes\n",
    )
    .expect("main's newer file");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: None,
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    assert!(why.is_none(), "the worktree goes: {why:?}");
}

/// What:
///  An ordinary add's differing ignored file whose add record is missing or names another path stays,
///  and the reason names the file.
/// Why:
///  Without a readable record of the add that carried the file in,
///  nothing can prove it unchanged;
///  a damaged record must not date the file either.
#[test]
fn an_ordinary_add_ignored_file_without_a_good_record_stays() {
    use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::ADDED_RECORD_NAME;
    for (label, record) in [
        ("second-look-ordinary-missing-record", None),
        (
            "second-look-ordinary-damaged-record",
            Some("another/worktree\n"),
        ),
    ] {
        let fixture: Fixture = a_repository_with_a_worktree(label, "*.secret\n");
        std::fs::write(
            fixture.worktree.join("draft.secret").as_path(),
            b"as the add gave it\n",
        )
        .expect("the add's copied file");
        // The record's modification time must stand strictly after the file's change time,
        // or a missing path check alone keeps the worktree through the clock tick.
        std::thread::sleep(Duration::from_millis(20));
        if let Some(bytes) = record {
            std::fs::write(
                fixture.admin().join(ADDED_RECORD_NAME).as_path(),
                bytes.as_bytes(),
            )
            .expect("the add's record");
        }
        std::fs::write(
            fixture.main.join("draft.secret").as_path(),
            b"main's newer bytes\n",
        )
        .expect("main's newer file");
        let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
            git_context();
        let empty: PathBuf = fixture.root.join("proc");
        std::fs::create_dir(empty.as_path()).expect("an empty process table");
        let look: SecondLook<'_> = SecondLook {
            context: &context,
            common_dir: fixture.common.as_path(),
            proc_root: empty.as_path(),
            landed_on: None,
            source: Some(fixture.main.as_path()),
            file_comparison: None,
        };
        let why: Option<String> =
            why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
        let said: String = why.expect("a file with no good add record keeps the worktree");
        assert!(
            said.contains("draft.secret"),
            "the reason names the file: {said}"
        );
        remove(fixture.root.as_path());
    }
}

/// What:
///  A worktree with no worktree the ignored files could be compared with stays,
///  and the reason says there is none.
/// Why:
///  A merge that ran in a repository without a worktree made no comparison,
///  and nothing then proves the ignored files are the repository's.
#[test]
fn a_worktree_with_no_compared_worktree_stays_on_the_second_look() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-no-source", ".claude/\n");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        landed_on: None,
        source: None,
        file_comparison: None,
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    assert!(
        matches!(&why, Some(said) if said.contains("without a worktree")),
        "nothing proves the ignored files are not the person's: {why:?}"
    );
}

/// What:
///  A commit only the worktree's own state names keeps the worktree,
///  and the same state loses it once nothing asks the question.
/// Why:
///  A removal deletes the worktree's own Git directory,
///  and with it the detached `HEAD` and the reflog that name a commit made there:
///  Git's own removal answers 0 and takes the commit,
///  and one collection then removes it for good.
///  The first arm is the state the question is about,
///  and the second is what a removal that asks nothing does with it,
///  so the control says both what is kept and what the loss is.
#[test]
fn a_commit_only_its_detached_head_names_keeps_the_worktree() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-stranded-commit", ".claude/\n");
    let commit: String = a_commit_on_a_detached_head(fixture.worktree.as_path(), "kept");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    // The process table is bound here, because the look lends its path and a temporary would be freed at the end of the
    // statement that built the look.
    let table: PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::an_empty_process_table(fixture.root.as_path());
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: table.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: None,
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    let said: String = why.expect("a commit only this worktree's own state names keeps it");
    assert!(
        said.contains(&commit[..12]),
        "the reason names the commit: {said}"
    );
    assert!(
        said.contains("detached HEAD") || said.contains("reflog") || said.contains("ORIG_HEAD"),
        "the reason names what holds the commit: {said}"
    );
    assert!(
        said.contains("branch"),
        "the reason gives the command that names the commit: {said}"
    );
}

/// What:
///  The loss the question above prevents:
///  a removal that asks nothing takes the commit,
///  and one collection removes it.
/// Why:
///   A control of a guard is worth what the state it keeps loses without it,
///  so this arm runs real Git's own removal and the collection on the same state.
#[test]
fn a_commit_only_its_detached_head_names_is_gone_once_a_removal_asks_nothing() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-stranded-commit-taken", ".claude/\n");
    let commit: String = a_commit_on_a_detached_head(fixture.worktree.as_path(), "taken");
    git(
        fixture.main.as_path(),
        &[
            "worktree",
            "remove",
            fixture.worktree.to_str().expect("a UTF-8 path"),
        ],
    );
    git(fixture.main.as_path(), &["gc", "--prune=now", "--quiet"]);
    let answered: std::process::Output =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output(
            fixture.main.as_path(),
            &["cat-file", "-e", commit.as_str()],
        );
    assert!(
        !answered.status.success(),
        "the collection took the commit nothing else names: {commit}"
    );
}

/// What:
///  A linked worktree of the fixture's repository,
///  detached onto a commit of its own.
/// Why:
///  The state the two controls above are about is one commit the worktree's own records alone name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = aCommitOnADetachedHead(worktree, 'kept'); // the full object name
/// ```
fn a_commit_on_a_detached_head(
    worktree: &Path,
    written: &str,
) -> String {
    git(worktree, &["checkout", "--quiet", "--detach"]);
    let tracked: PathBuf = worktree.join("README.md");
    std::fs::write(
        tracked.as_path(),
        format!("# fixture, edited on a detached head: {written}\n").into_bytes(),
    )
    .expect("an edit to a tracked file");
    age(tracked.as_path());
    git(
        worktree,
        &[
            "commit",
            "--quiet",
            "--all",
            "--message=a commit only this worktree's own state names",
        ],
    );
    let shown: Vec<u8> = git(worktree, &["rev-parse", "HEAD"]).stdout;
    return String::from_utf8(shown)
        .expect("a printed object name")
        .trim()
        .to_owned();
}

/// What:
///  The log Git keeps for the branch the fixture's worktree is on,
///  in the common Git directory.
/// Why:
///  It is the one name of a commit that outlives the removal of that worktree,
///  so the controls about a log entry's own time date this file and no other:
///  the log in the worktree's own Git directory dies with it whatever it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const log = theCommonLogOfTheWorktreesBranch(fixture); // <common>/logs/refs/heads/feature
/// ```
fn the_common_log_of_the_worktrees_branch(fixture: &Fixture) -> PathBuf {
    return fixture.common.join("logs/refs/heads/feature");
}

/// What:
///  Every entry of the log at `path` with its own time field set to `seconds`,
///  and every other byte of its lines kept as they are.
/// Why:
///  Git's expiry reads the time the entry itself holds,
///  and no option of `git commit` or `git worktree` dates a reflog entry,
///  so a control that reaches a state Git's expiry takes writes that one field.
///  A log Git wrote ends every line with a newline,
///  which this keeps,
///  because Git reads no last line that has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// everyEntryOfTheLogAt(log, '1000000000'); // `old new ident 1000000000 +0000<TAB>message` on every line
/// ```
fn every_entry_of_the_log_at(
    path: &Path,
    seconds: &str,
) {
    let text: String = String::from_utf8(std::fs::read(path).expect("the bytes of a reflog"))
        .expect("a reflog Git wrote holds text");
    let mut dated: String = String::new();
    for line in text.lines() {
        // Where the message starts: Git writes `old new ident time zone<TAB>message`, and a line an older Git wrote
        // holds no tab at all.
        let (header, message): (&str, Option<&str>) = match line.split_once('\t') {
            Some((header, message)) => (header, Some(message)),
            None => (line, None),
        };
        let mut fields: Vec<&str> = header.split(' ').collect();
        // The last two fields are the entry's time and the zone beside it, so the time is the one before them.
        let time: usize = fields.len() - 2;
        fields[time] = seconds;
        dated.push_str(fields.join(" ").as_str());
        if let Some(after_the_tab) = message {
            dated.push('\t');
            dated.push_str(after_the_tab);
        }
        dated.push('\n');
    }
    std::fs::write(path, dated.into_bytes()).expect("the log with the times a control states");
}

/// What:
///  The commit an amend took off the worktree's branch,
///  which that branch's log in the common Git directory still names.
/// Why:
///  An amend is the ordinary way a commit no reference holds stays named by a reflog,
///  and it is the state every control below is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = aCommitAnAmendTookOffTheBranch(worktree); // the full object name of the commit the amend replaced
/// ```
fn a_commit_an_amend_took_off_the_branch(worktree: &Path) -> String {
    let tracked: PathBuf = worktree.join("README.md");
    std::fs::write(tracked.as_path(), b"# fixture, edited before the amend\n")
        .expect("an edit to a tracked file");
    age(tracked.as_path());
    git(
        worktree,
        &[
            "commit",
            "--quiet",
            "--all",
            "--message=the commit an amend then took off the branch",
        ],
    );
    let shown: Vec<u8> = git(worktree, &["rev-parse", "HEAD"]).stdout;
    let commit: String = String::from_utf8(shown)
        .expect("a printed object name")
        .trim()
        .to_owned();
    std::fs::write(
        tracked.as_path(),
        b"# fixture, edited again for the amend\n",
    )
    .expect("an edit to a tracked file");
    age(tracked.as_path());
    git(
        worktree,
        &[
            "commit",
            "--quiet",
            "--all",
            "--amend",
            "--message=the commit the branch names now",
        ],
    );
    return commit;
}

/// What:
///  A commit whose only name outliving the removal is a log entry older than Git's expiry keeps the worktree,
///  and the sentence names the commit,
///  the log and the one command that keeps it.
/// Why:
///  Git's collection first expires a reflog entry older than `gc.reflogExpire`,
///  or older than `gc.reflogExpireUnreachable` when nothing reaches the commit it names,
///  and then works out what to keep,
///  so such an entry keeps nothing:
///  a removal that counted it as a name would go ahead and the next collection would take the commit.
#[test]
fn a_commit_an_expired_log_entry_alone_names_keeps_the_worktree() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-expired-log-entry", ".claude/\n");
    let commit: String = a_commit_an_amend_took_off_the_branch(fixture.worktree.as_path());
    let log: PathBuf = the_common_log_of_the_worktrees_branch(&fixture);
    every_entry_of_the_log_at(log.as_path(), "1000000000");
    let said: String = the_second_look_names(&fixture)
        .expect("a commit only a log entry older than the expiry names keeps the worktree");
    assert!(
        said.contains(&commit[..12]),
        "the reason names the commit: {said}"
    );
    assert!(
        said.contains("reflog"),
        "the reason names the reflog that holds it: {said}"
    );
    assert!(
        said.contains("git branch"),
        "the reason gives the command that names the commit: {said}"
    );
}

/// What:
///  A log of the repository that holds a complete line this program does not read as an entry keeps the worktree,
///  even though every entry it does read is inside Git's expiry.
/// Why:
///  Git reads no more entries of a log than its lines,
///  so a line this program skipped could be the entry an answer of Git's belongs to,
///  and no entry of any log then counts as a name;
///  the worktree stays and the person is told which commit only a log names.
#[test]
fn a_log_line_this_program_does_not_read_keeps_the_worktree() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-a-line-not-read", ".claude/\n");
    let commit: String = a_commit_an_amend_took_off_the_branch(fixture.worktree.as_path());
    let log: PathBuf = the_common_log_of_the_worktrees_branch(&fixture);
    let torn: String = format!(
        "{} {} Fixture <fixture@example.invalid> 1796410458 +0000\tcommit: a torn line\n",
        String::from("3").repeat(39),
        String::from("4").repeat(39)
    );
    let mut text: String = String::from_utf8(std::fs::read(log.as_path()).expect("a log"))
        .expect("a reflog Git wrote holds text");
    text.push_str(torn.as_str());
    std::fs::write(log.as_path(), text.into_bytes())
        .expect("the log with a line no reader names an object by");
    let said: String = the_second_look_names(&fixture)
        .expect("a line this program does not read keeps the worktree");
    assert!(
        said.contains(&commit[..12]),
        "the reason names the commit: {said}"
    );
}

/// What:
///  A commit whose only surviving name is an expired entry of a log whose reference Git does not have keeps the
///  worktree.
/// Why:
///  `reflog expire` is asked by reference,
///  so nothing can be asked about such a log,
///  and Git's own collection expires its entries all the same;
///  a reader that counted its entries as names would let the removal go and the next collection take the commit.
#[test]
fn a_commit_an_expired_entry_of_a_log_with_no_reference_names_keeps_the_worktree() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-log-without-a-reference", ".claude/\n");
    let commit: String = a_commit_an_amend_took_off_the_branch(fixture.worktree.as_path());
    let log: PathBuf = the_common_log_of_the_worktrees_branch(&fixture);
    every_entry_of_the_log_at(log.as_path(), "1000000000");
    let orphan: PathBuf = fixture
        .common
        .join("logs/refs/heads/a-branch-git-no-longer-has");
    std::fs::write(
        orphan.as_path(),
        format!(
            "{commit} {commit} Fixture <fixture@example.invalid> 1000000000 +0000\tthe log of a branch that is gone\n"
        )
        .into_bytes(),
    )
    .expect("a log whose reference Git does not have");
    let said: String = the_second_look_names(&fixture)
        .expect("a commit only a log with no reference names keeps the worktree");
    assert!(
        said.contains(&commit[..12]),
        "the reason names the commit: {said}"
    );
}

/// What:
///  The same state with the entry written at `0`,
///  the epoch,
///  keeps the worktree too.
/// Why:
///  A log line whose own time Git reads as `0` is one Git's expiry takes,
///  and a reader that keeps the entry because its time has the shape of a time would delete the commit's only name.
#[test]
fn a_commit_a_log_entry_at_the_epoch_alone_names_keeps_the_worktree() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-epoch-log-entry", ".claude/\n");
    let commit: String = a_commit_an_amend_took_off_the_branch(fixture.worktree.as_path());
    let log: PathBuf = the_common_log_of_the_worktrees_branch(&fixture);
    every_entry_of_the_log_at(log.as_path(), "0");
    let said: String = the_second_look_names(&fixture)
        .expect("a commit only a log entry at the epoch names keeps the worktree");
    assert!(
        said.contains(&commit[..12]),
        "the reason names the commit: {said}"
    );
}

/// What:
///  The loss the control above prevents:
///  a removal that asks nothing takes the commit,
///  and one collection removes it.
/// Why:
///  The state is the same amend with the log entry dated
///  and a real removal of the worktree:
///  without the question nothing is left that names the commit,
///  so this arm says what the kept worktree is worth.
#[test]
fn a_commit_an_expired_log_entry_alone_names_is_gone_once_a_removal_asks_nothing() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-expired-log-entry-taken", ".claude/\n");
    let commit: String = a_commit_an_amend_took_off_the_branch(fixture.worktree.as_path());
    let log: PathBuf = the_common_log_of_the_worktrees_branch(&fixture);
    every_entry_of_the_log_at(log.as_path(), "1000000000");
    git(
        fixture.main.as_path(),
        &[
            "worktree",
            "remove",
            fixture.worktree.to_str().expect("a UTF-8 path"),
        ],
    );
    git(fixture.main.as_path(), &["gc", "--prune=now", "--quiet"]);
    let answered: std::process::Output =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output(
            fixture.main.as_path(),
            &["cat-file", "-e", commit.as_str()],
        );
    assert!(
        !answered.status.success(),
        "the collection took the commit only an expired log entry named: {commit}"
    );
}

/// What:
///  A commit whose only name outliving the removal is a log entry inside Git's expiry lets the worktree go.
/// Why:
///  This is the arm that must not change:
///  an entry Git's expiry keeps is a name a collection keeps,
///  so keeping the worktree for it would refuse a removal Git would have kept the commit through,
///  and a reader that answered "keep" for every log entry would be nothing but a slower way to never remove a worktree.
#[test]
fn a_commit_a_log_entry_inside_the_expiry_names_lets_the_worktree_go() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-live-log-entry", ".claude/\n");
    let commit: String = a_commit_an_amend_took_off_the_branch(fixture.worktree.as_path());
    let why: Option<String> = the_second_look_names(&fixture);
    assert_eq!(
        why, None,
        "a log entry inside the expiry is a name that outlives the removal: {commit}"
    );
}

/// What:
///  The same state,
///  with the commit the log entry names alive after real Git's own removal and a collection.
/// Why:
///  The control above says the worktree goes;
///  this arm says that letting it go loses nothing,
///  which is what makes the entry a name a collection keeps rather than a name this program believes in.
#[test]
fn a_log_entry_inside_the_expiry_keeps_the_commit_through_a_collection() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-live-log-entry-kept", ".claude/\n");
    let commit: String = a_commit_an_amend_took_off_the_branch(fixture.worktree.as_path());
    git(
        fixture.main.as_path(),
        &[
            "worktree",
            "remove",
            fixture.worktree.to_str().expect("a UTF-8 path"),
        ],
    );
    git(fixture.main.as_path(), &["gc", "--prune=now", "--quiet"]);
    let answered: std::process::Output =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git_output(
            fixture.main.as_path(),
            &["cat-file", "-e", commit.as_str()],
        );
    assert!(
        answered.status.success(),
        "the log entry inside the expiry kept the commit: {commit}"
    );
}

/// What:
///  An edit an `assume-unchanged` mark hides keeps the worktree,
///  and the reason names the file.
/// Why:
///  The mark tells every command of Git to believe the index entry rather than the file,
///  so `git status` calls the worktree clean,
///  Git's own removal deletes it without a word,
///  and the wrapper's proof of cleanliness hands the removal to Git.
///  An edit to a tracked file is Git work no removal destroys,
///  however it is hidden.
#[test]
fn an_edit_behind_assume_unchanged_keeps_the_worktree() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-assume-unchanged", ".claude/\n");
    let tracked: PathBuf = fixture.worktree.join("README.md");
    git(
        fixture.worktree.as_path(),
        &["update-index", "--assume-unchanged", "--", "README.md"],
    );
    std::fs::write(tracked.as_path(), b"# fixture, edited behind a mark\n")
        .expect("an edit to a tracked file");
    let said: String =
        the_second_look_names(&fixture).expect("an edit assume-unchanged hides keeps the worktree");
    assert!(
        said.contains("README.md"),
        "the reason names the file: {said}"
    );
    assert!(
        said.contains("assume-unchanged"),
        "the reason names the mark: {said}"
    );
    assert_eq!(
        std::fs::read(tracked.as_path()).expect("the bytes of the edit"),
        b"# fixture, edited behind a mark\n"
    );
}

/// What:
///  An edit a `skip-worktree` mark hides keeps the worktree,
///  and the reason names the file.
/// Why:
///  `git sparse-checkout` writes that mark by itself,
///  so the state is one a person reaches without ever typing a flag,
///  and the removal then deletes bytes no command of Git has seen.
#[test]
fn an_edit_behind_skip_worktree_keeps_the_worktree() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-skip-worktree", ".claude/\n");
    let tracked: PathBuf = fixture.worktree.join("README.md");
    git(
        fixture.worktree.as_path(),
        &["update-index", "--skip-worktree", "--", "README.md"],
    );
    std::fs::write(
        tracked.as_path(),
        b"# fixture, edited behind a sparse mark\n",
    )
    .expect("an edit to a tracked file");
    let said: String =
        the_second_look_names(&fixture).expect("an edit skip-worktree hides keeps the worktree");
    assert!(
        said.contains("README.md"),
        "the reason names the file: {said}"
    );
    assert!(
        said.contains("skip-worktree"),
        "the reason names the mark: {said}"
    );
    assert_eq!(
        std::fs::read(tracked.as_path()).expect("the bytes of the edit"),
        b"# fixture, edited behind a sparse mark\n"
    );
}

/// What:
///  The loss the two controls above prevent:
///  a removal that asks nothing deletes the bytes a mark hides.
/// Why:
///  Git's own refusal reads what the index says,
///  and the mark is what keeps it from looking.
#[test]
fn an_edit_behind_a_mark_is_gone_once_a_removal_asks_nothing() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-hidden-edit-taken", ".claude/\n");
    let tracked: PathBuf = fixture.worktree.join("README.md");
    git(
        fixture.worktree.as_path(),
        &["update-index", "--assume-unchanged", "--", "README.md"],
    );
    std::fs::write(tracked.as_path(), b"# fixture, edited behind a mark\n")
        .expect("an edit to a tracked file");
    git(
        fixture.main.as_path(),
        &[
            "worktree",
            "remove",
            fixture.worktree.to_str().expect("a UTF-8 path"),
        ],
    );
    assert!(
        !tracked.exists(),
        "the removal took the bytes no command of Git saw: {}",
        tracked.display()
    );
}

/// What:
///  The answer of the proof a removal makes again,
///  read with an empty process table.
/// Why:
///  Every control above asks one question of one fixture,
///  and the proof reads a process table the caller names,
///  so the empty table is what keeps this machine's programs out of the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const why = theSecondLookNames(fixture); // string | undefined
/// ```
fn the_second_look_names(fixture: &Fixture) -> Option<String> {
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::an_empty_process_table(fixture.root.as_path());
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: table.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: None,
    };
    return why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
}

/// What:
///  A worktree registered inside the one being removed keeps it when that worktree's `HEAD` names no branch.
/// Why:
///  A detached `HEAD` is a state a worktree has,
///  and the registration reader the sweep uses keeps only registrations that name a branch.
///  The nested worktree's files and its own record go with the outer one,
///  so a reading that drops it destroys Git work no other reading noticed.
#[test]
fn a_nested_worktree_whose_head_names_no_branch_keeps_the_outer_one() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-nested-detached", ".claude/\n");
    let inside: PathBuf = fixture.worktree.join(".claude/worktrees/b");
    git(
        fixture.worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            inside.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let said: String = the_second_look_names(&fixture)
        .expect("a nested worktree with a detached HEAD keeps the outer one");
    assert!(
        said.contains("another worktree this repository registers is inside it"),
        "{said}"
    );
    assert!(
        said.contains(inside.display().to_string().as_str()),
        "the reason names the nested worktree: {said}"
    );
    assert!(
        said.contains("no branch"),
        "the reason says the nested worktree's HEAD names no branch: {said}"
    );
}

/// What:
///  An opener that counts how many regular files a look opens.
/// Why:
///  A second look over an unchanged kept worktree must open no copied file again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CountingOpener { opens = 0; openRegularFile(path) { this.opens++; return LIVE_REGULAR_FILE_OPENER.openRegularFile(path); } }
/// ```
struct CountingOpener<'a> {
    /// The number of opens made so far.
    opens: &'a std::cell::Cell<usize>,
}

impl OpensRegularFiles for CountingOpener<'_> {
    fn open_regular_file(
        &self,
        path: &Path,
    ) -> Result<Option<std::fs::File>, crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError>{
        self.opens.set(self.opens.get() + 1);
        return LIVE_REGULAR_FILE_OPENER.open_regular_file(path);
    }
}

#[test]
fn a_second_look_at_an_unchanged_kept_worktree_opens_no_copied_file_again() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-remembered-large", "*.log\n");
    let large: Vec<u8> = vec![b'x'; COMPARE_BUFFER_BYTES * 2];
    std::fs::write(fixture.main.join("big.log").as_path(), large.as_slice())
        .expect("the repository's large ignored file");
    std::fs::write(fixture.worktree.join("big.log").as_path(), large.as_slice())
        .expect("the worktree's large copied ignored file");
    std::fs::write(
        fixture.main.join("own.log").as_path(),
        b"the repository's own\n",
    )
    .expect("the repository's differing file");
    std::fs::write(
        fixture.worktree.join("own.log").as_path(),
        b"the person's own\n",
    )
    .expect("the differing file that keeps the worktree");
    std::thread::sleep(Duration::from_millis(50));
    let memory: ComparisonMemory = ComparisonMemory::new();
    let opens: std::cell::Cell<usize> = std::cell::Cell::new(0);
    let opener: CountingOpener<'_> = CountingOpener {
        opens: &opens,
    };
    let controls: FileComparisonControls<'_> = FileComparisonControls {
        memory: &memory,
        opener: &opener,
    };
    let context = git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: Some(controls),
    };
    let first: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    assert!(
        first
            .as_deref()
            .is_some_and(|why| return why.contains("own.log")),
        "the differing file keeps the worktree: {first:?}"
    );
    let first_opens: usize = opens.replace(0);
    assert!(first_opens > 0, "the first look opened the copied files");
    let second: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    assert!(
        second
            .as_deref()
            .is_some_and(|why| return why.contains("own.log")),
        "the unchanged worktree is still kept: {second:?}"
    );
    assert_eq!(
        opens.get(),
        0,
        "the second look opened no copied file of the unchanged worktree"
    );
    remove(fixture.root.as_path());
}

#[test]
fn a_copied_file_changed_between_looks_makes_the_second_look_read_it_again() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-changed-copied", "*.log\n");
    let main_copy: PathBuf = fixture.main.join("copy.log");
    let worktree_copy: PathBuf = fixture.worktree.join("copy.log");
    std::fs::write(main_copy.as_path(), b"A=1\n").expect("the repository's copy");
    std::fs::write(worktree_copy.as_path(), b"B=1\n").expect("the worktree's differing copy");
    std::thread::sleep(Duration::from_millis(50));
    let memory: ComparisonMemory = ComparisonMemory::new();
    let controls: FileComparisonControls<'_> = FileComparisonControls {
        memory: &memory,
        opener: &LIVE_REGULAR_FILE_OPENER,
    };
    let context = git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        landed_on: None,
        source: Some(fixture.main.as_path()),
        file_comparison: Some(controls),
    };
    let first: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    assert!(
        first
            .as_deref()
            .is_some_and(|why| return why.contains("copy.log")),
        "the differing copy keeps the worktree: {first:?}"
    );
    std::fs::write(worktree_copy.as_path(), b"A=1\n").expect("the worktree's changed copy");
    std::thread::sleep(Duration::from_millis(50));
    let second: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    assert_eq!(
        second, None,
        "the changed copy is read again and no longer keeps the worktree"
    );
    remove(fixture.root.as_path());
}

/// What:
///  A registration this program cannot read is passed over by this look,
///  whose answer is then about the other things it asks.
/// Why:
///  Whether its folder lies inside is asked of the tree that is to go,
///  by the `.git` files the removal's walk meets
///  (`worktree_removal_an_untold_registration_a_pointer_below_names_tests.rs`):
///  a look that kept the worktree here kept every worktree of the repository (issue 7294).
#[test]
fn a_registration_that_cannot_be_read_is_passed_over_here() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-unreadable-registration", ".claude/\n");
    let inside: PathBuf = fixture.worktree.join(".claude/worktrees/b");
    git(
        fixture.worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "sub",
            inside.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let admin: PathBuf = fixture.common.join("worktrees/b");
    std::fs::write(admin.join("gitdir").as_path(), b"\xff\xfe not text\n")
        .expect("a record no program can read");
    let said: Option<String> = the_second_look_names(&fixture);
    assert!(
        said.as_deref()
            .is_none_or(|words| return !words.contains("lies inside this one")),
        "{said:?}"
    );
}

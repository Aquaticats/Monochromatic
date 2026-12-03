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
    SecondLook,
    why_the_worktree_stays,
};
use crate::fs_btrfs_test_support::btrfs_fixture;
use crate::fs_kind::is_subvolume_root;
use crate::test_support::{
    age,
    fixture,
    git,
    git_context,
    repository,
};
use crate::testing::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use crate::worktree_copy::{
    GitStatus,
    GitStep,
};
use crate::worktree_copy_error::WorktreeCopyError;
use crate::worktree_ladder_run::{
    Ladder,
    LadderResult,
    begin_ladder,
};
use crate::worktree_ladder_test_support::{
    main_identity,
    plan_to,
    subvolume_repository,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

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
///  A process table holding one process of this account whose working folder cannot be read,
///  the machine's uptime and that process's own mount table,
///  with this command's mount table beside it.
/// Why:
///  The answer for a process the kernel will not let this account look into is read from two files of it,
///  and a control writes both to say which of them it is about.
///  No `stat` is written,
///  so the process's age is one no control states,
///  which leaves the mount table the only answer about where it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWithAHiddenProcess(root, 4242, theirMounts);
/// ```
fn a_table_with_a_hidden_process(
    root: &Path,
    pid: u32,
    their_mounts: &str,
) -> PathBuf {
    let table: PathBuf = root.join("proc");
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    std::fs::create_dir_all(table.join("self").as_path()).expect("this command's own entry");
    std::fs::write(
        table.join("self").join("mountinfo"),
        THE_TABLE_OF_THIS_COMMAND,
    )
    .expect("this command's own mount table");
    std::fs::write(entry.join("mountinfo"), their_mounts.as_bytes())
        .expect("the process's own mount table");
    std::fs::write(
        entry.join("cwd"),
        b"not a link, so nothing can be read from it",
    )
    .expect("a working folder that cannot be read");
    std::fs::write(entry.join("comm"), b"kscreenlocker_greet\n")
        .expect("the name the kernel shows");
    std::fs::write(table.join("uptime"), b"1000.00 0.00\n").expect("the machine's uptime");
    return table;
}

/// The mount table of this command's namespace,
/// as a fixture writes it.
/// Why:
///  The proof compares a process's table with this command's own,
///  and a control writes both:
///  the numbers are a stand-in for the shape `proc(5)` gives a line,
///  and no claim about the kernel rests on them.
const THE_TABLE_OF_THIS_COMMAND: &str = "\
30 36 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
";

/// The mount table of a namespace this command is not in,
/// as a fixture writes it.
/// Why:
///  A namespace made from this one holds the same file systems under numbers of their own,
///  so a table that shares no number with this command's is what a process standing elsewhere shows.
///  A stand-in,
/// as the table above is.
const THE_TABLE_OF_ANOTHER_NAMESPACE: &str = "\
300 299 0:32 / / rw,noatime master:1 - zfs zpcachyos/ROOT/cos/root rw,xattr
";

/// What:
///  A process this account may not look into,
///  standing in a mount namespace of its own,
///  does not stop the removal.
/// Why:
///  The proof made immediately before the destruction is the second of the two callers that judge this:
///  the landed sweep makes it on the merge's side,
///  and the commit service makes it again before Git deletes the worktree.
///  Both reach the same reading,
///  and this control is the one that shows the reading answers the caller that would have kept the worktree.
#[test]
fn a_hidden_process_in_another_mount_namespace_does_not_stop_the_removal_on_the_second_look() {
    let fixture: Fixture =
        a_repository_with_a_worktree("second-look-hidden-elsewhere", ".claude/\n");
    let context: crate::transaction_git::GitContext = git_context();
    let table: PathBuf =
        a_table_with_a_hidden_process(fixture.root.as_path(), 4242, THE_TABLE_OF_ANOTHER_NAMESPACE);
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: table.as_path(),
        source: Some(fixture.main.as_path()),
    };
    assert_eq!(
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path()),
        None,
        "a process whose mounts never reach this worktree does not keep it"
    );
}

/// What:
///  A process this account may not look into,
///  standing in this command's own mount namespace,
///  keeps the worktree,
///  and the reason names the program beside the number.
/// Why:
///  This is the shape of the screen locker of 2026-11-20,
///  and the words a person reads say what the program is,
///  which is what tells them whether it could have been working in a worktree at all.
#[test]
fn a_hidden_process_in_this_namespace_stops_the_second_look_and_names_its_program() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-hidden-here", ".claude/\n");
    let context: crate::transaction_git::GitContext = git_context();
    let table: PathBuf =
        a_table_with_a_hidden_process(fixture.root.as_path(), 4242, THE_TABLE_OF_THIS_COMMAND);
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: table.as_path(),
        source: Some(fixture.main.as_path()),
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    let said: String = why.expect("a process in this namespace keeps the worktree");
    for words in [
        "process 4242 (kscreenlocker_greet)",
        "hides its working folder",
        "unlocking the screen ends the screen locker",
    ] {
        assert!(said.contains(words), "the reason says {words}: {said}");
    }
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
    let context: crate::transaction_git::GitContext = git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        source: Some(fixture.main.as_path()),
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
    let context: crate::transaction_git::GitContext = git_context();
    let table: PathBuf =
        a_table_with_one_process(fixture.root.as_path(), 4242, fixture.worktree.as_path());
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: table.as_path(),
        source: Some(fixture.main.as_path()),
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    assert_eq!(why, Some(String::from("process 4242 is working in it")));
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
    let context: crate::transaction_git::GitContext = git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        source: Some(fixture.main.as_path()),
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
    let context: crate::transaction_git::GitContext = git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        source: Some(fixture.main.as_path()),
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
        "worktree::worktree_removal_second_look::tests::a_worktree_inside_one_whose_path_is_not_text_stays_on_the_second_look",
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
    let context: crate::transaction_git::GitContext = git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        source: Some(fixture.main.as_path()),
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
///  A process this account cannot look into,
///  started at `started`,
///  and a process table that holds it.
/// Why:
///   The time a worktree was made is the only fact that separates a process that could be inside it from one that cannot,
///  so a control states that start rather than waiting for a program to be born at the moment it needs.
///  A file where a link belongs is a working folder nothing can read:
///  this account's answer to a folder a program hides.
///  No mount table is written,
///  which leaves the process's start the only reading about where it stands,
///  and the machine is said to have been up for `UPTIME_SECONDS`,
///  so a start written as ticks of a second stays small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWithAHiddenProcessStartedAt(root, 6666, started);
/// ```
fn a_table_with_a_hidden_process_started_at(
    root: &Path,
    pid: u32,
    started: SystemTime,
) -> PathBuf {
    // Long enough that a start written as ticks of a second stays a small number.
    const UPTIME_SECONDS: u64 = 100_000;
    // The kernel counts a process's start in ticks of a second, which this host answers as a hundred.
    const TICKS_IN_A_SECOND: u64 = 100;
    let table: PathBuf = root.join("proc");
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    std::fs::write(
        entry.join("cwd"),
        b"not a link, so nothing can be read from it",
    )
    .expect("a working folder that cannot be read");
    let age: Duration = SystemTime::now()
        .duration_since(started)
        .expect("a start in the past");
    let age_ticks: u64 = u64::try_from(age.as_millis()).expect("an age that fits the ticks") / 10;
    let started_ticks: u64 = UPTIME_SECONDS * TICKS_IN_A_SECOND - age_ticks;
    let mut fields: Vec<String> = vec![String::from("R")];
    for _unused in 0..18 {
        fields.push(String::from("0"));
    }
    fields.push(started_ticks.to_string());
    std::fs::write(table.join("uptime"), format!("{UPTIME_SECONDS}.00 0.00\n"))
        .expect("the machine's uptime");
    std::fs::write(
        entry.join("stat"),
        format!("{pid} (a helper) {}\n", fields.join(" ")),
    )
    .expect("the process's own row");
    return table;
}

/// What:
///  A worktree whose folder existed before its own registration is judged by the registration,
///  which is what Git's records prove the worktree was made at,
///  so a process that started between the folder and the registration proves nothing about it.
/// Why:
///   This is the reading a snapshot makes on every volume:
///  the worktree's folder carries a birth time older than the worktree,
///  and a sweep that judged a hidden process by it kept the worktree for as long as any process started after that,
///  the account's service manager included.
///  The folder here is made a second before Git adds the worktree into it,
///  so the window between the folder's birth and the registration's is wide enough to place a process in,
///  and no btrfs volume is needed for the state.
///  The process that started after the registration keeps the worktree,
///  so the arm that goes is no sweep that never ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(whyTheWorktreeStays(betweenLook, worktree, admin)).toBeUndefined();
/// expect(whyTheWorktreeStays(afterLook, worktree, admin)).toContain('process 6767');
/// ```
#[test]
fn a_worktree_whose_folder_is_older_than_its_registration_is_judged_by_the_registration() {
    let fixture: Fixture = a_repository_with_a_worktree_added_after(
        "second-look-folder-first",
        ".claude/\n",
        Duration::from_millis(1_200),
    );
    let context: crate::transaction_git::GitContext = git_context();
    let folder_born: SystemTime = std::fs::metadata(fixture.worktree.as_path())
        .expect("the worktree")
        .created()
        .expect("a birth time for the worktree's folder");
    let made: SystemTime = std::fs::metadata(fixture.admin().as_path())
        .expect("the registration")
        .created()
        .expect("a birth time for the registration");
    assert!(
        folder_born < made,
        "the folder this control made before the add is older than the registration Git wrote"
    );
    let between: SystemTime = folder_born
        + made
            .duration_since(folder_born)
            .expect("the registration is younger than the folder")
            / 2;
    let between_table: PathBuf =
        a_table_with_a_hidden_process_started_at(fixture.root.as_path(), 6767, between);
    let between_look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: between_table.as_path(),
        source: Some(fixture.main.as_path()),
    };
    assert_eq!(
        why_the_worktree_stays(
            &between_look,
            fixture.worktree.as_path(),
            fixture.admin().as_path()
        ),
        None,
        "a process that started before the worktree was made proves nothing about it, so a landed worktree goes"
    );
    let after: SystemTime = made
        + SystemTime::now()
            .duration_since(made)
            .expect("the worktree was made a moment ago")
            / 2;
    let after_table: PathBuf =
        a_table_with_a_hidden_process_started_at(fixture.root.as_path(), 6767, after);
    let after_look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: after_table.as_path(),
        source: Some(fixture.main.as_path()),
    };
    let why: Option<String> = why_the_worktree_stays(
        &after_look,
        fixture.worktree.as_path(),
        fixture.admin().as_path(),
    );
    let said: String =
        why.expect("a process that started after the worktree was made may be working inside it");
    assert!(
        said.contains("process 6767") && said.contains("hides its working folder"),
        "the reason names the process and what it hides: {said}"
    );
}

/// What:
///  A worktree made as a snapshot is removed when the only process that could work in it started before the
///  worktree was made,
///  and kept when it started after.
/// Why:
///   A btrfs snapshot keeps the birth time of the subvolume it was taken from,
///  so the worktree's folder reads as old as the checkout the worktree came from,
///  and a sweep that judged a process that hides its working folder by the folder's birth time kept every snapshot-made
///  worktree for as long as that process lived
///  (reported on 2026-11-13:
///  a worktree made at 20:16 carried the folder birth time `2026-11-08T03:33:27.264647059-05:00`,
///  and the account's service manager had started eleven hours before it,
///  so that process kept the worktree).
///  The record Git writes as it adds a worktree is not inside a snapshot,
///  so the time it names separates the worktree's own work from every process older than the worktree.
///  The worktree here is one the ladder's own btrfs rung made,
///  which is the route this program takes on a volume that can snapshot,
///  and the two arms differ only in when the process started,
///  so the arm that goes is no sweep that never ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(whyTheWorktreeStays(olderLook, worktree, admin)).toBeUndefined();
/// expect(whyTheWorktreeStays(youngerLook, worktree, admin)).toContain('process 6666');
/// ```
#[test]
fn btrfs_a_worktree_made_as_a_snapshot_is_judged_by_when_the_worktree_was_made() {
    let Some(root) = btrfs_fixture("second-look-snapshot-made-time") else {
        return;
    };
    let repo: PathBuf = subvolume_repository(root.as_path());
    let source_born: SystemTime = std::fs::metadata(repo.as_path())
        .expect("the source subvolume")
        .created()
        .expect("a birth time for the source");
    // The worktree's folder carries the source's birth time, so the add is made a second after it: a process started
    // between the two started after the source was made and before the worktree was.
    std::thread::sleep(Duration::from_millis(1_200));
    let worktree: PathBuf = a_snapshot_worktree(repo.as_path(), root.as_path());
    let admin: PathBuf = repo.join(".git/worktrees/topic");
    let made: SystemTime = std::fs::metadata(admin.as_path())
        .expect("the registration")
        .created()
        .expect("a birth time for the registration");
    assert_eq!(
        std::fs::metadata(worktree.as_path())
            .expect("the worktree")
            .created()
            .expect("a birth time for the worktree"),
        source_born,
        "the folder the snapshot became carries the source's birth time, which is the reading this control exists for"
    );
    assert!(
        source_born < made,
        "the record that says when the worktree was made is younger than the source it was copied from"
    );
    let context: crate::transaction_git::GitContext = git_context();
    let common: PathBuf = repo.join(".git");
    let older: SystemTime = source_born
        + made
            .duration_since(source_born)
            .expect("the record is younger than the source")
            / 2;
    let older_table: PathBuf =
        a_table_with_a_hidden_process_started_at(root.as_path(), 6666, older);
    let older_look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: common.as_path(),
        proc_root: older_table.as_path(),
        source: Some(repo.as_path()),
    };
    assert_eq!(
        why_the_worktree_stays(&older_look, worktree.as_path(), admin.as_path()),
        None,
        "a process that started before the worktree was made proves nothing about it, so a landed worktree goes"
    );
    let younger: SystemTime = made
        + SystemTime::now()
            .duration_since(made)
            .expect("the worktree was made a moment ago")
            / 2;
    let younger_table: PathBuf =
        a_table_with_a_hidden_process_started_at(root.as_path(), 6666, younger);
    let younger_look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: common.as_path(),
        proc_root: younger_table.as_path(),
        source: Some(repo.as_path()),
    };
    let why: Option<String> =
        why_the_worktree_stays(&younger_look, worktree.as_path(), admin.as_path());
    let said: String =
        why.expect("a process that started after the worktree was made may be working inside it");
    assert!(
        said.contains("process 6666") && said.contains("hides its working folder"),
        "the reason names the process and what it hides: {said}"
    );
}

/// What:
///  A worktree the ladder's btrfs rung made,
///  which is the worktree a person's own wrapper makes on a volume that can snapshot.
/// Why:
///   The control above is about the time this worktree was made,
///  and a worktree Git added with a checkout has a folder born at the add,
///  so a control of the snapshot state has to make the worktree the way the rung does:
///  real Git adds it without a checkout,
///  and the ladder puts a snapshot of the source at the destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktree = aSnapshotWorktree(repo, root); // the destination, a snapshot of the source subvolume
/// ```
fn a_snapshot_worktree(
    repo: &Path,
    root: &Path,
) -> PathBuf {
    let destination: PathBuf = root.join("topic");
    let plan = plan_to(destination.clone());
    let ladder: Ladder = begin_ladder(Some(&plan), &git_context(), &main_identity(repo));
    assert_eq!(
        ladder.first_step(),
        GitStep::WithoutCheckout(plan.insert_at),
        "a clean subvolume source is snapshotted"
    );
    git(
        repo,
        &[
            "worktree",
            "add",
            "--no-checkout",
            "-b",
            "topic",
            "../topic",
        ],
    );
    // The rung needs no Git step of its own here, and a step this control did not expect would be another add.
    let mut no_step = |_step: &GitStep<'_>| {
        return Err(WorktreeCopyError(String::from(
            "the tree is the source's, so the ladder runs no Git step",
        )));
    };
    let result: LadderResult = ladder.finish(
        GitStatus {
            code: Some(0),
        },
        &mut no_step,
        &git_context(),
        &mut std::io::sink(),
        &mut std::io::sink(),
    );
    assert_eq!(
        result.git,
        GitStatus {
            code: Some(0)
        }
    );
    assert!(
        is_subvolume_root(destination.as_path()).expect("the destination is probed"),
        "the destination is the snapshot's own subvolume"
    );
    assert!(
        result.carried.is_some(),
        "the destination received the source's ignored state with the snapshot"
    );
    return std::fs::canonicalize(destination.as_path()).expect("the canonical worktree");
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
    let context: crate::transaction_git::GitContext = git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        source: Some(fixture.main.as_path()),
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
///  A worktree with no worktree the ignored files could be compared with stays,
///  and the reason says there is none.
/// Why:
///  A merge that ran in a repository without a worktree made no comparison,
///  and nothing then proves the ignored files are the repository's.
#[test]
fn a_worktree_with_no_compared_worktree_stays_on_the_second_look() {
    let fixture: Fixture = a_repository_with_a_worktree("second-look-no-source", ".claude/\n");
    let context: crate::transaction_git::GitContext = git_context();
    let empty: PathBuf = fixture.root.join("proc");
    std::fs::create_dir(empty.as_path()).expect("an empty process table");
    let look: SecondLook<'_> = SecondLook {
        context: &context,
        common_dir: fixture.common.as_path(),
        proc_root: empty.as_path(),
        source: None,
    };
    let why: Option<String> =
        why_the_worktree_stays(&look, fixture.worktree.as_path(), fixture.admin().as_path());
    assert!(
        matches!(&why, Some(said) if said.contains("without a worktree")),
        "nothing proves the ignored files are not the person's: {why:?}"
    );
}

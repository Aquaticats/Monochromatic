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
use crate::test_support::{
    age,
    fixture,
    git,
    git_context,
    repository,
};
use std::path::{
    Path,
    PathBuf,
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

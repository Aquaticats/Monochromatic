//! What:
//! Tests of the record of locks read or written,
//! the mount table reader,
//! and the rule that decides what a missing machine-wide lock means.
//! Why:
//! The rule decides whether `install`,
//! `prune --managers` and `prune --toolchain` keep what only a lock that cannot be reached still names,
//! so each of its states is planted here and none of them may be read as "the lock names nothing".
//! The fixtures use ordinary folders and ordinary symbolic links:
//! no test mounts anything,
//! so a mount point whose file system is away is planted the way this tool sees it,
//! as a folder the record of locks read or written names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the machine-wide lock that is not there', () => { it('keeps what a lock behind a link to nothing names', ...); });
//! ```

/// Imports the record of locks read or written the rule asks about,
/// and the record a machine-wide run leaves of the lock it wrote.
use super::super::the_locks_this_tool_has_read::{
    TheLocksThisToolHasRead,
    read_apart,
    record,
    the_file_in,
};
/// Imports the mount table reader.
use super::super::the_mounts_this_process_sees::{
    TheMountsThisProcessSees,
    read as read_the_mounts,
};
/// Imports the lock behind a link,
/// which answers for itself before the rule is asked.
use super::super::{
    UnreadableLock,
    the_state_of_a_lock_that_is_there_and_cannot_be_read_through,
};
/// Imports the two recorders,
/// which are the fact the keeps below rest on,
/// the read one the removal steps of both scopes call,
/// and the failure a writing run reports when the record does not name the lock it left.
use super::super::{
    record_that_this_run_read_the_machine_wide_lock,
    record_that_this_run_wrote_the_machine_wide_lock,
    record_the_machine_wide_lock_a_writing_run_left,
};
/// Imports the rule under test,
/// which is the module this test file belongs to.
use super::{
    TheFolderAbove,
    the_folder_above,
    the_word_for_a_machine_wide_lock_that_is_not_there,
};
/// Imports the scratch-directory helper.
use crate::test_scratch::scratch;
/// Imports the failure type the last of them answers with.
use crate::toolchain::error::ToolchainError;
/// Imports the environment a record's place is computed from,
/// the scope whose machine-wide lock the rule names,
/// and the plan's file name,
/// which the keep line names for the folder that holds no plan.
use crate::toolchain::scope::{
    EnvMap,
    PLAN_FILE_NAME,
    ScopeKind,
    global_scope,
    repo_scope,
};
/// Imports the trait that sets a fixture's mode,
/// which is how a state folder a run may not write into is planted.
use std::os::unix::fs::PermissionsExt;

/// What:
/// The command a run in a checkout that reads the machine-wide lock was,
/// which the sentences this file reads name after the mend they ask for.
/// Why:
/// The rule is reached by `prune --toolchain` and `prune --managers` in a checkout,
/// and the command its sentence names is the run's own;
/// this file reads the sentences of one of them,
/// so one spelling stands for both and no assertion rests on the verb.
fn the_command_of_this_prune() -> String {
    return String::from("mpm-shadow prune --toolchain");
}

/// Imports the file-system module (folders,
/// files and links).
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// An account on disk:
/// a home folder,
/// a checkout with a plan,
/// and the environment that names both.
/// Why:
/// The record of locks read or written lives under the state directory,
/// and the machine-wide lock lives under the config directory,
/// so both have to be inside the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anAccount(): { directory: TempDir; root: string; env: EnvMap; home: string }
/// ```
fn an_account() -> (tempfile::TempDir, PathBuf, EnvMap, PathBuf) {
    let directory = scratch();
    let home: PathBuf = directory.path().join("home");
    let root: PathBuf = directory.path().join("work");
    fs::create_dir_all(&home).expect("make the home");
    fs::create_dir_all(&root).expect("make the checkout");
    let env: EnvMap = EnvMap::from_pairs(&[
        ("HOME", home.to_str().expect("utf-8")),
        (
            "XDG_CONFIG_HOME",
            directory.path().join("config").to_str().expect("utf-8"),
        ),
        (
            "XDG_STATE_HOME",
            directory.path().join("state").to_str().expect("utf-8"),
        ),
    ]);
    return (directory, root, env, home);
}

/// What:
/// The text of a machine-wide lock that names one pnpm package.
/// Why:
/// The rule's answer is a state,
/// not a name,
/// so any well-formed lock stands for "a lock is here and names something".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aLockText = '{"schemaVersion":1,"digest":"sha256:0","tools":{}}\n'
/// ```
fn a_lock_text() -> String {
    return String::from("{\"schemaVersion\":1,\"digest\":\"sha256:0\",\"tools\":{}}\n");
}

/// What:
/// The folder the account's machine-wide lock lives in,
/// made ready for a file.
/// Why:
/// Most states are about a folder that is there,
/// so the fixture starts from the one state a person's run leaves behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theFoldersMade = (scope: { otherScopeLock?: string }): string => { mkdirSync(dirname(scope.otherScopeLock), { recursive: true }); return dirname(scope.otherScopeLock); }
/// ```
fn the_folders_made(lock: &Path) -> PathBuf {
    let folder: PathBuf = lock.parent().expect("the lock has a folder").to_path_buf();
    fs::create_dir_all(&folder).expect("make the machine-wide folder");
    return folder;
}

/// A lock that is not there and that no fact names is a lock that names nothing.
#[test]
fn a_lock_that_was_never_there_names_nothing() {
    // The state before anyone ran `install --global`: this tool's own folder tree was never made, and the tool has read
    // or written no lock at that path, so the absence is the lock's own.
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope.other_scope_lock.expect("a repository scope names it");
    let config: PathBuf = lock
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .expect("the config folder")
        .to_path_buf();
    fs::create_dir_all(&config).expect("make the config folder and nothing below it");
    fs::write(
        config.join("mimeapps.list"),
        "a file another program keeps here",
    )
    .expect("write a file");
    let word: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(Default::default()),
        &TheLocksThisToolHasRead::Names(Default::default()),
        None,
        &the_command_of_this_prune(),
    );
    assert!(
        word.is_none(),
        "a lock nobody wrote names nothing: {word:?}"
    );
}

/// A lock this tool read before and cannot reach now keeps what it may name,
/// even when the folder the lock was in is gone altogether.
#[test]
fn a_lock_this_tool_read_before_keeps_what_it_may_name_when_its_folder_is_gone() {
    // What: the folder the lock lived in is removed, which is what a mount point whose file system went away leaves
    //  when the mount point itself is a folder inside the tree.
    // Why: nothing on the file system says a lock was ever there, so the record of locks read or written is the only
    //  witness, and a run that read the absence as "names nothing" removes what that lock asks for.
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope.other_scope_lock.expect("a repository scope names it");
    let folder: PathBuf = the_folders_made(&lock);
    fs::write(&lock, a_lock_text()).expect("write the lock");
    let recorded: Option<String> = record(&scope.state_dir, &lock, &the_command_of_this_prune());
    assert_eq!(
        recorded, None,
        "the record of locks read or written is written"
    );
    fs::remove_dir_all(&folder).expect("the folder is gone, its lock with it");
    let record_file: Option<PathBuf> = Some(the_file_in(&scope.state_dir));
    let word: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(Default::default()),
        &read_apart(record_file.as_deref()),
        record_file.as_deref(),
        &the_command_of_this_prune(),
    );
    let read_before: UnreadableLock =
        word.expect("a lock this tool read before is a lock it cannot read now");
    assert!(
        read_before
            .state
            .contains("this tool has recorded a lock below"),
        "the line says the record is why: {}",
        read_before.state
    );
    assert!(
        read_before
            .remedy
            .contains("mount the file system that holds it"),
        "the remedy names the way out: {}",
        read_before.remedy
    );
}

/// A mount point the record of locks read or written names is a file system this run cannot see,
/// and one the mount table names now is a file system that is there.
#[test]
fn a_folder_the_record_names_is_a_mount_point_whose_file_system_is_away() {
    // What: the folder above the lock holds nothing (a file system that is not mounted leaves it empty) and the record
    //  of locks read or written names a lock below it, which a run made while the file system was mounted.
    // Why: this is the state the whole rule exists for, and the mount table is what tells the other direction: a folder
    //  the table names is a file system that is there now, so a lock missing below it is a lock that is not there.
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope.other_scope_lock.expect("a repository scope names it");
    let folder: PathBuf = the_folders_made(&lock);
    fs::write(&lock, a_lock_text()).expect("write the lock");
    assert_eq!(
        record(&scope.state_dir, &lock, &the_command_of_this_prune()),
        None,
        "the record of locks read or written is written"
    );
    fs::remove_file(&lock).expect("the lock is gone, its folder stays");
    let record_file: Option<PathBuf> = Some(the_file_in(&scope.state_dir));
    let read_locks: TheLocksThisToolHasRead = read_apart(record_file.as_deref());
    let kept: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(Default::default()),
        &read_locks,
        record_file.as_deref(),
        &the_command_of_this_prune(),
    );
    assert!(
        kept.is_some(),
        "a lock read behind a folder with nothing mounted is a lock this run cannot read"
    );
    let mut mounted_now: std::collections::BTreeSet<PathBuf> = Default::default();
    mounted_now.insert(folder);
    let named: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(mounted_now),
        &read_locks,
        record_file.as_deref(),
        &the_command_of_this_prune(),
    );
    assert!(
        named.is_none(),
        "a file system that is mounted there now holds no lock, which is the lock's own answer: {named:?}"
    );
}

/// A mount point the table names above the lock's own folder does not hide a lock the record names,
/// and the same mount point over a record that names no lock there still names nothing.
#[test]
fn a_mount_point_above_the_locks_own_folder_does_not_hide_a_lock_the_record_names() {
    // What: `XDG_CONFIG_HOME` is a folder this run's mount table names (a file system mounted there now), the folder
    //  below it that held the machine-wide lock is gone, and the record of locks read or written names that lock.
    // Why: L-6 of the second-pass read of `0.2.7-alpha.30`: a file system mounted above the lock's own folder can hide
    //  a folder a person removed, so the rule that answers "names nothing" there removes every install only the
    //  machine-wide lock names.
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope.other_scope_lock.expect("a repository scope names it");
    // What: the folder the mount table is about to name, three levels above the lock file itself: the lock's own
    //  folder, then the tool's own config area, then `XDG_CONFIG_HOME`.
    let mounted: PathBuf = lock
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .expect("the config folder")
        .to_path_buf();
    let held: PathBuf = the_folders_made(&lock);
    fs::write(&lock, a_lock_text()).expect("write the lock");
    assert_eq!(
        record(&scope.state_dir, &lock, &the_command_of_this_prune()),
        None,
        "the record of locks read or written is written"
    );
    let record_file: Option<PathBuf> = Some(the_file_in(&scope.state_dir));
    // What: the tool's own config area removed, which takes the lock's folder and the lock with it,
    //  so the deepest folder above the lock that is there is the mount point itself.
    fs::remove_dir_all(mounted.join("monochromatic-dev"))
        .expect("the tool's own area is gone, the lock with it");
    assert!(
        fs::symlink_metadata(&held).is_err(),
        "the folder that held the lock is not there: {}",
        held.display()
    );
    let mut mounted_now: std::collections::BTreeSet<PathBuf> = Default::default();
    mounted_now.insert(mounted.clone());
    // What: the side of the record that names a lock, which is the side a fixture folder has to plant.
    // Why: the folder that held the lock carries no proof that the lock existed, so the record's line is the only
    //  witness the keep rests on.
    let read_locks: TheLocksThisToolHasRead = read_apart(record_file.as_deref());
    assert!(
        read_locks != TheLocksThisToolHasRead::Names(Default::default()),
        "the record names the lock the fixture wrote inside the mount point, so an empty one passes nothing: {read_locks:?}"
    );
    let kept: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(mounted_now.clone()),
        &read_locks,
        record_file.as_deref(),
        &the_command_of_this_prune(),
    );
    let read_before: UnreadableLock = kept
        .expect("a mount point above the lock's own folder does not hide a lock the record names");
    assert!(
        read_before
            .state
            .contains("this tool has recorded a lock below"),
        "the line says the record is why: {}",
        read_before.state
    );
    assert!(
        read_before.state.contains(&mounted.display().to_string()),
        "the line names the folder the mount table names: {}",
        read_before.state
    );
    // What: the sentence after the lock's path, which is the rule's own answer and must end in a word.
    // Why: the keep line a person reads is `the lock <path> <state>`, so a state that ends in a folder's path reads as
    //  a lock whose path was cut short.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lastWord = readBefore.state.split(' ').at(-1)!;
    // ```
    let last_word: &str = read_before
        .state
        .split(' ')
        .next_back()
        .expect("the state has words");
    assert!(
        !last_word.ends_with('/') && !Path::new(last_word).is_absolute(),
        "the state ends in a word and not in a folder's path: {}",
        read_before.state
    );
    // What: the keep line's own clause about what stands in the lock's place now.
    // Why: the fixture's mount point is there, so the line must not tell a person to mount a file system this run
    //  already reads, and the answer for the unmounted folder is asked beside it.
    assert!(
        read_before
            .state
            .contains("a file system is mounted at that folder now")
            && !read_before
                .state
                .contains("a mount point whose file system is not mounted"),
        "the line names a mount point that is there: {}",
        read_before.state
    );
    assert!(
        read_before.remedy.contains("`mpm-shadow install --global`"),
        "the remedy names the command that writes the lock there again: {}",
        read_before.remedy
    );
    // What: the machine-wide plan, named before that command, for the same reason as the empty folder's line.
    // Why: a mount above the lock's own folder hides the plan that writes the lock too, so the command is only
    //  reachable once that plan is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readBefore.remedy.slice(0, readBefore.remedy.indexOf('`mpm-shadow install --global`'))).toContain('write the machine-wide plan at');
    // ```
    assert!(
        read_before
            .remedy
            .contains("write the machine-wide plan at"),
        "the remedy names the plan before the command: {}",
        read_before.remedy
    );
    assert!(
        read_before
            .remedy
            .contains(&the_file_in(&scope.state_dir).display().to_string()),
        "the remedy names the record's line as the other way out: {}",
        read_before.remedy
    );
    // What: the same folder with no file system mounted there now, which is the unmounted mount point the rule was
    //  written for first.
    // Why: one sentence cannot say both states, and the answer for each has to stay what a person in it acts on.
    let unmounted: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(Default::default()),
        &read_locks,
        record_file.as_deref(),
        &the_command_of_this_prune(),
    );
    let unmounted_kept: UnreadableLock =
        unmounted.expect("a folder nothing is mounted at keeps too");
    assert!(
        unmounted_kept
            .state
            .contains("a mount point whose file system is not mounted")
            && unmounted_kept
                .remedy
                .contains("mount the file system that holds it"),
        "the unmounted folder keeps with the remedy that mounts it: {} / {}",
        unmounted_kept.state,
        unmounted_kept.remedy
    );
    // What: the same mount point and a record that names no lock below it, which is an account that never read or
    //  wrote one.
    // Why: the record is the one fact that tells this state from a lock that was never there, so a record without a
    //  line for it must still read as a lock that names nothing; otherwise every account whose config folder is on a
    //  file system of its own would keep every install.
    let no_lock_named: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(mounted_now.clone()),
        &TheLocksThisToolHasRead::Names(Default::default()),
        record_file.as_deref(),
        &the_command_of_this_prune(),
    );
    assert!(
        no_lock_named.is_none(),
        "a record that names no lock below the mount point names nothing: {no_lock_named:?}"
    );
    // What: the same mount point and a record this run cannot read.
    // Why: a record that cannot be read says nothing about whether a lock was read below the folder, so the keep is
    //  the answer every other state gives too.
    let unreadable_record: Option<UnreadableLock> =
        the_word_for_a_machine_wide_lock_that_is_not_there(
            &lock,
            &TheMountsThisProcessSees::Names(mounted_now),
            &TheLocksThisToolHasRead::CouldNotBeRead(String::from(
                "/x/state/monochromatic-dev/mpm-shadow/read-locks: Permission denied (os error 13)",
            )),
            record_file.as_deref(),
            &the_command_of_this_prune(),
        );
    let unread_record_kept: UnreadableLock =
        unreadable_record.expect("a record this run cannot read keeps what the lock may name");
    assert!(
        unread_record_kept
            .state
            .contains("record of the locks this tool has read or written cannot be read"),
        "the line names the record and why: {}",
        unread_record_kept.state
    );
    // What: the way out the same line gives, which may delete the record only on an account that wrote none.
    // Why: a record holds the locks a run read and the locks a run wrote, so a person told "no lock was ever read"
    //  could delete the line `install --global` left and lose the installs only that lock names.
    assert!(
        unread_record_kept
            .remedy
            .contains("never read or written a lock"),
        "the remedy says when a person may delete the record: {}",
        unread_record_kept.remedy
    );
}

/// An empty folder where the tool's own config area sits is the state a person's folder and an unmounted disk share.
#[test]
fn an_empty_config_folder_keeps_what_the_lock_may_name() {
    // What: the folder this tool's folders live in is there and holds nothing, and the tool has read or written no lock
    //  there.
    // Why: a mount point whose disk is not mounted holds nothing, and so does a folder nothing was ever written into;
    //  the two cannot be told apart, so the answer keeps what the lock may name and says what a person does about both.
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope.other_scope_lock.expect("a repository scope names it");
    let folder: PathBuf = the_folders_made(&lock);
    let word: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(Default::default()),
        &TheLocksThisToolHasRead::Names(Default::default()),
        None,
        &the_command_of_this_prune(),
    );
    let empty_keeps: UnreadableLock =
        word.expect("an empty folder inside the tool's own area is not a lock that names nothing");
    assert!(
        empty_keeps.state.contains(&folder.display().to_string())
            && empty_keeps.state.contains("is empty"),
        "the line names the folder and what it holds: {}",
        empty_keeps.state
    );
    assert!(
        empty_keeps.remedy.contains("`mpm-shadow install --global`"),
        "the remedy names the command that makes the lock: {}",
        empty_keeps.remedy
    );
    // What: the machine-wide plan, named before the command that needs it.
    // Why: an empty folder holds no plan either, and that command refuses a folder without one before it writes
    //  anything (measured in this state on 2026-12-01: exit 2, `the toolchain plan … does not exist`),
    //  so a remedy that named only the command was one that could not be carried out where it was printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(emptyKeeps.remedy).toContain(`write the machine-wide plan at ${join(folder, PLAN_FILE_NAME)}`);
    // expect(emptyKeeps.remedy.indexOf('write the machine-wide plan at')).toBeLessThan(emptyKeeps.remedy.indexOf('`mpm-shadow install --global`'));
    // ```
    let the_plan: String = format!(
        "write the machine-wide plan at {}",
        folder.join(PLAN_FILE_NAME).display()
    );
    let plan_at: usize = empty_keeps
        .remedy
        .find(&the_plan)
        .expect("the remedy names the plan a person writes first");
    let command_at: usize = empty_keeps
        .remedy
        .find("`mpm-shadow install --global`")
        .expect("the remedy names the command");
    assert!(
        plan_at < command_at,
        "the remedy says what to write before it names the command: {}",
        empty_keeps.remedy
    );
}

/// A folder above the tool's own config area says nothing,
/// so an empty home is not read as an unmounted disk.
#[test]
fn an_empty_home_folder_is_not_an_unmounted_disk() {
    // What: the home folder is there and holds nothing, and every folder below it is missing.
    // Why: a fresh account is exactly this, so keeping every install there would make the first run of the tool on a
    //  new account keep every install for ever; the mount table and the record of locks read or written are the facts
    //  that can still say a file system is away, and neither names this folder.
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope.other_scope_lock.expect("a repository scope names it");
    let word: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(Default::default()),
        &TheLocksThisToolHasRead::Names(Default::default()),
        None,
        &the_command_of_this_prune(),
    );
    assert!(
        word.is_none(),
        "a fresh account has no machine-wide lock: {word:?}"
    );
}

/// A folder above the lock that is a file is a lock no run can read.
#[test]
fn a_file_where_a_folder_belongs_is_a_lock_that_cannot_be_read() {
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope.other_scope_lock.expect("a repository scope names it");
    let folder: PathBuf = lock.parent().expect("a folder").to_path_buf();
    fs::create_dir_all(folder.parent().expect("a folder above")).expect("make the folder above");
    fs::write(&folder, "not a folder").expect("a file stands where the folder belongs");
    let word: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(Default::default()),
        &TheLocksThisToolHasRead::Names(Default::default()),
        None,
        &the_command_of_this_prune(),
    );
    let a_file_in_the_way: UnreadableLock =
        word.expect("a file where a folder belongs is a state no run may pass");
    assert!(
        a_file_in_the_way
            .state
            .contains("is a file and not a folder"),
        "the line says what stands in the way: {}",
        a_file_in_the_way.state
    );
}

/// A link whose target is not there is the same state in every role of a lock,
/// so the rule leaves that state to the reader that names it.
#[test]
fn a_link_to_nothing_is_the_readers_state_and_not_the_rules() {
    // What: the folders above the lock are replaced by a link whose target does not exist.
    // Why: the reader of every lock names that state already (M1 of the read of `0.2.7-alpha.28`), so a second line
    //  about the same file would say one thing twice.
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope.other_scope_lock.expect("a repository scope names it");
    let folder: PathBuf = lock.parent().expect("a folder").to_path_buf();
    let area: PathBuf = folder.parent().expect("a folder above").to_path_buf();
    fs::create_dir_all(area.parent().expect("the config folder")).expect("make the config folder");
    std::os::unix::fs::symlink(
        fs::canonicalize(area.parent().expect("the config folder"))
            .expect("the config folder resolves")
            .join("a-disk-that-is-not-mounted"),
        &area,
    )
    .expect("link the area away");
    let above: TheFolderAbove = the_folder_above(&lock);
    assert!(
        matches!(above, TheFolderAbove::LinkToNothing { .. }),
        "the deepest folder above the lock is a link to nothing: {above:?}"
    );
    let word: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(Default::default()),
        &TheLocksThisToolHasRead::Names(Default::default()),
        None,
        &the_command_of_this_prune(),
    );
    assert!(word.is_none(), "the reader names this state: {word:?}");
    // What: the reader's own answer for the same path, which is the line a person reads.
    // Why: `read_to_string` on a path below a link to nothing answers "no such file or directory", which is the answer
    //  the reader has to tell from an absent lock.
    let error: std::io::Error = fs::read_to_string(&lock).expect_err("the path reads as not there");
    let state: Option<String> =
        the_state_of_a_lock_that_is_there_and_cannot_be_read_through(&lock, &error);
    let readers_line: String = state.expect("the link is there, so the reader names it");
    assert!(
        readers_line.contains("which is a symbolic link whose target")
            && readers_line.contains("is not there, so the lock behind it cannot be read"),
        "the reader's line says which folder is the link, where it points and that the lock behind it cannot be read: \
         {readers_line}"
    );
    assert!(
        readers_line.contains("a-disk-that-is-not-mounted"),
        "the line names what the link points at, so a person knows what to put back: {readers_line}"
    );
}

/// A mount table this run could not read qualifies nothing.
#[test]
fn a_mount_table_that_cannot_be_read_keeps_what_the_lock_may_name() {
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope.other_scope_lock.expect("a repository scope names it");
    the_folders_made(&lock);
    let word: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::CouldNotBeRead(String::from(
            "/proc/self/mountinfo: Permission denied (os error 13)",
        )),
        &TheLocksThisToolHasRead::Names(Default::default()),
        None,
        &the_command_of_this_prune(),
    );
    let no_table: UnreadableLock =
        word.expect("a table this run cannot read is a state it may not pass");
    assert!(
        no_table
            .state
            .contains("whether a file system is mounted at")
            && no_table.state.contains("cannot be told"),
        "the line says which question went unanswered: {}",
        no_table.state
    );
}

/// A record of locks read or written that this run could not read qualifies nothing either,
/// and the line names the file and the way to mend it.
#[test]
fn a_record_that_cannot_be_read_keeps_what_the_lock_may_name() {
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope.other_scope_lock.expect("a repository scope names it");
    let folder: PathBuf = the_folders_made(&lock);
    let record_file: PathBuf = the_file_in(&scope.state_dir);
    fs::create_dir_all(record_file.parent().expect("the state folder"))
        .expect("make the state folder");
    fs::write(&record_file, "a text that is not this tool's record\n")
        .expect("write a record of another shape");
    let word: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(Default::default()),
        &read_apart(Some(&record_file)),
        Some(&record_file),
        &the_command_of_this_prune(),
    );
    let no_record: UnreadableLock =
        word.expect("a record this run cannot read is a state it may not pass");
    assert!(
        no_record
            .state
            .contains("record of the locks this tool has read or written cannot be read"),
        "the line says which record and why: {}",
        no_record.state
    );
    assert!(
        no_record
            .remedy
            .contains(&record_file.display().to_string()),
        "the remedy names the file to mend: {}",
        no_record.remedy
    );
    // The mount table's answer for a folder that is empty but inside the tool's own area is the same state, and this
    // asserts the fixture's folder is the empty one: the file the record names is a sibling of the lock's folder.
    assert!(
        folder.ends_with("toolchain"),
        "the machine-wide lock lives in the toolchain folder: {}",
        folder.display()
    );
}

/// The record is a text with one line per lock,
/// and a text of another shape is not read as one.
#[test]
fn the_record_names_the_locks_a_run_read_or_wrote() {
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = PathBuf::from("/a/folder/toolchain.lock.json");
    let state: PathBuf = scope.state_dir;
    assert_eq!(
        record(&state, &lock, &the_command_of_this_prune()),
        None,
        "the record is written"
    );
    let file: PathBuf = the_file_in(&state);
    let text: String = fs::read_to_string(&file).expect("the record is readable");
    assert!(
        text.contains(&format!("lock {}\n", lock.display())),
        "the record names the lock: {text}"
    );
    // A second run that read the same lock writes nothing: the file keeps its own modification time.
    let before: std::time::SystemTime = fs::metadata(&file)
        .expect("the record's metadata")
        .modified()
        .expect("a time");
    assert_eq!(
        record(&state, &lock, &the_command_of_this_prune()),
        None,
        "the second record is a no-op"
    );
    let after: std::time::SystemTime = fs::metadata(&file)
        .expect("the record's metadata")
        .modified()
        .expect("a time");
    assert_eq!(
        before, after,
        "a lock already recorded is not written again"
    );
    assert!(
        matches!(read_apart(Some(&file)), TheLocksThisToolHasRead::Names(names) if names.contains(&lock)),
        "the record reads back as the lock it names"
    );
}

/// The mount table reader names the mount points of this process,
/// and a name it holds an escape for is the folder with the space in it.
#[test]
fn the_mount_table_reader_names_the_mount_points_of_this_process() {
    let mounts: TheMountsThisProcessSees = read_the_mounts();
    let TheMountsThisProcessSees::Names(points) = mounts else {
        panic!("this process's own mount table is readable: {mounts:?}");
    };
    assert!(
        points.contains(&PathBuf::from("/")),
        "the root file system is mounted in every namespace: {points:?}"
    );
    assert!(
        points
            .iter()
            .all(|point| return !point.to_string_lossy().contains("\\040")),
        "a mount point whose name holds a space is read as the folder it is: {points:?}"
    );
}

/// The empty-folder keep is inside this tool's own config area only,
/// and the machine-wide scope of a fresh account names the same rule.
#[test]
fn the_global_scope_of_a_fresh_account_is_not_a_mount_point_state() {
    // What: a machine-wide scope, whose own lock is the config folder's lock and whose record a global run writes.
    // Why: a global run's scope names no other scope's lock, so the rule is asked for repository scopes only; this
    //  asserts the fixture's own account answers the same way from either scope's environment.
    let (_directory, _root, env, _home) = an_account();
    let global = global_scope(&env).expect("a global scope");
    assert_eq!(global.kind, ScopeKind::Global);
    assert!(
        global.other_scope_lock.is_none(),
        "a machine-wide scope names no checkout's lock"
    );
}

/// What:
/// The state the owner answered for on 2026-11-30:
/// the folder that held a machine-wide lock is a mount point whose file system is away,
/// something wrote into the bare mount point so the folder holds entries,
/// and the lock itself is out of reach.
/// Why:
/// The rule answered "the lock names nothing" here,
/// because the folder is neither empty nor named by the mount table
/// and no lock was read below it;
/// the run that wrote the lock records it,
/// so the record is the fact that closes the state
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "How `mpm-shadow` closes the state of a mounted config folder that is away").
#[test]
fn a_lock_a_global_install_wrote_is_kept_when_its_folder_holds_an_entry_and_nothing_is_mounted() {
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope
        .other_scope_lock
        .clone()
        .expect("a repository scope names it");
    let global = global_scope(&env).expect("a machine-wide scope");
    // What: the lock a person's `install --global` writes, at the path the checkout reads it at.
    // Why: the record's line and the rule's question have to name one path, or the keep is about a file no run wrote.
    assert_eq!(
        global.lock_file, lock,
        "the machine-wide scope's own lock is the lock a checkout reads as the other scope's"
    );
    let folder: PathBuf = the_folders_made(&lock);
    fs::write(&lock, a_lock_text()).expect("write the lock");
    assert_eq!(
        record_that_this_run_wrote_the_machine_wide_lock(&global, "mpm-shadow install -g"),
        None,
        "the run that wrote the lock records it"
    );
    // What: the file system going away, which leaves the bare mount point with what something else wrote into it.
    // Why: a folder that holds entries is the state the empty-folder answer cannot reach, so this is the one the
    //  record has to close.
    fs::remove_file(&lock).expect("the lock is out of reach");
    fs::write(
        folder.join("mimeapps.list"),
        "a file another program keeps here\n",
    )
    .expect("write into the mount point");
    let record_file: Option<PathBuf> = Some(the_file_in(&scope.state_dir));
    let kept: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(Default::default()),
        &read_apart(record_file.as_deref()),
        record_file.as_deref(),
        &the_command_of_this_prune(),
    );
    let a_lock_the_tool_wrote: UnreadableLock =
        kept.expect("a lock this tool recorded below that folder is a lock this run cannot read");
    assert!(
        a_lock_the_tool_wrote
            .state
            .contains("this tool has recorded a lock below"),
        "the line says the record is why: {}",
        a_lock_the_tool_wrote.state
    );
    assert!(
        a_lock_the_tool_wrote
            .state
            .contains("its record of the locks it has read or written names"),
        "the line says what the record holds, for a lock a run wrote and one it read: {}",
        a_lock_the_tool_wrote.state
    );
    assert!(
        a_lock_the_tool_wrote
            .state
            .contains("a mount point whose file system is not mounted"),
        "the line says what stands in the lock's place: {}",
        a_lock_the_tool_wrote.state
    );
    // What: the same folder and lock with no record of either, which is the state before this change and the state of
    //  an account whose lock an earlier release wrote.
    // Why: without this arm the keep above could be a keep for any reason, and the control has to show that the record
    //  is what decides it.
    let unrecorded: Option<UnreadableLock> = the_word_for_a_machine_wide_lock_that_is_not_there(
        &lock,
        &TheMountsThisProcessSees::Names(Default::default()),
        &TheLocksThisToolHasRead::Names(Default::default()),
        record_file.as_deref(),
        &the_command_of_this_prune(),
    );
    assert!(
        unrecorded.is_none(),
        "a folder that holds an entry and that no record names a lock below answers that the lock names nothing: \
         {unrecorded:?}"
    );
}

/// What:
/// The record of a lock a machine-wide run wrote,
/// and the line every other scope's run leaves alone.
/// Why:
/// A checkout's own lock is its own file and git vouches for it,
/// so a run in a checkout must not put that lock into the account's record of machine-wide ones;
/// only the machine-wide scope's own lock is recordable here at all.
#[test]
fn a_checkouts_own_lock_is_not_the_machine_wide_lock_a_run_records() {
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    fs::write(&scope.lock_file, a_lock_text()).expect("write the checkout's lock");
    assert_eq!(
        record_that_this_run_wrote_the_machine_wide_lock(&scope, "mpm-shadow install -g"),
        None,
        "a checkout's lock is not recorded as a machine-wide one"
    );
    assert!(
        fs::symlink_metadata(the_file_in(&scope.state_dir)).is_err(),
        "no record was written for a checkout's own lock"
    );
}

/// What:
/// The machine-wide lock either scope records when a removal step of it reads the lock:
/// a checkout's `other_scope_lock`,
/// and the machine-wide scope's own lock file.
/// Why:
/// The decision covers an account after "a removal step that read the lock" has run,
/// and `prune --global --managers` and `prune --global --toolchain` are such steps of the machine-wide scope;
/// a run that recorded nothing there would leave an account that only ever pruned uncovered.
#[test]
fn a_removal_step_of_either_scope_records_the_machine_wide_lock_it_read() {
    let (_directory, root, env, _home) = an_account();
    let scope = repo_scope(&root, &env).expect("a scope");
    let lock: PathBuf = scope
        .other_scope_lock
        .clone()
        .expect("a repository scope names it");
    let global = global_scope(&env).expect("a machine-wide scope");
    the_folders_made(&lock);
    fs::write(&lock, a_lock_text()).expect("write the lock");
    // What: the machine-wide scope's own non-dry removal step, which reads its own lock.
    // Why: the machine-wide scope names no other scope's lock, so a recorder that asked only for that field recorded
    //  nothing at all for this run.
    assert_eq!(
        record_that_this_run_read_the_machine_wide_lock(
            &global,
            true,
            "mpm-shadow prune -g --toolchain"
        ),
        None,
        "the machine-wide run records the lock it read"
    );
    let record_file: PathBuf = the_file_in(&global.state_dir);
    let recorded: String = fs::read_to_string(&record_file).expect("the record is written");
    assert!(
        recorded.contains(&format!("lock {}\n", lock.display())),
        "the record names the lock both scopes read: {recorded}"
    );
    // What: the same call a dry run makes, after the record is removed.
    // Why: "both `--dry-run` verbs write neither the lock nor the record" is a promise of the README, and a recorder
    //  that ignored the caller's answer would break it here.
    fs::remove_file(&record_file).expect("the record is removed for the dry-run arm");
    assert_eq!(
        record_that_this_run_read_the_machine_wide_lock(
            &global,
            false,
            "mpm-shadow prune -g --toolchain"
        ),
        None,
        "a dry run records nothing"
    );
    assert!(
        fs::symlink_metadata(&record_file).is_err(),
        "a dry run wrote no record: {}",
        record_file.display()
    );
    // What: the checkout's own non-dry removal step, which reads the machine-wide lock as the other scope's.
    // Why: that is the run the record existed for before this change, and it must keep writing it.
    assert_eq!(
        record_that_this_run_read_the_machine_wide_lock(
            &scope,
            true,
            "mpm-shadow prune --toolchain"
        ),
        None,
        "a checkout's removal step records the machine-wide lock it read"
    );
    assert!(
        fs::read_to_string(&record_file)
            .expect("the record is written")
            .contains(&format!("lock {}\n", lock.display())),
        "the record names the lock the checkout read"
    );
}

/// A machine-wide lock this account may not read is a failure the run says,
/// not a success without a record.
#[test]
fn a_lock_that_cannot_be_read_after_the_write_is_a_sentence_and_not_silence() {
    let (_directory, _root, env, _home) = an_account();
    let global = global_scope(&env).expect("a machine-wide scope");
    the_folders_made(&global.lock_file);
    fs::write(&global.lock_file, a_lock_text()).expect("write the lock");
    // What: the lock's own permissions taken away, which is the one state a person can put a lock in without a mount.
    // Why: the recorder answers a failure for it, and the sentence has to name the lock and what to do, because the
    //  alternative is a run that reports success with the record of its own lock missing.
    let mode_before: u32 = std::os::unix::fs::PermissionsExt::mode(
        &fs::metadata(&global.lock_file)
            .expect("the lock's metadata")
            .permissions(),
    );
    let mut locked = fs::metadata(&global.lock_file)
        .expect("the lock's metadata")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut locked, 0o000);
    fs::set_permissions(&global.lock_file, locked).expect("take the lock's permissions away");
    let said: Option<String> =
        record_that_this_run_wrote_the_machine_wide_lock(&global, "mpm-shadow install -g");
    let mut restored = fs::metadata(&global.lock_file)
        .expect("the lock's metadata")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut restored, mode_before);
    fs::set_permissions(&global.lock_file, restored).expect("give the lock its permissions back");
    let sentence: String = said.expect("a lock this run cannot read is a failure it says");
    assert!(
        sentence.contains(&global.lock_file.display().to_string())
            && sentence.contains("cannot be read"),
        "the sentence names the lock and the state: {sentence}"
    );
    assert!(
        sentence.contains("check that this account may read that file")
            && sentence.contains("then run"),
        "the sentence says what a person does and then what to run: {sentence}"
    );
    assert!(
        fs::symlink_metadata(the_file_in(&global.state_dir)).is_err(),
        "no record line claims a lock this run could not read"
    );
}

/// A run that wrote the machine-wide lock and could not record it says the record holds the locks a run read or wrote,
/// and the failure it reports carries that sentence.
#[test]
fn a_record_a_writing_run_could_not_write_is_a_sentence_about_the_locks_a_run_read_or_wrote() {
    let (_directory, _root, env, _home) = an_account();
    let global = global_scope(&env).expect("a machine-wide scope");
    the_folders_made(&global.lock_file);
    fs::write(&global.lock_file, a_lock_text()).expect("write the lock");
    // What: the state folder made and its write bit taken away, after the lock is there.
    // Why: the write of the lock's line is what fails, so the run has to say so rather than report a lock it left
    //  unrecorded, and a later run in a checkout would read that lock's absence as a lock that names nothing.
    let state: PathBuf = global.state_dir.clone();
    fs::create_dir_all(&state).expect("make the state folder");
    fs::set_permissions(&state, fs::Permissions::from_mode(0o500))
        .expect("take its write bit away");
    let said: Result<(), ToolchainError> =
        record_the_machine_wide_lock_a_writing_run_left(&global, "mpm-shadow install -g");
    fs::set_permissions(&state, fs::Permissions::from_mode(0o700))
        .expect("give the folder its write bit back");
    let failure: ToolchainError =
        said.expect_err("a record this run cannot write is a failure it reports");
    assert!(
        failure.text().contains(
            "the record of the locks this tool has read or written does not name the machine-wide \
                                  lock"
        ),
        "the failure names what the record holds: {}",
        failure.text()
    );
}

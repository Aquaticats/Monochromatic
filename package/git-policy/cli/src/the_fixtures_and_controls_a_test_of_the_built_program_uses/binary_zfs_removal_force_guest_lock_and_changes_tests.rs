//! What:
//!  The arms of the forced removal whose subject is what a person left on the
//!  slot:
//!  a lock on the registration,
//!  and the files a worktree at the slot holds.
//! Why:
//!  The owner answered that two forces delete a person's lock file and then run
//!  the removal,
//!  and that one force or none refuses it naming `git worktree unlock -- <slot>`
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "Two forces at a person's lock").
//!  Git itself writes the lock,
//!  in the file and the mode the lock design measured,
//!  so the arm lets Git write it rather than writing the bytes itself.
//!  The files at the slot are Git's own gradation,
//!  added by the building round with the owner's veto open:
//!  without force the removal refuses what Git's own removal refuses and names
//!  `--force`,
//!  and one force passes it.
//!  These arms test that gradation as it was built and say so;
//!  they are not a decision of the project's.
//!  They run where `CLI_GIT_ZFS_REMOVAL_FORCE_GUEST` names the guest,
//!  printing `SKIP` everywhere else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(arm.wrapperGit(['worktree', 'remove', '--force', '--force', slot]).status).toBe(0);
//! ```

use super::zfs_removal_force_guest_fixture::{
    Arm,
    SLOT,
    THE_LOCKS_FILE,
    in_the_guest,
    shown,
};
use super::zfs_sweep_guest::command_ok;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::process::{
    Command,
    Output,
};
use std::time::Duration;

/// How long one Git query of this arm is given to answer.
/// Why the crate's own backstop:
///  each of these is one Git command of the guest's own checkout,
///  and the crate's bound for one such command is the supervisor's shared backstop
///  (`supervisor_limits::SHARED.backstop`,
///  `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_supervisor_limits.rs:60` to `:64`),
///  which is ten minutes and the figure `NATIVE_GIT_BOUND_SECONDS` names
///  (`the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_program_names_and_time_bound.rs:93`,
///  whose doc says why a slow host must land inside it:
///  issue 6479).
///  So the figure is the crate's and not a number this arm picks,
///  and a Git that never answers ends the arm by name instead of holding the whole guest run.
const A_GIT_QUERY_CEILING: Duration = super::supervisor_limits::SHARED.backstop;

/// The words a person's lock holds in these arms,
/// which is the reason `git worktree lock` was given.
const THE_LOCK_REASON: &str = "held by a person";

/// The file one arm writes at the slot,
/// which is the tracked file the fixture's checkout committed.
const THE_TRACKED_FILE: &str = "a.txt";

/// What:
///  Arm 5:
///  a person's lock on a real registration.
/// Why:
///  The lock design fixes three facts a person's own machine then holds:
///  the file is `worktrees/<id>/locked`,
///  Git writes the words plus one newline,
///  and P1 measured the mode `0644`.
///  The arm reads all three,
///  then the three counts of force the owner's answer names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(said).toContain(`git worktree unlock -- ${SLOT}`);
/// ```
#[test]
fn zfs_removal_force_guest_a_persons_lock_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(8);
    arm.attach_at_the_slot();
    let lock_path: PathBuf = arm.place.registration.join(THE_LOCKS_FILE);
    command_ok(
        "git",
        &[
            "-C",
            shown(arm.checkout.as_path()),
            "worktree",
            "lock",
            "--reason",
            THE_LOCK_REASON,
            shown(arm.place.slot.as_path()),
        ],
    );
    let facts: std::fs::Metadata = std::fs::metadata(lock_path.as_path())
        .expect("the lock Git wrote stands under the registration");
    assert!(
        facts.is_file(),
        "the lock is the file Git writes, at {}",
        lock_path.display()
    );
    assert_eq!(
        facts.mode() & 0o7777,
        0o644,
        "the mode the lock design measured for Git's own lock"
    );
    let words: String =
        std::fs::read_to_string(lock_path.as_path()).expect("the lock's words read");
    assert_eq!(
        words,
        format!("{THE_LOCK_REASON}\n"),
        "Git writes the reason and one newline"
    );
    println!(
        "REMOVAL-FORCE arm=5 lock=git-wrote-it at={} mode=0644 words={THE_LOCK_REASON}",
        lock_path.display()
    );
    for (count, force_words) in [("none", Vec::<&str>::new()), ("one", vec!["--force"])] {
        let mut arguments: Vec<&str> = vec!["worktree", "remove"];
        arguments.extend(force_words);
        arguments.push(shown(arm.place.slot.as_path()));
        let answer: std::process::Output = arm.wrapper_git(arguments.as_slice());
        let said: String = Arm::said(&answer);
        println!("REMOVAL-FORCE arm=5 count={count} said={said}");
        assert_eq!(
            answer.status.code(),
            Some(1),
            "with {count} force a person's lock refuses the removal: {said}"
        );
        assert!(
            said.contains(
                "holds a lock this add cannot attribute to itself (its words are `held by a person`)"
            ),
            "the refusal reads the lock's own words: {said}"
        );
        assert!(
            said.contains(&format!("git worktree unlock -- {SLOT}")),
            "the refusal names the command that unlocks it: {said}"
        );
        assert!(
            said.contains(&format!("git worktree remove --force --force -- {SLOT}")),
            "the refusal names the two forces that pass it: {said}"
        );
        assert_eq!(
            std::fs::read_to_string(lock_path.as_path()).expect("the lock still reads"),
            format!("{THE_LOCK_REASON}\n"),
            "a refusal left the person's lock as Git wrote it"
        );
        assert!(arm.exists(arm.clone.as_str()), "the clone still stands");
        assert_eq!(arm.plan_entries(), 0, "no plan was written");
    }
    let sweeper: std::process::Child = arm.start_the_sweeper();
    let two: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    let said: String = Arm::said(&two);
    println!("REMOVAL-FORCE arm=5 two-forces said={said}");
    assert_eq!(
        two.status.code(),
        Some(0),
        "two forces delete the lock and remove the worktree: {said}"
    );
    assert!(
        said.contains(&format!(
            "two forces were given, so this removal deleted the lock at {}",
            lock_path.display()
        )),
        "the report names the lock it deleted: {said}"
    );
    assert!(
        !lock_path.exists(),
        "the lock file is gone from the registration"
    );
    assert!(
        !arm.exists(arm.clone.as_str()),
        "the clone the lock guarded is gone"
    );
    assert!(
        !arm.place.registration.exists(),
        "the registration went with the removal"
    );
    assert!(
        !arm.place.slot.exists(),
        "the slot folder went with the removal"
    );
    println!("REMOVAL-FORCE arm=5 two-forces=lock-deleted-and-worktree-removed");
    arm.tear_down();
}

/// What:
///  Arm 6's modified-file half:
///  a tracked file at the slot holds what its index does not.
/// Why:
///  Git's own removal refuses a worktree holding modified or untracked files
///  while the command carries no force,
///  and the wrapper answers the slot before Git runs,
///  so without this reading it would destroy files Git would have kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(said).toContain('holds modified or untracked files');
/// ```
#[test]
fn zfs_removal_force_guest_a_modified_file_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(9);
    arm.attach_at_the_slot();
    std::fs::write(
        arm.place.slot.join(THE_TRACKED_FILE),
        "the arm changed a line\n",
    )
    .expect("the slot's tracked file is changed");
    let refused: std::process::Output =
        arm.wrapper_git(&["worktree", "remove", shown(arm.place.slot.as_path())]);
    let said: String = Arm::said(&refused);
    println!("REMOVAL-FORCE arm=6a modified said={said}");
    assert_eq!(
        refused.status.code(),
        Some(1),
        "a worktree holding a modified file refuses the removal without force: {said}"
    );
    assert!(
        said.contains(&format!(
            "the worktree at the slot `{SLOT}` holds modified or untracked files"
        )),
        "the refusal is Git's own reading: {said}"
    );
    assert!(
        said.contains(&format!("git worktree remove --force -- {SLOT}")),
        "the refusal names the one force that passes it: {said}"
    );
    assert!(arm.exists(arm.clone.as_str()), "the clone still stands");
    assert_eq!(arm.plan_entries(), 0, "no plan was written");
    let sweeper: std::process::Child = arm.start_the_sweeper();
    let one: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    let removed: String = Arm::said(&one);
    println!("REMOVAL-FORCE arm=6a one-force said={removed}");
    assert_eq!(
        one.status.code(),
        Some(0),
        "one force removes a worktree holding a modified file: {removed}"
    );
    assert!(
        !arm.exists(arm.clone.as_str()),
        "the clone and the file it held are gone"
    );
    println!("REMOVAL-FORCE arm=6a modified=refused-without-force removed-with-one");
    arm.tear_down();
}

/// What:
///  Arm 6's untracked-file half:
///  a file at the slot belongs to no index entry.
/// Why:
///  The untracked scan is the second half of Git's own cleanliness proof,
///  and it is the half a modification to a tracked file cannot prove.
///  The sentence names that file as untracked rather than calling the worktree
///  one that holds modified or untracked files,
///  because a worktree in this shape holds no modified file at all
///  (issue 6689).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(said).toContain('holds an untracked file that no ignore rule covers');
/// ```
#[test]
fn zfs_removal_force_guest_an_untracked_file_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(10);
    arm.attach_at_the_slot();
    std::fs::write(arm.place.slot.join("untracked.txt"), "nobody's file\n")
        .expect("the slot holds an untracked file");
    let refused: std::process::Output =
        arm.wrapper_git(&["worktree", "remove", shown(arm.place.slot.as_path())]);
    let said: String = Arm::said(&refused);
    println!("REMOVAL-FORCE arm=6b untracked said={said}");
    assert_eq!(
        refused.status.code(),
        Some(1),
        "a worktree holding an untracked file refuses the removal without force: {said}"
    );
    assert!(
        said.contains(&format!(
            "the worktree at the slot `{SLOT}` holds an untracked file that no ignore rule covers"
        )),
        "the refusal says what the worktree holds: {said}"
    );
    assert!(arm.exists(arm.clone.as_str()), "the clone still stands");
    let sweeper: std::process::Child = arm.start_the_sweeper();
    let one: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    let removed: String = Arm::said(&one);
    println!("REMOVAL-FORCE arm=6b one-force said={removed}");
    assert_eq!(
        one.status.code(),
        Some(0),
        "one force removes a worktree holding an untracked file: {removed}"
    );
    assert!(
        !arm.exists(arm.clone.as_str()),
        "the clone and the untracked file are gone"
    );
    println!("REMOVAL-FORCE arm=6b untracked=refused-without-force removed-with-one");
    arm.tear_down();
}

/// What:
///  Arm 6's staged-change half:
///  the index at the slot holds the file's bytes and `HEAD` does not,
///  and the slot is the worktree a real add leaves,
///  whose `.git` is the registration's pointer.
/// Why:
///  Git's own removal runs `git status --porcelain --ignore-submodules=none` at
///  the worktree (`builtin/worktree.c:1390` at Git `v2.56.1`),
///  which lists a staged change,
///  so a staged change alone refuses at exit 128 as a modified file does,
///  and the arm records that beside stock Git's own answer on a plain worktree
///  of the same repository.
///  Issue 6674 read Git as running `update-index --refresh` and `ls-files
///  --others`,
///  which no release from `v2.35.0` to `v2.56.1` does,
///  and a fixture that left the clone's copied administration at the slot gave
///  the staged add the copy's index rather than the registration's,
///  so the reading compared the file with an index nothing wrote.
///  The arm therefore reads which index the add at the slot writes before it
///  asks the removal anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(['-C', slot, 'add', THE_TRACKED_FILE]);
/// expect(gitAt(slot).revParseGitPathIndex()).toBe(registration.index);
/// expect(arm.wrapperGit(['worktree', 'remove', slot]).status).toBe(1);
/// expect(arm.wrapperGit(['worktree', 'remove', '--force', slot]).status).toBe(0);
/// ```
#[test]
fn zfs_removal_force_guest_a_staged_change_arm() {
    if !in_the_guest() {
        return;
    }
    let arm: Arm = Arm::make(11);
    arm.attach_at_the_slot();
    // The add's own exchange has run under the mount, so the slot's `.git` is the pointer every command there follows.
    let slot_git: PathBuf = arm.place.slot.join(".git");
    let facts: std::fs::Metadata =
        std::fs::symlink_metadata(slot_git.as_path()).expect("the slot's .git reads");
    assert!(
        facts.is_file(),
        "the add leaves the registration's pointer at the slot, not the clone's copied administration"
    );
    let pointer: String =
        std::fs::read_to_string(slot_git.as_path()).expect("the slot's pointer reads");
    assert!(
        pointer.contains(shown(arm.place.registration.as_path())),
        "the slot's .git names its registration: {pointer}"
    );
    let index_the_git_names: PathBuf = arm.registration_index_git_names();
    println!(
        "REMOVAL-FORCE arm=6c slot-git=pointer index={}",
        index_the_git_names.display()
    );
    let before: Vec<u8> = std::fs::read(index_the_git_names.as_path())
        .expect("the registration's index reads before the add");
    std::fs::write(
        arm.place.slot.join(THE_TRACKED_FILE),
        "the arm staged this line\n",
    )
    .expect("the slot's tracked file is changed");
    command_ok(
        "git",
        &[
            "-C",
            shown(arm.place.slot.as_path()),
            "add",
            THE_TRACKED_FILE,
        ],
    );
    let after: Vec<u8> = std::fs::read(index_the_git_names.as_path())
        .expect("the registration's index reads after the add");
    assert_ne!(
        before, after,
        "the add at the slot wrote the registration's index, which is the one the reading reads"
    );
    assert!(
        !arm.place.slot.join(".git/index").exists(),
        "the slot's .git is the pointer, so no second index stands beside it"
    );
    let mut asking_status: Command = Command::new("git");
    asking_status.args([
        "-C",
        shown(arm.place.slot.as_path()),
        "status",
        "--porcelain",
        "--ignore-submodules=none",
    ]);
    // One Git query, waited for within `A_GIT_QUERY_CEILING`.
    let staged: Output = output_of_within_bound(&mut asking_status, A_GIT_QUERY_CEILING)
        .expect("Git's own status of the slot reads");
    let listed: String = String::from_utf8_lossy(staged.stdout.as_slice()).to_string();
    println!("REMOVAL-FORCE arm=6c git-status={}", listed.trim());
    assert_eq!(
        listed.trim(),
        "M  a.txt",
        "the slot's only change is staged: {listed}"
    );
    // Stock Git's own removal, on a plain worktree of the same repository that holds the same change: that is the
    // comparison, because the clone at the slot is never handed to Git's own removal.
    let plain: PathBuf = arm.root.join("plain");
    command_ok(
        "git",
        &[
            "-C",
            shown(arm.checkout.as_path()),
            "worktree",
            "add",
            "--quiet",
            shown(plain.as_path()),
            "HEAD",
        ],
    );
    std::fs::write(plain.join(THE_TRACKED_FILE), "the arm staged this line\n")
        .expect("the plain worktree's tracked file is changed");
    command_ok(
        "git",
        &["-C", shown(plain.as_path()), "add", THE_TRACKED_FILE],
    );
    let mut asking_version: Command = Command::new("git");
    asking_version.arg("--version");
    // One Git query, waited for within `A_GIT_QUERY_CEILING`.
    let version: Output = output_of_within_bound(&mut asking_version, A_GIT_QUERY_CEILING)
        .expect("stock Git's own version reads");
    let mut removing: Command = Command::new("git");
    removing.args([
        "-C",
        shown(arm.checkout.as_path()),
        "worktree",
        "remove",
        shown(plain.as_path()),
    ]);
    // One Git query, waited for within `A_GIT_QUERY_CEILING`; the refusal this arm reads is the status below.
    let ordinary: Output = output_of_within_bound(&mut removing, A_GIT_QUERY_CEILING)
        .expect("stock Git's own removal answers");
    let opinion: String = String::from_utf8_lossy(ordinary.stderr.as_slice())
        .trim()
        .to_string();
    println!(
        "REMOVAL-FORCE arm=6c ordinary-git={} exit={:?} said={opinion}",
        String::from_utf8_lossy(version.stdout.as_slice()).trim(),
        ordinary.status.code()
    );
    assert_eq!(
        ordinary.status.code(),
        Some(128),
        "stock Git's own removal refuses a worktree whose only change is staged: {opinion}"
    );
    assert!(
        opinion.contains("contains modified or untracked files"),
        "stock Git's refusal is the sentence that offers --force: {opinion}"
    );
    command_ok(
        "git",
        &[
            "-C",
            shown(arm.checkout.as_path()),
            "worktree",
            "remove",
            "--force",
            shown(plain.as_path()),
        ],
    );
    // The refusal is made before the removal files any unmount request, so no sweeper stands beside it; the one force
    // below files one and waits for the handler's receipt.
    let none: std::process::Output =
        arm.wrapper_git(&["worktree", "remove", shown(arm.place.slot.as_path())]);
    let said: String = Arm::said(&none);
    println!("REMOVAL-FORCE arm=6c staged-no-force said={said}");
    assert_eq!(
        none.status.code(),
        Some(1),
        "the removal refuses what Git's own removal refuses: {said}"
    );
    assert!(
        said.contains(&format!(
            "the worktree at the slot `{SLOT}` holds a staged change the worktree's commit does not"
        )),
        "the refusal says what the worktree holds: {said}"
    );
    assert!(
        said.contains(&format!("git worktree remove --force -- {SLOT}")),
        "the refusal names the one force that passes it: {said}"
    );
    assert!(arm.exists(arm.clone.as_str()), "the clone still stands");
    assert_eq!(arm.plan_entries(), 0, "no plan was written");
    let sweeper: std::process::Child = arm.start_the_sweeper();
    let one: std::process::Output = arm.wrapper_git(&[
        "worktree",
        "remove",
        "--force",
        shown(arm.place.slot.as_path()),
    ]);
    arm.stop_the_sweeper(sweeper);
    let removed: String = Arm::said(&one);
    println!("REMOVAL-FORCE arm=6c staged-one-force said={removed}");
    assert_eq!(
        one.status.code(),
        Some(0),
        "one force removes a worktree whose only change is staged: {removed}"
    );
    assert!(
        !arm.exists(arm.clone.as_str()),
        "the clone went with the removal"
    );
    println!("REMOVAL-FORCE arm=6c staged=refused-without-force-as-git-does removed-with-one");
    arm.tear_down();
}

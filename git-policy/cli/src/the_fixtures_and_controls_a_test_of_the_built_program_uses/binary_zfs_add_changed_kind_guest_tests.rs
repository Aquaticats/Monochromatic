//! Adds over a main checkout where a tracked path is not what the index records,
//!  with a real ZFS clone.
//!
//! A tracked link deleted from the main checkout once refused every add.
//! A link swapped for a file,
//!  and the reverse,
//!  were refused by the same comparison,
//!  and a tracked folder deleted whole was refused by the walk that reads the paths.
//! Each arm makes one such change,
//!  adds,
//!  and reads the new worktree:
//!  it holds what the commit holds and `git status` names nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! breakTheCheckout(); const slot = add(); expect(status(slot)).toBe('');
//! ```

#![cfg(target_os = "linux")]

/// Import the shared ZFS add fixture and its guest guard.
/// What:
///     `Fixture` is the guest's one checkout with the built wrapper,
///     `guest` answers whether this is the throwaway guest,
///     and `output_of_the_started_child` waits for a started add under a bound.
/// Why:
///     These arms use the pool the other add arms use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Fixture, guest, outputOfTheStartedChild } from './zfs-add-guest.ts';
/// ```
use crate::zfs_add_guest::{
    Fixture,
    guest,
    output_of_the_started_child,
};
/// Import the spawner that ends a child with the test thread.
/// What:
///     `spawn_owned` starts a command in a group of its own.
/// Why:
///     An add left running after a failed arm would keep mounting on the guest's pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnOwned } from '@monochromatic-dev/disposable-test-folders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
/// Import the file system path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///     The arms name files in the checkout and in the new worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import process start and result records.
/// What:
///     `Command` describes a program to start,
///     `Child` is it running,
///     and `Output` its status and streams.
/// Why:
///     Each arm starts the add and reads what it said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Output,
};

/// The bytes of the file a link points at.
const POINTED_AT: &[u8] = b"pointed at\n";

/// The bytes of the tracked regular file.
const ORDINARY: &[u8] = b"ordinary\n";

/// One arm's committed folder in the main checkout,
/// put back and its slot cleared however the arm ends.
struct Arm {
    /// The guest's checkout and pool.
    fixture: Fixture,
    /// The arm's name,
    /// which is also its folder,
    /// branch and slot.
    name: &'static str,
}

impl Drop for Arm {
    /// Put the main checkout back,
    /// so a failed arm refuses nothing in the next one.
    fn drop(&mut self) {
        let folder: PathBuf = self.fixture.root.join(self.name);
        // What: `symlink_metadata` reads the entry itself and does not follow a link.
        // Why:  the last arm leaves a link where its folder stood, which a checkout would not replace by itself.
        if std::fs::symlink_metadata(folder.as_path()).is_ok_and(|found| return found.is_symlink())
        {
            // `let _` discards the answer: the checkout below fails loudly if the link stayed.
            let _removed: std::io::Result<()> = std::fs::remove_file(folder.as_path());
            let _moved: std::io::Result<()> =
                std::fs::rename(self.aside().as_path(), folder.as_path());
        }
        // `&[..]` lends a fixed list of words to the fixture's Git.
        self.fixture.git(&["checkout", "--quiet", "--", self.name]);
        self.fixture.clear_the_slot(self.name);
    }
}

impl Arm {
    /// Commit this arm's files to the main checkout:
    /// a file,
    /// a link to another,
    /// and that other.
    fn prepare(name: &'static str) -> Arm {
        let fixture: Fixture = Fixture::prepare();
        fixture.prepare_the_real_handler();
        fixture.clear_the_slot(name);
        // A pool that ran this arm before still holds its branch,
        // which the add is about to make.
        if !fixture.git(&["branch", "--list", name]).is_empty() {
            fixture.git(&["branch", "--delete", "--force", name]);
        }
        let folder: PathBuf = fixture.root.join(name);
        // The same pool also holds the folder; it is written again from nothing.
        // `let _` discards the answer, which on a new pool is that there is no folder.
        let _gone: std::io::Result<()> = std::fs::remove_dir_all(folder.as_path());
        // `expect` ends the arm with these words when the step fails.
        std::fs::create_dir_all(folder.as_path()).expect("the arm's folder");
        std::fs::write(folder.join("pointed-at.txt"), POINTED_AT).expect("the pointed-at file");
        std::fs::write(folder.join("ordinary.txt"), ORDINARY).expect("the ordinary file");
        std::os::unix::fs::symlink("pointed-at.txt", folder.join("link")).expect("the link");
        fixture.git(&["add", "--", name]);
        // A pool that ran this arm before holds the same files in a commit,
        // and Git refuses a commit of nothing.
        if !fixture
            .git(&["status", "--porcelain", "--", name])
            .is_empty()
        {
            fixture.git(&["commit", "--quiet", "-m", name, "--", name]);
        }
        // `Arm { fixture, name }` builds the record, and as the last line it is the return value.
        return Arm {
            fixture,
            name,
        };
    }

    /// Where an arm moves its folder while a link stands for it.
    fn aside(&self) -> PathBuf {
        return self.fixture.root.join(format!("{}-aside", self.name));
    }

    /// One file of this arm in the main checkout.
    fn in_main(
        &self,
        file: &str,
    ) -> PathBuf {
        return self.fixture.root.join(self.name).join(file);
    }

    /// Run the arm's add to its end while the real handler serves the mount.
    fn add(&self) -> Output {
        let mut add: Command = self
            .fixture
            .add_command_making_a_branch(self.name, self.name);
        // `&mut` lends the command for the start, which changes it.
        let child: Child = spawn_owned(&mut add).expect("the add starts");
        self.fixture.serve_the_real_handler_until_end(&child);
        return output_of_the_started_child(child);
    }

    /// The add made a ZFS clone that holds what the commit holds,
    /// and its Git names no change.
    fn assert_the_worktree_is_the_commit(
        &self,
        added: &Output,
    ) {
        // `from_utf8_lossy` reads bytes as text, and `into_owned` keeps a copy of it.
        let said: String = String::from_utf8_lossy(added.stderr.as_slice()).into_owned();
        assert!(added.status.success(), "the add failed: {said}");
        assert!(
            said.contains("made the worktree as a ZFS clone"),
            "the add took the clone route: {said}"
        );
        let slot: PathBuf = self.fixture.slot(self.name);
        let folder: PathBuf = slot.join(self.name);
        assert_eq!(
            std::fs::read_link(folder.join("link")).expect("the link is a link"),
            Path::new("pointed-at.txt"),
            "{said}"
        );
        for (file, bytes) in [("pointed-at.txt", POINTED_AT), ("ordinary.txt", ORDINARY)] {
            let found: std::fs::Metadata =
                std::fs::symlink_metadata(folder.join(file)).expect("the file stands");
            assert!(found.is_file(), "{file} is a regular file: {said}");
            assert_eq!(
                std::fs::read(folder.join(file)).expect("the file reads"),
                bytes,
                "{file}: {said}"
            );
        }
        // `expect` as above: the slot's path is plain text in this fixture.
        let status: String = self.fixture.git(&[
            "-C",
            slot.to_str().expect("a text path"),
            "status",
            "--porcelain",
        ]);
        assert_eq!(status, "", "git status is clean: {said}");
    }
}

#[test]
fn a_tracked_link_missing_in_the_main_checkout_stands_in_the_new_worktree() {
    if !guest() {
        return;
    }
    let arm: Arm = Arm::prepare("missing-link");
    std::fs::remove_file(arm.in_main("link")).expect("the tracked link is deleted");
    let added: Output = arm.add();
    arm.assert_the_worktree_is_the_commit(&added);
}

#[test]
fn a_tracked_link_that_became_a_file_stands_as_a_link_in_the_new_worktree() {
    if !guest() {
        return;
    }
    let arm: Arm = Arm::prepare("link-became-a-file");
    std::fs::remove_file(arm.in_main("link")).expect("the tracked link goes");
    std::fs::write(arm.in_main("link"), b"a file now\n").expect("a file takes its name");
    let added: Output = arm.add();
    arm.assert_the_worktree_is_the_commit(&added);
}

/// The link points at a tracked file,
/// so a fill that wrote through it would change that file.
#[test]
fn a_tracked_file_that_became_a_link_stands_as_a_file_in_the_new_worktree() {
    if !guest() {
        return;
    }
    let arm: Arm = Arm::prepare("file-became-a-link");
    std::fs::remove_file(arm.in_main("ordinary.txt")).expect("the tracked file goes");
    std::os::unix::fs::symlink("pointed-at.txt", arm.in_main("ordinary.txt"))
        .expect("a link takes its name");
    let added: Output = arm.add();
    arm.assert_the_worktree_is_the_commit(&added);
}

#[test]
fn a_tracked_folder_missing_in_the_main_checkout_stands_in_the_new_worktree() {
    if !guest() {
        return;
    }
    let arm: Arm = Arm::prepare("missing-folder");
    std::fs::remove_dir_all(arm.fixture.root.join(arm.name)).expect("the tracked folder goes");
    let added: Output = arm.add();
    arm.assert_the_worktree_is_the_commit(&added);
}

/// A folder swapped for a link is refused,
/// and the same command,
/// run again after the folder is back,
/// finishes the worktree.
#[test]
fn the_same_add_run_again_after_a_refused_capture_finishes_the_worktree() {
    if !guest() {
        return;
    }
    let arm: Arm = Arm::prepare("folder-became-a-link");
    let folder: PathBuf = arm.fixture.root.join(arm.name);
    std::fs::rename(folder.as_path(), arm.aside().as_path()).expect("the folder moves");
    std::os::unix::fs::symlink(arm.aside(), folder.as_path()).expect("a link takes its name");
    let refused: Output = arm.add();
    let said: String = String::from_utf8_lossy(refused.stderr.as_slice()).into_owned();
    assert!(!refused.status.success(), "the add is refused: {said}");
    assert!(
        said.contains("run the same `git worktree add` command again"),
        "{said}"
    );
    std::fs::remove_file(folder.as_path()).expect("the link goes");
    std::fs::rename(arm.aside().as_path(), folder.as_path()).expect("the folder is back");
    let added: Output = arm.add();
    arm.assert_the_worktree_is_the_commit(&added);
}

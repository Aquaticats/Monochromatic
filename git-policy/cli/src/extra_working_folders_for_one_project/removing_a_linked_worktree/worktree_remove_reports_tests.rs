//! Controls for the commands the removal reports print:
//! the report of a registration that holds a submodule's own repository,
//! the report of an unfinished removal,
//! the pruning command,
//! and the recipe that refuses that folder.
//! Each reads the command the line printed as a shell reads it,
//! and compares its words with the values the line was given.

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::*;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_printed_command_and_its_words::{
    command_of,
    every_value,
    expect_words,
    path_of,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::Registration;
use std::ffi::OsString;
use std::path::PathBuf;

/// The words of one command,
/// as the list a control expects them.
fn words(parts: &[&[u8]]) -> Vec<Vec<u8>> {
    let mut expected: Vec<Vec<u8>> = Vec::new();
    for part in parts {
        expected.push(part.to_vec());
    }
    return expected;
}

/// The registration one worktree's administrative folder stands under.
fn a_registration(
    admin: &std::path::Path,
    worktrees: &std::path::Path,
) -> Registration {
    return Registration {
        id: OsString::from("wt"),
        admin: admin.to_path_buf(),
        worktrees: worktrees.to_path_buf(),
        gitdir_text: Vec::new(),
    };
}

/// Every awkward value reaches `rm --recursive` and `git worktree remove --force`
/// as the one path the line named.
#[test]
fn the_submodule_reports_commands_name_their_paths_as_one_word_each() {
    for value in every_value() {
        let path: PathBuf = path_of(value.as_slice());
        let left_in_the_registration: String =
            a_submodule_repository_left_in_the_registration_report(
                path.as_path(),
                path.as_path(),
                path.as_path(),
            );
        // What: the words `rm --recursive`, the mark that ends its options, and then the path as one word.
        // Why:  a path beginning with a dash reaches `rm` as the path only after the mark.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expectedRm = ['rm', '--recursive', '--'].map((w) => Buffer.from(w)).concat([value]);
        // ```
        let mut expected_rm: Vec<Vec<u8>> = words(&[b"rm", b"--recursive", b"--"]);
        expected_rm.push(value.clone());
        expect_words(
            command_of(left_in_the_registration.as_str(), "rm --recursive").as_str(),
            expected_rm.as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the submodule-left line about {value:?}: {error}");
        });

        let refused: String = a_submodule_repository_report(path.as_path(), path.as_path());
        let mut expected_remove: Vec<Vec<u8>> =
            words(&[b"git", b"worktree", b"remove", b"--force", b"--"]);
        expected_remove.push(value.clone());
        expect_words(
            command_of(refused.as_str(), "git worktree remove --force").as_str(),
            expected_remove.as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the submodule-refused line about {value:?}: {error}");
        });
    }
}

/// The unfinished-removal report names the registration in each of its three commands as one word.
#[test]
fn the_unfinished_removal_commands_name_their_paths_as_one_word_each() {
    for value in every_value() {
        let common_dir: PathBuf = path_of(value.as_slice());
        let worktrees: PathBuf = common_dir.join("worktrees");
        let admin: PathBuf = worktrees.join("wt");
        let registration: Registration = a_registration(admin.as_path(), worktrees.as_path());
        let report: String = incomplete_report(
            common_dir.as_path(),
            &registration,
            common_dir.as_path(),
            "the folder could not be emptied",
        );

        let mut expected_prune: Vec<Vec<u8>> = words(&[b"git", b"--git-dir"]);
        let mut git_directory_word: Vec<u8> = b"--git-dir=".to_vec();
        git_directory_word.extend_from_slice(common_dir.as_os_str().as_encoded_bytes());
        expected_prune.pop();
        expected_prune.push(git_directory_word);
        expected_prune.push(b"worktree".to_vec());
        expected_prune.push(b"prune".to_vec());
        expect_words(
            command_of(report.as_str(), "git ").as_str(),
            expected_prune.as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the unfinished-removal report about {value:?}: {error}");
        });

        let mut expected_chmod: Vec<Vec<u8>> = words(&[b"chmod", b"--recursive", b"u+rwx", b"--"]);
        expected_chmod.push(admin.as_os_str().as_encoded_bytes().to_vec());
        expect_words(
            command_of(report.as_str(), "chmod --recursive").as_str(),
            expected_chmod.as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the unfinished-removal chmod about {value:?}: {error}");
        });

        let mut expected_rm: Vec<Vec<u8>> = words(&[b"rm", b"--recursive", b"--"]);
        expected_rm.push(admin.as_os_str().as_encoded_bytes().to_vec());
        expect_words(
            command_of(report.as_str(), "rm --recursive").as_str(),
            expected_rm.as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the unfinished-removal rm about {value:?}: {error}");
        });
    }
}

/// The pruning command names the checkout as one word,
/// whether the registration's path is a text that ends in `/.git`,
/// or holds bytes that are no text at all.
#[test]
fn the_pruning_command_names_the_checkout_as_one_word() {
    for value in every_value() {
        let checkout: PathBuf = path_of(value.as_slice());
        let common_dir: PathBuf = checkout.join(".git");
        // What: the pruning command is the whole of what this function returns, with no backticks around it,
        //       because the report puts them there.
        // Why:  the words are read from the text the report prints, so this reads the function's own answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = pruneCommand(commonDir);
        // ```
        let command: String = prune_command(common_dir.as_path());
        let is_a_text: bool = std::str::from_utf8(value.as_slice()).is_ok();
        let mut expected: Vec<Vec<u8>> = words(&[b"git"]);
        if is_a_text {
            expected.push(b"-C".to_vec());
            expected.push(value.clone());
        } else {
            let mut git_directory_word: Vec<u8> = b"--git-dir=".to_vec();
            git_directory_word.extend_from_slice(common_dir.as_os_str().as_encoded_bytes());
            expected.push(git_directory_word);
        }
        expected.push(b"worktree".to_vec());
        expected.push(b"prune".to_vec());
        expect_words(command.as_str(), expected.as_slice()).unwrap_or_else(|error| {
            panic!("the pruning command about {value:?}: {error}");
        });
    }
}

/// What:
///  The line a kept folder that no record names carries the caution `README.md` and `SPEC.md` promise,
///  in their own words,
///  and still prints the command that takes the folder as one pastable command.
/// Why:
///  The line used to ask only that nothing writes there,
///  and the promise `README.md` and `SPEC.md` make is that the command comes with
///  "once you are sure it holds nothing of yours".
///  A folder this wrapper keeps because no record names its writer is one another program wrote,
///  so a person who deletes it may delete that program's work
///  (the second-pass read of `0.6.1-alpha.60` of 2026-12-02,
///  finding L4).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = aFolderThatCameBackReport(folder, [], false, undefined, { kind: 'not-shown-to-be-ours' });
/// expect(report).toContain('once you are sure it holds nothing of yours');
/// expect(report).not.toContain('Once nothing writes there');
/// ```
#[test]
fn the_line_for_a_folder_no_record_names_asks_the_person_before_the_delete() {
    let folder: PathBuf = PathBuf::from(control_home("someone", "worktrees/one"));
    // What: the line for a folder this command kept because no record of it names what wrote there.
    // Why:  this is the arm the finding is about, and the caution is the sentence's own promise to a person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report = aFolderThatCameBackReport(folder, [], false, undefined, WhyItStayed.NotShownToBeOurs);
    // ```
    let report: String = a_folder_that_came_back_report(
        folder.as_path(),
        &[],
        false,
        None,
        &WhyItStayed::NotShownToBeOurs,
    );
    assert!(
        report.contains("you are sure it holds nothing of yours"),
        "the line asks what the README and the SPEC promise: {report}"
    );
    assert!(
        !report.contains("Once nothing writes there"),
        "the line asks no weaker condition than the promise: {report}"
    );
    // What: the words a shell gives `rm` for the command the line prints, with the mark the line writes.
    // Why:  the finding is about the condition and not the command, so this asserts the command still reaches
    //       `rm` as the mark and then the folder as one word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(wordsAre(commandOf(report, 'rm --recursive'), ['rm', '--recursive', '--', folder])).toBeUndefined();
    // ```
    let mut expected: Vec<Vec<u8>> = words(&[b"rm", b"--recursive", b"--"]);
    expected.push(folder.as_os_str().as_encoded_bytes().to_vec());
    expect_words(
        command_of(report.as_str(), "rm --recursive").as_str(),
        expected.as_slice(),
    )
    .unwrap_or_else(|error| {
        panic!("the kept folder's command: {error}\n{report}");
    });
}

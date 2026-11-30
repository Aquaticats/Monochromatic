//! Controls for the commands the removal reports print:
//! the report of a registration that holds a submodule's own repository,
//! the report of an unfinished removal,
//! the pruning command,
//! and the recipe that refuses that folder.
//! Each reads the command the line printed as a shell reads it,
//! and compares its words with the values the line was given.

use super::*;
use crate::testing::a_printed_command_and_its_words::{
    command_of,
    every_value,
    expect_words,
    path_of,
};
use crate::worktree_remove_registry::Registration;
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
        let mut expected_rm: Vec<Vec<u8>> = words(&[b"rm", b"--recursive"]);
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
            words(&[b"git", b"worktree", b"remove", b"--force"]);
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

        let mut expected_chmod: Vec<Vec<u8>> = words(&[b"chmod", b"--recursive", b"u+rwx"]);
        expected_chmod.push(admin.as_os_str().as_encoded_bytes().to_vec());
        expect_words(
            command_of(report.as_str(), "chmod --recursive").as_str(),
            expected_chmod.as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the unfinished-removal chmod about {value:?}: {error}");
        });

        let mut expected_rm: Vec<Vec<u8>> = words(&[b"rm", b"--recursive"]);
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
/// whether the registration's path is a text and ends in `/.git`, or holds bytes that are no text at all.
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

/// The recipe's refusal names the slot as one word in the command that takes the folder with the registration.
/// The slot it holds is a text,
/// so this control reads the values a text can hold.
#[test]
fn the_recipe_refusal_names_its_slot_as_one_word() {
    use crate::worktree_clone_binding_record::registration_removals::RecipeRefusal;
    for value in every_value() {
        let Ok(slot) = std::str::from_utf8(value.as_slice()) else {
            continue;
        };
        let refusal: RecipeRefusal = RecipeRefusal::SubmoduleRepositoryStands {
            folder: String::from("modules"),
            slot: String::from(slot),
        };
        let message: String = refusal.message();
        let mut expected: Vec<Vec<u8>> = words(&[b"git", b"worktree", b"remove", b"--force"]);
        expected.push(value.clone());
        expect_words(
            command_of(message.as_str(), "git worktree remove --force").as_str(),
            expected.as_slice(),
        )
        .unwrap_or_else(|error| {
            panic!("the recipe refusal about {value:?}: {error}");
        });
    }
}

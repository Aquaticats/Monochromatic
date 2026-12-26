//! What:
//!  The note for an add typed in a linked worktree and the main-checkout command it suggests.
//! Why:
//!  The suggested command must make the same worktree as the typed add,
//!  resolving the typed worktree's start and local commit-ish names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = linkedWorktreeAddNote(invocation, args);
//! ```

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::{
    destination_is_the_routes_slot,
    the_routes_add,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::Invocation;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_linked_worktree_note_questions::{
    commit_of,
    is_a_branch,
    linked_head_start,
    names_only_this_worktree,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::{
    AddRequest,
    read_add_request,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::Path;

#[cfg(unix)]
fn word_bytes(word: &OsString) -> Vec<u8> {
    return word.as_os_str().as_encoded_bytes().to_vec();
}

#[cfg(unix)]
fn is_dash_word(word: &[u8]) -> bool {
    return word == b"--";
}

#[cfg(unix)]
fn quoted_word(word: &[u8]) -> String {
    return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(word);
}

/// What:
///  The typed words that are neither an operand nor the mark that ends the options,
///  in their order.
/// Why:
///  Git takes options after the folder too (`git worktree add <folder> -b <branch>`),
///  so the written command collects them in front of its own `--`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options = words.filter((word, at) => !operandPositions.includes(at) && !endsOptions(word));
/// ```
#[cfg(unix)]
fn options_of(
    words: &[OsString],
    operand_positions: &[usize],
) -> Vec<Vec<u8>> {
    let mut options: Vec<Vec<u8>> = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let bytes: Vec<u8> = word_bytes(word);
        if operand_positions.contains(&at) || is_dash_word(&bytes) || bytes == b"--end-of-options" {
            continue;
        }
        options.push(bytes);
    }
    return options;
}

/// What:
///  Tell the person who typed an add in a linked worktree that the same add for the main checkout clones,
///  and write the command that does so,
///  or answer nothing when the note would not be true.
/// Why:
///  An add typed in a linked worktree takes Git's own checkout and copies its ignored files one by one today,
///  while the same add typed for the main checkout is served by the ZFS clone route;
///  the note tells them before the copy starts,
///  with the destination made absolute so the written command means the same place from the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = linkedWorktreeAddNote(invocation, args);
/// ```
#[cfg(unix)]
pub(super) fn linked_worktree_add_note(
    invocation: &Invocation,
    arguments: &[OsString],
) -> Option<String> {
    let WorktreeIdentity::LinkedWorktree {
        common_dir,
        ..
    } = &invocation.identity
    else {
        return None;
    };
    invocation.add_plan.as_ref()?;
    let destination = invocation.destination.as_deref()?;
    let main_root: &Path = common_dir.parent()?;
    let main_identity: WorktreeIdentity = WorktreeIdentity::MainWorktree {
        common_dir: common_dir.clone(),
        git_dir: common_dir.clone(),
        worktree_root: main_root.to_path_buf(),
    };
    let main_served: bool = matches!(
        the_routes_add(&main_identity, destination, &LiveMountedDatasets),
        Ok(Some(_))
    );
    return linked_worktree_note_when_main_served(invocation, arguments, main_served);
}

/// What:
///  The words after `add` for a command run from the main checkout that makes the same worktree.
///  `None` outside the command means the note is silent;
///  `Some(None)` means the note has only its sentence because no command means the same worktree.
/// Why:
///  The command must make the same commit and the same kind of branch as the typed add in the linked worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = linkedWorktreeCommandWhenMainServed(invocation, args, mainServed);
/// ```
#[cfg(unix)]
fn linked_worktree_command_when_main_served(
    invocation: &Invocation,
    arguments: &[OsString],
    main_served: bool,
) -> Option<Option<Vec<Vec<u8>>>> {
    if invocation.quiet || !invocation.creates || !main_served {
        return None;
    }
    let WorktreeIdentity::LinkedWorktree {
        common_dir,
        git_dir,
        worktree_root,
    } = &invocation.identity
    else {
        return None;
    };
    let plan = invocation.add_plan.as_ref()?;
    let destination = invocation.destination.as_deref()?;
    let main_root: &Path = common_dir.parent()?;
    if !destination_is_the_routes_slot(main_root, destination) {
        return None;
    }
    let words: &[OsString] = arguments.get(plan.insert_at..)?;
    let Some(AddRequest::Create(parsed)) = read_add_request(words) else {
        return None;
    };
    let mut options: Vec<Vec<u8>> = options_of(words, parsed.operand_positions.as_slice());
    let mut operands: Vec<Vec<u8>> = vec![destination.as_os_str().as_encoded_bytes().to_vec()];
    if let Some(target_at) = parsed.operand_positions.get(1).copied() {
        let word: &[u8] = words[target_at].as_os_str().as_encoded_bytes();
        if names_only_this_worktree(
            invocation,
            worktree_root.as_path(),
            git_dir.as_path(),
            common_dir.as_path(),
            word,
        ) {
            let Some(commit) = commit_of(
                invocation,
                worktree_root.as_path(),
                words[target_at].as_os_str(),
            ) else {
                return Some(None);
            };
            operands.push(commit);
        } else {
            operands.push(word.to_vec());
        }
    } else if !parsed.orphan {
        // Without a commit-ish,
        // Git checks out the branch named like the folder when there is one,
        // and otherwise starts at the HEAD of the worktree the add was typed in.
        // An orphan branch starts at no commit,
        // and Git refuses one that names a start.
        let git_names_the_branch: bool = parsed.new_branch.is_none() && !parsed.detach;
        let name: &OsStr = destination.file_name()?;
        if !git_names_the_branch || !is_a_branch(invocation, worktree_root.as_path(), name) {
            let Some(start) = linked_head_start(invocation, worktree_root.as_path()) else {
                return Some(None);
            };
            operands.push(start);
            if git_names_the_branch {
                options.insert(0, name.as_encoded_bytes().to_vec());
                options.insert(0, b"-b".to_vec());
            }
        }
    }
    options.push(b"--".to_vec());
    options.extend(operands);
    return Some(Some(options));
}

/// What:
///  Build the linked-worktree note for a known answer of the main checkout's route gate.
/// Why:
///  The route gate reads the machine's pool and mount table;
///  keeping its answer an input lets controls prove the note's words and its silences without a pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = linkedWorktreeNoteWhenMainServed(invocation, args, mainServed);
/// ```
#[cfg(unix)]
fn linked_worktree_note_when_main_served(
    invocation: &Invocation,
    arguments: &[OsString],
    main_served: bool,
) -> Option<String> {
    let command: Option<Vec<Vec<u8>>> =
        linked_worktree_command_when_main_served(invocation, arguments, main_served)?;
    let WorktreeIdentity::LinkedWorktree {
        common_dir,
        worktree_root,
        ..
    } = &invocation.identity
    else {
        return None;
    };
    let main_root: &Path = common_dir.parent()?;
    let quoted_linked: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(worktree_root.as_os_str().as_encoded_bytes());
    let quoted_main: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_under_a_dot_slash(main_root.as_os_str().as_encoded_bytes());
    let sentence: String = format!(
        "monochromatic-git-policy-cli: this add copies the ignored files of {quoted_linked} one by one; the same command for the main checkout clones in seconds with the main checkout's ignored files and build folders"
    );
    let Some(words) = command else {
        return Some(format!("{sentence}."));
    };
    let dash_at: usize = words
        .iter()
        .map(Vec::as_slice)
        .position(is_dash_word)
        .unwrap_or(words.len());
    let quoted_options: String = words[..dash_at]
        .iter()
        .map(Vec::as_slice)
        .map(quoted_word)
        .collect::<Vec<String>>()
        .join(" ");
    let quoted_operands: String = words[dash_at + 1..]
        .iter()
        .map(Vec::as_slice)
        .map(quoted_word)
        .collect::<Vec<String>>()
        .join(" ");
    let options_part: String = if quoted_options.is_empty() {
        String::new()
    } else {
        format!("{quoted_options} ")
    };
    if dash_at == words.len() {
        return Some(format!(
            "{sentence}: `git -C {quoted_main} worktree add {options_part}`"
        ));
    }
    return Some(format!(
        "{sentence}: `git -C {quoted_main} worktree add {options_part}-- {quoted_operands}`"
    ));
}

#[cfg(all(test, unix))]
#[path = "worktree_copy_forward_linked_worktree_note_tests.rs"]
mod linked_worktree_note_tests;

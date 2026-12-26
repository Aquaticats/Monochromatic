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
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitRequest;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::{
    AddRequest,
    read_add_request,
};
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::Path;

#[cfg(unix)]
fn is_hex_digit_byte(byte: &u8) -> bool {
    return byte.is_ascii_hexdigit();
}

#[cfg(unix)]
fn is_uppercase_byte(byte: &u8) -> bool {
    return byte.is_ascii_uppercase();
}

#[cfg(unix)]
fn is_pseudo_ref_byte(byte: &u8) -> bool {
    return byte.is_ascii_uppercase() || byte.is_ascii_digit() || *byte == b'_';
}

#[cfg(unix)]
fn word_bytes(word: &OsString) -> Vec<u8> {
    return word.as_os_str().as_encoded_bytes().to_vec();
}

#[cfg(unix)]
fn quoted_word(word: &[u8]) -> String {
    return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(word);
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
///  Run real Git in the typed worktree and answer its standard output without the final line ending.
/// Why:
///  Resolving a commit-ish or the worktree's branch needs the typed worktree's own Git answers,
///  and no answer means no command can be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const out = gitOutput(invocation, cwd, args);
/// ```
#[cfg(unix)]
fn git_output(
    invocation: &Invocation,
    cwd: &Path,
    arguments: &[OsString],
) -> Option<Vec<u8>> {
    let request: GitRequest = GitRequest::new(cwd, arguments);
    let output = run_git(&invocation.context, &request).ok()?;
    if !output.succeeded() {
        return None;
    }
    let mut bytes: Vec<u8> = output.stdout;
    while matches!(bytes.last().copied(), Some(b'\n' | b'\r')) {
        bytes.pop();
    }
    if bytes.is_empty() {
        return None;
    }
    return Some(bytes);
}

/// What:
///  Resolve one local commit-ish in the typed worktree to the commit it names.
/// Why:
///  HEAD-based and worktree-only names would otherwise resolve against the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = commitOf(invocation, linkedRoot, word);
/// ```
#[cfg(unix)]
fn commit_of(
    invocation: &Invocation,
    linked_root: &Path,
    word: &OsStr,
) -> Option<Vec<u8>> {
    let mut spec: Vec<u8> = word.as_encoded_bytes().to_vec();
    spec.extend_from_slice(b"^{commit}");
    return git_output(
        invocation,
        linked_root,
        &[
            OsString::from("rev-parse"),
            OsString::from("--verify"),
            OsString::from("--quiet"),
            OsString::from_vec(spec),
        ],
    );
}

/// What:
///  Whether a word is a branch,
///  tag,
///  remote or commit id that names the same commit everywhere.
/// Why:
///  Such words stay as written;
///  other names are resolved in the typed worktree before the command moves to the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shared = namesSameEverywhere(invocation, linkedRoot, word);
/// ```
#[cfg(unix)]
fn names_same_everywhere(
    invocation: &Invocation,
    linked_root: &Path,
    word: &[u8],
) -> bool {
    if word.len() >= 4 && word.len() <= 64 && word.iter().all(is_hex_digit_byte) {
        return true;
    }
    if word.starts_with(b"refs/heads/")
        || word.starts_with(b"refs/tags/")
        || word.starts_with(b"refs/remotes/")
    {
        return true;
    }
    for prefix in ["refs/heads/", "refs/tags/", "refs/remotes/"] {
        let mut full: Vec<u8> = prefix.as_bytes().to_vec();
        full.extend_from_slice(word);
        let found = git_output(
            invocation,
            linked_root,
            &[
                OsString::from("rev-parse"),
                OsString::from("--verify"),
                OsString::from("--quiet"),
                OsString::from_vec(full),
            ],
        );
        if found.is_some() {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a word names something only this worktree's Git state can resolve.
/// Why:
///  HEAD, @, -,
///  worktree-only pseudo refs and Git-folder files name different commits in the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const local = namesLinkedWorktreeOnly(invocation, identity, word);
/// ```
#[cfg(unix)]
fn names_only_this_worktree(
    invocation: &Invocation,
    linked_root: &Path,
    git_dir: &Path,
    common_dir: &Path,
    word: &[u8],
) -> bool {
    if names_same_everywhere(invocation, linked_root, word) {
        return false;
    }
    if word == b"-"
        || word == b"@"
        || word.starts_with(b"@")
        || word == b"HEAD"
        || (word.starts_with(b"HEAD")
            && matches!(word.get(4).copied(), Some(b'^' | b'~' | b':' | b'@')))
        || word.starts_with(b"refs/worktree/")
        || word.starts_with(b"refs/bisect/")
    {
        return true;
    }
    if !word.contains(&b'/')
        && word.iter().any(is_uppercase_byte)
        && word.iter().all(is_pseudo_ref_byte)
    {
        return true;
    }
    let relative = Path::new(OsStr::from_bytes(word));
    return !relative.is_absolute()
        && (git_dir.join(relative).exists() || common_dir.join(relative).exists());
}

/// What:
///  The branch the typed worktree is on,
///  or its commit when detached.
/// Why:
///  An add without a commit-ish starts at this worktree's HEAD,
///  which the main checkout does not share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const start = linkedHeadStart(invocation, linkedRoot);
/// ```
#[cfg(unix)]
fn linked_head_start(
    invocation: &Invocation,
    linked_root: &Path,
) -> Option<Vec<u8>> {
    if let Some(branch) = git_output(
        invocation,
        linked_root,
        &[
            OsString::from("symbolic-ref"),
            OsString::from("--short"),
            OsString::from("--quiet"),
            OsString::from("HEAD"),
        ],
    ) {
        return Some(branch);
    }
    return commit_of(invocation, linked_root, OsStr::new("HEAD"));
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
    let destination_at: usize = *parsed.operand_positions.first()?;
    let mut rewritten: Vec<Vec<u8>> = words.iter().map(word_bytes).collect();
    rewritten[destination_at] = destination.as_os_str().as_encoded_bytes().to_vec();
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
            rewritten[target_at] = commit;
        }
        rewritten.insert(destination_at, b"--".to_vec());
        return Some(Some(rewritten));
    }
    let Some(start) = linked_head_start(invocation, worktree_root.as_path()) else {
        return Some(None);
    };
    rewritten.insert(destination_at, b"--".to_vec());
    if parsed.new_branch.is_none() && !parsed.detach {
        let Some(name) = destination.file_name() else {
            return Some(None);
        };
        let mut with_branch: Vec<Vec<u8>> = vec![b"-b".to_vec(), name.as_encoded_bytes().to_vec()];
        with_branch.extend(rewritten);
        with_branch.push(start);
        return Some(Some(with_branch));
    }
    rewritten.push(start);
    return Some(Some(rewritten));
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
        .position(|word| return word.as_slice() == b"--")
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

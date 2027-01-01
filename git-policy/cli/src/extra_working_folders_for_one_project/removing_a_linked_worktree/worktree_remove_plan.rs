//! What:
//!  The plan for one `git worktree remove` that the wrapper may serve with a subvolume destroy:
//! the one directory it names,
//!  and whether the command carries one force,
//! counted the way Git counts its force options;
//!  and the directory one such command names in every other form,
//!  which is what the clone route's refusal reads.
//! Why:
//!  Only a command whose every option is a force spelling Git reads as zero or one force,
//! and whose single operand is a non-empty directory name,
//! is served;
//! every other option changes what Git checks,
//! so those stay with Git.
//!  Counting the force options the way Git counts them makes a removal spelled `--no-force`
//! or `--force --no-force` take this route exactly as the plain spelling does,
//! so every question before the destroy is asked of all of them.
//!  A slot a whole clone is bound to is refused whatever the command's options,
//!  though,
//!  so the refusal reads the operand of every spelling Git accepts
//!  (`parse_removal_target`),
//!  and both readings take their operands from `worktree_operands`.
//! The name is read the way Git reads it:
//!  first as the last components of the registered worktree paths,
//! then as a path,
//! and a path is only the worktree's when the repository registers that directory:
//!  a folder of another spelling that merely stands at the name the person typed is not a worktree,
//!  so this route serves nothing for it,
//!  and the look at a freed name never acts on it
//!  (`worktree_removal_the_folder_a_removal_left.rs`).
//! The force is part of the plan because it decides whether the removal runs Git's
//!  cleanliness proof at all (`remove_worktree` in Git's `builtin/worktree.c` calls `check_clean_worktree` only when
//!  `force` is zero),
//! and a forced removal is the one an agent runs on a worktree it has worked in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const plan = parseRemovePlan(['worktree', 'remove', '../topic'], 0, cwd, commonDir); // undefined: Git removes it
//! ```

use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_operands::operands_after_options;
/// What:
///  `read_plain_file` reads a plain file whole without waiting on a named pipe,
///  and `GIT_FILE_LIMIT` bounds a `.git` pointer.
/// Why:
///  the folder of a failed add is a directory anything may write,
///  and its `.git` name must be read as Git reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainFile, GIT_FILE_LIMIT } from '../plain-file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    GIT_FILE_LIMIT,
    read_plain_file,
};
/// What:
///  `pointer_target` resolves the path a `.git` file's `gitdir:` line names.
/// Why:
///  the registration the pointer names is what this question compares with this repository's `worktrees` directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pointerTarget } from './worktree-add-binding-registration-path';
/// ```
use crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::pointer_target;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Which of Git's own readings one long option carries.
/// Why:
///  A countup option has two readings and not one:
///  the set form adds one,
///  and the negated form sets the count back to zero
///  (`parse-options.c:179` to `:196` at Git `v2.56.1`),
///  so a reader that knew only "counts" would count `--force --no-force`
///  as one force where Git counts none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ALongForce = 'not-this-option' | 'one' | 'reset';
/// ```
enum ALongForce {
    /// The word is no spelling of this command's force.
    NotThisOption,
    /// The word adds one force.
    One,
    /// The word sets the count back to zero.
    Reset,
}

/// What:
///  Whether a word is one Git accepts as a prefix of `force`.
/// Why:
///  Git's long-option reader takes any prefix of a long name that no other option of the command also begins
///  (`parse-options.c:563` to `:566` at Git `v2.56.1`),
///  and `worktree remove` declares one long option,
///  `force`,
///  so `--f`,
/// `--fo`,
/// `--for` and `--forc` are the same reading as `--force`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAForcePrefix = (word: string) => word.length >= 1 && 'force'.startsWith(word);
/// ```
fn is_a_prefix_of_force(word: &[u8]) -> bool {
    return !word.is_empty() && b"force".starts_with(word);
}

/// What:
///  Which force `--<word>` carries.
/// Why:
///  The two readings differ in what they do to the count,
///  and Git's parser strips one `no-` before it compares the word
///  (`parse-options.c:530` to `:537` at Git `v2.56.1`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const longForce = (word: string) => isAForcePrefix(word) ? 'one' : isAForcePrefix(word.replace(/^no-/, '')) ? 'reset' : 'not-this-option';
/// ```
fn long_force_of(word: &[u8]) -> ALongForce {
    if is_a_prefix_of_force(word) {
        return ALongForce::One;
    }
    // `--no` and `--n` are the negated form of any option whose name begins `no-`, abbreviated as
    //  far as one letter (`parse-options.c:568` to `:571` at Git `v2.56.1`), so each resets the count.
    if word == b"no" || word == b"n" {
        return ALongForce::Reset;
    }
    let Some(negated) = word.strip_prefix(b"no-") else {
        return ALongForce::NotThisOption;
    };
    return if is_a_prefix_of_force(negated) {
        ALongForce::Reset
    } else {
        ALongForce::NotThisOption
    };
}

/// What:
///  The force count of a command whose every option is a force spelling Git accepts,
///  or nothing when the command carries another option or one Git refuses.
/// Why:
///  The plan serves a removal whose only options are force spellings,
///  and it must tell the count Git reads from the words before it decides whether to serve one force;
///  `None` keeps every other option on Git's own route,
///  including a command Git answers with its usage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forceCountOfOnlyForceOptions(tokens: string[]): number | undefined; // undefined: another option is there
/// ```
fn force_count_of_only_force_options(tokens: &[OsString]) -> Option<usize> {
    // The count Git has read so far, and whether a separator has ended the options.
    let mut count: usize = 0;
    let mut options_end: bool = false;
    for token in tokens {
        let bytes: &[u8] = token.as_encoded_bytes();
        // `--` and `--end-of-options` end the options and are passed on to neither the command nor the count.
        if !options_end && (bytes == b"--" || bytes == b"--end-of-options") {
            options_end = true;
            continue;
        }
        // An operand, a word after the separator, or a word of one `-` is no option at all.
        if options_end || bytes.len() < 2 || !bytes.starts_with(b"-") {
            continue;
        }
        // A short cluster is force only while every letter is one `f`, as Git reads `-ff` as two forces.
        let Some(long) = bytes.strip_prefix(b"--") else {
            let cluster: &[u8] = &bytes[1..];
            for letter in cluster.iter() {
                if *letter != b'f' {
                    return None;
                }
            }
            count = count.saturating_add(cluster.len());
            continue;
        };
        // A long word must be a force spelling, and a negated one resets the count as Git's does.
        match long_force_of(long) {
            ALongForce::One => count = count.saturating_add(1),
            ALongForce::Reset => count = 0,
            ALongForce::NotThisOption => return None,
        }
    }
    // What: `Some(count)` wraps the count Git would read from words whose every option is force.
    // Why:  the plan accepts zero or one force and leaves more than one to Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return count;
    // ```
    return Some(count);
}

/// What:
///  Plan one invocation of `git worktree remove` that names exactly one directory
/// and whose every option is a force spelling Git counts as zero or one force.
/// Why:
///   Every other option changes what Git checks,
/// so those forms stay with Git.
/// Counting the force spellings the way Git counts them means `--no-force` and `--force --no-force`
/// produce the plain plan rather than reaching Git with none of this route's questions asked.
/// One force is served because Git's own `--force` removal deletes exactly the worktree the destroy deletes,
/// and because a forced removal is the form the wrapper's own reports tell a person to run;
/// a second force stays Git's own.
/// `common_dir` is the invoking repository's common Git directory,
/// where Git's list of worktree paths lives;
/// without it only the path form is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseRemovePlan(args: string[], subcommandIndex: number, start: string, commonDir?: string): RemovePlan | undefined;
/// ```
pub fn parse_remove_plan(
    arguments: &[OsString],
    subcommand_index: usize,
    start: &Path,
    common_dir: Option<&Path>,
) -> Option<RemovePlan> {
    if arguments.get(subcommand_index)?.as_encoded_bytes() != b"worktree"
        || arguments.get(subcommand_index + 1)?.as_encoded_bytes() != b"remove"
    {
        return None;
    }
    let rest: &[OsString] = &arguments[subcommand_index + 2..];
    // What: the force count Git reads from the words, or nothing when an option is not one of Git's force spellings.
    // Why:  a command carrying another option is Git's own, and a second force is what lets Git remove a locked worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = forceCountOfOnlyForceOptions(rest);
    // if (count === undefined || count > 1) return undefined;
    // ```
    let force_count: usize = force_count_of_only_force_options(rest)?;
    if force_count > 1 {
        return None;
    }
    // What: the operands Git sees after its option parser drops the options, of which a removal takes exactly one.
    // Why:  a command naming another count is Git's usage, and the plan needs the one name to resolve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const operands = operandsAfterOptions(rest);
    // const [operand] = operands;
    // if (operands.length !== 1 || !operand) return undefined;
    // ```
    let operands: Vec<&OsString> = operands_after_options(rest);
    let [typed] = operands.as_slice() else {
        return None;
    };
    let operand: &OsString = typed;
    // Joined to the start directory an empty operand would name that directory, while Git answers that '' is not a working tree.
    if operand.is_empty() {
        return None;
    }
    // What: whether Git reads the one force the words carry, which decides every force-guarded question below.
    // Why:  a zero count is the plain unforced removal, `--no-force` included.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const force = count === 1;
    // ```
    let force: bool = force_count == 1;
    // Git matches the typed name against the registered paths first, and a name that matches one of them names that worktree.
    if let Some(common) = common_dir
        && let Some(target) = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::path_git_picks_for_operand(
            common,
            operand.as_os_str(),
        )
    {
        return Some(RemovePlan {
            target,
            operand: operand.clone(),
            force,
        });
    }
    let target: PathBuf = std::fs::canonicalize(start.join(operand)).ok()?;
    if !target.is_dir() {
        return None;
    }
    // A folder that stands at the name is no worktree of this repository unless the repository registers
    //  it: under `core.ignorecase` Git's own suffix match picks a worktree whose path differs from the
    //  typed name only by case, so a folder of the operand's own spelling can stand beside the worktree
    //  the removal takes. Nothing of that folder is this program's to delete, and no removal of this
    //  program names it, so the whole command is Git's.
    if let Some(common) = common_dir
        && !crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::a_registration_names(
            common,
            target.as_path(),
        )
        && missing_registration_of_this_repository(target.as_path(), common).is_none()
    {
        return None;
    }
    return Some(RemovePlan {
        target,
        operand: operand.clone(),
        force,
    });
}

/// What:
///  The registration a folder's `.git` file names,
///  when that entry is directly below this repository's `worktrees` directory and does not exist.
/// Why:
///  a killed `git worktree add` can leave a folder with files whose `.git` names a registration that went away,
///  and Git's own removal refuses that folder as no working tree;
///  only that shape is served here,
///  so a folder with no pointer or one naming another repository stays Git's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingRegistrationOfThisRepository(destination: Path, commonDir: Path): Path | undefined;
/// ```
pub(crate) fn missing_registration_of_this_repository(
    destination: &Path,
    common_dir: &Path,
) -> Option<PathBuf> {
    let pointer: Vec<u8> =
        read_plain_file(destination.join(".git").as_path(), GIT_FILE_LIMIT).ok()?;
    let named: PathBuf = pointer_target(destination, pointer.as_slice()).ok()?;
    let worktrees: PathBuf = match std::fs::canonicalize(common_dir) {
        Ok(found) => found.join("worktrees"),
        Err(_unreadable) => common_dir.join("worktrees"),
    };
    if named.parent() != Some(worktrees.as_path()) {
        return None;
    }
    return match std::fs::symlink_metadata(named.as_path()) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(named),
        Ok(_present) => None,
        Err(_unreadable) => None,
    };
}

/// What:
///  The worktree one `git worktree remove` names,
///  whatever options the command carries,
///  resolved to a directory that exists.
/// Why:
///  A slot a whole managed clone is bound to is refused for every spelling of the command,
///  because `SPEC.md`'s sentence exempts none and Git's own hint steers a person to the double force
///  (`SPEC.md`,
///  "Removal of a ZFS worktree clone";
///  `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
///  "refuse instead of falling through to Git's recursive removal").
///  The plan above serves only the plain form,
///  so the refusal needs the operand without the force decision,
///  and it reads the same operands the move refusal does.
///  A command naming two operands names no one worktree,
///  and Git answers it with its own usage;
///  the refusal leaves that form to Git.
///  The folder a registration names may be gone while the registration and the binding record stand,
///  so the reading is Git's own list first and a directory that stands second:
///  a slot a person moved aside or deleted is still the slot the removal would orphan a clone at
///  (`worktree_remove_registry::the_worktree_path_git_would_remove`).
///  The start directory is optional because Git's own match against the registered paths needs none:
///  a spelling whose global options the caller does not serve can still name a worktree by a name the registry knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseRemovalTarget(args: string[], subcommandIndex: number, start?: string, commonDir?: string): string | undefined;
/// ```
pub fn parse_removal_target(
    arguments: &[OsString],
    subcommand_index: usize,
    start: Option<&Path>,
    common_dir: Option<&Path>,
) -> Option<PathBuf> {
    if arguments.get(subcommand_index)?.as_encoded_bytes() != b"worktree"
        || arguments.get(subcommand_index + 1)?.as_encoded_bytes() != b"remove"
    {
        return None;
    }
    let operands: Vec<&OsString> = operands_after_options(&arguments[subcommand_index + 2..]);
    // Git's removal takes exactly one worktree, and `remove_worktree` answers every other count with its usage.
    let [typed] = operands.as_slice() else {
        return None;
    };
    let operand: &OsString = typed;
    if operand.is_empty() {
        return None;
    }
    // What: The worktree Git would remove for this name, in every spelling that names one.
    // Why: Git's own list holds a registration's path after the slot's folder is moved aside or deleted, and Git's
    //      removal would then delete that registration while the binding record and the clone it names stand, so the
    //      record's refusal has to be reached for that spelling too (`SPEC.md`, "Removal of a ZFS worktree clone").
    if let Some(common) = common_dir
        && let Some(target) =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::the_worktree_path_git_would_remove(
                common,
                start,
                operand.as_os_str(),
            )
    {
        return Some(target);
    }
    // Without a list to read, only a directory that stands names a worktree, which is the reading this route always had.
    let target: PathBuf = std::fs::canonicalize(start?.join(operand)).ok()?;
    return target.is_dir().then_some(target);
}

/// What:
///  The number of forces one `git worktree remove` carried,
///  in every spelling Git accepts.
/// Why:
///  The project decided on 2026-11-28 that this removal counts force the way Git does,
///  so the reading is Git's own and not the wrapper's invention:
///  a short cluster counts one force per `f` (`parse-options.c:426` to `:440`),
///  `--force` and each of its prefixes count one,
///  `--no-force` and each of its prefixes set the count back to zero,
///  and a word after `--` is no option at all
///  (`parse-options.c:120` to `:196` at Git `v2.56.1`).
///  Git permutes its options around the operand,
///  so a force after the path counts as one before it,
///  and every option of the command is read here and not only those before the worktree's name.
///  A word that is an option and not one of this command's force spellings is a
///  spelling Git answers with its usage and no removal at all,
///  and this wrapper answers that spelling before Git would,
///  so the whole count is zero:
///  no command gains force from a word Git refused,
///  and a refused spelling never passes a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const force = countOfTheForce(['-f', '-f', 'one']); // 2
/// ```
pub fn count_of_the_force(tokens: &[OsString]) -> usize {
    // What: the force count Git reads, and zero when a word is an option Git refuses.
    // Why:  a command Git answers with its usage gains no force from any other word, so no refusal is passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return forceCountOfOnlyForceOptions(tokens) ?? 0;
    // ```
    return force_count_of_only_force_options(tokens).unwrap_or(0);
}

/// Removal plan controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_remove_plan_tests.rs"]
mod tests;

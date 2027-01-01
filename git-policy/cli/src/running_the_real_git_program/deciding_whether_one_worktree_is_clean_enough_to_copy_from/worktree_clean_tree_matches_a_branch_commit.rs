//! What:
//!  The tree Git builds from the files of an indexless worktree,
//!  and whether a commit reachable from a branch holds that tree.
//! Why:
//!  An add cut off before its index was published can leave a worktree whose files equal a commit the repository
//!  reaches from a branch that is not the commit the registration's `HEAD` names (issue 7002 met one whose files
//!  matched a later commit on `main`).
//!  The folder then holds nothing the repository lacks,
//!  and Git's own attributes,
//!  filters and ignore rules judge every file when Git builds its tree.
//!  The worktree's tree is built through the temporary index seeded from the registration's `HEAD`,
//!  so a path tracked in `HEAD` keeps its place even while an ignore rule matches it,
//!  and an ignored path `HEAD` does not track stays out.
//!  The tree is written into a temporary object store beside the temporary index,
//!  so the repository's own object store gains no object and no temporary tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const matches = filesEqualABranchCommit(context, root, gitDir, commonDir, temporary, indexPath); // boolean
//! ```

// What:     `use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;`
//           imports the one run that starts real Git and answers its bytes.
// Why:      The temporary tree and the branch tree listing are Git's own answers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { runGit } from './transaction-git';
// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
// What:     `use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;`
//           imports the object database reader.
// Why:      The tree of the matched commit is read to refuse a submodule entry.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ObjectDatabase } from './the-object-database';
// ```
// What: A function of the object reader's file that says why a database did not open.
// Why:  A refusal names the reason that applies, such as a shallow history, instead of a general sentence.
//
// In TS you'd write (pseudocode):
// ```ts
// import { whyNoObjectDatabase } from './the-object-database';
// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::why_the_object_reader_stands_down::why_no_object_database;
// What:     `use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::{FlatEntry, MODE_GITLINK, flatten_tree};`
//           imports the flattened tree entry type, the submodule mode and the tree flattener.
// Why:      A matched commit whose tree holds a submodule entry is refused before any folder is removed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { flattenTree, MODE_GITLINK, type FlatEntry } from './trees-and-commits';
// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::trees_and_commits::{
    FlatEntry,
    MODE_GITLINK,
    flatten_tree,
};
// What:     `use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::from_hex;`
//           imports the hex-object reader.
// Why:      The matched tree name is converted to the bytes the object database reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fromHex } from './object-shapes-and-zlib';
// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::from_hex;
// What:     `is_line_feed_byte` answers whether one byte is the line feed that ends a line.
// Why:      Git's branch tree listing is split into lines by the crate's one shared answer to that question.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isLineFeedByte } from './the-bytes-that-separate-lines-paths-and-words.ts';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;
// What:     `use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;`
//           imports the object format of a repository.
// Why:      Object names are twenty bytes for SHA-1 and thirty-two for SHA-256.
//
// In TS you'd write (pseudocode):
// ```ts
// type ObjectFormat = 'sha1' | 'sha256';
// ```
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
// What:     `use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::repository_hash_length;`
//           imports the configuration reader for the repository's object format.
// Why:      The matched tree's entries cannot be read without knowing the object name length.
//
// In TS you'd write (pseudocode):
// ```ts
// import { repositoryHashLength } from './subvolume-index-file-options';
// ```
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::repository_hash_length;
// What:     `use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{CleanRefusal, CleanRefusalKind};`
//           imports the refusal type and kind of the removal proof.
// Why:      Every unreadable answer and the submodule answer use the proof's own vocabulary.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CleanRefusal, CleanRefusalKind } from './worktree-clean-stat-verdicts';
// ```
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    CleanRefusal,
    CleanRefusalKind,
};
// What:     `use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{GitContext, GitOutput, GitRequest};`
//           imports the request and context types every Git child runs with.
// Why:      The runs name the registration and worktree explicitly and remove a caller's repository variables.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { GitContext, GitOutput, GitRequest } from './transaction-git-request-and-reply-types';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
// What:     `use std::ffi::OsString;` imports the owned operating-system text type.
// Why:      Git arguments and paths may hold bytes no UTF-8 string can.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a path is a string in Node.
// ```
use std::ffi::OsString;
// What:     `use std::path::{Path, PathBuf};` imports the borrowed path type and its owned sibling.
// Why:      Paths are lent to the Git runs while the temporary object store and alternate list are built here.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path, PathBuf } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// The variables that would select a repository or object store other than the registration this scan names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REPOSITORY_VARIABLES = ['GIT_DIR', 'GIT_WORK_TREE', 'GIT_COMMON_DIR', 'GIT_INDEX_FILE', 'GIT_OBJECT_DIRECTORY', 'GIT_ALTERNATE_OBJECT_DIRECTORIES'];
/// ```
const REPOSITORY_VARIABLES: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

/// What:
///  Whether the files of this indexless worktree equal the root tree of a commit a branch reaches.
/// Why:
///  The registration's `HEAD` names the commit the add was cut off at,
///  and a clone taken at a later commit on a branch holds that later commit's files while the registration still
///  names the earlier one.
///  A tree no branch commit holds returns `Ok(false)`,
///  so the caller keeps the refusal against `HEAD`.
///  A Git run that fails,
///  a matched tree holding a submodule,
///  or an unreadable repository returns the refusal naming that cause.
///
/// # Errors
/// The cause no branch tree could be proven clean against,
/// or the matched tree's holding a submodule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// filesEqualABranchCommit(context, root, gitDir, commonDir, temporary, index); // boolean
/// ```
pub(crate) fn files_equal_a_branch_commit(
    context: &GitContext,
    root: &Path,
    git_dir: &Path,
    common_dir: &Path,
    temporary: &Path,
    index_path: &Path,
) -> Result<bool, CleanRefusal> {
    let index_environment: Vec<(OsString, OsString)> = vec![(
        OsString::from("GIT_INDEX_FILE"),
        index_path.as_os_str().to_os_string(),
    )];
    let read_tree_words: [OsString; 2] = [OsString::from("read-tree"), OsString::from("HEAD")];
    let rebuilt: GitOutput = git_for_the_registration(
        context,
        root,
        git_dir,
        index_environment.as_slice(),
        &read_tree_words,
    )?;
    if rebuilt.code != Some(0) {
        return Err(CleanRefusal::unreadable(format!(
            "Git could not build a temporary index from HEAD: {}",
            String::from_utf8_lossy(rebuilt.stderr.as_slice()).trim()
        )));
    }
    let object_store: PathBuf = temporary.join("objects");
    if let Err(error) = std::fs::create_dir(object_store.as_path()) {
        return Err(CleanRefusal::unreadable(format!(
            "a temporary object store cannot be made in {} ({error})",
            temporary.display()
        )));
    }
    if let Err(error) = write_the_repository_as_an_alternate(
        object_store.as_path(),
        common_dir.join("objects").as_path(),
    ) {
        return Err(CleanRefusal::unreadable(format!(
            "the repository's object store cannot be named as the temporary store's alternate ({error})"
        )));
    }
    let store_environment: Vec<(OsString, OsString)> = vec![
        (
            OsString::from("GIT_INDEX_FILE"),
            index_path.as_os_str().to_os_string(),
        ),
        (
            OsString::from("GIT_OBJECT_DIRECTORY"),
            object_store.as_os_str().to_os_string(),
        ),
    ];
    let tree: String =
        build_the_worktree_tree(context, root, git_dir, store_environment.as_slice())?;
    let list_words: [OsString; 4] = [
        OsString::from("rev-list"),
        OsString::from("--branches"),
        OsString::from("--no-commit-header"),
        OsString::from("--format=%T"),
    ];
    let listed: GitOutput = git_for_the_registration(context, root, git_dir, &[], &list_words)?;
    if listed.code != Some(0) {
        return Ok(false);
    }
    let tree_bytes: &[u8] = tree.as_bytes();
    let mut held: bool = false;
    for line in listed.stdout.split(is_line_feed_byte) {
        if line == tree_bytes {
            held = true;
            break;
        }
    }
    if !held {
        return Ok(false);
    }
    refuse_a_submodule_in_the_matched_tree(tree.as_str(), common_dir)?;
    return Ok(true);
}

/// What:
///  One Git run over this registration and worktree,
///  with the environment and subcommand words the caller names.
/// Why:
///  The worktree may carry a copied `.git` folder of its own,
///  and the registration is the repository this proof serves,
///  so the command names both absolutely and removes the caller's repository and object store variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitForTheRegistration(context, root, gitDir, environment, words); // GitOutput
/// ```
pub(crate) fn git_for_the_registration(
    context: &GitContext,
    root: &Path,
    git_dir: &Path,
    environment: &[(OsString, OsString)],
    words: &[OsString],
) -> Result<GitOutput, CleanRefusal> {
    let mut arguments: Vec<OsString> = vec![
        OsString::from("--git-dir"),
        git_dir.as_os_str().to_os_string(),
        OsString::from("--work-tree"),
        root.as_os_str().to_os_string(),
    ];
    arguments.extend_from_slice(words);
    let mut unset: Vec<OsString> = Vec::new();
    for name in REPOSITORY_VARIABLES {
        unset.push(OsString::from(*name));
    }
    let request: GitRequest = GitRequest {
        cwd: root.to_path_buf(),
        arguments,
        without_prefix: true,
        unset,
        environment: environment.to_vec(),
        ..GitRequest::default()
    };
    return match run_git(context, &request) {
        Ok(finished) => Ok(finished),
        Err(error) => Err(CleanRefusal::unreadable(format!(
            "Git could not run for the worktree without an index ({error})"
        ))),
    };
}

/// What:
///  Names the repository's own object store as the alternate of a temporary one.
/// Why:
///  Every object the worktree's files already have is found in the repository's store,
///  and any object the worktree newly hashes stays in the temporary store beside the temporary index.
///  The alternate file holds one C-quoted path when a line would break it or change how Git reads it
///  (`parse_alternates` in `odb.c` hands a quoted line to `unquote_c_style` in `quote.c` of Git 2.56.0).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheRepositoryAsAnAlternate(temporaryObjects: Path, repositoryObjects: Path): void;
/// ```
fn write_the_repository_as_an_alternate(
    temporary_objects: &Path,
    repository_objects: &Path,
) -> std::io::Result<()> {
    let info: PathBuf = temporary_objects.join("info");
    std::fs::create_dir(info.as_path())?;
    let path: &[u8] = repository_objects.as_os_str().as_encoded_bytes();
    let needs_quoting: bool =
        path.contains(&b'\n') || path.starts_with(b"\"") || path.starts_with(b"#");
    let mut line: Vec<u8> = match needs_quoting {
        true => quoted_alternate(path),
        false => path.to_vec(),
    };
    line.push(b'\n');
    return std::fs::write(info.join("alternates").as_path(), line.as_slice());
}

/// What:
///  A path as one C-quoted line Git's alternate reader unquotes byte for byte.
/// Why:
///  A quote or backslash would end or escape a path early,
///  and control bytes have escapes Git reads back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotedAlternate(path: Uint8Array): Uint8Array;
/// ```
fn quoted_alternate(path: &[u8]) -> Vec<u8> {
    let mut text: Vec<u8> = Vec::with_capacity(path.len() + 2);
    text.push(b'"');
    for byte in path {
        match byte {
            b'"' => text.extend_from_slice(b"\\\""),
            b'\\' => text.extend_from_slice(b"\\\\"),
            b'\n' => text.extend_from_slice(b"\\n"),
            b'\r' => text.extend_from_slice(b"\\r"),
            b'\t' => text.extend_from_slice(b"\\t"),
            _ => text.push(*byte),
        }
    }
    text.push(b'"');
    return text;
}

/// What:
///  The tree Git writes from the worktree's files through the temporary index seeded from `HEAD`.
/// Why:
///  Git's own attributes,
///  filters and ignore rules judge every file,
///  and the temporary object store keeps every written object out of the repository's own store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildTheWorktreeTree(context, root, gitDir, environment): string;
/// ```
fn build_the_worktree_tree(
    context: &GitContext,
    root: &Path,
    git_dir: &Path,
    environment: &[(OsString, OsString)],
) -> Result<String, CleanRefusal> {
    let add_words: [OsString; 2] = [OsString::from("add"), OsString::from("--all")];
    let added: GitOutput =
        git_for_the_registration(context, root, git_dir, environment, &add_words)?;
    if added.code != Some(0) {
        return Err(CleanRefusal::unreadable(format!(
            "Git could not build a temporary tree of the worktree: {}",
            String::from_utf8_lossy(added.stderr.as_slice()).trim()
        )));
    }
    let write_words: [OsString; 1] = [OsString::from("write-tree")];
    let written: GitOutput =
        git_for_the_registration(context, root, git_dir, environment, &write_words)?;
    if written.code != Some(0) {
        return Err(CleanRefusal::unreadable(format!(
            "Git could not write the temporary tree of the worktree: {}",
            String::from_utf8_lossy(written.stderr.as_slice()).trim()
        )));
    }
    let tree: String = String::from_utf8_lossy(written.stdout.as_slice())
        .trim()
        .to_owned();
    if tree.is_empty() {
        return Err(CleanRefusal::unreadable(String::from(
            "Git wrote no tree for the worktree",
        )));
    }
    return Ok(tree);
}

/// What:
///  Refuse a matched commit whose tree holds a submodule entry.
/// Why:
///  A submodule's own repository is not read here,
///  and the proof of an indexed worktree refuses a gitlink under the same rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseASubmoduleInTheMatchedTree(tree: string, commonDir: Path): void;
/// ```
fn refuse_a_submodule_in_the_matched_tree(
    tree: &str,
    common_dir: &Path,
) -> Result<(), CleanRefusal> {
    let hash_length: usize = match repository_hash_length(common_dir) {
        Some(found) => found,
        None => {
            return Err(CleanRefusal::unreadable(String::from(
                "the repository configuration is unreadable",
            )));
        }
    };
    let format: ObjectFormat = if hash_length == 32 {
        ObjectFormat::Sha256
    } else {
        ObjectFormat::Sha1
    };
    let database: ObjectDatabase =
        match ObjectDatabase::open_of_the_repository_alone(common_dir, None, format) {
            Some(found) => found,
            None => {
                return Err(CleanRefusal::unreadable(why_no_object_database(common_dir)));
            }
        };
    let tree_name: Vec<u8> = match from_hex(tree.as_bytes(), format) {
        Some(found) => found,
        None => {
            return Err(CleanRefusal::unreadable(String::from(
                "the matched tree names no object",
            )));
        }
    };
    let entries: Vec<FlatEntry> = match flatten_tree(&database, tree_name.as_slice(), format) {
        Some(found) => found,
        None => {
            return Err(CleanRefusal::unreadable(
                database.unreadable_words("the matched tree"),
            ));
        }
    };
    for entry in entries {
        if entry.mode == MODE_GITLINK {
            return Err(CleanRefusal::new(
                CleanRefusalKind::Submodule,
                format!(
                    "{} is a submodule in the commit whose tree the worktree matches",
                    String::from_utf8_lossy(entry.path.as_slice())
                ),
            ));
        }
    }
    return Ok(());
}

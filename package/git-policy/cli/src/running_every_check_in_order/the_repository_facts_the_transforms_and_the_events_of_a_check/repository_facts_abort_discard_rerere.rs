//! What:
//!  Which paths whose worktree file differs from Git's recorded conflict result
//!  are exactly the postimage a recorded `rerere` resolution put there.
//! Why:
//!  Git prints `Resolved '<path>' using previous resolution.` and leaves the recorded postimage in the worktree
//!  while the index entry stays unmerged,
//!  so comparing the worktree with `AUTO_MERGE` alone counts Git's own
//!  resolution as a person's work and refuses an abort that would lose nothing.
//!  A recorded postimage is applied to this conflict by Git's own `git rerere` in a private Git directory,
//!  whose index copy and worktree files hold only the conflict Git recorded;
//!  the real checkout,
//!  its index and its rerere cache are never written.
//!  A path whose bytes differ from that result,
//!  or that cannot be compared at all,
//!  is the person's work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const excused = pathsARecordedRerereResolutionPutThere({ facts, candidates });
//! ```

/// The provider whose Git,
/// global options and environment answer the questions.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// The repository location from the provider.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    common_directory,
    git_directory,
    worktree_root,
};
/// The output of one captured Git run.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
/// Running one real-Git read or the private `rerere` start.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::run_metadata_git_without;
/// The interface through which the provider answers the repository location.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Converting the path bytes Git printed into a filesystem path.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::path_from_git_bytes;
/// Reading and writing plain files without waiting on a pipe.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    copy_file_bytes_by_reading_and_writing,
    read_plain_file,
    write_plain_file,
};
/// The names the repository scratch folder is made under.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
/// Preparing the repository's private scratch folder.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::prepare_repository_scratch;
/// Creating and removing private folders.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::{
    create_private_directory,
    create_private_directory_all,
    remove_tree,
};
/// A fresh name for this check's private folder.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// The answer a NUL-separated path list is read with.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// Owned operating-system text of the arguments.
use std::ffi::OsString;
/// The temporary folder is removed on every exit of the comparison.
struct PrivateRerereTree {
    /// The folder this check made and owns.
    path: PathBuf,
}

impl Drop for PrivateRerereTree {
    fn drop(&mut self) {
        let _removed = remove_tree(self.path.as_path());
    }
}

/// What:
///  The candidate paths whose worktree bytes equal the postimage Git's own `rerere` applies to this conflict.
/// Why:
///  Anything that cannot be compared is left out,
///  so the caller keeps counting it as the person's work and the abort stays refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsARecordedRerereResolutionPutThere(facts, candidates): Uint8Array[];
/// ```
pub(super) fn paths_a_recorded_rerere_resolution_put_there(
    facts: &mut GitFacts,
    candidates: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    return recorded_rerere_paths(facts, candidates).unwrap_or_default();
}

/// The comparison itself,
/// or why it could not be made.
fn recorded_rerere_paths(
    facts: &mut GitFacts,
    candidates: &[Vec<u8>],
) -> Option<Vec<Vec<u8>>> {
    if candidates.is_empty() {
        return None;
    }
    let location = facts.location().ok()?;
    let identity = location.identity;
    let common_dir: &Path = common_directory(&identity)?;
    let git_dir: &Path = git_directory(&identity)?;
    let root: &Path = worktree_root(&identity)?;
    let real_cache: PathBuf = common_dir.join("rr-cache");
    if std::fs::symlink_metadata(real_cache.as_path()).is_err() {
        return None;
    }
    let unmerged: Vec<Vec<u8>> = unmerged_paths(facts)?;
    let scratch: PathBuf = prepare_repository_scratch(common_dir, SCRATCH_PLACES).ok()?;
    let name: String = format!("rerere-abort-{}", random_uuid().unwrap_or_default());
    let tree: PathBuf = scratch.join(name);
    create_private_directory(tree.as_path()).ok()?;
    let private: PrivateRerereTree = PrivateRerereTree {
        path: tree.clone(),
    };
    let discovery_git: PathBuf = tree.join("git-discovery");
    let resolving_git: PathBuf = tree.join("git-resolving");
    let private_worktree: PathBuf = tree.join("worktree");
    write_private_git(discovery_git.as_path(), git_dir.join("index").as_path())?;
    write_private_git(resolving_git.as_path(), git_dir.join("index").as_path())?;
    create_private_directory(private_worktree.as_path()).ok()?;
    let conflicts: Vec<(Vec<u8>, Vec<u8>)> = conflict_contents(facts, unmerged.as_slice())?;
    for (path, bytes) in &conflicts {
        write_private_worktree_file(private_worktree.as_path(), path.as_slice(), bytes)?;
    }
    // One private run with an empty cache records the conflict id of every path,
    //  so the recorded entries can be copied into a fresh private Git directory under their own ids.
    //  A second run with those entries present resolves exactly what a recorded resolution resolves,
    //  and a run, not this program's own reading of the cache, applies it.
    let discovery: MetadataOutput =
        run_private_rerere(facts, discovery_git.as_path(), private_worktree.as_path())?;
    if !discovery.success {
        return None;
    }
    let mapping: Vec<(String, Vec<u8>)> = merge_rr_mapping(discovery_git.as_path())?;
    for (id, path) in &mapping {
        if !candidates
            .iter()
            .any(|candidate| candidate.as_slice() == path.as_slice())
        {
            continue;
        }
        let Some(real_entry) = real_cache_entry(real_cache.as_path(), id.as_str()) else {
            continue;
        };
        let Some(base) = id.split('.').next() else {
            continue;
        };
        let private_entry: PathBuf = resolving_git.join("rr-cache").join(base);
        create_private_directory_all(private_entry.as_path()).ok()?;
        copy_cache_entry(real_entry.as_path(), private_entry.as_path())?;
    }
    let second: MetadataOutput =
        run_private_rerere(facts, resolving_git.as_path(), private_worktree.as_path())?;
    if !second.success {
        return None;
    }
    let mut excused: Vec<Vec<u8>> = Vec::new();
    for candidate in candidates {
        let Some(native) = path_from_git_bytes(candidate.as_slice()) else {
            continue;
        };
        let Ok(expected) = read_plain_file(
            private_worktree.join(native.as_path()).as_path(),
            SMALL_FILE_LIMIT,
        ) else {
            continue;
        };
        let Ok(actual) = read_plain_file(root.join(native.as_path()).as_path(), SMALL_FILE_LIMIT)
        else {
            continue;
        };
        if expected == actual {
            excused.push(candidate.clone());
        }
    }
    drop(private);
    return Some(excused);
}

/// The conflict paths the index holds unmerged,
/// each once.
fn unmerged_paths(facts: &mut GitFacts) -> Option<Vec<Vec<u8>>> {
    let mut arguments: Vec<OsString> = facts.global_prefix.to_vec();
    for token in [
        "--no-optional-locks",
        "ls-files",
        "--unmerged",
        "--full-name",
        "-z",
    ] {
        arguments.push(OsString::from(token));
    }
    let answer: MetadataOutput = facts
        .query(arguments, "the unmerged paths of this operation")
        .ok()?;
    if !answer.success {
        return None;
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for field in answer.stdout.split(is_nul_byte) {
        let Some(tab) = field.iter().position(|byte| return *byte == b'\t') else {
            continue;
        };
        let path: Vec<u8> = field[tab + 1..].to_vec();
        if !path.is_empty() && !paths.contains(&path) {
            paths.push(path);
        }
    }
    return Some(paths);
}

/// Write a private Git directory holding its config,
/// HEAD and a copy of the index.
fn write_private_git(
    private_git: &Path,
    index: &Path,
) -> Option<()> {
    create_private_directory(private_git).ok()?;
    create_private_directory_all(private_git.join("objects").as_path()).ok()?;
    create_private_directory_all(private_git.join("refs/heads").as_path()).ok()?;
    write_plain_file(
        private_git.join("HEAD").as_path(),
        b"ref: refs/heads/main\n",
    )
    .ok()?;
    write_plain_file(
        private_git.join("config").as_path(),
        b"[core]\n\trepositoryformatversion = 0\n\tbare = false\n[rerere]\n\tenabled = true\n",
    )
    .ok()?;
    copy_file_bytes_by_reading_and_writing(index, private_git.join("index").as_path()).ok()?;
    return Some(());
}

/// Write one path of the private worktree,
/// making its parent folders first.
fn write_private_worktree_file(
    private_worktree: &Path,
    path: &[u8],
    bytes: &[u8],
) -> Option<()> {
    let native = path_from_git_bytes(path)?;
    if native.is_absolute() {
        return None;
    }
    let destination: PathBuf = private_worktree.join(native);
    if let Some(parent) = destination.parent() {
        create_private_directory_all(parent).ok()?;
    }
    write_plain_file(destination.as_path(), bytes).ok()?;
    return Some(());
}

/// The conflict contents Git recorded in `AUTO_MERGE` for each unmerged path.
fn conflict_contents(
    facts: &mut GitFacts,
    unmerged: &[Vec<u8>],
) -> Option<Vec<(Vec<u8>, Vec<u8>)>> {
    let mut contents: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    for path in unmerged {
        let oid: String = merge_blob_oid(facts, path.as_slice())?;
        let mut arguments: Vec<OsString> = facts.global_prefix.to_vec();
        for token in ["--no-optional-locks", "cat-file", "blob"] {
            arguments.push(OsString::from(token));
        }
        arguments.push(OsString::from(oid));
        let answer: MetadataOutput = facts
            .query(arguments, "the conflict Git recorded for a path")
            .ok()?;
        if !answer.success {
            return None;
        }
        contents.push((path.clone(), answer.stdout));
    }
    return Some(contents);
}

/// The blob `AUTO_MERGE` holds at one path.
fn merge_blob_oid(
    facts: &mut GitFacts,
    path: &[u8],
) -> Option<String> {
    let native = path_from_git_bytes(path)?;
    let mut literal: OsString = OsString::from(":(top,literal)");
    literal.push(native.as_os_str());
    let mut arguments: Vec<OsString> = facts.global_prefix.to_vec();
    for token in [
        "--no-optional-locks",
        "ls-tree",
        "-z",
        "--full-tree",
        "AUTO_MERGE",
        "--",
    ] {
        arguments.push(OsString::from(token));
    }
    arguments.push(literal);
    let answer: MetadataOutput = facts
        .query(arguments, "the recorded conflict result of a path")
        .ok()?;
    if !answer.success {
        return None;
    }
    let field: &[u8] = answer.stdout.split(is_nul_byte).next().unwrap_or_default();
    let tab: usize = field.iter().position(|byte| return *byte == b'\t')?;
    let header: String = String::from_utf8_lossy(&field[..tab]).into_owned();
    let parts: Vec<&str> = header.split(' ').collect();
    let [_mode, _kind, oid] = parts.as_slice() else {
        return None;
    };
    return Some(String::from(*oid));
}

/// Run `git rerere` in the private Git directory.
fn run_private_rerere(
    facts: &mut GitFacts,
    private_git: &Path,
    private_worktree: &Path,
) -> Option<MetadataOutput> {
    let mut arguments: Vec<OsString> = Vec::new();
    arguments.push(OsString::from("-C"));
    arguments.push(private_worktree.as_os_str().to_os_string());
    arguments.push(OsString::from("--git-dir"));
    arguments.push(private_git.as_os_str().to_os_string());
    arguments.push(OsString::from("--work-tree"));
    arguments.push(private_worktree.as_os_str().to_os_string());
    arguments.push(OsString::from("rerere"));
    let remove: &[&str] = &[
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_NAMESPACE",
        "GIT_PREFIX",
    ];
    facts.queries += 1;
    let answer: MetadataOutput = run_metadata_git_without(
        facts.real_git.as_path(),
        arguments.as_slice(),
        facts.overlay.as_slice(),
        remove,
    )
    .ok()?;
    return Some(answer);
}

/// The mapping `MERGE_RR` holds from conflict id to path.
fn merge_rr_mapping(private_git: &Path) -> Option<Vec<(String, Vec<u8>)>> {
    let bytes: Vec<u8> =
        read_plain_file(private_git.join("MERGE_RR").as_path(), SMALL_FILE_LIMIT).ok()?;
    let mut mapping: Vec<(String, Vec<u8>)> = Vec::new();
    for field in bytes.split(is_nul_byte) {
        if field.is_empty() {
            continue;
        }
        let Some(tab) = field.iter().position(|byte| return *byte == b'\t') else {
            continue;
        };
        let id: String = String::from_utf8_lossy(&field[..tab]).into_owned();
        mapping.push((id, field[tab + 1..].to_vec()));
    }
    return Some(mapping);
}

/// The real rr-cache entry directory whose name is the hash part of one conflict id.
fn real_cache_entry(
    real_cache: &Path,
    id: &str,
) -> Option<PathBuf> {
    let base: &str = id.split('.').next()?;
    let entry: PathBuf = real_cache.join(base);
    if entry.is_dir() {
        return Some(entry);
    }
    return None;
}

/// Copy every plain file of one rr-cache entry directory into the private cache.
fn copy_cache_entry(
    source: &Path,
    destination: &Path,
) -> Option<()> {
    let listing = std::fs::read_dir(source).ok()?;
    for entry in listing.flatten() {
        let path: PathBuf = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = entry.file_name();
        copy_file_bytes_by_reading_and_writing(path.as_path(), destination.join(name).as_path())
            .ok()?;
    }
    return Some(());
}

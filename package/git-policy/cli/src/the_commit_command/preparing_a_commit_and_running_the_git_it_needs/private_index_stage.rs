//! What:
//!  Write the corrections of one policy pass into the private commit index:
//! each correction's bytes as a blob,
//!       then the index entry that names that blob.
//! Why:
//!  Corrections land in the private index,
//! never in the real index or the worktree.
//!  The incumbent patches the private index with `git apply --cached`;
//!       here the policy already holds the corrected bytes,
//! so the blob and the entry are written directly.
//!  A pass corrects thousands of files at once,
//!  so the pass writes every blob in one Git start and every entry in one more:
//!  a start for each correction cost two processes per file,
//!  and a thousand corrected files took 12,181 ms against real Git's 136 ms on 2026-11-16.
//!  A pass that fails that way is written one correction at a time instead,
//!  so the failure still names the path Git refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await git(['hash-object', '-w', '--no-filters', '--stdin-paths'], { input: files });
//! await git(['update-index', '--add', '-z', '--index-info'], { input: entries, indexPath });
//! ```

use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::Correction;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{GitContext, GitOutput, GitRequest};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The private index and the Git context its writes run in.
/// Why:
///   One value keeps the index,
/// object store and repository together at every write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PrivateStage = { indexPath: string; objectDirectory?: string; cwd: string };
/// ```
#[derive(Clone, Copy)]
pub struct PrivateStage<'a> {
    /// Real Git executable and the invocation's overlay.
    pub context: &'a GitContext,
    /// Repository directory the commands run from.
    pub cwd: &'a Path,
    /// Private commit index receiving the entries.
    pub index: &'a Path,
    /// Object store receiving the blobs;
    /// the real store when absent.
    pub object_directory: Option<&'a Path>,
}

/// What:
///  Git's file mode text for a candidate mode.
/// Why:
///   `update-index --cacheinfo` takes the mode in Git's spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MODES = { regular: '100644', executable: '100755', symlink: '120000', gitlink: '160000' };
/// ```
pub fn git_mode(mode: CandidateMode) -> &'static str {
    match mode {
        CandidateMode::Regular => return "100644",
        CandidateMode::Executable => return "100755",
        CandidateMode::Symlink => return "120000",
        CandidateMode::Gitlink => return "160000",
    }
}

/// What:
///  Write one correction's bytes into the private index.
/// Why:
///   A correction the index cannot take is a failure of the pass,
/// reported with its path.
///  One correction is a pass of one,
///  so it takes the same two starts a pass of many does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await stageCorrections({ indexPath, corrections: [correction] });
/// ```
pub(crate) fn stage_correction(
    stage: &PrivateStage<'_>,
    correction: &Correction,
) -> Result<(), String> {
    // What: the correction as a one-element list, without copying it.
    // Why:  the batch takes a list, and one correction is the shape a caller that asks about one path has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await stageCorrections(stage, [correction]);
    // ```
    return stage_corrections(stage, std::slice::from_ref(correction));
}

/// What:
///  Write every correction of one pass into the private index in two Git starts.
/// Why:
///   The corrected bytes go into files beside the index,
///  because `git hash-object --stdin-paths` is the one Git form that writes many blobs in one start;
///  the entries then go in through `update-index --index-info`,
///  whose NUL-terminated records carry a path of any bytes.
///  A batch that Git refuses is written one correction at a time by the caller,
///  which names the path in the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await stageCorrections({ indexPath, corrections }); // one hash-object, one update-index
/// ```
pub(crate) fn stage_corrections(
    stage: &PrivateStage<'_>,
    corrections: &[Correction],
) -> Result<(), String> {
    if corrections.is_empty() {
        return Ok(());
    }
    // The folder the corrected bytes are written into, beside the private index it is about.
    let directory: PathBuf = stage.index.with_extension(CORRECTED_FOLDER_SUFFIX);
    // A folder an earlier pass left is removed first, so no file of it is hashed as this pass's.
    if let Err(error) = std::fs::remove_dir_all(&directory)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(format!("removing {} failed: {error}", directory.display()));
    }
    if let Err(error) = std::fs::create_dir_all(&directory) {
        return Err(format!("making {} failed: {error}", directory.display()));
    }
    // What: the two writes, whose answer is kept so the folder goes whatever they say.
    // Why:  a failed pass must leave no corrected bytes of its own beside the index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = stageAllCorrections(stage, corrections, directory);
    // ```
    let outcome: Result<(), String> =
        stage_all_corrections(stage, corrections, directory.as_path());
    // What: the folder's removal, whose failure says nothing to a caller the writes already answered.
    // Why:  the pass is over, and a folder it could not remove is one no later pass reads as its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(directory, { recursive: true, force: true });
    // ```
    let _removed = std::fs::remove_dir_all(&directory);
    return outcome;
}

/// What:
///  The suffix of the folder a pass writes its corrected bytes into,
///  which `with_extension` puts in place of the index's own extension.
/// Why:
///   The folder sits beside the index it is about,
///  inside the commit's own scratch place,
///  so it shares the index's lifetime and no name of it reaches the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CORRECTED_FOLDER_SUFFIX = 'corrected';
/// ```
const CORRECTED_FOLDER_SUFFIX: &str = "corrected";

/// What:
///  The two writes of `stage_corrections`,
///  with the folder already made.
/// Why:
///   The folder is removed whatever these answer,
///  so the caller has one place where a failed pass leaves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blobs = await writeBlobsThroughGit(stage, files);
/// await updateEntriesThroughGit(stage, corrections, blobs);
/// ```
fn stage_all_corrections(
    stage: &PrivateStage<'_>,
    corrections: &[Correction],
    directory: &Path,
) -> Result<(), String> {
    // The file of each correction's corrected bytes, by the correction's position in the pass.
    let mut files: Vec<PathBuf> = Vec::with_capacity(corrections.len());
    for (position, correction) in corrections.iter().enumerate() {
        // The file the corrected bytes are written into; its name is a number, so no path of the
        // repository reaches the line list `hash-object --stdin-paths` reads.
        let file: PathBuf = directory.join(position.to_string());
        if let Err(error) = std::fs::write(&file, correction.after.as_ref()) {
            return Err(format!(
                "writing the corrected bytes of {} failed: {error}",
                file.display()
            ));
        }
        files.push(file);
    }
    // The object name of each file's bytes, in the order the files were given.
    let blobs: Vec<String> = write_blobs_through_git(stage, files.as_slice())?;
    return update_entries_through_git(stage, corrections, blobs.as_slice());
}

/// What:
///  Write every file of a batch as a blob in one Git start,
///  answering the object names in the order the files were given.
/// Why:
///   The per-correction form started Git once for each blob,
/// and the corrected bytes are already on the disk,
///  so one `hash-object --stdin-paths` writes them all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blobs = await git(['hash-object', '-w', '--no-filters', '--stdin-paths'], { input: files.join('\n') });
/// ```
fn write_blobs_through_git(
    stage: &PrivateStage<'_>,
    files: &[PathBuf],
) -> Result<Vec<String>, String> {
    // The lines the start reads: one file path each, which is a form with no escape for a newline.
    let mut input: Vec<u8> = Vec::new();
    for file in files {
        // The path as bytes, absent when the platform's paths are not bytes.
        let Some(line) = path_line(file) else {
            return Err(String::from(
                "a batch path holds a newline, which hash-object --stdin-paths cannot read",
            ));
        };
        input.extend_from_slice(line.as_slice());
        input.push(b'\n');
    }
    // The mark before the write, so the pass's own record can name what it took.
    let began: std::time::Instant = std::time::Instant::now();
    // What: the object write: every file's bytes stored as a blob, with no attribute filter applied.
    // Why:  the corrected bytes are the bytes to store, and a path-based EOL rule of the repository would rewrite them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = await git(['hash-object', '-w', '--no-filters', '--stdin-paths'], { input });
    // ```
    let mut request: GitRequest = GitRequest::new(
        stage.cwd,
        &["hash-object", "-w", "--no-filters", "--stdin-paths"],
    );
    request.without_prefix = true;
    request.repository_selection = crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::from_global_options(
        stage.cwd,
        stage.context.global_prefix.as_slice(),
    );
    request.object_directory = stage.object_directory.map(Path::to_path_buf);
    request.input = Some(input);
    let output: GitOutput = private_git(stage, &request, "hash-object")?;
    crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::prepare_work_spans::note_span(
        crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::prepare_work_spans::POLICY_BLOB_WRITE,
        began.elapsed(),
    );
    // The object names Git answered, one per line.
    let mut blobs: Vec<String> = Vec::new();
    for line in String::from_utf8_lossy(output.stdout.as_slice()).lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            blobs.push(trimmed.to_string());
        }
    }
    // A start that answered another count of names than it was given files is not this pass's answer.
    if blobs.len() != files.len() {
        return Err(format!(
            "git hash-object answered {} names for {} files",
            blobs.len(),
            files.len()
        ));
    }
    return Ok(blobs);
}

/// What:
///  Point every corrected path's entry at its blob in one Git start.
/// Why:
///  `--index-info` reads one mode,
///  object and path per NUL-terminated record,
/// so a path with a tab or a newline in it reaches Git as the bytes it is,
///  and a pass of thousands of corrections costs one child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await git(['update-index', '--add', '-z', '--index-info'], { input: records, indexPath });
/// ```
pub(crate) fn update_entries_through_git(
    stage: &PrivateStage<'_>,
    corrections: &[Correction],
    blobs: &[String],
) -> Result<(), String> {
    // The records: the mode and object in Git's own spelling, a tab, the path, and a NUL.
    let mut input: Vec<u8> = Vec::new();
    for (correction, blob) in corrections.iter().zip(blobs.iter()) {
        input.extend_from_slice(format!("{} {}\t", git_mode(correction.mode), blob).as_bytes());
        input.extend_from_slice(correction.path.as_slice());
        input.push(0);
    }
    // The mark before the write, so the pass's own record can name what it took.
    let began: std::time::Instant = std::time::Instant::now();
    // What: the entry write into the private index, in one start for the whole pass.
    // Why:  one `update-index` per corrected path was the other half of the two processes per file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await git(['update-index', '--add', '-z', '--index-info'], { input, indexPath });
    // ```
    let mut request: GitRequest =
        GitRequest::new(stage.cwd, &["update-index", "--add", "-z", "--index-info"]);
    request.without_prefix = true;
    request.repository_selection = crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::from_global_options(
        stage.cwd,
        stage.context.global_prefix.as_slice(),
    );
    request.index = Some(stage.index.to_path_buf());
    request.object_directory = stage.object_directory.map(Path::to_path_buf);
    request.input = Some(input);
    private_git(stage, &request, "update-index")?;
    crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::prepare_work_spans::note_span(
        crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::prepare_work_spans::POLICY_ENTRY_WRITE,
        began.elapsed(),
    );
    return Ok(());
}

/// What:
///  One file path's bytes,
///  as the line `hash-object --stdin-paths` reads.
/// Why:
///  The line list has no escape,
///  so a path holding a newline is refused here
///  and the caller writes the pass one correction at a time instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = (path: string) => (path.includes('\n') ? undefined : path);
/// ```
#[cfg(unix)]
fn path_line(path: &Path) -> Option<Vec<u8>> {
    use std::os::unix::ffi::OsStrExt;
    // The path as the bytes the filesystem holds, so a name that is not UTF-8 reaches Git unchanged.
    let bytes: &[u8] = path.as_os_str().as_bytes();
    if bytes.contains(&b'\n') {
        return None;
    }
    return Some(bytes.to_vec());
}

/// A platform whose paths this batch does not spell,
/// where every pass is written one correction at a time.
/// Why:
///   The line list carries paths as bytes,
/// and only a Unix path has those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = (): undefined => undefined;
/// ```
#[cfg(not(unix))]
fn path_line(_path: &Path) -> Option<Vec<u8>> {
    return None;
}

/// What:
///  Run one private Git command and turn a failure into its message.
/// Why:
///   Every write reports the same way,
/// so a failed write names the command that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = await git(args, { indexPath });
/// ```
fn private_git(
    stage: &PrivateStage<'_>,
    request: &GitRequest,
    name: &str,
) -> Result<GitOutput, String> {
    let output: GitOutput = match run_git(stage.context, request) {
        Ok(found) => found,
        Err(error) => return Err(format!("starting git {name}: {error}")),
    };
    if !output.succeeded() {
        return Err(format!("git {name} failed: {}", output.error_text()));
    }
    return Ok(output);
}

/// Controls for this module stay out of the release executable.
#[cfg(test)]
#[path = "private_index_stage_tests.rs"]
mod tests;

//! What:
//!  The files and ignore rules `main` holds,
//!  read once for a leftover folder's comparison.
//! Why:
//!  The owner's rule compares a leftover folder with `main`'s bytes at the same path,
//!  and judges an ignored file by `main`'s ignore rules and never by an ignore file inside the leftover folder.
//!  A temporary work tree holding only the `.gitignore` files from `main` makes Git answer
//!  `check-ignore` with exactly those rules,
//!  while the leftover folder is never read as an ignore source.
//!  The tree listing and the blobs come from the repository's own Git,
//!  so the comparison reads the same commit and bytes Git holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const rules = readMainRules(context, commonDir);
//! const temp = materializeIgnoreRules(commonDir, rules);
//! const ignored = ignoredPaths(context, commonDir, temp, candidatePaths);
//! ```

/// Import the context and output types of one Git run.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// Import the runner that starts real Git.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// Import the tree-record parser and its record type.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_tree_listings::{
    TreeRecord,
    parse_tree_records,
};
/// Import the candidate modes and validated object names.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::{
    CandidateMode,
    ObjectId,
    parse_object_id,
};
/// Import the chunk size every long path list is split by.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::paths_per_git_command::PATHSPEC_CHUNK_SIZE;
/// Import the repository scratch preparation and its names.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_scratch_places_repository::prepare_repository_scratch;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SCRATCH_PLACES;
/// Import the byte predicates for NUL-separated records.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::{
    is_nul_byte,
    is_slash,
};
/// Import a hash set for the ignored path answer.
use std::collections::HashSet;
/// Import owned OS text for Git arguments.
use std::ffi::OsString;
/// Import path builders and borrowed paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import raw bytes for path components.
use std::os::unix::ffi::OsStrExt;

/// The branch whose bytes and ignore rules a leftover folder is compared with.
const MAIN_BRANCH: &str = "refs/heads/main";

/// The variables that would select another repository than the one this Git run names.
const REPOSITORY_VARIABLES: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
];

/// The name of the per-directory ignore file Git reads from a work tree.
const GITIGNORE: &[u8] = b".gitignore";

/// What:
///  The `main` commit's files and the contents of its ignore files.
/// Why:
///  One read answers every path comparison and materializes every ignore rule the temporary work tree needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MainRules = { commit: ObjectId; files: Map<Buffer, TreeRecord>; ignoreFiles: [Buffer, Buffer][]; sha256: boolean };
/// ```
pub(crate) struct MainRules {
    /// The commit of `main` this listing came from,
    /// as lowercase hexadecimal text.
    pub(crate) commit: String,
    /// Every file `main` holds,
    /// keyed by its repository-relative path bytes.
    pub(crate) files: std::collections::HashMap<Vec<u8>, TreeRecord>,
    /// The path and bytes of every `.gitignore` regular file `main` holds.
    pub(crate) ignore_files: Vec<(Vec<u8>, Vec<u8>)>,
}

/// What:
///  The private temporary work tree holding only `main`'s ignore files.
/// Why:
///  Git's `check-ignore` reads `.gitignore` files below `--work-tree`,
///  so this directory is the work tree that gives it `main`'s rules and none from the leftover folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TempIgnoreRules = { directory: TempDir }; // removed when this value drops
/// ```
pub(crate) struct TempIgnoreRules {
    /// The temporary directory,
    /// kept alive for the Git run and removed when this value goes.
    directory: tempfile::TempDir,
}

/// What:
///  The root of the temporary work tree.
/// Why:
///  `check-ignore` is started with this directory as its working directory and `--work-tree`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = temp.directory.path;
/// ```
impl TempIgnoreRules {
    /// The temporary directory's path.
    pub(crate) fn path(&self) -> &Path {
        return self.directory.path();
    }
}

/// What:
///  Build one Git request that names `common_dir` explicitly and drops repository variables from the environment.
/// Why:
///  A caller's exported `GIT_DIR` or `GIT_WORK_TREE` must not make Git read another repository than the record's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryRequest(commonDir: string, cwd: string, args: string[]): GitRequest
/// ```
fn repository_request(
    common_dir: &Path,
    cwd: &Path,
    args: &[OsString],
    input: Option<Vec<u8>>,
) -> GitRequest {
    // What: the arguments with the repository named before the subcommand.
    // Why: `--git-dir` is the one option that selects the repository the record names.
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = ['--git-dir', commonDir, ...args];
    // ```
    let mut arguments: Vec<OsString> = Vec::new();
    arguments.push(OsString::from("--git-dir"));
    arguments.push(common_dir.as_os_str().to_owned());
    arguments.extend_from_slice(args);
    // What: the variables removed from Git's inherited environment.
    // Why: the explicit option is the only repository selection that may reach this run.
    // In TS you'd write (pseudocode):
    // ```ts
    // const unset = ['GIT_DIR', 'GIT_WORK_TREE', 'GIT_COMMON_DIR', 'GIT_INDEX_FILE'];
    // ```
    let mut unset: Vec<OsString> = Vec::new();
    for name in REPOSITORY_VARIABLES {
        unset.push(OsString::from(*name));
    }
    return GitRequest {
        cwd: cwd.to_path_buf(),
        arguments,
        without_prefix: true,
        unset,
        input,
        ..GitRequest::default()
    };
}

/// What:
///  Run one Git query in `common_dir` and return its output,
///  or the words for a run that failed or could not start.
/// Why:
///  The caller reads the output bytes and Git's status,
///  and every failure keeps the folder rather than guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitQuery(context: GitContext, commonDir: string, args: string[]): GitOutput
/// ```
fn git_query(
    context: &GitContext,
    common_dir: &Path,
    args: &[OsString],
) -> Result<GitOutput, String> {
    let request: GitRequest = repository_request(common_dir, common_dir, args, None);
    return match run_git(context, &request) {
        Ok(output) => Ok(output),
        Err(error) => Err(format!("Git could not be started: {error}")),
    };
}

/// What:
///  The commit `main` names,
///  as a validated object name.
/// Why:
///  The tree listing and every byte comparison rest on one resolved commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mainCommit(context: GitContext, commonDir: string): ObjectId // throws
/// ```
pub(crate) fn main_commit(
    context: &GitContext,
    common_dir: &Path,
) -> Result<ObjectId, String> {
    // What: the two arguments of the revision query.
    // Why: `--verify` refuses anything that does not resolve to one commit.
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['rev-parse', '--verify', 'refs/heads/main^{commit}'];
    // ```
    let args: [OsString; 3] = [
        OsString::from("rev-parse"),
        OsString::from("--verify"),
        OsString::from(format!("{MAIN_BRANCH}^{{commit}}")),
    ];
    let output: GitOutput = git_query(context, common_dir, args.as_slice())?;
    if output.code != Some(0) {
        let said: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_owned();
        return Err(format!(
            "the branch main could not be resolved in this repository ({said})"
        ));
    }
    // What: the commit name without its line ending.
    // Why: Git prints one hexadecimal object name and a newline.
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = output.stdout.trimEnd();
    // ```
    let mut bytes: &[u8] = output.stdout.as_slice();
    while let Some(byte) = bytes.last() {
        if *byte != b'\n' && *byte != b'\r' {
            break;
        }
        bytes = &bytes[..bytes.len() - 1];
    }
    return match parse_object_id(bytes) {
        Some(commit) => Ok(commit),
        None => Err(String::from(
            "the command that resolves main printed no complete object name",
        )),
    };
}

/// What:
///  Read one blob's exact bytes from the repository's object store.
/// Why:
///  The ignore file contents and no other object are needed from the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blobBytes(context: GitContext, commonDir: string, object: ObjectId): Buffer
/// ```
fn blob_bytes(
    context: &GitContext,
    common_dir: &Path,
    object: &ObjectId,
) -> Result<Vec<u8>, String> {
    // What: the cat-file request for exactly this object.
    // Why: the object name is already validated hexadecimal text.
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['cat-file', 'blob', object];
    // ```
    let args: [OsString; 3] = [
        OsString::from("cat-file"),
        OsString::from("blob"),
        OsString::from(object.as_str()),
    ];
    let output: GitOutput = git_query(context, common_dir, args.as_slice())?;
    if output.code != Some(0) {
        let said: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_owned();
        return Err(format!(
            "the blob {} of main could not be read ({said})",
            object.as_str()
        ));
    }
    return Ok(output.stdout);
}

/// What:
///  Read `main`'s complete file listing and the bytes of every `.gitignore` file it holds.
/// Why:
///  One listing answers every path question and one blob read per ignore file feeds the temporary work tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMainRules(context: GitContext, commonDir: string): MainRules // throws
/// ```
pub(crate) fn read_main_rules_for(
    context: &GitContext,
    common_dir: &Path,
    commit: &ObjectId,
) -> Result<MainRules, String> {
    // What: the arguments of the recursive full tree listing.
    // Why: `-z` keeps every path as raw bytes and `--full-tree` lists from the repository's top.
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['ls-tree', '-r', '-z', '--full-tree', commit];
    // ```
    let args: [OsString; 5] = [
        OsString::from("ls-tree"),
        OsString::from("-r"),
        OsString::from("-z"),
        OsString::from("--full-tree"),
        OsString::from(commit.as_str()),
    ];
    let output: GitOutput = git_query(context, common_dir, args.as_slice())?;
    if output.code != Some(0) {
        let said: String = String::from_utf8_lossy(output.stderr.as_slice())
            .trim()
            .to_owned();
        return Err(format!("the files of main could not be listed ({said})"));
    }
    let records: Vec<TreeRecord> = match parse_tree_records(output.stdout.as_slice()) {
        Ok(records) => records,
        Err(error) => return Err(error.message),
    };
    // What: the file map and ignore file list built from the listing.
    // Why: the scan asks by path and the temporary work tree asks for the ignore bytes.
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = new Map(); const ignoreFiles = [];
    // ```
    let mut files: std::collections::HashMap<Vec<u8>, TreeRecord> =
        std::collections::HashMap::new();
    let mut ignore_files: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    for record in records {
        // What: whether this record is a regular `.gitignore` file.
        // Why: Git's ignore machinery reads the file from the work tree, and a symlink is no regular ignore file here.
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = record.path.split('/').pop(); const regular = record.mode === Regular || record.mode === Executable;
        // ```
        let base: &[u8] = match record.path.rsplit(is_slash).next() {
            Some(found) => found,
            None => record.path.as_slice(),
        };
        let regular: bool = matches!(
            record.mode,
            CandidateMode::Regular | CandidateMode::Executable
        );
        // What: the path and bytes of this ignore file when it is one.
        // Why: the bytes are read before the record is stored, and the record is stored regardless.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (regular && base === '.gitignore') ignoreFiles.push([record.path, blobBytes(context, commonDir, record.object)]);
        // ```
        if regular && base == GITIGNORE {
            let bytes: Vec<u8> = blob_bytes(context, common_dir, &record.object)?;
            ignore_files.push((record.path.clone(), bytes));
        }
        files.insert(record.path.clone(), record);
    }
    return Ok(MainRules {
        commit: String::from(commit.as_str()),
        files,
        ignore_files,
    });
}

/// What:
///  Split one repository path into its plain components,
///  refusing an empty,
///  `.` or `..` component.
/// Why:
///  A path from a tree listing is written below the temporary work tree,
///  and no component may leave it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathComponents(path: Buffer): Buffer[] // throws
/// ```
fn path_components(path: &[u8]) -> Result<Vec<&[u8]>, String> {
    // What: the components the split yields, collected so each can be checked.
    // Why: one bad name refuses the whole ignore file record.
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = path.split(Buffer.from('/'));
    // ```
    let parts: Vec<&[u8]> = path.split(is_slash).collect();
    for part in &parts {
        if part.is_empty() || *part == b"." || *part == b".." || part.contains(&0_u8) {
            return Err(format!(
                "the ignore file path {} has a component that is not a plain name",
                String::from_utf8_lossy(path)
            ));
        }
    }
    return Ok(parts);
}

/// What:
///  Write `main`'s ignore files under a private temporary work tree.
/// Why:
///  Git's `check-ignore` reads ignore rules from the work tree it is given,
///  and this work tree holds every `.gitignore` of `main` at the same paths and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function materializeIgnoreRules(commonDir: string, rules: MainRules): TempIgnoreRules // throws
/// ```
pub(crate) fn materialize_ignore_rules(
    common_dir: &Path,
    rules: &MainRules,
) -> Result<TempIgnoreRules, String> {
    // What: the repository scratch directory the temporary work tree is made in.
    // Why: wrapper scratch never lives under the system temporary directory.
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = prepareRepositoryScratch(commonDir, SCRATCH_PLACES);
    // ```
    let scratch: PathBuf = match prepare_repository_scratch(common_dir, SCRATCH_PLACES) {
        Ok(scratch) => scratch,
        Err(error) => {
            return Err(format!(
                "the repository scratch directory cannot be prepared ({error})"
            ));
        }
    };
    // What: the owned temporary directory under that scratch.
    // Why: its drop removes it after the Git query, and a killed process leaves it for the scratch sweep.
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = tempfile.mkdtempIn(scratch, 'leftover-ignore-');
    // ```
    let directory: tempfile::TempDir = match tempfile::Builder::new()
        .prefix("leftover-ignore-")
        .tempdir_in(scratch.as_path())
    {
        Ok(made) => made,
        Err(error) => {
            return Err(format!(
                "the temporary work tree of main's ignore rules cannot be made ({error})"
            ));
        }
    };
    for (path, bytes) in &rules.ignore_files {
        let parts: Vec<&[u8]> = path_components(path.as_slice())?;
        // What: the path the ignore file takes below the temporary work tree.
        // Why: one component at a time keeps a name a plain relative path.
        // In TS you'd write (pseudocode):
        // ```ts
        // let destination = directory.path;
        // ```
        let mut destination: PathBuf = directory.path().to_path_buf();
        for part in parts {
            destination.push(std::ffi::OsStr::from_bytes(part));
        }
        // What: the parent directory of the ignore file.
        // Why: a nested `.gitignore` needs its directory before it can be written.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (destination.parent()) mkdirSync(parent, { recursive: true });
        // ```
        if let Some(parent) = destination.parent()
            && let Err(error) = std::fs::create_dir_all(parent)
        {
            return Err(format!(
                "the temporary directory {} for main's ignore rules cannot be made ({error})",
                parent.display()
            ));
        }
        if let Err(error) = std::fs::write(destination.as_path(), bytes.as_slice()) {
            return Err(format!(
                "the temporary ignore file {} cannot be written ({error})",
                destination.display()
            ));
        }
    }
    return Ok(TempIgnoreRules {
        directory,
    });
}

/// What:
///  Ask Git which of `paths` `main`'s ignore rules ignore.
///  `HashSet<Vec<u8>>` is the set of ignored repository-relative path bytes.
/// Why:
///  The rules live in the temporary work tree,
///  so no `.gitignore` inside the leftover folder can make one of its files ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ignoredPaths(context: GitContext, commonDir: string, rules: TempIgnoreRules, paths: Buffer[]): Set<Buffer> // throws
/// ```
pub(crate) fn ignored_paths(
    context: &GitContext,
    common_dir: &Path,
    rules: &TempIgnoreRules,
    paths: &[Vec<u8>],
) -> Result<HashSet<Vec<u8>>, String> {
    // What: every path the answer holds.
    // Why: one set answers the lookup for every entry.
    // In TS you'd write (pseudocode):
    // ```ts
    // const ignored = new Set();
    // ```
    let mut ignored: HashSet<Vec<u8>> = HashSet::new();
    // What: the chunks of paths one Git process receives.
    // Why: a tree with hundreds of thousands of paths is split by the shared bound.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let at = 0; at < paths.length; at += PATHSPEC_CHUNK_SIZE) { ... }
    // ```
    for chunk in paths.chunks(PATHSPEC_CHUNK_SIZE) {
        // What: the NUL-separated input Git reads.
        // Why: `-z --stdin` treats path bytes literally, including spaces and newlines.
        // In TS you'd write (pseudocode):
        // ```ts
        // const input = Buffer.concat(chunk.flatMap((p) => [p, Buffer.from([0])]));
        // ```
        let mut input: Vec<u8> = Vec::new();
        for path in chunk {
            input.extend_from_slice(path.as_slice());
            input.push(0);
        }
        // What: the arguments of the check-ignore query.
        // Why: `--no-index` judges paths alone, and `--work-tree` is the temporary tree with main's rules.
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = ['--work-tree', rules.path, 'check-ignore', '--no-index', '-z', '--stdin'];
        // ```
        let mut args: Vec<OsString> = Vec::new();
        args.push(OsString::from("--work-tree"));
        args.push(rules.path().as_os_str().to_owned());
        for word in ["check-ignore", "--no-index", "-z", "--stdin"] {
            args.push(OsString::from(word));
        }
        let request: GitRequest =
            repository_request(common_dir, rules.path(), args.as_slice(), Some(input));
        let output: GitOutput = match run_git(context, &request) {
            Ok(finished) => finished,
            Err(error) => {
                return Err(format!(
                    "Git could not be started to ask which paths main ignores ({error})"
                ));
            }
        };
        if !matches!(output.code, Some(0) | Some(1)) {
            let said: String = String::from_utf8_lossy(output.stderr.as_slice())
                .trim()
                .to_owned();
            return Err(format!(
                "Git could not answer which paths main ignores ({said})"
            ));
        }
        // What: each ignored path Git printed.
        // Why: Git prints only matching paths, each ending in NUL under `-z`.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const found of output.stdout.split(NUL)) { if (found.length) ignored.add(found.endsWith('/') ? found.slice(0,-1) : found); }
        // ```
        for found in output.stdout.split(is_nul_byte) {
            if found.is_empty() {
                continue;
            }
            let key: &[u8] = found.strip_suffix(b"/").unwrap_or(found);
            ignored.insert(key.to_vec());
        }
    }
    return Ok(ignored);
}

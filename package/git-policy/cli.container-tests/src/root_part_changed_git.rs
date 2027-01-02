//! What:
//!  The Git and archive reads the root-part release question makes.
//! Why:
//!  One command resolves two versions or commits,
//!  reads the crate source each commit holds and lists the paths between them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const tree = await crateTreeAt({ repository, commit });
//! ```

/// Import the bounded captured command runner and its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { runCommand } from './release-smoke-running-a-command.ts';
/// ```
use crate::release_smoke_running_a_command::{
    CommandOutcome,
    run_command,
};
/// Import the crate tree record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { CrateTree } from './root-part-changed-source-tree.ts';
/// ```
use crate::root_part_changed_source_tree::CrateTree;
/// Import the Git query seam and its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type GitQueries, gitDeadlineMilliseconds } from './rented-commit-git-query.ts';
/// ```
use git_policy_rented_try::rented_commit_git_query::{
    GIT_DEADLINE_MILLISECONDS,
    GitQueries,
    GitQueryOutcome,
};
/// Import the ordered map type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const files = new Map<string, string>();
/// ```
use std::collections::BTreeMap;
/// Import the borrowed and owned path types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the time span type for the read deadlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const deadline = 600_000;
/// ```
use std::time::Duration;

/// The tag prefix a released version of this crate carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const releaseTagPrefix = 'monochromatic-git-policy-cli-v';
/// ```
pub const RELEASE_TAG_PREFIX: &str = "monochromatic-git-policy-cli-v";

/// The archive program the tree read extracts with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tarProgram = 'tar';
/// ```
const TAR_PROGRAM: &str = "tar";

/// The crate source folder inside the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sourcePath = 'package/git-policy/cli/src';
/// ```
pub const CRATE_SOURCE_PATH: &str = "package/git-policy/cli/src";

/// The crate manifest inside the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const manifestPath = 'package/git-policy/cli/Cargo.toml';
/// ```
pub const CRATE_MANIFEST_PATH: &str = "package/git-policy/cli/Cargo.toml";

/// The repository root above a folder,
/// found by walking up to the folder holding `.git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryRootOf(start: string): string | undefined
/// ```
pub fn repository_root_of(start: &Path) -> Option<PathBuf> {
    // What: `current` begins at the caller's folder and climbs one parent each turn.
    // Why:  the release task runs in a package folder rather than the repository root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current = resolve(start);
    // ```
    let mut current: &Path = start;
    loop {
        if current.join(".git").exists() {
            return Some(current.to_path_buf());
        }
        current = current.parent()?;
    }
}

/// One revision named by a version or commit,
/// as Git's full commit text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveCommit({ git, repository, reference }): Promise<string>
/// ```
pub fn resolve_commit(
    git: &dyn GitQueries,
    repository: &str,
    reference: &str,
) -> Result<String, String> {
    // What: the two names a caller's word can mean, release tag first then Git revision.
    // Why:  the brief accepts a released version or any commit name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidates = [`${releaseTagPrefix}${reference}`, reference];
    // ```
    let candidates: [String; 2] = [
        format!("{RELEASE_TAG_PREFIX}{reference}"),
        reference.to_owned(),
    ];
    for candidate in &candidates {
        let spec: String = format!("{candidate}^{{commit}}");
        let outcome: GitQueryOutcome = git.query(
            repository,
            &["rev-parse", "--verify", "--quiet", spec.as_str()],
        );
        if outcome.status == 0 {
            let commit: &str = outcome.stdout.trim();
            if !commit.is_empty() {
                // What: `to_owned` copies the trimmed SHA into the owned answer.
                // Why:  the query outcome is dropped on return.
                return Ok(commit.to_owned());
            }
        }
    }
    return Err(format!(
        "could not resolve '{reference}' as a release version ({RELEASE_TAG_PREFIX}{reference}) or a commit"
    ));
}

/// The paths Git reports changed between two commits below one pathspec.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function changedPaths({ git, repository, from, to, pathspec }): Promise<string[]>
/// ```
pub fn changed_paths(
    git: &dyn GitQueries,
    repository: &str,
    from: &str,
    to: &str,
    pathspec: &str,
) -> Result<Vec<String>, String> {
    // What: one `git diff` asks for names only with renames split into two paths.
    // Why:  a reached old path deleted by a rename must still be named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await git.query(repository, ['diff', '--name-only', '--no-renames', from, to, '--', pathspec]);
    // ```
    let outcome: GitQueryOutcome = git.query(
        repository,
        &[
            "diff",
            "--name-only",
            "--no-renames",
            from,
            to,
            "--",
            pathspec,
        ],
    );
    if outcome.status != 0 {
        return Err(format!(
            "git diff {from} {to} -- {pathspec} exited {}",
            outcome.status
        ));
    }
    // What: `paths` collects the nonempty lines of Git's output.
    // Why:  Git prints one changed path per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths: string[] = [];
    // ```
    let mut paths: Vec<String> = Vec::new();
    for line in outcome.stdout.lines() {
        let path: &str = line.trim();
        if !path.is_empty() {
            // What: `to_owned` copies one trimmed path out of the outcome text.
            // Why:  the outcome is dropped after this loop.
            paths.push(path.to_owned());
        }
    }
    return Ok(paths);
}

/// The refusal sentence of a failed archive or extraction command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandRefusal(what: string, outcome: CommandOutcome): string
/// ```
fn command_refusal(
    what: &str,
    outcome: &CommandOutcome,
) -> String {
    return format!(
        "{what} exited {}: {}",
        outcome.status,
        outcome.stderr.trim()
    );
}

/// Read one file's text at one commit,
/// or nothing when that commit does not hold the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function fileTextAt({ git, repository, commit, path }): Promise<string | undefined>
/// ```
pub fn file_text_at(
    git: &dyn GitQueries,
    repository: &str,
    commit: &str,
    path: &str,
) -> Option<String> {
    // What: Git names one object at a commit with `<commit>:<path>`.
    // Why:  a manifest may be added or removed between the two commits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spec = `${commit}:${path}`;
    // ```
    let spec: String = format!("{commit}:{path}");
    let outcome: GitQueryOutcome = git.query(repository, &["show", spec.as_str()]);
    if outcome.status != 0 {
        return None;
    }
    return Some(outcome.stdout);
}

/// Read one commit's crate manifest and `.rs` files through a temporary archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function crate_tree_at({ repository, commit }): Promise<CrateTree>
/// ```
pub fn crate_tree_at(
    repository: &str,
    commit: &str,
) -> Result<CrateTree, String> {
    // What: a temporary folder owns the archive and the extracted files.
    // Why:  both are removed when the returned tree leaves its scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = await mkdtemp(...);
    // ```
    let scratch: tempfile::TempDir = tempfile::Builder::new()
        .prefix("root-part-tree-")
        .tempdir()
        .map_err(|error| return format!("could not make a scratch folder: {error}"))?;
    let archive_path: PathBuf = scratch.path().join("source.tar");
    let archive_text: String = archive_path.to_string_lossy().into_owned();
    // What: `deadline` gives the archive and extraction the same bound as a host Git query.
    // Why:  neither may wait forever, and that bound is already the repository's Git ceiling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Duration.fromMillis(gitDeadlineMilliseconds);
    // ```
    let deadline: Duration = Duration::from_millis(GIT_DEADLINE_MILLISECONDS);
    // What: the Git archive command words, each one shell word.
    // Why:  the archive holds only this crate's manifest and source folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const archiveArgs = ['-C', repository, 'archive', '--format=tar', `--output=${archivePath}`, commit, '--', manifestPath, sourcePath];
    // ```
    let archive_args: Vec<String> = vec![
        String::from("-C"),
        repository.to_owned(),
        String::from("archive"),
        String::from("--format=tar"),
        format!("--output={archive_text}"),
        commit.to_owned(),
        String::from("--"),
        String::from(CRATE_MANIFEST_PATH),
        String::from(CRATE_SOURCE_PATH),
    ];
    let archived: CommandOutcome = run_command("git", archive_args.as_slice(), deadline);
    if archived.status != 0 {
        return Err(command_refusal(
            format!("git archive {commit}").as_str(),
            &archived,
        ));
    }
    let tree_root: PathBuf = scratch.path().join("tree");
    std::fs::create_dir_all(tree_root.as_path())
        .map_err(|error| return format!("could not make {}: {error}", tree_root.display()))?;
    // What: the tar extraction command words for the freshly made tree folder.
    // Why:  Git's archive is a plain tar file and tar writes it into the scratch folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tarArgs = ['--extract', '--file', archivePath, '--directory', treeRoot];
    // ```
    let tar_args: Vec<String> = vec![
        String::from("--extract"),
        String::from("--file"),
        archive_text,
        String::from("--directory"),
        tree_root.to_string_lossy().into_owned(),
    ];
    let extracted: CommandOutcome = run_command(TAR_PROGRAM, tar_args.as_slice(), deadline);
    if extracted.status != 0 {
        return Err(command_refusal("tar --extract", &extracted));
    }
    return read_crate_tree(tree_root.as_path());
}

/// Read a manifest and the `.rs` files below an extracted crate source folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readCrateTree(root: Path): CrateTree
/// ```
fn read_crate_tree(root: &Path) -> Result<CrateTree, String> {
    let manifest_path: PathBuf = root.join(CRATE_MANIFEST_PATH);
    let manifest: String = std::fs::read_to_string(manifest_path.as_path()).map_err(|error| {
        return format!(
            "could not read {}: {error}",
            manifest_path.to_string_lossy()
        );
    })?;
    let source_root: PathBuf = root.join(CRATE_SOURCE_PATH);
    // What: `files` keeps every source file under its path relative to `src`.
    // Why:  the module-tree reader keys files by that form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = new Map<string, string>();
    // ```
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    collect_source_files(source_root.as_path(), source_root.as_path(), &mut files)?;
    return Ok(CrateTree {
        manifest,
        files,
    });
}

/// Collect every regular `.rs` file below one source folder without following links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectSourceFiles(folder: Path, sourceRoot: Path, files: Map<string, string>): void
/// ```
fn collect_source_files(
    folder: &Path,
    source_root: &Path,
    files: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    let entries = std::fs::read_dir(folder)
        .map_err(|error| return format!("could not read {}: {error}", folder.display()))?;
    for listed in entries {
        let entry = listed
            .map_err(|error| return format!("could not read {}: {error}", folder.display()))?;
        let path: PathBuf = entry.path();
        let kind = entry
            .file_type()
            .map_err(|error| return format!("could not read {}: {error}", path.display()))?;
        if kind.is_dir() {
            collect_source_files(path.as_path(), source_root, files)?;
            continue;
        }
        if !kind.is_file() {
            continue;
        }
        let name: String = path.to_string_lossy().into_owned();
        if !name.ends_with(".rs") {
            continue;
        }
        let relative: &Path = match path.strip_prefix(source_root) {
            Ok(value) => value,
            Err(_) => continue,
        };
        let key: String = relative.to_string_lossy().replace('\\', "/");
        let text: String = std::fs::read_to_string(path.as_path())
            .map_err(|error| return format!("could not read {}: {error}", path.display()))?;
        let _ = files.insert(key, text);
    }
    return Ok(());
}

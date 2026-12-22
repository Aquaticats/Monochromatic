//! What:
//!  Real Git repository setup and fact reads for scenario preparation controls.
//! Why:
//!  Positive cases execute real Git in disposable repositories and check exact
//!  heads,
//!  messages,
//!  staged index blobs and tracked file lists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // realGit calls from the scenario setup reference
//! ```

/// Import the existing disposable command harness.
/// What:
///     `DisposableCommandHarness` runs exact Git commands through the shared supervisor.
/// Why:
///     Fixture setup and fact reads stay on the package's process library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DisposableCommandHarness } from './disposable-command-harness.ts';
/// ```
use super::disposable_command_harness::DisposableCommandHarness;

/// Import the repository command record and checked runner helper.
/// What:
///     `RepositoryCommand` carries program,
///     arguments,
///     directory and complete environment and `run_checked` enforces zero exit.
/// Why:
///     Every Git call names exact arguments and receives the isolated complete environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runChecked, type CommandSpec } from './process-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_command::{
    RepositoryCommand,
    run_checked,
};

/// Import the real Git directory constant.
/// What:
///     `SYSTEM_GIT_DIRECTORY` names the image's installed Git directory.
/// Why:
///     Fixture setup bypasses the wrapper through the same absolute Git path as TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYSTEM_GIT_DIRECTORY = '/usr/bin';
/// ```
use git_policy_cli_e2e::concurrent_repository_fixture::SYSTEM_GIT_DIRECTORY;
use super::repository::{
    base_environment,
    create_layout,
    path_text,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Create a disposable root under the package target directory.
/// Why:
///  Scratch never goes to `/tmp` and every case owns an isolated repository.
pub fn fresh_root(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&base).expect("the test scratch root is made");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base)
        .expect("the fixture scratch root is made");
}

/// What:
///  Spell the real Git program path used by fixture setup and queries.
/// Why:
///  Setup bypasses the wrapper through the image's installed Git path.
pub fn real_git_program() -> PathBuf {
    return Path::new(SYSTEM_GIT_DIRECTORY).join("git");
}

/// What:
///  Replace every occurrence of the disposable root with `<root>`.
/// Why:
///  Captured outputs and errors replace their temporary root the same way.
pub fn normalize_text(
    root: &Path,
    text: &str,
) -> String {
    return text.replace(path_text(root).as_str(), "<root>");
}

/// What:
///  Normalize one text path to the captured shape.
/// Why:
///  Invocation directories and environments carry the disposable root.
pub fn normalize_path(
    root: &Path,
    path: &Path,
) -> String {
    return normalize_text(root, path_text(path).as_str());
}

/// What:
///  Convert short words into owned command arguments.
/// Why:
///  Git command records carry owned argument vectors.
pub fn words(items: &[&str]) -> Vec<String> {
    let mut owned: Vec<String> = Vec::with_capacity(items.len());
    for item in items {
        owned.push((*item).to_owned());
    }
    return owned;
}

/// What:
///  Run one real Git command and require success.
/// Why:
///  Fixture setup and fact reads use the actual Git under test.
pub async fn run_git(
    root: &Path,
    args: &[String],
    cwd: &Path,
) -> String {
    let command: RepositoryCommand = RepositoryCommand {
        program: real_git_program(),
        args: args.to_vec(),
        cwd: cwd.to_path_buf(),
        env: base_environment(root),
    };
    return match run_checked(&DisposableCommandHarness, &command).await {
        Ok(output) => output,
        Err(error) => panic!("fixture git command failed: {error}"),
    };
}

/// What:
///  Initialize one seeded repository with a bare remote.
/// Why:
///  Seed and amend setup expect a main branch upstream at a local bare remote.
pub async fn initialize_repository(
    root: &Path,
    files: &[(String, String)],
) {
    create_layout(root);
    let worktree: PathBuf = root.join("repo");
    let remote: PathBuf = root.join("remote.git");
    let mut bare_args: Vec<String> = words(&[
        "init",
        "--quiet",
        "--bare",
    ]);
    bare_args.push(path_text(&remote));
    let _bare: String = run_git(root, &bare_args, root).await;
    let mut init_args: Vec<String> = words(&[
        "init",
        "--quiet",
        "--initial-branch=main",
    ]);
    init_args.push(path_text(&worktree));
    let _initialized: String = run_git(root, &init_args, root).await;
    let configs: [(&str, &str); 3] = [
        ("user.name", "e2e"),
        ("user.email", "e2e@example.invalid"),
        ("core.autocrlf", "false"),
    ];
    for (key, value) in configs {
        let _configured: String = run_git(
            root,
            &words(&[
                "config",
                key,
                value,
            ]),
            worktree.as_path(),
        )
        .await;
    }
    let mut remote_args: Vec<String> = words(&[
        "remote",
        "add",
        "origin",
    ]);
    remote_args.push(path_text(&remote));
    let _remote: String = run_git(root, &remote_args, worktree.as_path()).await;
    for (path, text) in files {
        let absolute: PathBuf = worktree.join(path);
        if let Some(parent) = absolute.parent() {
            fs::create_dir_all(parent).expect("a fixture file parent is made");
        }
        fs::write(&absolute, text.as_bytes()).expect("a fixture file is written");
    }
    let mut add_args: Vec<String> = words(&[
        "add",
        "--",
    ]);
    for (path, _text) in files {
        add_args.push(path.clone());
    }
    let _added: String = run_git(root, &add_args, worktree.as_path()).await;
    let _committed: String = run_git(
        root,
        &words(&[
            "commit",
            "--quiet",
            "--message",
            "e2e seed",
        ]),
        worktree.as_path(),
    )
    .await;
    let _pushed: String = run_git(
        root,
        &words(&[
            "push",
            "--quiet",
            "--set-upstream",
            "origin",
            "main",
        ]),
        worktree.as_path(),
    )
    .await;
}

/// What:
///  Read one worktree file as text.
/// Why:
///  Captured cases record exact worktree bytes as text.
pub fn worktree_text(
    root: &Path,
    path: &str,
) -> String {
    return fs::read_to_string(root.join("repo").join(path))
        .expect("the fixture worktree file is readable");
}

/// What:
///  Read one committed blob as text.
/// Why:
///  Captured cases verify the exact committed bytes after setup commits.
pub async fn committed_text(
    root: &Path,
    path: &str,
) -> String {
    return run_git(
        root,
        &words(&[
            "show",
            &format!("HEAD:{path}"),
        ]),
        root.join("repo").as_path(),
    )
    .await;
}

/// What:
///  Read one staged index blob as text.
/// Why:
///  Partial staging must leave the exact staged bytes in the index.
pub async fn staged_text(
    root: &Path,
    path: &str,
) -> String {
    return run_git(
        root,
        &words(&[
            "show",
            &format!(":{path}"),
        ]),
        root.join("repo").as_path(),
    )
    .await;
}

/// What:
///  Read the sorted tracked file list of the fixture worktree.
/// Why:
///  Captured cases verify no extra or ignored path joined the commit.
pub async fn tracked_files(root: &Path) -> Vec<String> {
    let output: String = run_git(
        root,
        &words(&[
            "ls-files",
            "-z",
        ]),
        root.join("repo").as_path(),
    )
    .await;
    let mut names: Vec<String> = output
        .split('\0')
        .filter(|entry| return !entry.is_empty())
        .map(str::to_owned)
        .collect();
    names.sort();
    return names;
}

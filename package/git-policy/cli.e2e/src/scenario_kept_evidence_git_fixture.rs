//! What:
//!  Test-only materialization and normalization for the kept-evidence Git fixture.
//! Why:
//!  Captured Git read cases run against a disposable repository whose commit IDs
//!  are mapped to symbolic recipe names during comparison.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture recipe builder for fixtures/scenario-kept-evidence/git_cases.json
//! ```

/// Import the real-Git target record.
/// What:
///     `GitReadTarget` names the repository worktree,
///     executable and complete environment.
/// Why:
///     Materialization builds one target for the recipe commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const target = { worktree, realGit: 'git', realEnv: env };
/// ```
use crate::concurrent_git_read_target::GitReadTarget;

/// Import the recipe types and execution helpers.
/// What:
///     `RepositoryRecipe` is the decoded recipe,
///     `apply_recipe` creates commits and refs and
///     `checked_git` runs one plain Git command through the watched runner.
/// Why:
///     Recipe execution lives in its own module while this file owns the handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { applyRecipe, checkedGit, type RepositoryRecipe } from './git-recipe.ts';
/// ```
use crate::scenario_kept_evidence_git_recipe::{
    RepositoryRecipe,
    apply_recipe,
    checked_git,
};

/// Import the ready repository record and its nested option records.
/// What:
///     `ScenarioRepository` is the live repository type and `RepositoryOptions`,
/// `RepositoryHooks`,
///     `RepositoryWorktree` and `ScenarioService` fill its required fields.
/// Why:
///     The fixture constructs the same repository type workloads receive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
};

/// Import the JSON value type for fixture reading and normalization.
/// What:
///     `Value` carries untyped fixture cases and expected results.
/// Why:
///     Tests resolve symbols and normalize commit IDs before semantic comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture: unknown = JSON.parse(text);
/// ```
use serde_json::Value;

/// Import ordered maps,
/// filesystem helpers and paths.
/// What:
///     `BTreeMap` stores commit maps and environments,
///     `fs` creates directories and writes files,
///     and `Path`/`PathBuf` name disposable fixture paths.
/// Why:
///     The fixture lives under one temporary directory and owns its maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// import { join, dirname } from 'node:path';
/// ```
use std::collections::BTreeMap;
/// What:
///  `fs` is the standard filesystem module,
///  which holds the directory and file write calls the fixture makes,
///  and its sibling `std::io` holds the `io::Result` type they answer.
/// Why:
///  the fixture builder below creates its directories and writes its files through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  `PermissionsExt` is the Unix-only trait that gives `Permissions` its `from_mode` constructor,
///  taking permission bits as a number.
///  Its sibling on the standard type is `Permissions::readonly`,
///  which only answers whether writing is allowed.
/// Why:
///  the fixture builder sets an executable file's mode from a numeric value the captured recipe names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmod(path, 0o755);
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  `Path` is a borrowed filesystem path slice and `PathBuf` is an owned,
///  growable path.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  the fixture handle stores its disposable fixture paths as owned `PathBuf` values
///  and borrows one as `Path` when it joins children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, type Path } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the temporary directory builder and handle.
/// What:
///     `Builder` creates a directory under a stated parent and `TempDir` removes it on drop.
/// Why:
///     Fixture scratch stays under the crate target directory rather than the system temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(crateFolder, 'target', 'scenario-kept-evidence-'))
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///  Read the committed kept-evidence Git fixture document.
/// Why:
///  Tests share one committed oracle for recipe and expected read results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/scenario-kept-evidence/git_cases.json', 'utf8'))
/// ```
pub(crate) fn git_cases_fixture() -> Value {
    // What: Parse the embedded fixture JSON.
    // Why: A malformed committed fixture should fail with a named expectation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str(include_str!(
        "../fixtures/scenario-kept-evidence/git_cases.json"
    ))
    .expect("the kept-evidence Git reference fixture is JSON");
}

/// What:
///  One materialized fixture repository and its symbolic commit map.
/// Why:
///  Cases resolve commit tokens to actual IDs and normalize actual IDs back to tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { repository, worktree, notRepo, env, commits, oidTokens }
/// ```
pub(crate) struct TestRepository {
    /// Temporary directory owning every fixture path.
    _temp: TempDir,
    /// Scenario root directory.
    pub(crate) root: PathBuf,
    /// Main repository worktree.
    pub(crate) worktree: PathBuf,
    /// Plain non-repository directory path.
    pub(crate) not_repo: PathBuf,
    /// Path of the absent Git executable used for start rejection.
    pub(crate) missing_git: PathBuf,
    /// Git common directory of the fixture repository.
    pub(crate) common_dir: PathBuf,
    /// Complete isolated environment.
    pub(crate) env: BTreeMap<String, String>,
    /// Symbolic commit name to actual commit ID.
    pub(crate) commits: BTreeMap<String, String>,
    /// Actual commit ID to `commit:<name>` token.
    pub(crate) oid_tokens: BTreeMap<String, String>,
    /// Ready scenario repository used by live read helpers.
    pub(crate) repository: ScenarioRepository,
}

/// What:
///  Return the fixture scratch parent outside any repository checkout when available.
/// Why:
///  Git discovery from the non-repository case must stop at the filesystem boundary,
///  not reach this worktree's own Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(process.env.HOME, 'temp', 'agent')
/// ```
fn fixture_scratch_base() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        let base: PathBuf = PathBuf::from(home).join("temp").join("agent");
        if fs::create_dir_all(base.as_path()).is_ok() {
            let _permissions: Result<(), std::io::Error> =
                fs::set_permissions(base.as_path(), fs::Permissions::from_mode(0o700));
            return base;
        }
    }
    let fallback: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(fallback.as_path()).expect("the crate target directory is created");
    return fallback;
}

/// What:
///  Build one materialized kept-evidence fixture repository from the committed recipe.
/// Why:
///  Each Git case starts from the same recipe with fresh references and commit times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function materializeGitFixtureRepository(): Promise<TestRepository>
/// ```
pub(crate) async fn materialize_git_fixture_repository() -> TestRepository {
    // What: Load the committed fixture document.
    // Why: The recipe lives in the durable oracle file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = git_cases_fixture();
    // ```
    let fixture: Value = git_cases_fixture();
    // What: Decode the recipe from the fixture document.
    // Why: Typed operations drive the repository setup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recipe = fixture.recipe as RepositoryRecipe;
    // ```
    let recipe: RepositoryRecipe = serde_json::from_value(fixture["recipe"].clone())
        .expect("the kept-evidence Git fixture recipe parses");
    // What: Create the crate build directory and a temporary fixture root under it.
    // Why: Fixture scratch must not use the system temporary directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = join(crateFolder, 'target'); mkdir(base, { recursive: true });
    // const temp = await mkdtemp(join(base, 'scenario-kept-evidence-'));
    // ```
    let base: PathBuf = fixture_scratch_base();
    let temp: TempDir = Builder::new()
        .prefix("scenario-kept-evidence-")
        .tempdir_in(base.as_path())
        .expect("the fixture root is created under the fixture scratch base");
    // What: Record the fixture root and create its isolated home,
    //  runtime and non-repository directories.
    // Why: Git commands receive isolated configuration and the non-repository case needs a plain folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = temp.path();
    // await mkdir(join(root, 'home')); await mkdir(join(root, 'runtime')); await mkdir(join(root, 'not-repo'));
    // ```
    let root: PathBuf = temp.path().to_path_buf();
    let home: PathBuf = root.join("home");
    let runtime: PathBuf = root.join("runtime");
    let not_repo: PathBuf = root.join("not-repo");
    fs::create_dir_all(home.join(".config")).expect("the fixture home is created");
    fs::create_dir_all(runtime.as_path()).expect("the fixture runtime directory is created");
    fs::create_dir_all(not_repo.as_path())
        .expect("the fixture non-repository directory is created");
    // What: Build the complete environment with no session bus entry.
    // Why: Git must not see host Git configuration or session addresses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { HOME, XDG_CONFIG_HOME, XDG_RUNTIME_DIR, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: FIXTURE_GLOBAL_CONFIG, LANG: 'C', LC_ALL: 'C', PATH };
    // ```
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    env.insert(String::from("HOME"), home.to_string_lossy().into_owned());
    env.insert(
        String::from("XDG_CONFIG_HOME"),
        home.join(".config").to_string_lossy().into_owned(),
    );
    env.insert(
        String::from("XDG_RUNTIME_DIR"),
        runtime.to_string_lossy().into_owned(),
    );
    env.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
    env.insert(
        String::from("GIT_CONFIG_GLOBAL"),
        String::from(crate::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG),
    );
    env.insert(String::from("LANG"), String::from("C"));
    env.insert(String::from("LC_ALL"), String::from("C"));
    env.insert(
        String::from("PATH"),
        String::from("/usr/local/bin:/usr/bin:/bin"),
    );
    // What: Build the repository path and the target used for recipe commands.
    // Why: Every command runs plain `git` in the fixture worktree with the isolated environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = join(root, 'repo');
    // const target = { worktree, realGit: 'git', realEnv: env };
    // ```
    let worktree: PathBuf = root.join("repo");
    let target: GitReadTarget = GitReadTarget {
        worktree: worktree.clone(),
        real_git: PathBuf::from("git"),
        real_env: env.clone(),
    };
    // What: Initialize the main repository with its initial branch.
    // Why: Later recipe operations commit and branch from this repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await git(['init', '-q', '--initial-branch=main', worktree], root);
    // ```
    let worktree_text: String = worktree.to_string_lossy().into_owned();
    let _init_output: String = checked_git(
        &target,
        &[
            "init",
            "-q",
            "--initial-branch=main",
            worktree_text.as_str(),
        ],
        root.as_path(),
    )
    .await;
    // What: Execute the decoded recipe operations and collect commit maps.
    // Why: The handle needs the named commits and symbolic tokens for later cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { commits, oidTokens } = await applyRecipe(target, worktree, recipe);
    // ```
    let (commits, oid_tokens): (BTreeMap<String, String>, BTreeMap<String, String>) =
        apply_recipe(&target, worktree.as_path(), recipe).await;
    // What: Build the ready scenario repository record over the materialized paths.
    // Why: The live read helpers read the scenario repository type in this crate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository: ScenarioRepository = { root, worktree, commonDir, ... };
    // ```
    let common_dir: PathBuf = worktree.join(".git");
    let repository: ScenarioRepository = ScenarioRepository {
        root: root.clone(),
        worktree: worktree.clone(),
        common_dir: common_dir.clone(),
        git_dir: common_dir,
        remote: root.join("remote.git"),
        branch: String::from("main"),
        real_git: PathBuf::from("git"),
        marker_dir: root.join("markers"),
        log_dir: root.join("logs"),
        editor_program: root.join("editor"),
        scripted_editor_program: root.join("scripted-editor"),
        service: ScenarioService {
            runtime,
        },
        wrapper_env: env.clone(),
        real_env: env.clone(),
        options: RepositoryOptions {
            worktree: RepositoryWorktree::Main,
            hooks: RepositoryHooks::None,
            hook_events: Vec::new(),
            hook_mode: None,
            signing: false,
            editor_trailer: None,
            after_commit_records: None,
            seed_files: Vec::new(),
        },
    };
    // What: Build the absent executable path before the root moves into the handle.
    // Why: The fixture keeps the root path and the missing executable path as separate fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const missingGit = join(root, 'missing-git');
    // ```
    let missing_git: PathBuf = root.join("missing-git");
    // What: Return the handle with the temporary directory kept alive.
    // Why: Dropping the handle removes every fixture path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { _temp: temp, root, worktree, notRepo, env, commits, oidTokens, repository };
    // ```
    return TestRepository {
        _temp: temp,
        root,
        worktree,
        not_repo,
        missing_git,
        common_dir: repository.common_dir.clone(),
        env,
        commits,
        oid_tokens,
        repository,
    };
}

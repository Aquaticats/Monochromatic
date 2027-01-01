//! What:
//!  Test-only materialization of the scenario expectation repository recipes.
//! Why:
//!  Each captured case runs real Git commands in an isolated disposable repository,
//!  then compares exact bytes,
//!  commits and error text through the expectation boundary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // disposable repository builder for fixtures/scenario-expectations/scenario-expectations.json
//! ```

/// Import the sibling fixture record types.
/// What:
///     `FixtureCase`,
///     `FixtureOperation` and `FixtureRepository` describe one case recipe.
/// Why:
///     Materialization reads the same captured operations the TypeScript capture used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FixtureCase } from './scenario-expectations-fixture.ts';
/// ```
use super::test_fixture::{
    FixtureCase,
    FixtureOperation,
    FixtureRepository,
};

/// Import real-Git checked command helpers and the target record.
/// What:
///     `checked_stdout` runs Git through the shared watched runner,
///     and `GitReadTarget` carries the worktree,
///     executable and complete environment.
/// Why:
///     Recipe setup uses the same command boundary as the reads under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture.ts';
/// ```
use crate::concurrent_git_read_target::{
    GitReadTarget,
    WatchedRealGitRunner,
    checked_stdout,
};

/// Import live repository records needed by the public expectation entry.
/// What:
///     `ScenarioRepository as LiveScenarioRepository`,
///     `RepositoryOptions`,
///     `RepositoryWorktree`,
///     `RepositoryHooks` and `ScenarioService` build the live record.
/// Why:
///     The fixture calls the same public entry workloads call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository as LiveScenarioRepository,
    ScenarioService,
};

/// Import the shared JavaScript whitespace trimmer.
/// What:
///     `trim_javascript_whitespace` trims `rev-parse HEAD` output as TypeScript does.
/// Why:
///     Commit object names are stored without Git's trailing newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output.trim()
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// Import ordered maps,
/// filesystem calls,
/// path types,
/// the temporary directory builder and Git executable path constant.
/// What:
///     `BTreeMap` maps recipe commit names to object IDs,
///     `fs` writes fixture files,
///     `Path`/`PathBuf` name disposable locations,
///     `Builder`/`TempDir` own and remove the disposable root,
///     and `REAL_GIT` is the absolute Git executable.
/// Why:
///     Every fixture runs under one temporary directory with an isolated complete environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile, rm } from 'node:fs/promises';
/// import { mkdtempDisposable } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::collections::BTreeMap;
/// What:
///  `fs` is the standard filesystem module,
///  which holds the directory,
///  write and remove calls the fixture makes.
///  Its sibling `std::io` holds the `io::Result` type they answer.
/// Why:
///  the fixture repository builder below creates its folders and files through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile, rm } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  `Path` is a borrowed filesystem path slice and `PathBuf` is an owned,
///  growable path.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  the builder below takes the fixture root as a borrowed path and stores the paths it made as owned ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, type Path } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Builder` builds a temporary folder with options such as its prefix,
///  and `TempDir` deletes that folder when its value is dropped.
///  Its sibling `tempfile::tempdir_in` is the one-call form used elsewhere in this crate.
/// Why:
///  the fixture repository builder below asks for a prefix and keeps the returned
///  temporary directory so the repository lives for one case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(dir, 'prefix-'))
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// The absolute real Git executable used by the captured fixtures.
/// What:
///     `/usr/bin/git` is the system Git path the capture ran.
/// Why:
///     The fixture error messages name this exact command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REAL_GIT = '/usr/bin/git';
/// ```
const REAL_GIT: &str = "/usr/bin/git";

/// What:
///  One materialized disposable scenario repository.
/// Why:
///  Tests keep the live repository and commit symbol map for one captured case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { temporary, caseRoot, live, commits }
/// ```
pub(crate) struct MaterializedScenario {
    /// Temporary directory that removes the whole case when dropped.
    _temporary: TempDir,
    /// Disposable case root directory.
    case_root: PathBuf,
    /// Live scenario repository passed to the public expectation entry.
    pub(crate) live: LiveScenarioRepository,
    /// Recipe commit name to materialized object ID.
    commits: BTreeMap<String, String>,
}

/// Return a scratch parent outside the repository checkout.
/// What:
///     The parent sits under the user's temporary scratch tree when available.
/// Why:
///     Git discovery for the not-a-repository case must not reach this checkout's `.git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(process.env.HOME, 'temp', 'agent')
/// ```
fn scratch_base() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        let base: PathBuf = PathBuf::from(home).join("temp").join("agent");
        if fs::create_dir_all(base.as_path()).is_ok() {
            return base;
        }
    }
    let fallback: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("scenario-expectations-fixtures");
    fs::create_dir_all(fallback.as_path()).expect("fallback fixture directory is created");
    return fallback;
}

/// Run one recipe Git command that must exit zero and return standard output text.
/// What:
///     `run_git` converts a short word list into owned arguments and awaits checked Git.
/// Why:
///     Recipe setup stops with the Git error if a command fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runChecked({ command: '/usr/bin/git', args, cwd, env });
/// ```
async fn run_git(
    target: &GitReadTarget,
    cwd: &Path,
    words: &[&str],
) -> String {
    let mut args: Vec<String> = Vec::with_capacity(words.len());
    for word in words {
        args.push((*word).to_owned());
    }
    return checked_stdout(&WatchedRealGitRunner, target, args.as_slice(), cwd)
        .await
        .expect("fixture Git command succeeds");
}

/// Resolve one recipe commit symbol to its materialized object ID.
/// What:
///     `commit:<name>` looks up the map and any other text stays literal.
/// Why:
///     Inputs name commits symbolically because capture timestamps vary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symbol.startsWith('commit:') ? commits.get(symbol.slice(7)) : symbol
/// ```
fn resolve_symbol(
    symbol: &str,
    commits: &BTreeMap<String, String>,
) -> String {
    let Some(name) = symbol.strip_prefix("commit:") else {
        return symbol.to_owned();
    };
    return match commits.get(name) {
        Some(oid) => oid.clone(),
        None => panic!("unknown fixture commit symbol {symbol}"),
    };
}

/// Read the current commit ID after a recipe commit or merge.
/// What:
///     The helper trims `rev-parse HEAD` whitespace with JavaScript rules.
/// Why:
///     The map stores exact object ID text without a newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await realGit(['rev-parse', 'HEAD'])).trim()
/// ```
async fn current_commit(
    target: &GitReadTarget,
    cwd: &Path,
) -> String {
    let output: String = run_git(target, cwd, &["rev-parse", "HEAD"]).await;
    return String::from(trim_javascript_whitespace(output.as_str()));
}

/// Build one disposable repository from a captured case recipe.
/// What:
///     `materialize_scenario` creates an isolated root and environment,
///     replays the recipe's Git operations and returns the live repository record.
/// Why:
///     Every fixture case runs against real Git in a throwaway folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temporary = await mkdtempDisposable(join(scratchBase(), `scenario-expectations-${name}-`));
/// ```
pub(crate) async fn materialize_scenario(definition: &FixtureCase) -> MaterializedScenario {
    let base: PathBuf = scratch_base();
    let prefix: String = format!("scenario-expectations-{}-", definition.name);
    let temporary: TempDir = Builder::new()
        .prefix(prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("the fixture temporary directory is created");
    let case_root: PathBuf = temporary.path().to_path_buf();
    let worktree_name: &str = match &definition.repository {
        FixtureRepository::Git {
            ..
        } => "repo",
        FixtureRepository::Plain => "plain",
    };
    let worktree: PathBuf = case_root.join(worktree_name);
    fs::create_dir_all(worktree.as_path()).expect("the fixture worktree is created");
    let home: PathBuf = case_root.join("home");
    fs::create_dir_all(home.as_path()).expect("the fixture home is created");
    let home_text: String = home.to_string_lossy().into_owned();
    let xdg_config_text: String = home.join(".config").to_string_lossy().into_owned();
    let runtime_text: String = case_root.join("runtime").to_string_lossy().into_owned();
    let mut env: BTreeMap<String, String> = BTreeMap::new();
    env.insert(String::from("HOME"), home_text);
    env.insert(String::from("XDG_CONFIG_HOME"), xdg_config_text);
    env.insert(String::from("XDG_RUNTIME_DIR"), runtime_text);
    env.insert(String::from("GIT_CONFIG_NOSYSTEM"), String::from("1"));
    env.insert(
        String::from("GIT_CONFIG_GLOBAL"),
        String::from(crate::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG),
    );
    env.insert(String::from("LANG"), String::from("C"));
    env.insert(String::from("LC_ALL"), String::from("C"));
    env.insert(String::from("PATH"), String::from("/usr/bin:/bin"));
    let target: GitReadTarget = GitReadTarget {
        worktree: worktree.clone(),
        real_git: PathBuf::from(REAL_GIT),
        real_env: env.clone(),
    };
    let mut commits: BTreeMap<String, String> = BTreeMap::new();
    if let FixtureRepository::Git {
        default_branch,
        operations,
    } = &definition.repository
    {
        run_git(
            &target,
            worktree.as_path(),
            &["init", "-b", default_branch.as_str()],
        )
        .await;
        let config_entries: [(&str, &str); 4] = [
            ("user.name", "e2e"),
            ("user.email", "e2e@example.invalid"),
            ("commit.gpgsign", "false"),
            ("core.autocrlf", "false"),
        ];
        for (key, value) in config_entries {
            run_git(&target, worktree.as_path(), &["config", key, value]).await;
        }
        for operation in operations {
            match operation {
                FixtureOperation::Write {
                    path,
                    bytes,
                } => {
                    let destination: PathBuf = worktree.join(path.as_str());
                    if let Some(parent) = destination.parent() {
                        fs::create_dir_all(parent).expect("the fixture path parent is created");
                    }
                    fs::write(destination.as_path(), bytes).expect("the fixture file is written");
                }
                FixtureOperation::Delete {
                    path,
                } => {
                    fs::remove_file(worktree.join(path.as_str()))
                        .expect("the fixture file is removed");
                }
                FixtureOperation::Commit {
                    name,
                    message,
                    allow_empty,
                } => {
                    run_git(&target, worktree.as_path(), &["add", "-A"]).await;
                    let mut commit_words: Vec<&str> = vec!["commit"];
                    if *allow_empty {
                        commit_words.push("--allow-empty");
                    }
                    commit_words.push("-m");
                    commit_words.push(message.as_str());
                    run_git(&target, worktree.as_path(), commit_words.as_slice()).await;
                    let oid: String = current_commit(&target, worktree.as_path()).await;
                    commits.insert(name.clone(), oid);
                }
                FixtureOperation::Branch {
                    name,
                    reference,
                } => {
                    let mut branch_words: Vec<&str> = vec!["branch", name.as_str()];
                    // What: Resolve an optional symbolic branch start point.
                    // Why: A branch without a ref starts at the current commit.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const resolved = reference === undefined ? undefined : resolveCommit(reference);
                    // ```
                    let resolved: Option<String> = reference
                        .as_ref()
                        .map(|symbol| return resolve_symbol(symbol.as_str(), &commits));
                    if let Some(reference_oid) = resolved.as_deref() {
                        branch_words.push(reference_oid);
                    }
                    run_git(&target, worktree.as_path(), branch_words.as_slice()).await;
                }
                FixtureOperation::Checkout {
                    branch,
                } => {
                    run_git(
                        &target,
                        worktree.as_path(),
                        &["checkout", "--quiet", branch.as_str()],
                    )
                    .await;
                }
                FixtureOperation::CheckoutOrphan {
                    branch,
                } => {
                    run_git(
                        &target,
                        worktree.as_path(),
                        &["checkout", "--quiet", "--orphan", branch.as_str()],
                    )
                    .await;
                }
                FixtureOperation::Merge {
                    name,
                    branch,
                    message,
                } => {
                    run_git(
                        &target,
                        worktree.as_path(),
                        &[
                            "merge",
                            "--no-ff",
                            "--no-edit",
                            "-m",
                            message.as_str(),
                            branch.as_str(),
                        ],
                    )
                    .await;
                    let oid: String = current_commit(&target, worktree.as_path()).await;
                    commits.insert(name.clone(), oid);
                }
            }
        }
    }
    let git_dir: PathBuf = worktree.join(".git");
    let service: ScenarioService = ScenarioService {
        runtime: case_root.join("runtime"),
    };
    let options: RepositoryOptions = RepositoryOptions {
        worktree: RepositoryWorktree::Main,
        hooks: RepositoryHooks::None,
        hook_events: Vec::new(),
        hook_mode: None,
        signing: false,
        editor_trailer: None,
        after_commit_records: None,
        seed_files: Vec::new(),
    };
    let live: LiveScenarioRepository = LiveScenarioRepository {
        root: case_root.clone(),
        worktree,
        common_dir: git_dir.clone(),
        git_dir,
        remote: case_root.join("remote.git"),
        branch: String::from("main"),
        real_git: PathBuf::from(REAL_GIT),
        marker_dir: case_root.join("markers"),
        log_dir: case_root.join("logs"),
        editor_program: case_root.join("editor"),
        scripted_editor_program: case_root.join("scripted-editor"),
        service,
        wrapper_env: env.clone(),
        real_env: env,
        options,
    };
    return MaterializedScenario {
        _temporary: temporary,
        case_root,
        live,
        commits,
    };
}

/// Methods that resolve fixture symbols and normalize actual output text.
impl MaterializedScenario {
    /// What:
    ///  Resolve one commit symbol or literal from the fixture input.
    /// Why:
    ///  Requested base and head-before fields use symbolic commit names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resolveCommit(symbol)
    /// ```
    pub(crate) fn resolve_commit(
        &self,
        symbol: &str,
    ) -> String {
        return resolve_symbol(symbol, &self.commits);
    }

    /// What:
    ///  Replace actual commit IDs and the disposable root with fixture placeholders.
    /// Why:
    ///  Captured details and errors name symbolic commits and `<caseRoot>` paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text.replaceAll(caseRoot, '<caseRoot>').replaceAll(oid, `commit:${name}`)
    /// ```
    pub(crate) fn normalize_text(
        &self,
        text: &str,
    ) -> String {
        let case_root_text: String = self.case_root.to_string_lossy().into_owned();
        let mut result: String = String::from(text);
        result = result.replace(case_root_text.as_str(), "<caseRoot>");
        for (name, oid) in &self.commits {
            let token: String = format!("commit:{name}");
            result = result.replace(oid.as_str(), token.as_str());
        }
        return result;
    }
}

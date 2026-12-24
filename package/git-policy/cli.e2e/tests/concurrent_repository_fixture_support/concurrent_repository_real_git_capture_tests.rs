//! What:
//!  Captured-case controls for real Git commands and sequential configuration writes.
//! Why:
//!  The TypeScript fixture pins real Git stdout,
//!  failure messages and config row order,
//!  including rejected invalid keys.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compare realGit and configure with fixtures/concurrent-repository/real_git.json
//! ```

/// Import the disposable command harness.
/// What:
///     `DisposableCommandHarness` implements the production command runner trait.
/// Why:
///     Real Git commands run through the same exact-command boundary as production setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DisposableCommandHarness } from './disposable-command-harness.ts';
/// ```
use super::concurrent_repository_command_harness::DisposableCommandHarness;

/// Import fixture readers and path normalization.
/// What:
///     These helpers load the real Git document,
///     read named cases and normalize root paths.
/// Why:
///     Every captured accepted and rejected command answer is compared directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGitDocument, caseNamed, normalizeText } from './fixture-documents.ts';
/// ```
use super::concurrent_repository_fixture_documents::{
    cases_of,
    fresh_fixture_root,
    normalize_text,
    real_git_document,
    string_list,
};

/// Import the production command record and checked helper for setup and queries.
/// What:
///     `RepositoryCommand` is one exact child command and `run_checked` returns stdout or failure.
/// Why:
///     Initialisation and the config-list query are raw exact Git commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runChecked } from './process-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_command::{
    RepositoryCommand,
    run_checked,
};

/// Import the production repository path text helper.
/// What:
///     `path_text` spells a PathBuf as the string passed to commands and environments.
/// Why:
///     Command arguments and environment entries are strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(path)
/// ```
use git_policy_cli_e2e::concurrent_repository_model::path_text;

/// Import production real-Git execution and configuration helpers.
/// What:
///     `RealGitTarget`,
/// `configure`,
/// `git_arguments` and `real_git` are the behavior under test.
/// Why:
///     The captured cases exercise these exact public functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configure, realGit } from './real-git-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_real_git::{
    RealGitTarget,
    configure,
    git_arguments,
    real_git,
};

/// Import the system Git path constant.
/// What:
///     `SYSTEM_GIT_DIRECTORY` is the image directory holding the suite Git executable.
/// Why:
///     The captured error messages name `/usr/bin/git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYSTEM_GIT_DIRECTORY = '/usr/bin';
/// ```
use git_policy_cli_e2e::concurrent_repository_fixture::SYSTEM_GIT_DIRECTORY;
use git_policy_cli_e2e::git_not_a_repository_sentence::normalize_git_not_a_repository_sentence;

/// Import the sorted environment map type.
/// What:
///     `BTreeMap` holds the complete captured environment,
///     with `HashMap` and `Vec` as siblings.
/// Why:
///     Real Git receives only this disposable environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realEnv: Record<string, string> = { ... };
/// ```
use std::collections::BTreeMap;

/// Import filesystem helpers for disposable home and repository directories.
/// What:
///     `std::fs` creates the fixture root's home and repo folders.
/// Why:
///     Git initialises only inside the disposable directory tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(join(root, 'repo'), { recursive: true });
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows the fixture root and `PathBuf` owns the Git executable path.
/// Why:
///     The test target builds paths from the fixture root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the JSON value type for captured case rows.
/// What:
///     `Value` reads expected result strings and error messages.
/// Why:
///     The fixture is compared through parsed JSON rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cases = JSON.parse(text).cases;
/// ```
use serde_json::Value;

/// What:
///  Compare real Git success,
///  failure and configure rows with the captured fixture.
/// Why:
///  Real Git command behavior and config write ordering must match the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const case of cases) { ... }
/// ```
#[tokio::test]
async fn real_git_and_configure_match_every_captured_case() {
    let document: Value = real_git_document();
    let cases: &Vec<Value> = cases_of(&document);
    let fixture_root = fresh_fixture_root();
    let root: &Path = fixture_root.root.as_path();
    let home: PathBuf = root.join("home");
    let repo: PathBuf = root.join("repo");
    fs::create_dir_all(&home).expect("the fixture home directory is made");
    fs::create_dir_all(&repo).expect("the fixture repository directory is made");
    // What: build the disposable environment the capture gave real Git.
    // Why:  no host account or system config may affect Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realEnv = { HOME: join(root, 'home'), XDG_CONFIG_HOME: join(root, 'home/.config'), GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: FIXTURE_GLOBAL_CONFIG, LANG: 'C', LC_ALL: 'C', PATH: '/usr/bin:/usr/local/bin:/bin' };
    // ```
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert("HOME".to_owned(), path_text(&home));
    environment.insert(
        "XDG_CONFIG_HOME".to_owned(),
        path_text(&home.join(".config")),
    );
    environment.insert("GIT_CONFIG_NOSYSTEM".to_owned(), "1".to_owned());
    environment.insert("GIT_CONFIG_GLOBAL".to_owned(), git_policy_cli_e2e::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG.to_owned());
    environment.insert("LANG".to_owned(), "C".to_owned());
    environment.insert("LC_ALL".to_owned(), "C".to_owned());
    environment.insert(
        "PATH".to_owned(),
        format!("{SYSTEM_GIT_DIRECTORY}:/usr/local/bin:/bin"),
    );
    // What: form the absolute Git executable path used by the captured target.
    // Why:  error messages print this exact program path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const git = join('/usr/bin', 'git');
    // ```
    let git: PathBuf = Path::new(SYSTEM_GIT_DIRECTORY).join("git");
    let harness: DisposableCommandHarness = DisposableCommandHarness;
    // What: initialise the disposable repository at the captured branch.
    // Why:  every later query runs in this fresh repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await requireGit(['init', '--quiet', '--initial-branch=main', join(root, 'repo')], root, realEnv);
    // ```
    let repo_text: String = path_text(&repo);
    let init_args: Vec<String> = git_arguments(&[
        "init",
        "--quiet",
        "--initial-branch=main",
        &repo_text,
    ]);
    let init_command: RepositoryCommand = RepositoryCommand {
        program: git.clone(),
        args: init_args,
        cwd: root.to_path_buf(),
        env: environment.clone(),
    };
    let _initialized: String = run_checked(&harness, &init_command)
        .await
        .expect("the disposable repository initialises");
    let target: RealGitTarget<'_> = RealGitTarget {
        real_git: git.as_path(),
        real_env: &environment,
        worktree: repo.as_path(),
    };
    for case in cases {
        let name: &str = case["name"].as_str().expect("a case has a name");
        match name {
            "stdout-is-returned" => {
                let answer: String = real_git(
                    &harness,
                    &target,
                    &git_arguments(&["rev-parse", "--is-inside-work-tree"]),
                    None,
                )
                .await
                .expect("a successful Git query returns stdout");
                assert_eq!(
                    Value::String(answer),
                    case["result"],
                    "stdout-is-returned matches the capture"
                );
            }
            "cwd-override" => {
                let error: String = real_git(
                    &harness,
                    &target,
                    &git_arguments(&["rev-parse", "--show-toplevel"]),
                    Some(home.as_path()),
                )
                .await
                .expect_err("a non-repository working directory is rejected");
                assert_eq!(
                    normalize_git_not_a_repository_sentence(normalize_text(&error, root).as_str()),
                    normalize_git_not_a_repository_sentence(
                        case["error"]["message"]
                            .as_str()
                            .expect("captured cwd error message")
                    ),
                    "cwd-override matches the capture"
                );
            }
            "nonzero-exit-is-rejected" => {
                let error: String = real_git(
                    &harness,
                    &target,
                    &git_arguments(&["rev-parse", "--verify", "refs/heads/missing"]),
                    None,
                )
                .await
                .expect_err("a non-zero Git exit is rejected");
                assert_eq!(
                    normalize_git_not_a_repository_sentence(normalize_text(&error, root).as_str()),
                    normalize_git_not_a_repository_sentence(
                        case["error"]["message"]
                            .as_str()
                            .expect("captured nonzero error message")
                    ),
                    "nonzero-exit-is-rejected matches the capture"
                );
            }
            "configure-writes-sequential-pairs" => {
                let entries: Vec<(String, String)> = vec![
                    ("user.name".to_owned(), "e2e".to_owned()),
                    (
                        "user.signingKey".to_owned(),
                        "/tmp/fake key.pub".to_owned(),
                    ),
                    ("core.autocrlf".to_owned(), "false".to_owned()),
                ];
                configure(&harness, &target, &entries)
                    .await
                    .expect("sequential configure writes succeed");
                let query: RepositoryCommand = RepositoryCommand {
                    program: git.clone(),
                    args: git_arguments(&["config", "--local", "--list"]),
                    cwd: repo.clone(),
                    env: environment.clone(),
                };
                let listed: String = run_checked(&harness, &query)
                    .await
                    .expect("the local config list query succeeds");
                let rows: Vec<String> = listed
                    .lines()
                    .filter(|line| return !line.is_empty())
                    .map(|line| return normalize_text(line, root))
                    .collect();
                assert_eq!(
                    rows,
                    string_list(&case["result"]),
                    "configure-writes-sequential-pairs matches the capture"
                );
            }
            "configure-invalid-key-is-rejected" => {
                let entries: Vec<(String, String)> =
                    vec![("bad key".to_owned(), "value".to_owned())];
                let error: String = configure(&harness, &target, &entries)
                    .await
                    .expect_err("an invalid config key is rejected");
                assert_eq!(
                    normalize_git_not_a_repository_sentence(normalize_text(&error, root).as_str()),
                    normalize_git_not_a_repository_sentence(
                        case["error"]["message"]
                            .as_str()
                            .expect("captured invalid key message")
                    ),
                    "configure-invalid-key-is-rejected matches the capture"
                );
            }
            other => panic!("unexpected captured real Git case {other}"),
        }
    }
    assert!(!cases.is_empty(), "the captured real Git cases ran");
}

//! What:
//!  Fresh disposable scenario repositories for one concurrent scenario:
//!  a local bare remote,
//!  a repository with an upstream,
//!  optionally a linked worktree,
//!  hooks and SSH signing.
//! Why:
//!  The TypeScript `repository-fixture.ts` assembles those pieces and returns
//!  one ready repository handle with wrapper and real environments.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { createScenarioRepository, WRAPPER_BIN } from './repository-fixture.ts';
//! ```

/// Import the sorted environment map.
/// What:
///     `BTreeMap` stores environment names and values in sorted order,
///     with `HashMap` and `Vec` as siblings.
/// Why:
///     Both complete environments are carried as stable maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = Record<string, string>;
/// ```
use std::collections::BTreeMap;

/// Import the filesystem helper that makes scenario directories.
/// What:
///     `std::fs` creates the disposable directory tree before Git writes into it.
/// Why:
///     Git expects the scenario root and main worktree directories to exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a scenario root and `PathBuf` owns each computed directory.
/// Why:
///     Creation reads a borrowed root and stores owned paths in the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the existing helper-program installer and its typed records.
/// What:
///     `HelperProgramSources` names the three built helper executables,
///     `InstalledPrograms` holds their installed paths and `install_programs` copies them with executable mode.
/// Why:
///     The scenario tools directory gets the Rust native hook and editor programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installPrograms } from './hook-program-fixture.ts';
/// ```
use crate::commit_helper_hook_program::{
    HelperProgramSources,
    InstalledPrograms,
    install_programs,
};

/// Import the injectable command runner trait and real-Git helper.
/// What:
///     `RepositoryCommandRunner` runs exact commands and `RealGitTarget`,
///     `git_arguments` and `real_git` issue bootstrap Git calls.
/// Why:
///     Creation runs real Git through the injected runner for both repository shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './real-git-fixture.ts';
/// ```
use crate::concurrent_repository_command::RepositoryCommandRunner;
/// What:
///  `RealGitTarget` is the real Git executable,
///  its environment and its working folder as one borrowed record,
///  `real_git` resolves the real Git executable,
///  and `git_arguments` builds the shared argument words for one Git call.
///  Its sibling `RepositoryCommandRunner` above runs the injected repository commands.
/// Why:
///  the fixture creation below builds a `RealGitTarget` for its bootstrap commits,
///  so setup runs real Git outside the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type RealGitTarget, gitArguments, realGit } from './concurrent-repository-real-git.ts';
/// ```
use crate::concurrent_repository_real_git::{
    RealGitTarget,
    git_arguments,
    real_git,
};

/// Import the repository model and the path-text helper.
/// What:
///     `RepositoryOptions`,
/// `ScenarioRepository`,
/// `ScenarioService` and `ScenarioServiceBinding` describe creation's inputs and answer.
/// Why:
///     Creation turns options and service metadata into the public repository record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions, ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryOptions,
    RepositoryWorktree,
    ScenarioRepository,
    ScenarioService,
    ScenarioServiceBinding,
    path_text,
};

/// Import the seeded-repository and extras setup steps.
/// What:
///     `create_seeded_repository` creates the seed commit and `install_extras` adds signing and config hooks.
/// Why:
///     Repository creation composes those setup steps around the worktree shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSeededRepository, installExtras } from './repository-setup-fixture.ts';
/// ```
use crate::concurrent_repository_setup::{
    create_seeded_repository,
    install_extras,
};

/// Import the wrapper kind directory constant.
/// What:
///     `WRAPPER_NATIVE_BIN_DIRECTORY` is the path directory put first on PATH.
/// Why:
///     The repository environment must place the native wrapper before real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WRAPPER_BINS, WRAPPER_KIND } from './wrapper-selection-fixture.ts';
/// ```
use crate::concurrent_repository_wrapper_selection::WRAPPER_NATIVE_BIN_DIRECTORY;

/// What:
///  Directory whose `git` shadows real Git for wrapper runs.
/// Why:
///  Scenario commands resolve `git` from this first PATH entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const WRAPPER_BIN = WRAPPER_BINS[WRAPPER_KIND];
/// ```
pub const WRAPPER_BIN: &str = WRAPPER_NATIVE_BIN_DIRECTORY;

/// What:
///  System directories after the selected Git.
/// Why:
///  Both real and wrapper environments append this exact path tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYSTEM_PATH = '/usr/local/bin:/usr/bin:/bin';
/// ```
pub const SYSTEM_PATH: &str = "/usr/local/bin:/usr/bin:/bin";

/// What:
///  Directory of the image's installed Git,
///  the only Git the suite runs.
/// Why:
///  Setup runs real Git by absolute path under this directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYSTEM_GIT_DIRECTORY = '/usr/bin';
/// ```
pub const SYSTEM_GIT_DIRECTORY: &str = "/usr/bin";

/// What:
///  Create the directories every scenario root starts with.
/// Why:
///  Git needs the root and main worktree directories before `git init`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all(Object.values(directories).map((directory) => mkdir(directory, { recursive: true })));
/// ```
fn create_scenario_directories(
    home: &Path,
    markers: &Path,
    logs: &Path,
    tools: &Path,
    main: &Path,
) -> Result<(), String> {
    for directory in [home, markers, logs, tools, main] {
        fs::create_dir_all(directory).map_err(|error| return error.to_string())?;
    }
    return Ok(());
}

/// What:
///  Create the scenario repository from options,
///  service metadata,
///  a service binder and helper program sources.
/// Why:
///  One call produces the ready repository handle used by a scenario workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await createScenarioRepository({ root, options, service });
/// ```
pub async fn create_scenario_repository<R, S>(
    runner: &R,
    root: &Path,
    options: RepositoryOptions,
    service: ScenarioService,
    binder: &S,
    helper_sources: &HelperProgramSources,
) -> Result<ScenarioRepository, String>
where
    R: RepositoryCommandRunner + ?Sized,
    S: ScenarioServiceBinding + ?Sized,
{
    // What: compute every scenario directory under the borrowed root.
    // Why:  setup and the returned handle use the same directory names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = join(root, 'home'); const markers = join(root, 'markers'); ...
    // ```
    let home: PathBuf = root.join("home");
    let markers: PathBuf = root.join("markers");
    let logs: PathBuf = root.join("logs");
    let tools: PathBuf = root.join("tools");
    let main: PathBuf = root.join("repo");
    create_scenario_directories(&home, &markers, &logs, &tools, &main)?;
    // What: build the environment shared by wrapper and real-Git runs.
    // Why:  both environments isolate HOME,
    //       locale and marker/log directories from the host.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseEnv = { HOME: home, XDG_CONFIG_HOME: join(home, '.config'), GIT_CONFIG_NOSYSTEM: '1', LANG: 'C', LC_ALL: 'C', E2E_MARKER_DIR: markers, E2E_LOG_DIR: logs, ...(hookMode ? { E2E_HOOK_MODE: hookMode } : {}) };
    // ```
    let mut base_env: BTreeMap<String, String> = BTreeMap::new();
    base_env.insert("HOME".to_owned(), path_text(&home));
    base_env.insert(
        "XDG_CONFIG_HOME".to_owned(),
        path_text(&home.join(".config")),
    );
    base_env.insert("GIT_CONFIG_NOSYSTEM".to_owned(), "1".to_owned());
    base_env.insert("LANG".to_owned(), "C".to_owned());
    base_env.insert("LC_ALL".to_owned(), "C".to_owned());
    base_env.insert("E2E_MARKER_DIR".to_owned(), path_text(&markers));
    base_env.insert("E2E_LOG_DIR".to_owned(), path_text(&logs));
    if let Some(hook_mode) = options.hook_mode {
        base_env.insert(
            "E2E_HOOK_MODE".to_owned(),
            hook_mode.as_str().to_owned(),
        );
    }
    // What: form the real-Git environment by adding the system PATH.
    // Why:  fixture Git runs must bypass the wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const realEnv = { ...baseEnv, PATH: `${gitBin}:${SYSTEM_PATH}` };
    // ```
    let mut real_env: BTreeMap<String, String> = base_env.clone();
    real_env.insert(
        "PATH".to_owned(),
        format!("{SYSTEM_GIT_DIRECTORY}:{SYSTEM_PATH}"),
    );
    // What: form the absolute real Git path for bootstrap and observation.
    // Why:  the TypeScript module uses `/usr/bin/git` directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bootstrap = { realGit: join('/usr/bin', 'git'), realEnv, worktree: main };
    // ```
    let real_git_path: PathBuf = Path::new(SYSTEM_GIT_DIRECTORY).join("git");
    let bootstrap: RealGitTarget<'_> = RealGitTarget {
        real_git: &real_git_path,
        real_env: &real_env,
        worktree: &main,
    };
    // What: create the local bare remote and push the seed commit upstream.
    // Why:  every scenario starts with an identical seeded history.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remote = join(root, 'remote.git');
    // await createSeededRepository({ bootstrap, root, remote, seedFiles: options.seedFiles });
    // ```
    let remote: PathBuf = root.join("remote.git");
    create_seeded_repository(runner, &bootstrap, root, &remote, &options.seed_files).await?;
    // What: choose the worktree commands run in and add a linked one when asked.
    // Why:  linked scenarios push branch `work` and bind the linked Git directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = options.worktree === 'linked' ? join(root, 'linked') : main;
    // if (options.worktree === 'linked') { await realGit({ repository: bootstrap, args: ['worktree', 'add', '--quiet', '-b', 'work', worktree] }); await realGit({ repository: { ...bootstrap, worktree }, args: ['push', '--quiet', '--set-upstream', 'origin', 'work'] }); }
    // ```
    let worktree: PathBuf = match options.worktree {
        RepositoryWorktree::Linked => root.join("linked"),
        RepositoryWorktree::Main => main.clone(),
    };
    if options.worktree == RepositoryWorktree::Linked {
        let worktree_word: String = path_text(&worktree);
        let add_worktree: Vec<String> = vec![
            "worktree".to_owned(),
            "add".to_owned(),
            "--quiet".to_owned(),
            "-b".to_owned(),
            "work".to_owned(),
            worktree_word,
        ];
        let _worktree_stdout: String =
            real_git(runner, &bootstrap, &add_worktree, None).await?;
        let linked_target: RealGitTarget<'_> = RealGitTarget {
            real_git: bootstrap.real_git,
            real_env: bootstrap.real_env,
            worktree: &worktree,
        };
        let push_work: Vec<String> = git_arguments(&[
            "push",
            "--quiet",
            "--set-upstream",
            "origin",
            "work",
        ]);
        let _push_stdout: String =
            real_git(runner, &linked_target, &push_work, None).await?;
    }
    // What: determine this worktree's own Git directory and the common directory.
    // Why:  the service binds one worktree and work records live in its own Git directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commonDir = join(main, '.git');
    // const gitDir = options.worktree === 'linked' ? join(main, '.git', 'worktrees', 'linked') : join(main, '.git');
    // ```
    let common_dir: PathBuf = main.join(".git");
    let git_dir: PathBuf = match options.worktree {
        RepositoryWorktree::Linked => common_dir.join("worktrees").join("linked"),
        RepositoryWorktree::Main => common_dir.clone(),
    };
    // What: bind the injectable service to this worktree's own Git directory.
    // Why:  scenario commands must reach a service listening for this worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await service.bind({ gitDir });
    // ```
    binder.bind(&git_dir).await?;
    // What: install the three native helper programs into the tools directory.
    // Why:  config hooks and editors reference these installed paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = await installPrograms(tools);
    // ```
    let installed: InstalledPrograms = install_programs(&tools, helper_sources)
        .map_err(|error| return error.to_string())?;
    // What: form the wrapper environment with wrapper PATH and service runtime.
    // Why:  wrapper invocations resolve the native `git` and find the scenario service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperEnv = { ...baseEnv, PATH: `${WRAPPER_BIN}:${gitBin}:${SYSTEM_PATH}`, XDG_RUNTIME_DIR: service.runtime };
    // ```
    let mut wrapper_env: BTreeMap<String, String> = base_env;
    wrapper_env.insert(
        "PATH".to_owned(),
        format!("{WRAPPER_BIN}:{SYSTEM_GIT_DIRECTORY}:{SYSTEM_PATH}"),
    );
    wrapper_env.insert(
        "XDG_RUNTIME_DIR".to_owned(),
        path_text(&service.runtime),
    );
    // What: keep the hook path while moving installed editor paths into the handle.
    // Why:  install_extras registers the hook after the repository record exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = { ... , editorProgram: programs.editor, scriptedEditorProgram: programs.scriptedEditor, service, wrapperEnv, realEnv, options };
    // ```
    let hook_program: PathBuf = installed.hook;
    let branch: String = match options.worktree {
        RepositoryWorktree::Linked => "work".to_owned(),
        RepositoryWorktree::Main => "main".to_owned(),
    };
    let repository: ScenarioRepository = ScenarioRepository {
        root: root.to_path_buf(),
        worktree,
        common_dir,
        git_dir,
        remote,
        branch,
        real_git: real_git_path,
        marker_dir: markers,
        log_dir: logs,
        editor_program: installed.holding_editor,
        scripted_editor_program: installed.scripted_editor,
        service,
        wrapper_env,
        real_env,
        options,
    };
    // What: install signing and config hooks requested by the options.
    // Why:  the returned repository is ready for scenario commands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await installExtras({ repository, hookProgram: programs.hook });
    // return repository;
    // ```
    install_extras(runner, &repository, &hook_program).await?;
    return Ok(repository);
}

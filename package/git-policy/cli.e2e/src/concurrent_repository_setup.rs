//! What:
//!  Setup steps of a scenario repository:
//!  seeded main repository with its bare remote,
//!  SSH signing and config hooks.
//! Why:
//!  The TypeScript `repository-setup-fixture.ts` creates one seed commit,
//!  pushes it upstream,
//!  and then installs signing and hooks requested by repository options.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { createSeededRepository, installExtras } from './repository-setup-fixture.ts';
//! ```

/// Import the filesystem helpers used for seed directories and key files.
/// What:
///     `std::fs` writes seed bytes and reads the generated public key.
/// Why:
///     Repository setup materialises files in a disposable scenario root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, readFile, writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a path and `PathBuf` owns its sibling copy.
/// Why:
///     Setup accepts borrowed roots and builds owned per-seed targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the exact command record and checked runner helper.
/// What:
///     `RepositoryCommand` carries one command and `run_checked` enforces zero exit with the captured failure text.
/// Why:
///     `ssh-keygen` runs as one exact command under the injected runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runChecked } from './process-fixture.ts';
/// ```
use crate::concurrent_repository_command::{
    RepositoryCommand,
    RepositoryCommandRunner,
    run_checked,
};

/// Import the typed hook configuration argument builder.
/// What:
///     `config_hook_arguments` returns two `git config` argument vectors per event.
/// Why:
///     Config hooks are registered through the same helper the suite already ports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configHookArguments } from './hook-program-fixture.ts';
/// ```
use crate::commit_helper_hook_program::config_hook_arguments;

/// Import repository option and model types.
/// What:
///     `RepositoryHooks`,
/// `ScenarioRepository` and `SeedFile` describe what setup reads.
/// Why:
///     Setup branches on options and writes into the scenario root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions, ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryHooks,
    ScenarioRepository,
    SeedFile,
    path_text,
};

/// Import real-Git command and configuration helpers.
/// What:
///     `RealGitTarget`,
/// `configure` and `real_git` run Git through the runner.
/// Why:
///     Both the bootstrap repository and hook registration use real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configure, realGit, type RealGitTarget } from './real-git-fixture.ts';
/// ```
use crate::concurrent_repository_real_git::{
    RealGitTarget,
    configure,
    git_arguments,
    real_git,
};

/// Import the wrapper's JavaScript-compatible trim helper.
/// What:
///     `trim_javascript` removes the whitespace ECMAScript `trim` removes.
/// Why:
///     The allowed-signers line trims the generated public key with JS rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readFile(`${key}.pub`, 'utf8')).trim()
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;

/// What:
///  Committer name used by every scenario repository.
/// Why:
///  The seed commit and later fixtures carry one stable identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDENTITY = { name: 'e2e', email: 'e2e@example.invalid' } as const;
/// ```
pub const IDENTITY_NAME: &str = "e2e";

/// What:
///  Committer email used by every scenario repository.
/// Why:
///  Git identity and SSH key comment use the same stable address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDENTITY = { name: 'e2e', email: 'e2e@example.invalid' } as const;
/// ```
pub const IDENTITY_EMAIL: &str = "e2e@example.invalid";

/// What:
///  Return the public key path beside a private signing key path.
/// Why:
///  `ssh-keygen` writes the public key at the private path plus `.pub`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${key}.pub`
/// ```
fn public_key_path(key: &Path) -> PathBuf {
    let mut text: std::ffi::OsString = key.as_os_str().to_os_string();
    text.push(".pub");
    return PathBuf::from(text);
}

/// What:
///  Configure SSH signing with a fresh key.
/// Why:
///  Signing scenarios need a real ed25519 key,
///  an allowed-signers file and four git config entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runChecked({ command: 'ssh-keygen', args: ['-q', '-t', 'ed25519', '-N', '', '-C', IDENTITY.email, '-f', key], cwd: repository.root, env: repository.realEnv });
/// await writeFile(allowed, `${IDENTITY.email} ${(await readFile(`${key}.pub`, 'utf8')).trim()}\n`);
/// await configure({ repository, entries: [['gpg.format', 'ssh'], ['user.signingKey', `${key}.pub`], ['commit.gpgSign', 'true'], ['gpg.ssh.allowedSignersFile', allowed]] });
/// ```
async fn configure_signing<R: RepositoryCommandRunner + ?Sized>(
    runner: &R,
    repository: &ScenarioRepository,
) -> Result<(), String> {
    // What: form the private key path under the scenario root.
    // Why:  the key lives beside the repository for later verification.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = join(repository.root, 'signing-key');
    // ```
    let key: PathBuf = repository.root.join("signing-key");
    // What: assemble the exact key-generation command and environment.
    // Why:  key generation must run in the repository's real environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runChecked({ command: 'ssh-keygen', args: ['-q', '-t', 'ed25519', '-N', '', '-C', IDENTITY.email, '-f', key], cwd: repository.root, env: repository.realEnv });
    // ```
    let key_command: RepositoryCommand = RepositoryCommand {
        program: PathBuf::from("ssh-keygen"),
        args: vec![
            "-q".to_owned(),
            "-t".to_owned(),
            "ed25519".to_owned(),
            "-N".to_owned(),
            String::new(),
            "-C".to_owned(),
            IDENTITY_EMAIL.to_owned(),
            "-f".to_owned(),
            path_text(&key),
        ],
        cwd: repository.root.clone(),
        env: repository.real_env.clone(),
    };
    let _generated: String = run_checked(runner, &key_command).await?;
    // What: locate the public key `ssh-keygen` wrote beside the private key.
    // Why:  both allowed-signers and `user.signingKey` name this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const publicKey = `${key}.pub`;
    // ```
    let public_key: PathBuf = public_key_path(&key);
    // What: read and trim the generated public key.
    // Why:  the allowed-signers line has one trimmed key after the email.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const publicText = (await readFile(`${key}.pub`, 'utf8')).trim();
    // ```
    let public_text: String = fs::read_to_string(&public_key)
        .map_err(|error| return error.to_string())?;
    let trimmed: &str = trim_javascript(&public_text);
    // What: form the allowed-signers file path and content.
    // Why:  `git verify-commit` reads this file for signature checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allowed = join(repository.root, 'allowed-signers');
    // await writeFile(allowed, `${IDENTITY.email} ${trimmed}\n`);
    // ```
    let allowed: PathBuf = repository.root.join("allowed-signers");
    let allowed_text: String = format!("{IDENTITY_EMAIL} {trimmed}\n");
    fs::write(&allowed, allowed_text).map_err(|error| return error.to_string())?;
    // What: build the four signing config entries in TypeScript order.
    // Why:  each `git config` write is sequential and exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await configure({ repository, entries: [['gpg.format', 'ssh'], ['user.signingKey', `${key}.pub`], ['commit.gpgSign', 'true'], ['gpg.ssh.allowedSignersFile', allowed]] });
    // ```
    let entries: Vec<(String, String)> = vec![
        ("gpg.format".to_owned(), "ssh".to_owned()),
        ("user.signingKey".to_owned(), path_text(&public_key)),
        ("commit.gpgSign".to_owned(), "true".to_owned()),
        ("gpg.ssh.allowedSignersFile".to_owned(), path_text(&allowed)),
    ];
    let target: RealGitTarget<'_> = RealGitTarget::of_repository(repository);
    configure(runner, &target, &entries).await?;
    return Ok(());
}

/// What:
///  Create the bare remote and main repository with its seed commit pushed upstream.
/// Why:
///  Every scenario starts from one fresh upstream repository with exact seed bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await realGit({ repository: bootstrap, args: ['init', '--quiet', '--bare', remote], cwd: root });
/// await realGit({ repository: bootstrap, args: ['init', '--quiet', '--initial-branch=main', bootstrap.worktree], cwd: root });
/// await configure({ repository: bootstrap, entries: [['user.name', 'e2e'], ['user.email', 'e2e@example.invalid'], ['core.autocrlf', 'false']] });
/// await realGit({ repository: bootstrap, args: ['remote', 'add', 'origin', remote] });
/// // write seed files, add them, commit 'e2e seed', push -u origin main
/// ```
pub async fn create_seeded_repository<R: RepositoryCommandRunner + ?Sized>(
    runner: &R,
    bootstrap: &RealGitTarget<'_>,
    root: &Path,
    remote: &Path,
    seed_files: &[SeedFile],
) -> Result<(), String> {
    let remote_word: String = path_text(remote);
    // What: initialise the local bare remote.
    // Why:  scenarios push to this disposable upstream only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await realGit({ repository: bootstrap, args: ['init', '--quiet', '--bare', remote], cwd: root });
    // ```
    let init_bare: Vec<String> = vec![
        "init".to_owned(),
        "--quiet".to_owned(),
        "--bare".to_owned(),
        remote_word.clone(),
    ];
    let _bare_stdout: String = real_git(runner, bootstrap, &init_bare, Some(root)).await?;
    let worktree_word: String = path_text(bootstrap.worktree);
    // What: initialise the main repository on branch `main`.
    // Why:  the seed commit and linked worktree start from main.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await realGit({ repository: bootstrap, args: ['init', '--quiet', '--initial-branch=main', bootstrap.worktree], cwd: root });
    // ```
    let init_main: Vec<String> = vec![
        "init".to_owned(),
        "--quiet".to_owned(),
        "--initial-branch=main".to_owned(),
        worktree_word,
    ];
    let _main_stdout: String = real_git(runner, bootstrap, &init_main, Some(root)).await?;
    // What: set the stable committer identity and line-ending behavior.
    // Why:  seed commits and later commits must be identical on every host.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await configure({ repository: bootstrap, entries: [['user.name', 'e2e'], ['user.email', 'e2e@example.invalid'], ['core.autocrlf', 'false']] });
    // ```
    let identity_entries: Vec<(String, String)> = vec![
        ("user.name".to_owned(), IDENTITY_NAME.to_owned()),
        ("user.email".to_owned(), IDENTITY_EMAIL.to_owned()),
        ("core.autocrlf".to_owned(), "false".to_owned()),
    ];
    configure(runner, bootstrap, &identity_entries).await?;
    // What: add the bare remote as `origin`.
    // Why:  the seed push and branch upstream name this remote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await realGit({ repository: bootstrap, args: ['remote', 'add', 'origin', remote] });
    // ```
    let add_remote: Vec<String> = vec![
        "remote".to_owned(),
        "add".to_owned(),
        "origin".to_owned(),
        remote_word,
    ];
    let _remote_stdout: String = real_git(runner, bootstrap, &add_remote, None).await?;
    // What: write every seed file with its parent directory.
    // Why:  the seed commit carries exact bytes and nested paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all(seedFiles.map(async (file) => { await mkdir(dirname(join(worktree, file.path)), { recursive: true }); await writeFile(join(worktree, file.path), file.bytes); }));
    // ```
    for seed_file in seed_files {
        let target_path: PathBuf = bootstrap.worktree.join(&seed_file.path);
        if let Some(parent_directory) = target_path.parent() {
            fs::create_dir_all(parent_directory).map_err(|error| return error.to_string())?;
        }
        fs::write(&target_path, &seed_file.bytes).map_err(|error| return error.to_string())?;
    }
    // What: build the `git add --` argument vector with every seed path.
    // Why:  paths are passed after `--` exactly as TypeScript does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await realGit({ repository: bootstrap, args: ['add', '--', ...seedFiles.map((file) => file.path)] });
    // ```
    let mut add_args: Vec<String> = vec!["add".to_owned(), "--".to_owned()];
    add_args.extend(seed_files.iter().map(|file| return file.path.clone()));
    let _add_stdout: String = real_git(runner, bootstrap, &add_args, None).await?;
    // What: commit the seed files with the fixed message.
    // Why:  every scenario starts with one seed commit named `e2e seed`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await realGit({ repository: bootstrap, args: ['commit', '--quiet', '--message', 'e2e seed'] });
    // ```
    let commit_args: Vec<String> = git_arguments(&[
        "commit",
        "--quiet",
        "--message",
        "e2e seed",
    ]);
    let _commit_stdout: String = real_git(runner, bootstrap, &commit_args, None).await?;
    // What: push main upstream and set its tracking branch.
    // Why:  scenarios expect an upstream branch from the first moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await realGit({ repository: bootstrap, args: ['push', '--quiet', '--set-upstream', 'origin', 'main'] });
    // ```
    let push_args: Vec<String> = git_arguments(&[
        "push",
        "--quiet",
        "--set-upstream",
        "origin",
        "main",
    ]);
    let _push_stdout: String = real_git(runner, bootstrap, &push_args, None).await?;
    return Ok(());
}

/// What:
///  Register config hooks and signing requested by repository options.
/// Why:
///  Setup installs only the options this scenario chose,
///  in the same sequential order Git's config lock requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (repository.options.signing) await configureSigning(repository);
/// if (repository.options.hooks === 'config')
///   for (const args of configHookArguments({ hookProgram, events: repository.options.hookEvents }))
///     await realGit({ repository, args });
/// ```
pub async fn install_extras<R: RepositoryCommandRunner + ?Sized>(
    runner: &R,
    repository: &ScenarioRepository,
    hook_program: &Path,
) -> Result<(), String> {
    if repository.options.signing {
        // What: add the signing key and four signing config keys.
        // Why:  signed scenarios must sign every commit through SSH.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await configureSigning(repository);
        // ```
        configure_signing(runner, repository).await?;
    }
    if repository.options.hooks == RepositoryHooks::Config {
        // What: borrow the real-Git target before sequential hook writes.
        // Why:  `git config` writes take the config lock one at a time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const args of configHookArguments({ hookProgram, events: repository.options.hookEvents }))
        //   await realGit({ repository, args });
        // ```
        let target: RealGitTarget<'_> = RealGitTarget::of_repository(repository);
        let hook_rows: Vec<Vec<String>> =
            config_hook_arguments(hook_program, &repository.options.hook_events);
        for hook_args in hook_rows {
            let _row_stdout: String =
                real_git(runner, &target, &hook_args, None).await?;
        }
    }
    return Ok(());
}

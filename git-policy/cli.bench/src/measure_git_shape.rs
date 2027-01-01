//! What:
//!  Fixture repositories shaped like the person's main worktree and the page-cache eviction of a fixture.
//! Why:
//!  commit scenarios can run on a reflink copy of a prepared repository,
//!  copy only the policy hooks and refresh the index outside any timing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { shapedRepository, evictRepositoryCache, makeFixture } from './native-perf-shape.ts';
//! ```

/// What:
///  `RunRequest`,
///  `run_command` and the shared error run the copy and eviction commands.
/// Why:
///  every external command crosses no shell and returns its captured outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-perf-verification-process.ts';
/// ```
use crate::measure_git_command::{
    RunRequest,
    run_command,
};
/// What:
///  `MeasureGitError` is the shared failure returned by shape operations.
/// Why:
///  callers propagate copy,
///  Git and eviction failures through one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new Error(message);
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `environment`,
///  `repository` and `setup` create and configure fixture repositories.
/// Why:
///  shaped copies and default fixtures share the same environment and setup commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { environment, repository, setup } from './native-perf-git.ts';
/// ```
use crate::measure_git_git::{
    environment,
    repository,
    setup,
};
/// What:
///  `Path` and `PathBuf` name fixture directories and hook files.
/// Why:
///  shape and eviction operate on directories their callers own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `ShapeCopy` says how the prepared repository is copied,
///  one of two named values.
///  An `enum` is close to a TypeScript union of string literals,
///  and `#[derive(Clone, Copy)]` lets the value be handed on like a number instead of being given away.
///  A `bool` would be the sibling,
///  and would not say at the call which way `true` is.
/// Why:
///  a measurement needs a reflink copy,
///  while a test of what follows the copy has to run on a file system without reflinks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShapeCopy = 'reflink' | 'plain';
/// ```
#[derive(Clone, Copy)]
pub enum ShapeCopy {
    /// Share the prepared repository's disk blocks or fail,
    /// which every measurement asks for:
    /// bytes copied one by one would be measured as Git's work.
    Reflink,
    /// Copy every byte,
    /// for a test that measures nothing.
    Plain,
}

/// What:
///  `SHAPED_HOOKS` lists the policy hooks a shaped fixture copies from the imitated Git directory.
/// Why:
///  sample hooks that `git init` writes are never copied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHAPED_HOOKS = ['post-checkout', 'post-commit', 'post-merge', 'pre-push'] as const;
/// ```
const SHAPED_HOOKS: [&str; 4] = ["post-checkout", "post-commit", "post-merge", "pre-push"];

/// What:
///  `copy_repository` copies the folder `shape` to `directory`,
///  which must not exist yet,
///  with `cp`.
///  `&Path` is a borrowed path,
///  lent for the call;
///  its sibling `PathBuf` would hand the path over.
///  `Result<(), MeasureGitError>` is either nothing or the failure.
/// Why:
///  a reflink copy that fails is refused here,
///  with a sentence saying why a measurement copies no other way.
///  It is a function of its own,
///  so a test can meet that refusal with plain files and no Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function copyRepository(shape: string, directory: string, copy: ShapeCopy): Promise<void>
/// ```
pub async fn copy_repository(
    shape: &Path,
    directory: &Path,
    copy: ShapeCopy,
) -> Result<(), MeasureGitError> {
    // What: `match` picks the `cp` option for the asked way of copying.
    // Why:  `always` fails where no reflink can be made, and `never` copies the bytes on any file system.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reflinkOption = copy === 'reflink' ? '--reflink=always' : '--reflink=never';
    // ```
    let reflink_option: &str = match copy {
        ShapeCopy::Reflink => "--reflink=always",
        ShapeCopy::Plain => "--reflink=never",
    };
    // What: Copy the prepared repository with archive metadata.
    // Why:  the fixtures start as the preparation is, and the preparation stays unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copyRequest = { command: 'cp', args: ['--archive', reflinkOption, shape, directory], capture: true };
    // ```
    let copy_request: RunRequest = RunRequest {
        program: String::from("cp"),
        arguments: vec![
            String::from("--archive"),
            String::from(reflink_option),
            shape.to_string_lossy().into_owned(),
            directory.to_string_lossy().into_owned(),
        ],
        cwd: None,
        clear_environment: false,
        environment: Vec::new(),
        allow_failure: false,
    };
    // What: `if let Err(failure)` runs its block only when the copy failed, with the error in `failure`.
    // Why:  a failed reflink copy gets a sentence saying why a measurement does not copy another way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await runCommand(copyRequest); } catch (failure) { ... }
    // ```
    if let Err(failure) = run_command(&copy_request).await {
        // What: A failed plain copy returns `cp`'s own error; `Err(...)` is the failure variant of `Result`.
        // Why:  only the reflink copy has a rule of its own to explain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (copy === 'plain') throw failure;
        // ```
        if let ShapeCopy::Plain = copy {
            return Err(failure);
        }
        // What: Build the refusal of a measurement whose copy could not share blocks.
        // Why:  `cp` says "Operation not supported" for a file system without reflinks,
        //       which does not say that the measurement needs them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`... ${failure.message}`);
        // ```
        let message: String = format!(
            "the file system under {} did not take a reflink copy of the shape repository {}; a measurement copies it no other way, because bytes copied one by one would be measured as Git's work, so keep both on one file system that has reflinks, such as btrfs or XFS, not ext4 or tmpfs: {failure}",
            directory.to_string_lossy(),
            shape.to_string_lossy()
        );
        return Err(MeasureGitError::message(message));
    }
    // What: `Ok(())` is the success variant of `Result`, carrying nothing.
    // Why:  the copy is at `directory`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  Copy a prepared repository into a shaped fixture and refresh its index and hooks.
/// Why:
///  commit samples then run at the shape of the person's own worktree in a disposable copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function shapedRepository({ root, name, shape, hooksFrom, copy }): Promise<string>
/// ```
pub async fn shaped_repository(
    root: &Path,
    name: &str,
    shape: &Path,
    hooks_from: Option<&Path>,
    copy: ShapeCopy,
) -> Result<PathBuf, MeasureGitError> {
    // What: `directory` is the new repository folder inside the scratch root.
    // Why:  the prepared shape repository is never changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = join(root, name);
    // ```
    let directory: PathBuf = root.join(name);
    // What: Ask the prepared repository for its remotes.
    // Why:  a fixture a commit could push from is not disposable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remotes = await runCommand({ command: REAL_GIT, args: ['remote'], capture: true, cwd: shape, env: environment({ root, wrapped: false }) });
    // ```
    let remotes_request: RunRequest = RunRequest {
        program: String::from(crate::measure_git_git::REAL_GIT),
        arguments: vec![String::from("remote")],
        cwd: Some(shape.to_path_buf()),
        clear_environment: true,
        environment: environment(root, false, None).to_pairs(),
        allow_failure: false,
    };
    let remotes = run_command(&remotes_request).await?;
    // What: `remote_text` is the trimmed remote list.
    // Why:  the refusal prints the remote names without their line ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remotesText = remotes.stdout.trim();
    // ```
    let remote_text: String = remotes.stdout.trim().to_string();
    if !remote_text.is_empty() {
        // What: Build the recorded refusal for a shape with remotes.
        // Why:  the message names the shape path and every remote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`the shape repository ${shape} has remotes (${remotesText}); remove them before it is copied`);
        // ```
        let message: String = format!(
            "the shape repository {} has remotes ({remote_text}); remove them before it is copied",
            shape.to_string_lossy()
        );
        return Err(MeasureGitError::message(message));
    }
    copy_repository(shape, directory.as_path(), copy).await?;
    setup(
        root,
        directory.as_path(),
        &[
            String::from("config"),
            String::from("core.untrackedcache"),
            String::from("true"),
        ],
    )
    .await?;
    setup(
        root,
        directory.as_path(),
        &[
            String::from("update-index"),
            String::from("--refresh"),
            String::from("--really-refresh"),
        ],
    )
    .await?;
    setup(
        root,
        directory.as_path(),
        &[String::from("status"), String::from("--porcelain")],
    )
    .await?;
    if let Some(hooks_directory) = hooks_from {
        // What: Read the hook file names present in the imitated Git directory.
        // Why:  only hooks that exist there are copied into the fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const present = new Set(await readdir(hooksFrom));
        // ```
        let mut present: Vec<String> = Vec::new();
        for directory_entry in std::fs::read_dir(hooks_directory)? {
            // What: Keep one directory entry's file name text.
            // Why:  the check filters the four policy hook names.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const name of await readdir(hooksFrom)) present.add(name);
            // ```
            let found_entry = directory_entry?;
            present.push(found_entry.file_name().to_string_lossy().into_owned());
        }
        for hook in SHAPED_HOOKS {
            if present.iter().any(|present_name| {
                return present_name == hook;
            }) {
                // What: Copy one existing policy hook into the fixture's hooks folder.
                // Why:  a commit or status command then meets the same hook set as the imitated repository.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await copyFile(join(hooksFrom, hook), join(directory, '.git', 'hooks', hook));
                // ```
                let source: PathBuf = hooks_directory.join(hook);
                let target: PathBuf = directory.join(".git").join("hooks").join(hook);
                let _bytes: u64 = std::fs::copy(source, target)?;
            }
        }
    }
    return Ok(directory);
}

/// What:
///  Drop the cached pages of a repository's pack files,
///  index and packed refs through `dd` with `iflag=nocache`.
/// Why:
///  both arms can then read their files from disk without generating any load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function evictRepositoryCache(directory: string): Promise<void>
/// ```
/// What:
///  Build the ordered `dd` requests that drop a repository's cached pages.
/// Why:
///  fixture replay compares the exact commands and order without touching the host cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = [...(await readdir(packs)).map((name) => join(packs, name)), join(directory, '.git', 'index'), join(directory, '.git', 'packed-refs')];
/// ```
pub fn eviction_requests(directory: &Path) -> Result<Vec<RunRequest>, MeasureGitError> {
    // What: `packs` is the repository's pack directory.
    // Why:  every pack and pack index in it is one candidate file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packs = join(directory, '.git', 'objects', 'pack');
    // ```
    let packs: PathBuf = directory.join(".git").join("objects").join("pack");
    // What: `files` collects pack entries followed by index and packed refs.
    // Why:  the reference evicts those files in that order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = [...(await readdir(packs)).map((name) => join(packs, name)), join(directory, '.git', 'index'), join(directory, '.git', 'packed-refs')];
    // ```
    let mut files: Vec<PathBuf> = Vec::new();
    for directory_entry in std::fs::read_dir(packs.as_path())? {
        // `directory_entry` borrows one pack entry; its name joins the pack directory.
        let pack_entry = directory_entry?;
        files.push(packs.join(pack_entry.file_name()));
    }
    files.push(directory.join(".git").join("index"));
    files.push(directory.join(".git").join("packed-refs"));
    // What: `requests` collects one dd request per file in order.
    // Why:  production runs these requests and fixture replay compares their arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const requests = files.map((file) => ({ command: 'dd', args: [`if=${file}`, 'iflag=nocache', 'count=0', 'status=none'], capture: true, allowFailure: true }));
    // ```
    let mut requests: Vec<RunRequest> = Vec::new();
    for file in files {
        // What: Build the `dd` request for one file.
        // Why:  `iflag=nocache count=0` asks the kernel to drop clean pages without reading or writing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await runCommand({ command: 'dd', args: [`if=${file}`, 'iflag=nocache', 'count=0', 'status=none'], capture: true, allowFailure: true });
        // ```
        requests.push(RunRequest {
            program: String::from("dd"),
            arguments: vec![
                format!("if={}", file.to_string_lossy()),
                String::from("iflag=nocache"),
                String::from("count=0"),
                String::from("status=none"),
            ],
            cwd: None,
            clear_environment: false,
            environment: Vec::new(),
            allow_failure: true,
        });
    }
    return Ok(requests);
}

/// What:
///  Drop the cached pages of a repository's pack files,
///  index and packed refs through `dd` with `iflag=nocache`.
/// Why:
///  both arms can then read their files from disk without generating any load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function evictRepositoryCache(directory: string): Promise<void>
/// ```
pub async fn evict_repository_cache(directory: &Path) -> Result<(), MeasureGitError> {
    let requests: Vec<RunRequest> = eviction_requests(directory)?;
    for request in requests {
        // What: Run one file's page-cache eviction through the shared runner.
        // Why:  a failed eviction is ignored as the reference allows failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await runCommand(request);
        // ```
        let _outcome = run_command(&request).await?;
    }
    return Ok(());
}

/// What:
///  Make either the default thirty-file fixture or a shaped copy.
/// Why:
///  the program asks for one fixture shape through one entry point.
///  Every measurement comes through here,
///  so a shaped copy made here is always a reflink copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function makeFixture({ root, name, shape, hooksFrom }): Promise<string>
/// ```
pub async fn make_fixture(
    root: &Path,
    name: &str,
    shape: Option<&Path>,
    hooks_from: Option<&Path>,
) -> Result<PathBuf, MeasureGitError> {
    // What: Match the optional prepared shape repository.
    // Why:  an absent shape makes the default thirty-file repository.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return shape === undefined ? repository({ root, name }) : shapedRepository({ root, name, shape, hooksFrom, copy: 'reflink' });
    // ```
    return match shape {
        Some(shape_repository) => {
            shaped_repository(root, name, shape_repository, hooks_from, ShapeCopy::Reflink).await
        }
        None => repository(root, name).await,
    };
}

//! What:
//!  Derived base image builds and the gate and end-to-end lookups.
//! Why:
//!  These are the build and lookup parts of `native-test-base.ts`,
//!  reused by `build-git-test-image.ts` and the download control.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { ensureTestBase, ensureEndToEndBase } from './native-test-base.ts';
//! ```

/// Import the base image error type.
///
/// What:
///     `BaseImageCommandError` carries the captured TypeScript class name and sentence;
///     its sibling `std::io::Error` loses the class name.
/// Why:
///     every derived lookup returns the same typed error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::base_image_command_error::BaseImageCommandError;
/// Import the command runner and build environment constants.
///
/// What:
///     `run_command` and `CommandRequest` run Podman builds without a shell;
///     `PODMAN_BUILD_TEMP_DIRECTORY` and `TMPDIR_VARIABLE` name the build temp directory;
///     their siblings raw literals would duplicate the captured values.
/// Why:
///     image builds use the shared process control and build environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand, podmanBuildEnvironment, PODMAN_BUILD_TEMP_DIRECTORY } from './native-verification-process.ts';
/// ```
use crate::base_image_command_process::{
    CommandOutcome,
    CommandRequest,
    PODMAN_BUILD_TEMP_DIRECTORY,
    TMPDIR_VARIABLE,
    run_command,
};
/// Import the store's base image records and pull entry.
///
/// What:
///     `EnsureBaseInput`,
///     `PulledCachyos`,
///     `TestBase` and `pull_cachyos_latest_writing` carry the shared result and source records;
///     their siblings duplicating the structures would let field order drift.
/// Why:
///     the derived lookup consumes the store module's records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pullCachyosLatest, testBaseTag } from './native-test-base-the-base-image.ts';
/// ```
use crate::base_image_command_store::{
    EnsureBaseInput,
    PulledCachyos,
    TestBase,
    local_image_ids,
    pull_cachyos_latest_writing,
};
/// Import locked toolchain parsing and content-addressed tag naming.
///
/// What:
///     `locked_rust_toolchain_from_text` reads the nightly name,
///     and `test_base_tag` hashes the image ID,
///     Containerfile text and build arguments;
///     their siblings a new parser or hash would duplicate the captured logic.
/// Why:
///     the port reuses the already reviewed base image modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { testBaseTag } from './native-test-base-the-base-image.ts';
/// import { lockedRustToolchainFromText } from './locked-rust-toolchain.ts';
/// ```
use crate::container_image_base_image::{
    TestBaseTagInput,
    locked_rust_toolchain_from_text,
    test_base_tag,
};
/// Import the shared CachyOS constants and repository paths.
///
/// What:
///     the repository names,
///     build argument names,
///     Containerfile paths and lock path come from the existing constants module;
///     its siblings raw literals would duplicate the captured spellings.
/// Why:
///     the base image tag and build arguments must use the exact captured names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateRepository, gateContainerfilePath, browserslistDataLockPath } from './native-test-base-the-base-image.ts';
/// ```
use crate::container_image_base_image_constants::{
    BROWSERSLIST_DATA_DOWNLOAD_ARGUMENT,
    BROWSERSLIST_DATA_LOCK_ARGUMENT,
    END_TO_END_REPOSITORY,
    GATE_REPOSITORY,
    LOCK_FILE_NAME,
    RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME,
    browserslist_data_download_path,
    browserslist_data_lock_path,
    end_to_end_containerfile_path,
    gate_containerfile_path,
    repository_root,
};
/// Import the shared wrapper writer path,
/// arguments and mount builder.
///
/// What:
///     `wrapper_program_path` names the owner's bin,
///     `wrapper_program_arguments` builds its command line,
///     `WRAPPER_PROGRAM_NAME` is the program word
///     and `add_shared_wrapper_mount` builds the mount pair;
///     their sibling copying the wrapper text into Rust would give the behaviour a second owner.
/// Why:
///     each derived base build asks the shared `pacman` mirror-retry owner for its wrapper file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addSharedWrapperMount, wrapperProgramArguments } from './pacman-mirror-retry-wrapper-mount.ts';
/// ```
use crate::pacman_mirror_retry_wrapper_mount::{
    WRAPPER_PROGRAM_NAME,
    add_shared_wrapper_mount,
    wrapper_program_arguments,
    wrapper_program_path,
};
/// Import shared container limits and the build argument builder.
///
/// What:
///     `ContainerLimits` is the parsed limit record and `build_limit_arguments` builds the memory and CFS bounds;
///     its sibling `run_limit_arguments` belongs to started containers.
/// Why:
///     derived image builds receive the shared build bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildLimitArguments } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
};
/// Import ordered environment maps.
///
/// What:
///     `BTreeMap` owns explicit child environment pairs;
///     its sibling `HashMap` has no stable iteration order.
/// Why:
///     tests hand the stand-in's path and switch as an explicit environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
use std::collections::BTreeMap;
/// Import filesystem reads and directory creation.
///
/// What:
///     `std::fs` reads Containerfiles and the lock and creates the build context parent;
///     its sibling async filesystem would need an extra runtime dependency here.
/// Why:
///     the base image operations are synchronous around the command runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use std::fs;
/// Import `Write` for warning output.
///
/// What:
///     `Write` lets a caller capture warnings in a buffer;
///     its sibling `eprintln!` always writes the process standard error.
/// Why:
///     tests compare the captured warning text without touching global output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.warn(line);
/// ```
use std::io::Write;

/// What:
///  Reads the Rust toolchain name the repository lock records.
/// Why:
///  the gate base installs the lock's nightly rather than the distribution compiler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function lockedRustToolchain(): Promise<string>
/// ```
pub fn locked_rust_toolchain() -> Result<String, BaseImageCommandError> {
    // What: `lock_path` is the repository root's chromapm.lock.json.
    // Why:  The gate base must use the repository's one lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockPath = join(repositoryRoot, 'chromapm.lock.json');
    // ```
    let lock_path = repository_root().join(LOCK_FILE_NAME);
    // What: `lock_text` is the lock file's exact text.
    // Why:  The shared lock reader parses this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockText = await readFile(lockPath, 'utf8');
    // ```
    let lock_text: String = match fs::read_to_string(lock_path.as_path()) {
        Ok(text) => text,
        Err(_error) => {
            // What: returns the wrapped missing-lock refusal.
            // Why:  The TypeScript names the missing ancestors and what to do.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new LockedRustToolchainError(`no chromapm.lock.json in ${dir} or any directory above it`);
            // ```
            return Err(BaseImageCommandError::native_verification(format!(
                "The gate's base image installs the Rust toolchain chromapm.lock.json records rather than the distribution's, and no lock was usable: no {LOCK_FILE_NAME} in {} or any directory above it. Run this from inside the repository that holds the lock.",
                repository_root().display()
            )));
        }
    };
    // What: `match` reads the toolchain name or wraps the reader's refusal.
    // Why:  The shared reader owns the exact lock format rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lockedRustToolchainFromText(lockText);
    // ```
    return match locked_rust_toolchain_from_text(lock_text.as_str()) {
        Ok(toolchain) => Ok(toolchain),
        Err(error) => {
            // What: returns the wrapped lock refusal.
            // Why:  The gate's image cannot decide a compiler without the lock.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeVerificationError(`The gate's base image installs the Rust toolchain chromapm.lock.json records rather than the distribution's, and no lock was usable: ${error.message}. Run this from inside the repository that holds the lock.`);
            // ```
            Err(BaseImageCommandError::native_verification(format!(
                "The gate's base image installs the Rust toolchain chromapm.lock.json records rather than the distribution's, and no lock was usable: {error}. Run this from inside the repository that holds the lock."
            )))
        }
    };
}

/// What:
///  Returns the child environment a Podman build uses.
/// Why:
///  buildah needs `TMPDIR=/dev/shm` while every other variable stays the caller's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function podmanBuildEnvironment(): NodeJS.ProcessEnv { return { ...process.env, TMPDIR: '/dev/shm' }; }
/// ```
fn build_environment(environment: Option<&BTreeMap<String, String>>) -> BTreeMap<String, String> {
    // What: `map` owns the base variables for the build child.
    // Why:  The build command needs an explicit environment with TMPDIR replaced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const map = { ...process.env };
    // ```
    let mut map: BTreeMap<String, String> = match environment {
        Some(given) => given.clone(),
        None => std::env::vars().collect::<BTreeMap<String, String>>(),
    };
    // What: `.insert` sets TMPDIR for the build child alone.
    // Why:  The captured build environment points buildah's overlay at shared memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // map.TMPDIR = '/dev/shm';
    // ```
    map.insert(
        TMPDIR_VARIABLE.to_owned(),
        PODMAN_BUILD_TEMP_DIRECTORY.to_owned(),
    );
    // What: returns the owned build environment.
    // Why:  The command request borrows it while the build runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return map;
    // ```
    return map;
}

/// What:
///  Builds one derived image with the network allowed for the package manager.
/// Why:
///  the build context is empty and removed when the command ends,
///  and the build receives the limits,
///  base argument and extra build arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function buildDerivedImage({ tag, containerfilePath, cachyosImage, limits, buildArguments }): Promise<void>
/// ```
fn build_derived_image(
    tag: &str,
    containerfile_path: &std::path::Path,
    cachyos_image: &str,
    limits: &ContainerLimits,
    build_arguments: &[String],
    environment: Option<&BTreeMap<String, String>>,
) -> Result<(), BaseImageCommandError> {
    // What: `context_parent` is the ignored build directory under the sidecar crate.
    // Why:  A build context is empty and must live in a disposable folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = join(import.meta.dirname, 'node_modules', '.monochromatic');
    // ```
    let context_parent = repository_root()
        .join("package/git-policy/cli.container-tests/target/base-image-command-context");
    // What: `if let Err` returns a plain error when the parent cannot be made.
    // Why:  No build can start without a context folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(base, { recursive: true });
    // ```
    if let Err(error) = fs::create_dir_all(context_parent.as_path()) {
        // What: returns the filesystem error as an ordinary Error shape.
        // Why:  The captured TypeScript file failures are plain errors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw error;
        // ```
        return Err(BaseImageCommandError::other(format!(
            "could not create {}: {error}",
            context_parent.display()
        )));
    }
    // What: `context` is the empty temporary build context,
    //  removed when this function returns.
    // Why:  The Containerfiles copy nothing from their context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await using context = await createNativeContext({ prefix: 'monochromatic-git-policy-cli-base-' });
    // ```
    let context = match tempfile::Builder::new()
        .prefix("monochromatic-git-policy-cli-base-")
        .tempdir_in(context_parent.as_path())
    {
        Ok(created) => created,
        Err(error) => {
            // What: returns the context creation failure.
            // Why:  No build runs without its empty context directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(BaseImageCommandError::other(format!(
                "could not create a build context: {error}"
            )));
        }
    };
    // What: `build_env` owns this process's environment with TMPDIR replaced.
    // Why:  The writer and the build command need the shared-memory temporary directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buildEnv = podmanBuildEnvironment();
    // ```
    let build_env: BTreeMap<String, String> = build_environment(environment);
    // What: `wrapper_program` is the shared owner bin that writes the mirror-retry wrapper.
    // Why:  The build mounts that file over `/usr/local/bin/pacman` without this crate copying its text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperProgram = wrapperProgramPath(repositoryRoot);
    // ```
    let wrapper_program = wrapper_program_path(repository_root().as_path());
    // What: `wrapper_arguments` is the complete argument array of the owner's writer run.
    // Why:  The writer places its file into the disposable build context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperArguments = wrapperProgramArguments(wrapperProgram, context.path);
    // ```
    let wrapper_arguments: Vec<String> =
        wrapper_program_arguments(wrapper_program.as_path(), context.path());
    // What: `wrapper_request` describes the captured writer run with the build environment.
    // Why:  Its answer names the wrapper file and mount destination for this context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperRequest = { command: 'node', args: wrapperArguments, capture: true, allowFailure: false, env: buildEnv };
    // ```
    let wrapper_request = CommandRequest {
        program: WRAPPER_PROGRAM_NAME,
        args: wrapper_arguments.as_slice(),
        capture: true,
        allow_failure: false,
        environment: Some(&build_env),
        deadline: None,
    };
    // What: `wrapper_outcome` carries the two owner lines the mount word is built from.
    // Why:  A failed writer run returns its refusal through the shared runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperOutcome = await runCommand(wrapperRequest);
    // ```
    let wrapper_outcome: CommandOutcome = match run_command(&wrapper_request) {
        Ok(outcome) => outcome,
        Err(error) => {
            // What: returns the failed wrapper writer refusal.
            // Why:  No build starts without the wrapper file it mounts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(error);
        }
    };
    // What: `args` owns the complete `podman build` argument array.
    // Why:  The shared command runner passes each argument whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['build', '--pull=never', '--build-arg', `CACHYOS_IMAGE=${cachyosImage}`, ...];
    // ```
    let mut args: Vec<String> = vec![
        String::from("build"),
        String::from("--pull=never"),
        String::from("--build-arg"),
        format!("CACHYOS_IMAGE={cachyos_image}"),
    ];
    // What: `for` adds each extra `--build-arg` name and value pair.
    // Why:  The captured build arguments carry the lock,
    //  download program and toolchain texts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const argument of buildArguments) args.push('--build-arg', argument);
    // ```
    for argument in build_arguments {
        // What: `.push` appends the option word then its value.
        // Why:  Podman takes each build argument as two words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // args.push('--build-arg', argument);
        // ```
        args.push(String::from("--build-arg"));
        args.push(argument.clone());
    }
    // What: `.extend` adds the shared memory and CFS build bounds.
    // Why:  A build receives no CPU count or disk-weight option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // args.push(...buildLimitArguments(limits));
    // ```
    args.extend(build_limit_arguments(limits));
    // What: `.push` adds the tag and Containerfile path.
    // Why:  The derived image and its recipe are fixed before the build starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // args.push('--tag', tag, '--file', containerfilePath, context.path);
    // ```
    args.push(String::from("--tag"));
    args.push(tag.to_owned());
    args.push(String::from("--file"));
    args.push(containerfile_path.to_string_lossy().into_owned());
    // What: `context_path` is the empty context folder's path text.
    // Why:  The command request borrows an owned string slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // context.path
    // ```
    let context_path: String = context.path().to_string_lossy().into_owned();
    // What: `.push` appends the context folder as the last argument.
    // Why:  Podman reads the build context from the final positional word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // args.push(context.path);
    // ```
    args.push(context_path);
    // What: `mounted` places the shared wrapper mount before the tag pair.
    // Why:  The build runs the owner's wrapper ahead of `/usr/bin/pacman` for every package manager step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounted = addSharedWrapperMount(args, wrapperOutcome.stdout, context.path);
    // ```
    let mounted: Result<(), String> =
        add_shared_wrapper_mount(&mut args, wrapper_outcome.stdout.as_str(), context.path());
    // What: `Err(message)` returns the verification refusal naming the malformed writer answer.
    // Why:  A build without the mount would still run pacman and fail on a bad mirror.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mounted.error) throw new NativeVerificationError(mounted.error);
    // ```
    if let Err(message) = mounted {
        return Err(BaseImageCommandError::native_verification(message));
    }
    // What: `request` describes the inherited-output build command.
    // Why:  The build's own log streams to the caller's terminal as the TypeScript does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runCommand({ command: 'podman', args, env: buildEnv });
    // ```
    let request = CommandRequest {
        program: "podman",
        args: args.as_slice(),
        capture: false,
        allow_failure: false,
        environment: Some(&build_env),
        deadline: None,
    };
    // What: `completed` discards the outcome after a successful build.
    // Why:  Only a failed build returns an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runCommand(request);
    // ```
    let _completed = match run_command(&request) {
        Ok(outcome) => outcome,
        Err(error) => {
            // What: returns the failed build refusal.
            // Why:  The caller reports the failed step rather than reading an image.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(error);
        }
    };
    // What: drops the context directory now the build ended.
    // Why:  The temporary folder is removed whether the build passed or failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await context[Symbol.asyncDispose]();
    // ```
    let _cleaned = match context.close() {
        Ok(()) => true,
        Err(_error) => false,
    };
    // What: returns success after the build finished.
    // Why:  The caller inspects the local store for the new image ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  Ensures a derived image exists and builds it only when no local image matches.
/// Why:
///  an unchanged pull,
///  Containerfile and build arguments reuse the same tag and skip the build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ensureDerivedImage({ repository, containerfilePath, source, limits, buildArguments }): Promise<TestBase>
/// ```
fn ensure_derived_image(
    repository: &str,
    containerfile_path: &std::path::Path,
    source: &PulledCachyos,
    limits: &ContainerLimits,
    build_arguments: &[String],
    environment: Option<&BTreeMap<String, String>>,
) -> Result<TestBase, BaseImageCommandError> {
    // What: `containerfile_text` is the recipe text hashed into the tag.
    // Why:  Any Containerfile edit must produce a new tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const containerfileText = await readFile(containerfilePath, 'utf8');
    // ```
    let containerfile_text: String = match fs::read_to_string(containerfile_path) {
        Ok(text) => text,
        Err(error) => {
            // What: returns an ordinary Error for the unreadable recipe.
            // Why:  The TypeScript readFile failure is not a verification class.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(BaseImageCommandError::other(format!(
                "could not read {}: {error}",
                containerfile_path.display()
            )));
        }
    };
    // What: `arguments_text` joins the build arguments with newlines.
    // Why:  The TypeScript hashes exactly this joined text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buildArgumentsText = buildArguments.join('\n');
    // ```
    let arguments_text: String = build_arguments.join("\n");
    // What: `tag` names the derived image after its inputs.
    // Why:  A changed source,
    //  Containerfile or argument builds a new image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tag = testBaseTag({ repository, cachyosImageId, containerfileText, buildArgumentsText });
    // ```
    let tag: String = test_base_tag(&TestBaseTagInput {
        repository,
        cachyos_image_id: source.cachyos_image_id.as_str(),
        containerfile_text: containerfile_text.as_str(),
        build_arguments_text: arguments_text.as_str(),
    });
    // What: `existing` is the local image ID list for that tag.
    // Why:  An ID means an earlier run built the image and no build is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [existing] = await localImageIds(tag);
    // ```
    let existing: Vec<String> = local_image_ids(tag.as_str(), environment)?;
    // What: `if let Some` returns the cached base.
    // Why:  The captured result reports `built: false` in that case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (existing !== undefined) return { ...source, id: existing, tag, built: false };
    // ```
    if let Some(id) = existing.first() {
        // What: returns the cached derived base.
        // Why:  No build command runs when the image exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ...source, id: existing, tag, built: false };
        // ```
        return Ok(TestBase {
            cachyos_image: source.cachyos_image.clone(),
            cachyos_image_id: source.cachyos_image_id.clone(),
            id: id.clone(),
            tag,
            built: false,
        });
    }
    // What: builds the derived image for the pulled source.
    // Why:  The host holds no image for this tag yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await buildDerivedImage({ tag, containerfilePath, cachyosImage: source.cachyosImage, limits, buildArguments });
    // ```
    build_derived_image(
        tag.as_str(),
        containerfile_path,
        source.cachyos_image.as_str(),
        limits,
        build_arguments,
        environment,
    )?;
    // What: `built_ids` is the local lookup after the build.
    // Why:  The caller needs the new content-addressed ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [id] = await localImageIds(tag);
    // ```
    let built_ids: Vec<String> = local_image_ids(tag.as_str(), environment)?;
    // What: `id` is the new image ID or a refusal when none appeared.
    // Why:  A build that leaves no image cannot name one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (id === undefined) throw new NativeVerificationError(`The build of ${tag} finished but the host holds no such image.`);
    // ```
    let id: &String = match built_ids.first() {
        Some(found) => found,
        None => {
            // What: returns the missing-image refusal.
            // Why:  The TypeScript names the tag that finished without an image.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeVerificationError(`The build of ${tag} finished but the host holds no such image.`);
            // ```
            return Err(BaseImageCommandError::native_verification(format!(
                "The build of {tag} finished but the host holds no such image."
            )));
        }
    };
    // What: returns the newly built base.
    // Why:  The captured result reports `built: true`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...source, id, tag, built: true };
    // ```
    return Ok(TestBase {
        cachyos_image: source.cachyos_image.clone(),
        cachyos_image_id: source.cachyos_image_id.clone(),
        // What: `.clone()` copies the new ID into the result.
        // Why:  `built_ids` is dropped when this function returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // id
        // ```
        id: id.clone(),
        tag,
        built: true,
    });
}

/// What:
///  Reads one file the gate base build passes as a build argument.
/// Why:
///  the lock and download program are read as text because the Containerfile copies nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readFile(path, 'utf8')
/// ```
fn read_build_input(
    path: &std::path::Path,
    label: &str,
) -> Result<String, BaseImageCommandError> {
    // What: `match` reads the text or returns an ordinary Error.
    // Why:  A missing build input is a plain file error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await readFile(path, 'utf8');
    // ```
    return match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(error) => {
            // What: returns the unreadable input failure.
            // Why:  The message names which input could not be read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            Err(BaseImageCommandError::other(format!(
                "could not read {label} {}: {error}",
                path.display()
            )))
        }
    };
}

/// What:
///  Ensures the gate's base image exists and writes warnings to the caller's sink.
/// Why:
///  `build-git-test-image` and the download control share this lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ensureTestBase({ limits, source }): Promise<TestBase>
/// ```
pub fn ensure_test_base_writing(
    input: &EnsureBaseInput<'_>,
    stderr: &mut dyn Write,
) -> Result<TestBase, BaseImageCommandError> {
    // What: `lock_text` is the browserslist data lock text passed as a build argument.
    // Why:  The Containerfile copies nothing and reads this argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const browserslistDataLockText = await readFile(browserslistDataLockPath, 'utf8');
    // ```
    let lock_text: String = read_build_input(
        browserslist_data_lock_path().as_path(),
        "the browserslist data lock",
    )?;
    // What: `download_text` is the download program text passed as a build argument.
    // Why:  The image's download step runs this program from the argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const browserslistDataDownloadText = await readFile(browserslistDataDownloadPath, 'utf8');
    // ```
    let download_text: String = read_build_input(
        browserslist_data_download_path().as_path(),
        "the browserslist data download program",
    )?;
    // What: `toolchain` is the nightly name the repository lock records.
    // Why:  The gate base installs that exact compiler.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toolchain = await lockedRustToolchain();
    // ```
    let toolchain: String = locked_rust_toolchain()?;
    // What: `source` owns the pulled CachyOS image when no source was given.
    // Why:  The derived tag hashes the source ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = source ?? await pullCachyosLatest();
    // ```
    let pulled: PulledCachyos = match input.source {
        Some(given) => given.clone(),
        None => pull_cachyos_latest_writing(input.environment, stderr)?,
    };
    // What: `build_arguments` carries the three captured build argument texts in order.
    // Why:  Both the tag hash and the build command use this order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buildArguments = [
    //   `${browserslistDataLockArgument}=${lockText}`,
    //   `${browserslistDataDownloadArgument}=${downloadText}`,
    //   `${RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME}=${toolchain}`,
    // ];
    // ```
    let build_arguments: Vec<String> = vec![
        format!("{BROWSERSLIST_DATA_LOCK_ARGUMENT}={lock_text}"),
        format!("{BROWSERSLIST_DATA_DOWNLOAD_ARGUMENT}={download_text}"),
        format!("{RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME}={toolchain}"),
    ];
    // What: `containerfile` is the gate base Containerfile path.
    // Why:  The tag hashes that file's text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const containerfilePath = gateContainerfilePath;
    // ```
    let containerfile = gate_containerfile_path();
    // What: returns the derived gate base.
    // Why:  Callers receive its ID,
    //  tag and whether it was built.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await ensureDerivedImage({ repository: gateRepository, ... });
    // ```
    return ensure_derived_image(
        GATE_REPOSITORY,
        containerfile.as_path(),
        &pulled,
        input.limits,
        build_arguments.as_slice(),
        input.environment,
    );
}

/// What:
///  Ensures the gate's base image exists.
/// Why:
///  This is the plain TypeScript-compatible entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function ensureTestBase({ limits, source }): Promise<TestBase>
/// ```
pub fn ensure_test_base(input: &EnsureBaseInput<'_>) -> Result<TestBase, BaseImageCommandError> {
    // What: `standard_error` borrows this process's standard error sink.
    // Why:  Pull fallback warnings go to stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.warn(...);
    // ```
    let mut standard_error = std::io::stderr();
    // What: returns the lookup result written to standard error.
    // Why:  Production callers use the process streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await ensureTestBase(input);
    // ```
    return ensure_test_base_writing(input, &mut standard_error);
}

/// What:
///  Ensures the end-to-end suite's base image exists.
/// Why:
///  The end-to-end base takes the CachyOS image without extra build arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function ensureEndToEndBase({ limits, source }): Promise<TestBase>
/// ```
pub fn ensure_end_to_end_base_writing(
    input: &EnsureBaseInput<'_>,
    stderr: &mut dyn Write,
) -> Result<TestBase, BaseImageCommandError> {
    // What: `pulled` owns the pulled CachyOS image when no source was given.
    // Why:  The derived tag hashes the source ID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = source ?? await pullCachyosLatest();
    // ```
    let pulled: PulledCachyos = match input.source {
        Some(given) => given.clone(),
        None => pull_cachyos_latest_writing(input.environment, stderr)?,
    };
    // What: `containerfile` is the end-to-end base Containerfile path.
    // Why:  The tag hashes that file's text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const containerfilePath = endToEndContainerfilePath;
    // ```
    let containerfile = end_to_end_containerfile_path();
    // What: `build_arguments` is empty for the end-to-end base.
    // Why:  Its Containerfile takes no extra argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // buildArguments: []
    // ```
    let build_arguments: Vec<String> = Vec::new();
    // What: returns the derived end-to-end base.
    // Why:  Callers receive its ID,
    //  tag and built flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await ensureDerivedImage({ repository: endToEndRepository, ... });
    // ```
    return ensure_derived_image(
        END_TO_END_REPOSITORY,
        containerfile.as_path(),
        &pulled,
        input.limits,
        build_arguments.as_slice(),
        input.environment,
    );
}

/// What:
///  Ensures the end-to-end suite's base image exists.
/// Why:
///  This is the plain TypeScript-compatible entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function ensureEndToEndBase({ limits, source }): Promise<TestBase>
/// ```
pub fn ensure_end_to_end_base(
    input: &EnsureBaseInput<'_>
) -> Result<TestBase, BaseImageCommandError> {
    // What: `standard_error` borrows this process's standard error sink.
    // Why:  Pull fallback warnings go to stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.warn(...);
    // ```
    let mut standard_error = std::io::stderr();
    // What: returns the lookup result written to standard error.
    // Why:  Production callers use the process streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await ensureEndToEndBase(input);
    // ```
    return ensure_end_to_end_base_writing(input, &mut standard_error);
}

//! Building,
//! packing and pushing the forced act's libtest binary.
//!
//! What:
//!  Builds the library test target in the measured container image at the crate's own path,
//!  packs its executable as one archive and pushes that archive into the guest.
//! Why:
//!  A guest arm started with `cargo nextest run` compiles whatever the round pushed;
//!  this host-side build gives both arms the round's own binary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await buildTheLibtestBinary({ chosen });
//! await pushTheLibtestBinary({ chosen });
//! ```

/// Import the crate's folder inside the container source root.
/// What:
///     `CONTAINER_CRATE_PATH` is `package/git-policy/cli`,
///     the repository-relative folder the container runs cargo in.
/// Why:
///     `container_run_arguments` sets the container's workdir to the source root joined with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONTAINER_CRATE_PATH } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::CONTAINER_CRATE_PATH;
/// Import the folder the container finds the snapshot at.
/// What:
///     `CONTAINER_SOURCE_ROOT` is `/opt/forced-act`,
///     where the build context is mounted inside the container.
/// Why:
///     `container_run_arguments` mounts the snapshot folder there and `pack_the_binary`'s refusal names it when an
///     executable falls outside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONTAINER_SOURCE_ROOT } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::CONTAINER_SOURCE_ROOT;
/// Import the prefix every container executable path opens with.
/// What:
///     `CONTAINER_SOURCE_ROOT_PREFIX` is `/opt/forced-act/`,
///     the source root with its trailing slash.
/// Why:
///     `pack_the_binary` strips this prefix from the container's executable path to find the file in the host snapshot
///     folder,
///     and refuses a path that lacks it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONTAINER_SOURCE_ROOT_PREFIX } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::CONTAINER_SOURCE_ROOT_PREFIX;
/// Import the libtest archive's own name.
/// What:
///     `LIBTEST_ARCHIVE_NAME` is `forced-act-libtest.tar.gz`,
///     which the pack,
///     push and guest unpack all spell.
/// Why:
///     `pack_the_binary` writes it under the log folder and `push_the_libtest_binary` looks for it there before pushing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_ARCHIVE_NAME } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_ARCHIVE_NAME;
/// Import the guest path the arm scripts start the pushed binary from.
/// What:
///     `LIBTEST_BINARY_IN_THE_GUEST` is `/root/forced-act-libtest/git-policy-cli-libtest`,
///     the exact path both arm scripts start.
/// Why:
///     `pack_the_binary` takes its basename as the staged file's name and records the guest path in the build log's
///     appended facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_BINARY_IN_THE_GUEST } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_BINARY_IN_THE_GUEST;
/// Import the container build log's own name.
/// What:
///     `LIBTEST_BUILD_LOG` is `host-libtest-build.log`,
///     which holds the container's JSON artifact lines and the build facts appended after packing.
/// Why:
///     `build_the_libtest_binary` runs the container build into it and reads it back to find the executable,
///     and `pack_the_binary` appends the build facts to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_BUILD_LOG } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_BUILD_LOG;
/// Import the bound the container build is given.
/// What:
///     `LIBTEST_BUILD_TIMEOUT_MS` is 1,800,000 milliseconds,
///     four times the longest measured build of 458 seconds.
/// Why:
///     `build_the_libtest_binary` runs the container build under this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_BUILD_TIMEOUT_MS } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_BUILD_TIMEOUT_MS;
/// Import the measured CPU bound of the build container.
/// What:
///     `LIBTEST_CONTAINER_CPUS` is 4.0 CPUs,
///     the count the measured build of 2026-11-29 took whole.
/// Why:
///     `container_run_arguments` puts it into the shared limits record so the container cannot take more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_CONTAINER_CPUS } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_CONTAINER_CPUS;
/// Import the measured memory bound of the build container.
/// What:
///     `LIBTEST_CONTAINER_MEMORY` is `10g`,
///     under which the round of 2026-11-29 ran its build.
/// Why:
///     `container_run_arguments` puts it into the shared limits record the container runs under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_CONTAINER_MEMORY } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_CONTAINER_MEMORY;
/// Import the measured process bound of the build container.
/// What:
///     `LIBTEST_CONTAINER_PIDS_LIMIT` is 4,096,
///     the process cap every container of this package keeps.
/// Why:
///     `container_run_arguments` puts it into the shared limits record the container runs under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_CONTAINER_PIDS_LIMIT } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_CONTAINER_PIDS_LIMIT;
/// Import the image the libtest build runs in.
/// What:
///     `LIBTEST_IMAGE` is the measured CachyOS zigbuild image tag,
///     `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29`.
/// Why:
///     `build_the_libtest_binary` refuses when the image is absent and runs the build container from it,
///     and `pack_the_binary` records its tag in the build log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_IMAGE } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_IMAGE;
/// Import the Containerfile basename the absent-image refusal names.
/// What:
///     `LIBTEST_IMAGE_CONTAINERFILE_FILE` is `forced-act-guest-libtest-image.Containerfile`,
///     the file whose first lines record the command that builds the image.
/// Why:
///     `build_the_libtest_binary` names it in the refusal it prints when the image is absent,
///     so a person knows how to build it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_IMAGE_CONTAINERFILE_FILE } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_IMAGE_CONTAINERFILE_FILE;
/// Import the target triple the container build is given.
/// What:
///     `LIBTEST_TARGET` is `x86_64-unknown-linux-gnu.2.39`,
///     the glibc floor of the guest's Ubuntu 24.04 image.
/// Why:
///     `container_run_arguments` passes it to `cargo zigbuild` so the pushed binary links against the guest's glibc.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LIBTEST_TARGET } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::LIBTEST_TARGET;
/// Import this driver's error type.
/// What:
///     `CheckGuestForcedActError` is the driver's failure value,
///     carrying the original error class name and the refusal sentence.
/// Why:
///     Every function here answers `Result<_, CheckGuestForcedActError>`,
///     so a refused command or copy keeps the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError("the image ... does not stand on this host ...");
/// ```
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
/// Import the builder of the chosen guest record.
/// What:
///     `chosen_of(options)` answers the chosen guest record from parsed driver options.
/// Why:
///     `push_the_libtest_binary` builds one to prepare the guest's shared folder with the shared helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// ```
use crate::check_guest_forced_act_execution::chosen_of;
/// Import the builder of the guest facts record.
/// What:
///     `facts_of(options)` answers the guest facts record from parsed driver options.
/// Why:
///     `libtest_facts` delegates to it for callers that need the smaller record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { name: options.name, logDir: options.logDir };
/// ```
use crate::check_guest_forced_act_execution::facts_of;
/// Import the reader of the library executable path from a cargo build log.
/// What:
///     `executable_of(buildLog, logName)` parses the JSON artifact lines and answers the last library test target's
///     executable path,
///     refusing a malformed line or a log with none.
/// Why:
///     `build_the_libtest_binary` reads the container build log through it to learn which host file to pack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const executable = executableOf({ buildLog, logName: LIBTEST_BUILD_LOG });
/// ```
use crate::check_guest_forced_act_libtest_artifact::executable_of;
/// Import the shared builder of a container's limit flags.
/// What:
///     `run_limit_arguments_for(limits, environment)` answers the podman flags that state a limits record's memory,
///     CPUs,
///     process cap and I/O weight.
/// Why:
///     `container_run_arguments` takes the shared limits record through it and then overrides its values with the
///     measured libtest build bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runLimitArgumentsFor } from './base-image-command-store.ts';
/// ```
use git_policy_cli_container_tests::base_image_command_store::run_limit_arguments_for;
/// Import the shared shared-folder preparation.
/// What:
///     `ensure_guest_shared_folder` makes the guest's shared folder once and records the guest in `PreparedGuests`.
/// Why:
///     `push_the_libtest_binary` prepares the folder before it pushes the archive there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ensureTheGuestSharedFolder({ chosen });
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
/// Import the shared host command runner.
/// What:
///     `host(runner, logFolder, program, args, log, timeout)` runs one logged host command and keeps its log.
/// Why:
///     `pack_the_binary` runs `tar` and `build_the_libtest_binary` runs `podman` and `push_the_libtest_binary` runs `mvm`
///     through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await host({ chosen, command: 'tar', args: tarArguments, log: 'host-libtest-pack.log' });
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::host;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries.
/// Why:
///     Every function here is generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the layout reader and status query the build step uses.
/// What:
///     `read_log(path)` reads a log file back as text;
///     `status_of(runner, request)` runs one host command request and answers its exit status.
/// Why:
///     `build_the_libtest_binary` asks whether the image stands with the status query and reads the build log back with
///     the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readLog, statusOf } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    read_log,
    status_of,
};
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     `push_the_libtest_binary` builds its `mvm push` argument words and destination from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the shared folder mode and host command bound.
/// What:
///     `FOLDER_MODE` is the octal mode `0o700` a created folder receives;
///     `HOST_COMMAND_TIMEOUT_MS` is the milliseconds one host command may take.
/// Why:
///     `make_folder` creates the build context and staging folders with that mode,
///     and every host command here runs under that bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_MODE, HOST_COMMAND_TIMEOUT_MS } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::{
    FOLDER_MODE,
    HOST_COMMAND_TIMEOUT_MS,
};
/// Import the log folder record the host command takes.
/// What:
///     `GuestLogFolder` holds only the guest's log folder,
///     which the `host` helper needs to place its log.
/// Why:
///     Each host command here builds one from the run's log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestLogFolder } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
/// Import the shared parsed driver options record.
/// What:
///     `GuestDriverOptions` holds the parsed step,
///     guest name,
///     log folder and `--keep-guest` flag.
/// Why:
///     Every function here reads the guest name and log folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestDriverOptions = { step: string; name: string; logDir: string; keepGuest: boolean };
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     `push_the_libtest_binary` builds one from the options to prepare the guest's shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the POSIX path basename and joiner.
/// What:
///     `basename_posix(path)` answers a path's last segment,
///     and `join_posix(parts)` joins parts with `/` and collapses repeated slashes.
/// Why:
///     `pack_the_binary` joins the host snapshot path to the container's executable path and takes the guest binary's
///     basename for the staged file;
///     the other functions build their log and archive paths with the joiner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.basename(LIBTEST_BINARY_IN_THE_GUEST);
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::{
    basename_posix,
    join_posix,
};
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made.
/// Why:
///     `push_the_libtest_binary` hands the caller's preparation state to the shared folder helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the host command request record.
/// What:
///     `GuestHostCommandRequest` holds a host program,
///     its argument words and its bound.
/// Why:
///     `build_the_libtest_binary` builds one `podman image exists` request and asks `status_of` for its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const existsRequest = { program: 'podman', args: ['image', 'exists', LIBTEST_IMAGE], timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS };
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::GuestHostCommandRequest;
/// Import the shared container limits record's default getter.
/// What:
///     `default_gate_limits()` answers the package's shared limits record with its measured container bounds.
/// Why:
///     `container_run_arguments` takes that record and overrides its memory,
///     CPU and process values with the libtest build's own measured bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limits = { ...defaultGateLimits(), memory: LIBTEST_CONTAINER_MEMORY, cpus: LIBTEST_CONTAINER_CPUS, pidsLimit: LIBTEST_CONTAINER_PIDS_LIMIT };
/// ```
use git_policy_cli_container_tests::remote_prepare_gate_images_bounds::default_gate_limits;
/// Import the shared wrapper snapshot copy.
/// What:
///     `copy_wrapper_snapshot(packageRoot, context, extra)` copies the wrapper package and its linked crates into the
///     snapshot folder with their relative links intact.
/// Why:
///     `make_build_context` fills the container's build context with that repository-shaped copy,
///     keeping the copy's own error class name when it refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyWrapperSnapshot } from './native-wrapper-snapshot.ts';
/// ```
use git_policy_cli_container_tests::source_snapshot_wrapper::copy_wrapper_snapshot;
/// Import the ordered string map an optional environment is held in.
/// What:
///     `BTreeMap<String, String>` is a growable map kept in key order,
///     whose sibling `HashMap` orders its keys unpredictably;
///     the build functions take an optional one as the container's environment.
/// Why:
///     `container_run_arguments` passes it to the shared limit builder,
///     and the map keeps the container's variable names in a deterministic order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readonly environment?: ReadonlyMap<string, string>;
/// ```
use std::collections::BTreeMap;
/// Import the file options builder used to append to the build log.
/// What:
///     `OpenOptions` states how a file is opened (create,
///     append,
///     read or write) before `open` returns it;
///     the sibling `File::create` truncates instead of appending.
/// Why:
///     `pack_the_binary` appends the build facts to the container's build log without erasing the artifact lines already
///     there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(buildLogPath, appended);
/// ```
use std::fs::OpenOptions;
/// Import the shared output trait the appended file is written through.
/// What:
///     `Write` is the standard library trait a byte sink implements;
///     `write_all` writes a whole byte slice and `flush` pushes it out.
/// Why:
///     `pack_the_binary` calls `write_all` on the opened build log to append the build facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(buildLogPath, appended);
/// ```
use std::io::Write;
/// Import the Unix extension trait that states a directory builder's permission bits.
/// What:
///     `DirBuilderExt` is the trait whose `mode` sets the permission bits on a `DirBuilder` before it creates a folder.
/// Why:
///     `make_folder` calls `builder.mode(FOLDER_MODE)`,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path,
///     whose owned sibling is `PathBuf`;
///     `make_build_context` passes one to the snapshot copy.
/// Why:
///     The functions take the package root borrowed and only convert the context text to a path for the snapshot copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathLike } from 'node:fs';
/// ```
use std::path::Path;

/// Remove one path recursively or as a single file,
/// ignoring absence.
fn remove_path_force(path: &str) -> Result<(), CheckGuestForcedActError> {
    // Inspect the path first so a file and a folder each take their own call.
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(CheckGuestForcedActError::plain(error.to_string())),
    };
    let removed: std::io::Result<()> = if metadata.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    };
    return match removed {
        Ok(()) => Ok(()),
        Err(error) => Err(CheckGuestForcedActError::plain(error.to_string())),
    };
}

/// Make one folder recursively with owner-only permissions.
fn make_folder(path: &str) -> Result<(), CheckGuestForcedActError> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true).mode(FOLDER_MODE);
    return match builder.create(path) {
        Ok(()) => Ok(()),
        Err(error) => Err(CheckGuestForcedActError::plain(error.to_string())),
    };
}

/// Copy the wrapper snapshot into the container build context.
fn make_build_context(
    package_root: &Path,
    context: &str,
) -> Result<(), CheckGuestForcedActError> {
    remove_path_force(context)?;
    make_folder(context)?;
    return match copy_wrapper_snapshot(package_root, Path::new(context), &[]) {
        Ok(()) => Ok(()),
        Err(error) => Err(CheckGuestForcedActError::named(
            error.name(),
            error.to_string(),
        )),
    };
}

/// Build the libtest container argument array.
fn container_run_arguments(
    context: &str,
    environment: Option<&BTreeMap<String, String>>,
) -> Vec<String> {
    // Take the shared limits record through its public entry point, then set
    // the measured values of this build.
    let mut limits = default_gate_limits();
    limits.memory = LIBTEST_CONTAINER_MEMORY.to_owned();
    limits.cpus = LIBTEST_CONTAINER_CPUS;
    limits.pids_limit = LIBTEST_CONTAINER_PIDS_LIMIT;
    let mut arguments: Vec<String> = vec![String::from("run"), String::from("--rm")];
    arguments.extend(run_limit_arguments_for(&limits, environment));
    arguments.push(format!(
        "--volume={context}:{CONTAINER_SOURCE_ROOT}:rw"
    ));
    arguments.push(format!(
        "--workdir={CONTAINER_SOURCE_ROOT}/{CONTAINER_CRATE_PATH}"
    ));
    arguments.push(LIBTEST_IMAGE.to_owned());
    for word in [
        "cargo",
        "zigbuild",
        "--release",
        "--locked",
        "--features",
        "test-only-switches",
        "--lib",
        "--tests",
    ] {
        arguments.push(String::from(word));
    }
    arguments.push(format!("--target={LIBTEST_TARGET}"));
    arguments.push(String::from("--message-format=json"));
    return arguments;
}

/// Pack one built executable into the pushed archive for the guest.
fn pack_the_binary<Runner: ProgramRunner>(
    runner: &mut Runner,
    options: &GuestDriverOptions,
    context: &str,
    executable: &str,
) -> Result<String, CheckGuestForcedActError> {
    // The built file must stand below the folder the container mounted.
    if !executable.starts_with(CONTAINER_SOURCE_ROOT_PREFIX) {
        return Err(CheckGuestForcedActError::guest_driver(format!(
            "cargo reported the library's test target at {executable}, which is not under the folder the container mounted ({CONTAINER_SOURCE_ROOT}), so this reading cannot say which file on this host holds it"
        )));
    }
    // Translate the container path into this run's snapshot folder.
    let on_this_host: String = join_posix(&[
        context.to_owned(),
        executable[CONTAINER_SOURCE_ROOT_PREFIX.len()..].to_owned(),
    ]);
    let staging: String = join_posix(&[options.log_dir.clone(), String::from("libtest")]);
    remove_path_force(staging.as_str())?;
    make_folder(staging.as_str())?;
    let name_in_the_guest: String = basename_posix(LIBTEST_BINARY_IN_THE_GUEST);
    let staged_binary: String = join_posix(&[staging.clone(), name_in_the_guest]);
    if let Err(error) = std::fs::copy(on_this_host.as_str(), staged_binary.as_str()) {
        return Err(CheckGuestForcedActError::plain(error.to_string()));
    }
    // Pack the staging folder into the archive the guest unpacks.
    let archive: String = join_posix(&[options.log_dir.clone(), LIBTEST_ARCHIVE_NAME.to_owned()]);
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: options.log_dir.clone(),
    };
    let tar_arguments: Vec<String> = vec![
        String::from("--create"),
        String::from("--gzip"),
        String::from("--file"),
        archive.clone(),
        String::from("--directory"),
        staging,
        String::from("."),
    ];
    host(
        runner,
        &log_folder,
        "tar",
        tar_arguments.as_slice(),
        "host-libtest-pack.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    // Append the build facts to the build log, with the archive's byte size.
    let archive_bytes: u64 = match std::fs::metadata(archive.as_str()) {
        Ok(metadata) => metadata.len(),
        Err(error) => return Err(CheckGuestForcedActError::plain(error.to_string())),
    };
    let appended: String = [
        format!("libtest-image {LIBTEST_IMAGE}"),
        format!("libtest-executable {executable}"),
        format!("libtest-executable-on-this-host {on_this_host}"),
        format!("libtest-archive-bytes {archive_bytes}"),
        format!("libtest-guest-path {LIBTEST_BINARY_IN_THE_GUEST}"),
        String::new(),
    ]
    .join("\n");
    let build_log_path: String = join_posix(&[
        options.log_dir.clone(),
        LIBTEST_BUILD_LOG.to_owned(),
    ]);
    let mut file = match OpenOptions::new()
        .create(true)
        .append(true)
        .open(build_log_path.as_str())
    {
        Ok(opened) => opened,
        Err(error) => return Err(CheckGuestForcedActError::plain(error.to_string())),
    };
    if let Err(error) = file.write_all(appended.as_bytes()) {
        return Err(CheckGuestForcedActError::plain(error.to_string()));
    }
    return Ok(archive);
}

/// Build the libtest binary in the container and pack it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const archive = await buildTheLibtestBinary({ chosen });
/// ```
pub fn build_the_libtest_binary<Runner: ProgramRunner>(
    runner: &mut Runner,
    options: &GuestDriverOptions,
    package_root: &Path,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<String, CheckGuestForcedActError> {
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: options.log_dir.clone(),
    };
    // Refuse before copying anything when the measured image is absent.
    let exists_request: GuestHostCommandRequest = GuestHostCommandRequest {
        program: String::from("podman"),
        args: vec![
            String::from("image"),
            String::from("exists"),
            LIBTEST_IMAGE.to_owned(),
        ],
        timeout_milliseconds: HOST_COMMAND_TIMEOUT_MS,
    };
    let stands: i32 = status_of(runner, &exists_request)?;
    if stands != 0 {
        return Err(CheckGuestForcedActError::guest_driver(format!(
            "the image {LIBTEST_IMAGE} does not stand on this host, so no container can build the forced act's arm; build it once as that tag from {LIBTEST_IMAGE_CONTAINERFILE_FILE}, whose own first lines carry the command that does, and run this step again (the log of the run that found it absent is in {})",
            options.log_dir
        )));
    }
    // Copy the wrapper snapshot into the context the container mounts.
    let context: String = join_posix(&[
        options.log_dir.clone(),
        String::from("snapshot"),
    ]);
    make_build_context(package_root, context.as_str())?;
    // Build the library test target in the container and read its artifact.
    let run_arguments: Vec<String> =
        container_run_arguments(context.as_str(), environment);
    host(
        runner,
        &log_folder,
        "podman",
        run_arguments.as_slice(),
        LIBTEST_BUILD_LOG,
        LIBTEST_BUILD_TIMEOUT_MS,
    )?;
    let build_log_path: String = join_posix(&[
        options.log_dir.clone(),
        LIBTEST_BUILD_LOG.to_owned(),
    ]);
    let build_log: String = read_log(build_log_path.as_str())?;
    let executable: String = executable_of(build_log.as_str(), LIBTEST_BUILD_LOG)?;
    return pack_the_binary(runner, options, context.as_str(), executable.as_str());
}

/// Push the archive a build packed into the guest's shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pushTheLibtestBinary({ chosen });
/// ```
pub fn push_the_libtest_binary<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    backend: &GuestBackend,
    options: &GuestDriverOptions,
) -> Result<(), CheckGuestForcedActError> {
    // The archive must exist in this run's own log folder.
    let archive: String = join_posix(&[
        options.log_dir.clone(),
        LIBTEST_ARCHIVE_NAME.to_owned(),
    ]);
    let absent = match std::fs::metadata(archive.as_str()) {
        Ok(_) => false,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
        Err(error) => return Err(CheckGuestForcedActError::plain(error.to_string())),
    };
    if absent {
        return Err(CheckGuestForcedActError::guest_driver(format!(
            "this run holds no {LIBTEST_ARCHIVE_NAME} in {}, so there is no binary to push: run the driver's 'build' step first, which builds it in {LIBTEST_IMAGE} and packs it there",
            options.log_dir
        )));
    }
    // Make the shared folder where the backend mounts none, once per guest.
    let chosen: GuestChosen = chosen_of(options);
    ensure_guest_shared_folder(runner, prepared, backend, &chosen)?;
    let mut arguments: Vec<String> = backend.mvm_argument_words.clone();
    arguments.push(String::from("push"));
    arguments.push(options.name.clone());
    arguments.push(archive);
    arguments.push(backend.push_destination_of(LIBTEST_ARCHIVE_NAME));
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: options.log_dir.clone(),
    };
    host(
        runner,
        &log_folder,
        "mvm",
        arguments.as_slice(),
        "guest-push-libtest.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    return Ok(());
}

/// The guest facts of one run,
/// for callers that need the smaller record.
pub fn libtest_facts(options: &GuestDriverOptions) -> git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts {
    return facts_of(options);
}

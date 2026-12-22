//! Building,
//! packing and pushing the forced act's libtest binary.
//!
//! What:
//!  Builds the library test target in the measured container image at the
//!  crate's own path,
//!  packs its executable as one archive and pushes that
//!  archive into the guest.
//! Why:
//!  A guest arm started with `cargo nextest run` compiles whatever the round
//!  pushed;
//!  this host-side build gives both arms the round's own binary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await buildTheLibtestBinary({ chosen });
//! await pushTheLibtestBinary({ chosen });
//! ```

use crate::check_guest_forced_act_constants::CONTAINER_CRATE_PATH;
use crate::check_guest_forced_act_constants::CONTAINER_SOURCE_ROOT;
use crate::check_guest_forced_act_constants::CONTAINER_SOURCE_ROOT_PREFIX;
use crate::check_guest_forced_act_constants::LIBTEST_ARCHIVE_NAME;
use crate::check_guest_forced_act_constants::LIBTEST_BINARY_IN_THE_GUEST;
use crate::check_guest_forced_act_constants::LIBTEST_BUILD_LOG;
use crate::check_guest_forced_act_constants::LIBTEST_BUILD_TIMEOUT_MS;
use crate::check_guest_forced_act_constants::LIBTEST_CONTAINER_CPUS;
use crate::check_guest_forced_act_constants::LIBTEST_CONTAINER_MEMORY;
use crate::check_guest_forced_act_constants::LIBTEST_CONTAINER_PIDS_LIMIT;
use crate::check_guest_forced_act_constants::LIBTEST_IMAGE;
use crate::check_guest_forced_act_constants::LIBTEST_IMAGE_CONTAINERFILE_FILE;
use crate::check_guest_forced_act_constants::LIBTEST_TARGET;
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
use crate::check_guest_forced_act_execution::chosen_of;
use crate::check_guest_forced_act_execution::facts_of;
use crate::check_guest_forced_act_libtest_artifact::executable_of;
use git_policy_cli_container_tests::base_image_command_store::run_limit_arguments_for;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
use git_policy_cli_container_tests::guest_execution_host_command::host;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::{
    read_log,
    status_of,
};
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_bounds::{
    FOLDER_MODE,
    HOST_COMMAND_TIMEOUT_MS,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::{
    basename_posix,
    join_posix,
};
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_step_ending::GuestHostCommandRequest;
use git_policy_cli_container_tests::remote_prepare_gate_images_bounds::default_gate_limits;
use git_policy_cli_container_tests::source_snapshot_wrapper::copy_wrapper_snapshot;
use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::DirBuilderExt;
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

//! What:
//!  Gives the store's path a dataset of the guest's own pool and runs the
//!  publication-fsync probe against a dataset beside it.
//! Why:
//!  The store's arms need the ZFS dataset the design assumes,
//!  and the fsync
//!  probe's own markers prove the guest ran it.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_detached::{
    detached_step,
    guest_script,
};
use crate::check_guest_adoption_fixture::{
    ARM_TIMEOUT_MILLISECONDS,
    FINISH_MARGIN_MILLISECONDS,
    FSYNC_FOLDER,
    FSYNC_ROUND_FOLDER,
    FSYNC_ROUNDS,
    OPEN_ZFS_PATH,
    PROBE_DATASET,
    STORE_DATASET,
    STORE_PATH,
    STORE_POOL,
    STORE_POOL_IMAGE,
    expected_fsync_markers,
    probe_source_path,
};
use git_policy_cli_container_tests::guest_execution_host_command::host;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::read_log;
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// The store's own dataset-creating step log.
pub const STORE_DATASET_LOG: &str = "guest-store-dataset.log";

/// The log the publication-fsync step writes inside the guest's shared folder.
pub const FSYNC_STEP_LOG: &str = "guest-store-fsync.log";

/// The publication-fsync probe's own log.
pub const FSYNC_LOG: &str = "store-fsync.log";

/// Make the ZFS pool and the two datasets the store's arms write on.
pub fn store_dataset<Runner: ProgramRunner>(
    runner: &mut Runner,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<(), GuestScriptRefusal> {
    let script: String = [
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("mkdir --parents \"$(dirname {STORE_POOL_IMAGE})\""),
        format!(
            "if ! zpool list -H -o name | grep --quiet '^{STORE_POOL}$'; then truncate --size 1G {STORE_POOL_IMAGE}; zpool create -f {STORE_POOL} {STORE_POOL_IMAGE}; fi"
        ),
        format!(
            "zfs list -H -o name {STORE_DATASET} > /dev/null 2>&1 || zfs create {STORE_DATASET}"
        ),
        format!("zfs set mountpoint={STORE_PATH} {STORE_DATASET}"),
        format!(
            "zfs list -H -o name {PROBE_DATASET} > /dev/null 2>&1 || zfs create {PROBE_DATASET}"
        ),
        format!("zfs set mountpoint={FSYNC_FOLDER} {PROBE_DATASET}"),
        format!("chmod 0755 {STORE_PATH} {FSYNC_FOLDER}"),
        format!("findmnt --target {STORE_PATH} --output SOURCE --noheadings --first-only"),
    ]
    .join("\n");
    let _pulled: String = guest_script(
        runner,
        target,
        chosen,
        script.as_str(),
        STORE_DATASET_LOG,
        ARM_TIMEOUT_MILLISECONDS,
    )?;
    return Ok(());
}

/// Run the store's publication cost against a dataset of the store's own pool.
pub fn publication_fsync<Runner: ProgramRunner>(
    runner: &mut Runner,
    prepared: &mut PreparedGuests,
    target: &AdoptionGuestTarget,
    chosen: &GuestChosen,
) -> Result<String, GuestScriptRefusal> {
    let probe: String = probe_source_path();
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    let mut push_words: Vec<String> = target.backend.mvm_argument_words.clone();
    push_words.push(String::from("push"));
    push_words.push(chosen.name.clone());
    push_words.push(probe);
    push_words.push(target.backend.push_destination_of("probe-reaches-storage.py"));
    host(
        runner,
        &log_folder,
        "mvm",
        push_words.as_slice(),
        "guest-push-probe.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    let probe_in_guest: String = format!(
        "{}/probe-reaches-storage.py",
        target.words.guest_shared_folder
    );
    let script: String = [
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("mkdir --parents {FSYNC_ROUND_FOLDER}"),
        format!(
            "pool_device=$(findmnt --target {STORE_POOL_IMAGE} --output SOURCE --noheadings --first-only)"
        ),
        String::from("test -n \"$pool_device\""),
        String::from(
            "pool_disk=$(lsblk --noheadings --output PKNAME --paths \"$pool_device\")",
        ),
        format!(
            "python3 -I {probe_in_guest} {FSYNC_ROUND_FOLDER} {FSYNC_ROUNDS} --pool-device \"$(basename \"$pool_device\")\" --pool-disk \"$(basename \"$pool_disk\")\" > /mnt/shared/{FSYNC_LOG} 2>&1"
        ),
    ]
    .join("\n");
    let _step_log: String = detached_step(
        runner,
        prepared,
        target,
        chosen,
        script.as_str(),
        FSYNC_STEP_LOG,
        ARM_TIMEOUT_MILLISECONDS,
        ARM_TIMEOUT_MILLISECONDS + FINISH_MARGIN_MILLISECONDS,
    )?;
    let pulled_path: String = join_posix(&[
        chosen.log_dir.clone(),
        String::from(FSYNC_LOG),
    ]);
    let mut pull_words: Vec<String> = target.backend.mvm_argument_words.clone();
    pull_words.push(String::from("pull"));
    pull_words.push(chosen.name.clone());
    pull_words.push(format!(
        "{}/{}",
        target.words.guest_shared_folder, FSYNC_LOG
    ));
    pull_words.push(pulled_path.clone());
    host(
        runner,
        &log_folder,
        "mvm",
        pull_words.as_slice(),
        "host-pull-store-fsync.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    let pulled: String = read_log(pulled_path.as_str())?;
    require_markers(
        pulled.as_str(),
        &expected_fsync_markers(),
        "the pulled publication-fsync log",
        "the guest ran the probe without that arm",
    )?;
    return Ok(pulled);
}

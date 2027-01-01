//! What:
//!  Gives the store's path a dataset of the guest's own pool and runs the
//!  publication-fsync probe against a dataset beside it.
//! Why:
//!  The store's arms need the ZFS dataset the design assumes,
//!  and the fsync probe's own markers prove the guest ran it.

/// Import the resolved adoption guest target.
///
/// What:
///     `AdoptionGuestTarget` pairs the backend record with the script words resolved for it;
///     its sibling a bare `GuestBackend` lacks the shared-folder words the pull path reads.
/// Why:
///     the store dataset and fsync steps pass the target to their guest helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import this package's detached-step starter and its one-shot script runner.
///
/// What:
///     `detached_step` starts one script that outlives its start command and waits for its status line,
///     and `guest_script` runs one bounded script through `mvm exec`;
///     their sibling running both the same way would either hold the fsync probe's command open
///     or detach the short dataset step.
/// Why:
///     `store_dataset` runs as one bounded script while the fsync probe runs detached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { detachedStep, guestScript } from './check-guest-adoption-detached.ts';
/// ```
use crate::check_guest_adoption_detached::{
    detached_step,
    guest_script,
};
/// Import the store and fsync fixture constants and markers.
///
/// What:
///     `ARM_TIMEOUT_MILLISECONDS` bounds each step and `FINISH_MARGIN_MILLISECONDS` the host's extra wait,
///     `FSYNC_FOLDER` and `FSYNC_ROUND_FOLDER` are the probe's folders in the guest,
///     `FSYNC_ROUNDS` its round count,
///     `OPEN_ZFS_PATH` the guest's OpenZFS userspace path,
///     `PROBE_DATASET` and `STORE_DATASET` the two datasets,
///     `STORE_PATH` the store's path,
///     `STORE_POOL` and `STORE_POOL_IMAGE` the pool and its image,
///     `expected_fsync_markers` the lines the fsync log must hold,
///     and `probe_source_path` the probe script's host path;
///     their sibling literals here would drift from the adoption fixture.
/// Why:
///     the dataset script creates those datasets and the fsync step pushes and runs that probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   ARM_TIMEOUT_MILLISECONDS, FINISH_MARGIN_MILLISECONDS, FSYNC_FOLDER, FSYNC_ROUND_FOLDER,
///   FSYNC_ROUNDS, OPEN_ZFS_PATH, PROBE_DATASET, STORE_DATASET, STORE_PATH, STORE_POOL,
///   STORE_POOL_IMAGE, expectedFsyncMarkers, probeSourcePath,
/// } from './check-guest-adoption-fixture.ts';
/// ```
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
/// Import the visible host command runner.
///
/// What:
///     `host` runs one logged host command and refuses a nonzero exit status;
///     its sibling calling the operating system here would skip the step log.
/// Why:
///     the fsync step pushes the probe and pulls its log through visible host commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { host } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::host;
/// Import the injectable process boundary the guest commands run through.
///
/// What:
///     `ProgramRunner` is the trait whose real implementation starts host processes and whose fake records them;
///     its sibling calling the operating system directly would make these steps untestable without a guest.
/// Why:
///     both steps hand the passed runner to their guest helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the reader of one pulled host log file.
///
/// What:
///     `read_log` reads a host log file as text;
///     its sibling `std::fs::read_to_string` would answer a raw error instead of the shared refusal.
/// Why:
///     the fsync step reads the pulled probe log back through it before judging it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readLog } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::read_log;
/// Import the timeout bound for one visible host command.
///
/// What:
///     `HOST_COMMAND_TIMEOUT_MS` is the bound in milliseconds one visible host command may take;
///     its sibling a literal here would drift from the shared bounds.
/// Why:
///     the fsync step's push and pull host commands are bounded by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOST_COMMAND_TIMEOUT_MS } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the record of a guest's log folder.
///
/// What:
///     `GuestLogFolder` wraps the host log folder one guest command writes its step logs in;
///     its sibling a bare string would let a caller forget to wrap it.
/// Why:
///     the fsync step's `host` calls take the log folder record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestLogFolder } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
/// Import the check that refuses a log lacking an expected line.
///
/// What:
///     `require_markers` refuses a log that misses an expected line;
///     its sibling a substring search anywhere in the log would accept a marker in the wrong place.
/// Why:
///     the pulled fsync log must prove the probe ran its two arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireMarkers } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::require_markers;
/// Import the record of the guest name and log folder this run chose.
///
/// What:
///     `GuestChosen` holds the guest's name and the folder its host logs go in;
///     its sibling passing the two strings separately would let them drift apart.
/// Why:
///     both steps read the guest name and log folder from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the POSIX path joiner for guest paths.
///
/// What:
///     `join_posix` joins path segments with forward slashes regardless of the host's separator;
///     its sibling `std::path::join` would use the host separator inside the guest's POSIX paths.
/// Why:
///     the fsync log's pulled path is a guest-side POSIX path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { joinPosix } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
/// Import the refusal type these steps answer on a failed step or a bad log.
///
/// What:
///     `GuestScriptRefusal` carries the refusal's class name and its sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     both steps answer their refusals in that shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the shared-folder preparation state the detached step hands on.
///
/// What:
///     `PreparedGuests` records which guests already have a shared folder so it is made once;
///     its sibling passing a fresh value each step would re-create the folder.
/// Why:
///     the fsync step's detached run makes the guest's shared folder only once through this state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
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
    push_words.push(
        target
            .backend
            .push_destination_of("probe-reaches-storage.py"),
    );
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
    let pulled_path: String = join_posix(&[chosen.log_dir.clone(), String::from(FSYNC_LOG)]);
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

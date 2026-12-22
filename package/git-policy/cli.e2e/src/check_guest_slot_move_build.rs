//! What:
//!  The slot-state guest driver's build of the arm target:
//!  the paths its script names,
//!  the script itself,
//!  and the detached start whose end the host waits for.
//! Why:
//!  The build takes minutes and a guest agent can lose a long command's result,
//!  so the TypeScript starts the script under `setsid nohup`,
//!  appends the status line and waits for that line and the pulled log.
//!  The shared detached start and completion operations own that order here too.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await startDetachedGuestScript({ chosen, script: theCrateBuildScript(), log: BUILD_LOG, timeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS, nameCheck: 'launcher' });
//! return await awaitDetachedGuestScript({ chosen, log: BUILD_LOG, finishTimeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS });
//! ```

use crate::check_guest_slot_move_error::CheckGuestSlotMoveError;
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use std::cell::RefCell;

/// What:
///  Where the crate is unpacked and built inside the guest.
/// Why:
///  Every account may traverse this folder and the arm's script names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_DIR = '/opt/git-policy-cli-slot-state';
/// ```
pub const CRATE_DIR: &str = "/opt/git-policy-cli-slot-state";

/// What:
///  The pool this driver makes for the arm.
/// Why:
///  The arm's checkout dataset and clone are made on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL = 'git-policy-cli-slot-state';
/// ```
pub const POOL: &str = "git-policy-cli-slot-state";

/// What:
///  The file-backed vdev the pool stands on.
/// Why:
///  The guest script truncates and creates the pool from this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL_IMAGE = '/var/lib/git-policy-cli-slot-state-fixture/pool.img';
/// ```
const POOL_IMAGE: &str = "/var/lib/git-policy-cli-slot-state-fixture/pool.img";

/// What:
///  The folder the pool's vdev stands in.
/// Why:
///  The guest script makes this folder before it truncates the vdev.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL_IMAGE_FOLDER = '/var/lib/git-policy-cli-slot-state-fixture';
/// ```
const POOL_IMAGE_FOLDER: &str = "/var/lib/git-policy-cli-slot-state-fixture";

/// What:
///  The checkout the arm registers,
///  clones and removes.
/// Why:
///  The arm names it under the guest's own root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHECKOUT = '/root/slot-state-checkout';
/// ```
pub const CHECKOUT: &str = "/root/slot-state-checkout";

/// What:
///  The OpenZFS userspace the guest built.
/// Why:
///  Every `zfs` and `zpool` the arm runs comes from this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SBIN = '/opt/openzfs-2.4.4/sbin';
/// ```
pub const SBIN: &str = "/opt/openzfs-2.4.4/sbin";

/// What:
///  How long the guest's build may take,
///  in milliseconds.
/// Why:
///  The measured build took minutes and the host waits this long before refusing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_BUILD_TIMEOUT_MS = 2_400_000;
/// ```
const CRATE_BUILD_TIMEOUT_MS: i64 = 2_400_000;

/// What:
///  How much longer the host waits than the build's own bound.
/// Why:
///  The guest needs room to write the status line the host reads after the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_FINISH_MARGIN_MS = 180_000;
/// ```
const BUILD_FINISH_MARGIN_MS: i64 = 180_000;

/// What:
///  The log the build writes into the guest's shared folder.
/// Why:
///  The host reads its status line and pulls this log back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_LOG = 'slot-state-crate-build.log';
/// ```
const BUILD_LOG: &str = "slot-state-crate-build.log";

/// What:
///  The shell script that unpacks the archive,
///  makes the pool and builds the target.
/// Why:
///  The guest's script must name the same paths the driver exports to the arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theCrateBuildScript(): string { return [...].join('\n'); }
/// ```
pub fn the_crate_build_script() -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("set -eu"));
    lines.push(String::from(
        "if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi",
    ));
    lines.push(format!("rm --recursive --force {CRATE_DIR}"));
    lines.push(format!("mkdir --parents {CRATE_DIR}"));
    lines.push(format!(
        "tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIR}"
    ));
    lines.push(format!("mkdir --parents {POOL_IMAGE_FOLDER}"));
    lines.push(format!(
        "if ! {SBIN}/zpool list -H -o name {POOL} > /dev/null 2>&1; then"
    ));
    lines.push(format!("  truncate --size 1G {POOL_IMAGE}"));
    lines.push(format!(
        "  {SBIN}/zpool create -f -O mountpoint=none {POOL} {POOL_IMAGE}"
    ));
    lines.push(String::from("fi"));
    lines.push(format!("mkdir --parents {CHECKOUT}"));
    lines.push(format!("cd {CRATE_DIR}/package/git-policy/cli"));
    lines.push(String::from("export PATH=/root/.cargo/bin:$PATH"));
    lines.push(String::from(
        "cargo build --release --test native_binary --locked --features test-only-switches -j 2 > /root/slot-state-build.log 2>&1",
    ));
    lines.push(String::from("tail --lines=3 /root/slot-state-build.log"));
    return lines.join("\n");
}

/// What:
///  Start the guest's build detached and wait for its pulled log.
/// Why:
///  The host starts the launcher,
///  waits for the `DONE=` line and pulls the log,
///  refusing a missing or nonzero ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startDetachedGuestScript({ chosen, script, log: BUILD_LOG, timeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS, nameCheck: 'launcher' });
/// return await awaitDetachedGuestScript({ chosen, log: BUILD_LOG, finishTimeoutMilliseconds: CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS });
/// ```
pub fn build_detached<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    words: &GuestScriptBackendWords,
    chosen: &GuestChosen,
    prepared: &mut PreparedGuests,
) -> Result<String, CheckGuestSlotMoveError> {
    let script: String = the_crate_build_script();
    let runner_cell: RefCell<&mut Runner> = RefCell::new(runner);
    let prepared_cell: RefCell<&mut PreparedGuests> = RefCell::new(prepared);
    let started = {
        let ensure = |call_chosen: &GuestChosen, _call_words: &GuestScriptBackendWords| {
            let mut runner_ref = runner_cell.borrow_mut();
            let mut prepared_ref = prepared_cell.borrow_mut();
            return ensure_guest_shared_folder(
                &mut **runner_ref,
                &mut **prepared_ref,
                backend,
                call_chosen,
            );
        };
        let run_required = |request: &GuestStepCommandRequest| {
            let mut runner_ref = runner_cell.borrow_mut();
            return run_required_step_command(&mut **runner_ref, request);
        };
        let run_quiet = |request: &GuestQuietCommandRequest| {
            let mut runner_ref = runner_cell.borrow_mut();
            return run_quiet_step_command(&mut **runner_ref, request);
        };
        start_detached_guest_script(
            chosen,
            script.as_str(),
            BUILD_LOG,
            CRATE_BUILD_TIMEOUT_MS,
            GuestNameCheck::Launcher,
            words,
            ensure,
            run_required,
            run_quiet,
        )
    };
    if let Err(refusal) = started {
        return Err(CheckGuestSlotMoveError::from(refusal));
    }
    let runner_ref: &mut Runner = runner_cell.into_inner();
    let _prepared_ref: &mut PreparedGuests = prepared_cell.into_inner();
    return match complete_detached_with_runner(
        runner_ref,
        words,
        chosen,
        BUILD_LOG,
        CRATE_BUILD_TIMEOUT_MS + BUILD_FINISH_MARGIN_MS,
    ) {
        Ok(pulled) => Ok(pulled),
        Err(refusal) => Err(CheckGuestSlotMoveError::from(refusal)),
    };
}

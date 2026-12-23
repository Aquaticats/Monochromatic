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

/// Import the driver's typed error record.
/// What:
///     `CheckGuestSlotMoveError` holds a shared-helper refusal or a snapshot verification error,
/// keeping the original class name beside the sentence.
/// Why:
///     The detached build returns that error when a helper refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestSlotMoveError } from './check-guest-slot-move-error.ts';
/// ```
use crate::check_guest_slot_move_error::CheckGuestSlotMoveError;
/// Import the shared detached-script completion.
/// What:
///     `complete_detached_with_runner` waits for one detached script's status line through the runner and pulls its log.
/// Why:
///     The detached build waits that way for the crate build script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await awaitDetachedGuestScript({ chosen, log: BUILD_LOG, finishTimeoutMilliseconds });
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_completion::complete_detached_with_runner;
/// Import the shared shared-folder preparation.
/// What:
///     `ensure_guest_shared_folder` makes the guest's shared folder once and records the guest in `PreparedGuests`.
/// Why:
///     The detached start receives it as its callback to prepare the share before launching.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ensureTheGuestSharedFolder({ chosen, backend });
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::ensure_guest_shared_folder;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run steps and host queries.
/// Why:
///     The detached build is generic in `Runner: ProgramRunner` so tests pass a recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the shared step runners.
/// What:
///     `run_required_step_command` and `run_quiet_step_command` wrap the runner with their log and failure behaviour.
/// Why:
///     The detached start takes both as the logged and quiet command callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runQuietStepCommand, runRequiredStepCommand } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_step_commands::{
    run_quiet_step_command,
    run_required_step_command,
};
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     The detached build takes the resolved backend to build its script words and shared-folder command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the provider-aware backend words record.
/// What:
///     `GuestScriptBackendWords` holds the guest name words,
///     hostname rule and shared folder that guest script helpers read.
/// Why:
///     The build takes one from the caller to name and quote paths in the crate-build script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptBackendWords } from './mvm-guest-backend-words.ts';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the chosen guest name and log folder record.
/// What:
///     `GuestChosen` holds the guest's name and its log folder.
/// Why:
///     The detached build takes one to name its guest and write its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the shared detached guest script starter.
/// What:
///     `start_detached_guest_script` writes and pushes a detached script's files,
///     prepares the share through the callbacks and starts the launcher.
/// Why:
///     The detached build starts its crate-build script through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startDetachedGuestScript } from './mvm-guest-detached-script.ts';
/// ```
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
/// Import the choice of whether a started script's hostname check runs.
/// What:
///     `GuestNameCheck::Launcher` puts the hostname check in the launcher script only.
/// Why:
///     The crate-build launcher refuses a wrong guest before the build starts,
///     while the build script itself carries no check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nameCheck: 'launcher'
/// ```
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
/// Import the record of which guests already had their shared folder prepared.
/// What:
///     `PreparedGuests` remembers each guest name whose shared folder was already made.
/// Why:
///     The detached build hands its caller's preparation state to the shared start and completion helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the two request records the runner closures take.
/// What:
///     `GuestStepCommandRequest` holds a logged step's log folder,
///     program,
///     argument words,
///     log and bound;
///     `GuestQuietCommandRequest` is the same without a log.
/// Why:
///     The detached build hands these to the shared command callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GuestStepCommandRequest { logDirectory: string; program: string; argumentWords: string[]; log: string; timeoutMilliseconds: number }
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
/// Import `RefCell` for sharing one mutable runner across helper closures.
/// What:
///     `RefCell` gives interior mutable access while each closure keeps an immutable capture.
/// Why:
///     The detached start's callbacks each borrow the one runner the build borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // one runner object shared by the closures
/// ```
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

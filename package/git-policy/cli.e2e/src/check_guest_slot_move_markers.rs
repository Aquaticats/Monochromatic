//! What:
//!  The slot-state driver's arm script and the marker lines its pulled log must hold.
//! Why:
//!  The TypeScript driver greps twenty-five fixed lines out of the guest's arm log
//!  and refuses a pulled log that lacks any of them,
//!  so a green arm that printed nothing fails instead of passing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const EXPECTED_MARKERS = ['SLOT-STATE mounted ...', ...] as const;
//! const arm = ['set -eu', ...EXPECTED_MARKERS.map(...), 'cp ...'].join('\n');
//! ```

/// Import the constants naming the guest checkout,
/// crate folder,
/// pool and OpenZFS sbin.
/// What:
///     `CHECKOUT` is the guest's checkout folder,
///     `CRATE_DIR` the unpacked crate folder,
///     `POOL` the pool name and `SBIN` the OpenZFS tools folder.
/// Why:
///     The arm script quotes all four into its commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHECKOUT, CRATE_DIR, POOL, SBIN } from './check-guest-slot-move-build.ts';
/// ```
use crate::check_guest_slot_move_build::{
    CHECKOUT,
    CRATE_DIR,
    POOL,
    SBIN,
};
/// Import the driver's typed error record.
/// What:
///     `CheckGuestSlotMoveError` holds a shared-helper refusal or a snapshot verification error,
/// keeping the original class name beside the sentence.
/// Why:
///     `require_pulled_markers` answers it when a pulled arm log lacks an expected marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CheckGuestSlotMoveError } from './check-guest-slot-move-error.ts';
/// ```
use crate::check_guest_slot_move_error::CheckGuestSlotMoveError;
/// Import the shared marker scan.
/// What:
///     `missing_markers(text, markers)` answers every marker the log text lacks,
///     in the markers' order.
/// Why:
///     `require_pulled_markers` reports the first missing marker by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { missingMarkers } from './mvm-guest-arm-log.ts';
/// ```
use git_policy_cli_container_tests::guest_script_arm_log::missing_markers;
/// Import the provider-aware backend words record.
/// What:
///     `GuestScriptBackendWords` holds the guest name words,
///     hostname rule and shared folder that guest script helpers read.
/// Why:
///     `arm_script` takes it to quote the shared arm log path and the guest-name guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptBackendWords } from './mvm-guest-backend-words.ts';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the shell quoting helper.
/// What:
///     `shell_quote` wraps one argument word in single quotes so the guest shell reads it as one value.
/// Why:
///     The arm script quotes the guest name and every marker grep word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from './mvm-guest-script-text.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;

/// What:
///  The log name the guest writes its arm output to inside its shared folder.
/// Why:
///  The launcher names the same log,
///  and the host pulls this file into its own log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pulledPath = join(chosen.logDir, 'slot-state-arm.log');
/// ```
pub const ARM_LOG_NAME: &str = "slot-state-arm.log";

/// What:
///  How long the guest arm may take inside the guest,
///  in milliseconds.
/// Why:
///  The host bound doubles this,
///  and the guest's own timeout fires its margin before the host's stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_TIMEOUT_MS = 900_000;
/// ```
pub const ARM_TIMEOUT_MS: i64 = 900_000;

/// What:
///  The environment variable the arm reads so it never writes on a machine nobody named.
/// Why:
///  The guest arm skips itself unless this variable names its throwaway guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_VARIABLE = 'CLI_GIT_ZFS_SLOT_STATE_GUEST';
/// ```
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_SLOT_STATE_GUEST";

/// What:
///  Where the arm log lives inside the guest.
/// Why:
///  The cargo run writes there,
///  the checks grep there and the copy moves it into the shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '/root/slot-state-arm.log'
/// ```
const GUEST_ARM_LOG: &str = "/root/slot-state-arm.log";

/// What:
///  Where the guest's shared folder holds the pulled arm log.
/// Why:
///  The host pulls this path back into its own log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '/mnt/shared/slot-state-arm.log'
/// ```
const GUEST_SHARED_ARM_LOG: &str = "/mnt/shared/slot-state-arm.log";

/// What:
///  The lines a pulled arm log must hold,
///  in the driver's order.
/// Why:
///  A run passes only when the arm performed every one of them and no `SKIP` line appeared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXPECTED_MARKERS = [...] as const;
/// ```
pub const EXPECTED_MARKERS: [&str; 25] = [
    "SLOT-STATE mounted class=mounted managed clone dataset=",
    "SLOT-STATE record-behind-mount class=cannot be proved",
    "SLOT-STATE unmounted class=known unmounted clone intent=mount-requested",
    "SLOT-STATE scene slot=removal class=known unmounted clone",
    "SLOT-STATE scene slot=aliased-removal class=known unmounted clone",
    "SLOT-STATE pending-add class=pending add",
    "SLOT-STATE pending-removal class=pending removal",
    "MOVE-REFUSAL mounted cause=bound",
    "MOVE-REFUSAL mounted git=refused-busy",
    "MOVE-REFUSAL wrapper-mounted cause=bound status=refused",
    "MOVE-REFUSAL unmounted cause=bound",
    "MOVE-REFUSAL wrapper-unmounted cause=bound status=refused",
    "MOVE-REFUSAL unmounted git=succeeded",
    "REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands",
    "REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone",
    "REMOVAL wrapper-through-a-shell-alias class=known-unmounted-clone status=removed clone=gone records=gone",
    "PRUNE-POINTER intact registration=kept",
    "PRUNE-POINTER restored registration=kept",
    "REPAIR damaged registration=stands",
    "REPAIR pruned registration=gone",
    "SLOT-STATE reused-name class=zfs-clone",
    "SLOT-STATE replaced-folder refused record=kept",
    "SLOT-STATE killed-record-end settled=removed record=ended",
    "SLOT-STATE replaced-after-end class=mounted path=inside-checkout",
    "SLOT-STATE done",
];

/// What:
///  The guest script that builds the arm target and checks every marker line.
/// Why:
///  The script names the arm's paths once and refuses a returned arm that skipped itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arm = [...].join('\n');
/// ```
pub fn arm_script(
    name: &str,
    backend: &GuestScriptBackendWords,
) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("set -eu"));
    lines.push(format!("cd {CRATE_DIR}/package/git-policy/cli"));
    lines.push(String::from("export PATH=/root/.cargo/bin:$PATH"));
    lines.push(format!(
        "export {GUEST_VARIABLE}={}",
        backend.hostname_of(name)
    ));
    lines.push(format!("export CLI_GIT_ZFS_SWEEP_POOL={POOL}"));
    lines.push(format!("export CLI_GIT_ZFS_SWEEP_SBIN={SBIN}"));
    lines.push(format!("export CLI_GIT_ZFS_SWEEP_CHECKOUT={CHECKOUT}"));
    lines.push(String::from(
        "if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level all --filterset \"test(zfs_slot_state_guest)\" > /root/slot-state-arm.log 2>&1; then status=0; else status=$?; fi",
    ));
    lines.push(String::from("tail --lines=60 /root/slot-state-arm.log"));
    lines.push(String::from("test \"$status\" = 0"));
    lines.push(String::from(
        "if grep --quiet '^SKIPPED' /root/slot-state-arm.log; then echo 'the slot-state arm returned without running'; exit 1; fi",
    ));
    for marker in EXPECTED_MARKERS {
        let quoted: String = shell_quote(marker);
        lines.push(format!(
            "if ! grep --quiet --fixed-strings {quoted} {GUEST_ARM_LOG}; then echo 'the slot-state arm printed no line holding:' {quoted}; exit 1; fi"
        ));
    }
    lines.push(format!("cp {GUEST_ARM_LOG} {GUEST_SHARED_ARM_LOG}"));
    return lines.join("\n");
}

/// What:
///  Refuse a pulled log that lacks any marker the arm must print.
/// Why:
///  The driver throws a plain error naming the first missing marker in list order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const marker of EXPECTED_MARKERS)
///   if (!pulled.includes(marker)) throw new Error(`the pulled slot-state log lacks ${marker}; ...`);
/// ```
pub fn require_pulled_markers(pulled: &str) -> Result<(), CheckGuestSlotMoveError> {
    let wanted: Vec<String> = EXPECTED_MARKERS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
    let missing: Vec<String> = missing_markers(pulled, wanted.as_slice());
    if let Some(first) = missing.first() {
        return Err(CheckGuestSlotMoveError::plain(format!(
            "the pulled slot-state log lacks {first}; the guest ran the arm without performing it"
        )));
    }
    return Ok(());
}

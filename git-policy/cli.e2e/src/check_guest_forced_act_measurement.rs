//! The forced-act driver's `user-manager` measurement step.
//!
//! What:
//!  Runs the guest script that reads what the kernel answers a locked holder's
//!  copy before and after `systemctl --user stop`.
//! Why:
//!  The owner's answer of 2026-11-23 stops a locked holder's own unit through the account's own user manager;
//!  this step records that stop's readings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await measureTheStop(chosen);
//! ```

/// Import the six marker lines a completed measurement prints.
/// What:
///     `MEASUREMENT_MARKERS` lists the lines that name each measured phase and variant:
///     documentation,
///     linger,
///     the slot variant,
///     private-mounts,
///     private-users and finished.
/// Why:
///     `measure_the_stop` requires every one in the guest's printed log,
///     so a step that printed no such state fails instead of passing silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MEASUREMENT_MARKERS } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::MEASUREMENT_MARKERS;
/// Import the bound the measurement script is given.
/// What:
///     `MEASUREMENT_TIMEOUT_MS` is 600,000 milliseconds,
///     because the step starts a user manager and two transient units around four reads.
/// Why:
///     `measure_the_stop` runs the measurement script under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MEASUREMENT_TIMEOUT_MS } from './check-guest-forced-act-constants.ts';
/// ```
use crate::check_guest_forced_act_constants::MEASUREMENT_TIMEOUT_MS;
/// Import this driver's error type.
/// What:
///     `CheckGuestForcedActError` is the driver's failure value,
///     carrying the original error class name and the refusal sentence.
/// Why:
///     `measure_the_stop` answers `Result<(), CheckGuestForcedActError>`,
///     so a refused script,
///     missing marker or failed copy keeps the class and words the ported tests assert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("the measurement's log lacks MEASURE phase=finished; the guest made no such state");
/// ```
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
/// Import the four execution helpers the measurement step uses.
/// What:
///     `backend_words_of` builds the guest's backend words,
///     `chosen_of` builds the chosen guest record,
///     `require_log_markers` refuses a log missing a marker and `run_guest_script_with_words` runs one script and returns
///     its log text.
/// Why:
///     The measurement step runs its script,
///     checks its markers and names its guest through those helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { backendWordsOf, chosenOf, requireLogMarkers, runGuestScriptWithWords } from './check-guest-forced-act-execution.ts';
/// ```
use crate::check_guest_forced_act_execution::{
    backend_words_of,
    chosen_of,
    require_log_markers,
    run_guest_script_with_words,
};
/// Import the shared host command runner.
/// What:
///     `host(runner, logFolder, program, args, log, timeout)` runs one logged host command and keeps its log.
/// Why:
///     The measurement step copies the guest log to its evidence name with the host's `cp` through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await host({ chosen, command: 'cp', args: [source, destination], log: 'host-keep-measurement.log' });
/// ```
use git_policy_cli_container_tests::guest_execution_host_command::host;
/// Import the injectable program boundary every command runs through.
/// What:
///     `ProgramRunner` is the trait a runner implements to run one step and one host query.
/// Why:
///     `measure_the_stop` is generic in `Runner: ProgramRunner` so tests pass a scripted runner and run no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramRunner } from './mvm-guest-step-command.ts';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
/// Import the resolved guest backend record.
/// What:
///     `GuestBackend` names the backend,
///     its `mvm` argument words and its hostname rule.
/// Why:
///     `measure_the_stop` takes the resolved backend to build its guest's script words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// Import the bound one host command may take.
/// What:
///     `HOST_COMMAND_TIMEOUT_MS` is the milliseconds one host command may take.
/// Why:
///     The measurement step's `cp` host command runs under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOST_COMMAND_TIMEOUT_MS } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the log folder record the host command takes.
/// What:
///     `GuestLogFolder` holds only the guest's log folder,
///     which the `host` helper needs to place its log.
/// Why:
///     The measurement step builds one from the chosen guest for its `cp` command.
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
///     `measure_the_stop` reads the guest name and log folder from it.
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
///     The measurement step builds one from the options to name its guest and find its logs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from './mvm-guest-guest-facts.ts';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the POSIX path joiner.
/// What:
///     `join_posix` joins path parts with `/` and collapses repeated slashes,
///     the way Node's `path.join` does.
/// Why:
///     The measurement step builds the guest log and evidence paths with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// join(chosen.logDir, log_name);
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// The guest script the measurement step runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', 'ROOT=/var/lib/zfs-forced-act-fixture', ...].join('\n');
/// ```
const MEASUREMENT_SCRIPT: &str = r#"set -eu
ROOT=/var/lib/zfs-forced-act-fixture
SLOT="$ROOT/measure-slot"
DEST="$ROOT/measure-dest"
PROBE="$ROOT/probe.py"
mkdir --parents "$ROOT" "$SLOT" "$DEST"
echo "== the release this guest boots, and the manager it runs"
uname --kernel-release
systemctl --version | head --lines=1
echo "MEASURE phase=documentation"
echo "== the guest own manual on lingering, which starts an account own user manager with no login"
for page in /usr/share/man/man1/loginctl.1.gz; do if test -f "$page"; then echo "page=$page"; gzip --decompress --stdout "$page" | grep --fixed-strings --after-context=6 -- linger || true; fi; done
echo "== lingering, which starts the account own user manager"
loginctl enable-linger root
loginctl show-user root --property=Linger --value
for look in $(seq 1 120); do if systemctl is-active --quiet user@0.service; then break; fi; sleep 0.5; done
systemctl is-active user@0.service
export XDG_RUNTIME_DIR=/run/user/0
export DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus
systemctl --user is-system-running || true
echo "MEASURE phase=linger"
cat > "$PROBE" <<"PROBE_SOURCE"
import ctypes
import errno
import os
import sys
libc = ctypes.CDLL("libc.so.6", use_errno=True)
MS_SLAVE = 1 << 19
MS_REC = 1 << 14
MS_MOVE = 1 << 13
mode, slot, dest = sys.argv[1], sys.argv[2], sys.argv[3]
NS_GET_USERNS = 0xB701
def answer(name, made):
    if made == 0:
        return name + "=accepted"
    return name + "=" + errno.errorcode.get(ctypes.get_errno(), str(ctypes.get_errno()))
if mode == "owner":
    namespace = os.open("/proc/" + slot + "/ns/mnt", os.O_RDONLY)
    print("owner=" + str(os.fstat(libc.ioctl(namespace, NS_GET_USERNS)).st_ino))
    sys.exit(0)
if mode == "move-and-unmount":
    libc.mount(None, b"/", None, MS_REC | MS_SLAVE, None)
    print(answer("move", libc.mount(slot.encode(), dest.encode(), None, MS_MOVE, None)))
print(answer("unmount", libc.umount2(slot.encode(), 0)))
PROBE_SOURCE
measure() {
  variant=$1
  shift
  unit="r11-measure-$variant"
  echo "== one mount at the slot, made in the namespace the manager own tree descends from"
  nsenter --target 1 --mount -- mount --types tmpfs tmpfs "$SLOT"
  nsenter --target 1 --mount -- findmnt --noheadings --output TARGET "$SLOT"
  echo "MEASURE phase=slot variant=$variant"
  systemd-run --user --expand-environment=no --unit="$unit" --property=PrivateMounts=yes "$@" /usr/bin/sleep infinity > /dev/null
  pid=
  for look in $(seq 1 200); do pid=$(systemctl --user show --property=MainPID --value "$unit" 2>/dev/null || true); if test -n "$pid" && test "$pid" != 0; then break; fi; sleep 0.1; done
  namespaces="mnt=$(readlink /proc/$pid/ns/mnt) user=$(readlink /proc/$pid/ns/user) ours=$(readlink /proc/self/ns/user)"
  cgroup=$(grep "^0::" "/proc/$pid/cgroup" || true)
  echo "MEASURE variant=$variant unit=$unit pid=$pid namespaces=$namespaces cgroup=$cgroup"
  echo "MEASURE variant=$variant the-units-copy=$(grep --fixed-strings --count -- "$SLOT " "/proc/$pid/mountinfo" || true)"
  owner=$(python3 "$PROBE" owner "$pid" "$SLOT" 2>&1 || true)
  ours=$(readlink /proc/self/ns/user)
  echo "MEASURE variant=$variant $owner the-guests-own-user-namespace=$ours"
  before=$(nsenter --target "$pid" --mount -- python3 "$PROBE" move-and-unmount "$SLOT" "$DEST" 2>&1 || true)
  stop=$(systemctl --user stop "$unit" 2>&1 || true)
  sleep 0.5
  state=$(systemctl --user is-active "$unit" 2>&1 || true)
  holds=$(test -e "/proc/$pid/ns/mnt" && echo there || echo gone)
  tasks=$(cat "/proc/$pid/cgroup" 2>/dev/null || echo gone)
  after=$(nsenter --target 1 --mount -- python3 "$PROBE" unmount "$SLOT" "$DEST" 2>&1 || true)
  echo "MEASURE variant=$variant before=$before"
  echo "MEASURE variant=$variant stop=$stop after-state=$state after-namespace=$holds after-tasks=$tasks"
  echo "MEASURE variant=$variant the-hosts-own-unmount-after=$after"
  nsenter --target 1 --mount -- umount "$SLOT" 2>/dev/null || true
}
echo "== a unit of PrivateMounts=yes alone"
measure private-mounts
echo "MEASURE variant=private-mounts"
echo "== the same unit with a user namespace of its own"
measure private-users --property=PrivateUsers=yes
echo "MEASURE variant=private-users"
loginctl disable-linger root
echo "MEASURE phase=finished""#;

/// Run the measurement step and copy its log to the evidence name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await measureTheStop(chosen);
/// ```
pub fn measure_the_stop<Runner: ProgramRunner>(
    runner: &mut Runner,
    backend: &GuestBackend,
    options: &GuestDriverOptions,
) -> Result<(), CheckGuestForcedActError> {
    // Run the guest script through the resolved backend words.
    let chosen: GuestChosen = chosen_of(options);
    let words = backend_words_of(backend, chosen.name.as_str());
    let log_name: &str = "guest-forced-act-measurement.log";
    let printed: String = run_guest_script_with_words(
        runner,
        &words,
        &chosen,
        MEASUREMENT_SCRIPT,
        log_name,
        MEASUREMENT_TIMEOUT_MS,
    )?;
    // Every measured fact must appear in the guest's own output.
    require_log_markers(
        printed.as_str(),
        &MEASUREMENT_MARKERS,
        "the measurement's log",
        "the guest made no such state",
    )?;
    // Copy the guest log to the evidence name with the host's `cp`.
    let source: String = join_posix(&[chosen.log_dir.clone(), log_name.to_owned()]);
    let destination: String = join_posix(&[
        chosen.log_dir.clone(),
        String::from("forced-act-measurement.log"),
    ]);
    let log_folder: GuestLogFolder = GuestLogFolder {
        log_dir: chosen.log_dir.clone(),
    };
    host(
        runner,
        &log_folder,
        "cp",
        &[source, destination],
        "host-keep-measurement.log",
        HOST_COMMAND_TIMEOUT_MS,
    )?;
    return Ok(());
}

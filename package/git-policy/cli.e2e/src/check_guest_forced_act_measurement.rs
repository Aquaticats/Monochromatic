//! The forced-act driver's `user-manager` measurement step.
//!
//! What:
//!  Runs the guest script that reads what the kernel answers a locked holder's
//!  copy before and after `systemctl --user stop`.
//! Why:
//!  The owner's answer of 2026-11-23 stops a locked holder's own unit through
//!  the account's own user manager;
//!  this step records that stop's readings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await measureTheStop(chosen);
//! ```

use crate::check_guest_forced_act_constants::MEASUREMENT_MARKERS;
use crate::check_guest_forced_act_constants::MEASUREMENT_TIMEOUT_MS;
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
use crate::check_guest_forced_act_execution::{
    backend_words_of,
    chosen_of,
    require_log_markers,
    run_guest_script_with_words,
};
use git_policy_cli_container_tests::guest_execution_host_command::host;
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestLogFolder;
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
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
    let destination: String =
        join_posix(&[chosen.log_dir.clone(), String::from("forced-act-measurement.log")]);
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

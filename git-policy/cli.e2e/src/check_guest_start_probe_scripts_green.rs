//! What:
//! the green arm script,
//! which runs every probe measurement claim.
//! Why:
//! the script asserts every record line itself and fails when one is
//! missing rather than returning without running the arms.

/// What:
///  These constants are the guest fixture's fixed names the green script reads:
///  `CONFIGURATION` the wrapper configuration path,
///  `HANDLER` the installed release handler words,
///  `OPEN_ZFS_PATH` and `OPEN_ZFS_PREFIX` the guest OpenZFS userspace,
///  `POOL` the file-backed pool,
///  `PROBE_DATASET` the fixture dataset and `RECORD` the result file the probe writes.
///  Their sibling `GREEN_MARKERS` in the same module lists the lines the green log must hold.
/// Why:
///  the green script below writes each one into its own shell variable or asserts its text in the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONFIGURATION, HANDLER, OPEN_ZFS_PATH, OPEN_ZFS_PREFIX, POOL, PROBE_DATASET, RECORD } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::{
    CONFIGURATION,
    HANDLER,
    OPEN_ZFS_PATH,
    OPEN_ZFS_PREFIX,
    POOL,
    PROBE_DATASET,
    RECORD,
};

/// The green arm script captured from `green-arm.ts`.
pub fn green_script() -> String {
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_PREFIX}/lib"),
        String::from("check() {"),
        String::from("  if ! grep --quiet --fixed-strings \"$1\" \"$2\"; then"),
        String::from("    echo \"MISSING $1 in $2\""),
        String::from("    cat \"$2\""),
        String::from("    exit 1"),
        String::from("  fi"),
        String::from("  echo \"PROBE $3\""),
        String::from("}"),
        format!(
            "sed --in-place 's|{POOL}/nosnap/git-worktree-probe-absent|{PROBE_DATASET}|' {CONFIGURATION}"
        ),
        String::from("cat /proc/self/mountinfo | sort > /root/mountinfo-before.txt"),
        format!("zpool sync {POOL}"),
        format!("cat /proc/spl/kstat/zfs/{POOL}/txgs > /root/txgs-before.txt"),
        String::from(
            "t0=$(awk 'NR > 2 { if ($1 > top) top = $1 } END { print top }' /root/txgs-before.txt)",
        ),
        String::from("echo \"PROBE start fence $t0\""),
        String::from("for round in 1 2 3 4 5; do"),
        String::from("  start=$(date +%s%N)"),
        format!("  {HANDLER} start-probe > /root/probe-run.log 2>&1 || true"),
        String::from("  end=$(date +%s%N)"),
        String::from("  echo \"ROUND $round $(( (end - start) / 1000 )) us\""),
        format!("  cp {RECORD} /root/record-probe.txt"),
        String::from("  control_start=$(date +%s%N)"),
        format!(
            "  CLI_GIT_TEST_ONLY_START_PROBE=disabled {HANDLER} start-probe > /root/probe-control.log 2>&1 || true"
        ),
        String::from("  control_end=$(date +%s%N)"),
        String::from("  echo \"CONTROL $round $(( (control_end - control_start) / 1000 )) us\""),
        format!("  cp {RECORD} /root/record-control.txt"),
        String::from("done"),
        String::from("echo \"PROBE record after the passing run:\"; cat /root/record-probe.txt"),
        String::from("check 'verdict passed' /root/record-probe.txt 'verdict passed'"),
        String::from(
            "check 'step attach-exclusive-create passed' /root/record-probe.txt 'attach passed'",
        ),
        String::from(
            "check 'step walk-refusal-controls passed' /root/record-probe.txt 'refusal controls refused'",
        ),
        String::from(
            "check 'step scan-while-held passed' /root/record-probe.txt 'scan saw the worker and the holder'",
        ),
        String::from(
            "check 'step scan-after-holder passed' /root/record-probe.txt 'scan saw the worker alone'",
        ),
        String::from("check 'step move passed' /root/record-probe.txt 'move passed'"),
        String::from("check 'step unmount passed' /root/record-probe.txt 'unmount passed'"),
        String::from(
            "check 'step closing-scan passed' /root/record-probe.txt 'closing scan clear'",
        ),
        String::from(
            "check 'verdict skipped' /root/record-control.txt 'disabled control wrote a skipped record'",
        ),
        String::from("echo \"PROBE disabled control record:\"; cat /root/record-control.txt"),
        format!("zpool sync {POOL}"),
        format!("cat /proc/spl/kstat/zfs/{POOL}/txgs > /root/txgs-after.txt"),
        String::from(
            "if awk -v t0=\"$t0\" 'NR > 2 && $1 >= t0 && ($4 != 0 || $6 != 0 || $8 != 0) { bad = 1 } NR > 2 && $1 >= t0 { seen = 1 } END { exit !(seen && !bad) }' /root/txgs-after.txt; then",
        ),
        String::from("  echo \"PROBE txg window clean\""),
        String::from("else"),
        String::from(
            "  echo \"PROBE txg window held a write\"; awk -v t0=\"$t0\" 'NR > 2 && $1 >= t0' /root/txgs-after.txt; exit 1",
        ),
        String::from("fi"),
        String::from("cat /proc/self/mountinfo | sort > /root/mountinfo-after.txt"),
        String::from(
            "if cmp --silent /root/mountinfo-before.txt /root/mountinfo-after.txt; then echo \"PROBE host table unchanged\"; else echo \"PROBE host table changed\"; exit 1; fi",
        ),
        String::from("for namespace in /proc/[0-9]*/ns/mnt; do"),
        String::from(
            "  if nsenter --mount=\"$namespace\" cat /proc/self/mountinfo 2>/dev/null | grep --quiet \"git-worktree-probe@ready\"; then echo \"PROBE source still mounted in $namespace\"; exit 1; fi",
        ),
        String::from("done"),
        String::from("echo \"PROBE source absent afterwards\""),
        String::from("rm --force /root/held.txt"),
        String::from("rm --recursive --force /root/held-mount"),
        String::from("mkdir --parents /root/held-mount"),
        format!(
            "unshare --mount sh -c '/sbin/mount.zfs {PROBE_DATASET}@ready /root/held-mount && touch /root/held.txt && sleep 30' &"
        ),
        String::from(
            "for wait in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do test -f /root/held.txt && break; sleep 0.5; done",
        ),
        String::from("test -f /root/held.txt"),
        format!("{HANDLER} start-probe > /root/probe-held.log 2>&1 || true"),
        format!("cp {RECORD} /root/record-held.txt"),
        String::from(
            "check 'step attach-exclusive-create not-exercised' /root/record-held.txt 'held source not exercised'",
        ),
        String::from(
            "check 'reason source-held' /root/record-held.txt 'held source names its cause'",
        ),
        String::from("check 'errno EBUSY' /root/record-held.txt 'held source answers EBUSY'"),
        String::from("pkill --signal KILL --full \"^/sbin/mount.zfs\" || true"),
        String::from("wait || true"),
        format!(
            "sed --in-place 's|{PROBE_DATASET}|{POOL}/nosnap/git-worktree-probe-absent|' {CONFIGURATION}"
        ),
        format!("{HANDLER} start-probe > /root/probe-absent.log 2>&1 || true"),
        format!(
            "sed --in-place 's|{POOL}/nosnap/git-worktree-probe-absent|{PROBE_DATASET}|' {CONFIGURATION}"
        ),
        format!("cp {RECORD} /root/record-absent.txt"),
        String::from("check 'source-existed no' /root/record-absent.txt 'absent source recorded'"),
        String::from(
            "check 'reason missing-source' /root/record-absent.txt 'absent source names its cause'",
        ),
        String::from("check 'errno ENOENT' /root/record-absent.txt 'absent source answers ENOENT'"),
        String::from(
            "check 'verdict blocked' /root/record-absent.txt 'absent source blocks the route'",
        ),
        format!(
            "systemd-run --unit=git-worktree-probe-test --quiet --wait --collect --expand-environment=no --property=SystemCallFilter=~move_mount --property=SystemCallErrorNumber=EPERM {HANDLER} start-probe || true"
        ),
        format!("cp {RECORD} /root/record-refused.txt"),
        String::from(
            "check 'step attach-place failed' /root/record-refused.txt 'refused step attach-place errno EPERM'",
        ),
        String::from("check 'errno EPERM' /root/record-refused.txt 'refused step errno EPERM'"),
        format!(
            "CLI_GIT_TEST_ONLY_START_PROBE=hold-move {HANDLER} start-probe > /root/probe-hold.log 2>&1 || true"
        ),
        format!("cp {RECORD} /root/record-timeout.txt"),
        String::from("check 'verdict timed-out' /root/record-timeout.txt 'timed-out'"),
        String::from(
            "check 'in-flight unmount' /root/record-timeout.txt 'timed-out in flight unmount'",
        ),
        String::from(
            "check 'last-finished move' /root/record-timeout.txt 'timed-out last finished move'",
        ),
        format!(
            "CLI_GIT_TEST_ONLY_START_PROBE=hold-unshare {HANDLER} start-probe > /root/probe-kill.log 2>&1 & mode=$!"
        ),
        String::from("started=false"),
        String::from(
            "for attempt in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40; do",
        ),
        format!(
            "  if grep --quiet --fixed-strings \"state started\" {RECORD} 2>/dev/null; then started=true; break; fi"
        ),
        String::from("  sleep 0.05"),
        String::from("done"),
        format!(
            "test \"$started\" = true || {{ echo \"MISSING the started record before the kill\"; cat {RECORD} 2>/dev/null; exit 1; }}"
        ),
        String::from("kill -KILL \"$mode\" || true"),
        String::from("wait \"$mode\" 2>/dev/null || true"),
        format!("pkill --signal KILL --full \"^{HANDLER} start-probe$\" || true"),
        String::from("sleep 0.2"),
        format!("cp {RECORD} /root/record-killed.txt"),
        String::from(
            "check 'state started' /root/record-killed.txt 'killed mode left a started record'",
        ),
        String::from("echo \"GREEN done\""),
    ];
    return lines.join("\n");
}

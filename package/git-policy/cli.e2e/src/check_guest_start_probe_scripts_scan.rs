//! What:
//! the M7 scan arm script.
//! Why:
//! it checks the baseline scans,
//! a source held before the run,
//! a late mount during it and a pinned empty mount namespace.

/// What:
///  `PROBE_DATASET` is the fixture dataset the scan arm snaps and mounts as `@ready`
///  while it holds a mount in another namespace.
///  Its sibling `PROBE_ENCRYPTED` in the same module is the encrypted dataset.
/// Why:
///  the scan script below mounts this one dataset to give the running probe a late mount to notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROBE_DATASET } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::PROBE_DATASET;
/// What:
///  `probe_script` wraps an arm's own shell lines in the shared header that exports `PATH`,
///  the handler words,
///  the record path and the two shell helper functions.
///  Its sibling `record_line_assertion` copies the M1 controls' shared assertion lines into owned strings.
/// Why:
///  the scan script below calls the handler through `$H` and reads `$REC` from that header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { probeScript } from './check-guest-start-probe-scripts-base.ts';
/// ```
use crate::check_guest_start_probe_scripts_base::probe_script;

/// The M7 scan arms script captured from `scan-arm.ts`.
pub fn m7_scan_script() -> String {
    let lines: Vec<String> = vec![
        String::from("$H start-probe > /root/m7-baseline.log 2>&1 || true"),
        String::from(
            "if grep -q \"^step scan-while-held passed\" $REC && grep -q \"^step scan-after-holder passed\" $REC && grep -q \"^step closing-scan passed\" $REC; then echo \"M7 baseline-scans-passed\"; else echo \"M7 baseline-scans-failed\"; cat $REC; exit 1; fi",
        ),
        String::from("mkdir --parents /root/m7-held-mount"),
        format!(
            "unshare --mount sh -c 'mount -t zfs {PROBE_DATASET}@ready /root/m7-held-mount && touch /root/m7-held.txt && sleep 30' &"
        ),
        String::from(
            "for wait in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do test -f /root/m7-held.txt && break; sleep 0.5; done",
        ),
        String::from("test -f /root/m7-held.txt"),
        String::from("$H start-probe > /root/m7-held.log 2>&1 || true"),
        String::from(
            "if grep -q \"^step attach-exclusive-create not-exercised\" $REC && grep -q \"reason source-held\" $REC && grep -q \"errno EBUSY\" $REC; then echo \"M7 held-source-not-exercised\"; else echo \"M7 held-source-not-seen\"; cat $REC; exit 1; fi",
        ),
        String::from("pkill --signal KILL --full \"^/sbin/mount.zfs\" || true"),
        String::from("wait || true"),
        String::from("mkdir --parents /root/m7-late"),
        String::from("rm --force /root/m7-go"),
        format!(
            "unshare --mount sh -c 'while test ! -f /root/m7-go; do sleep 0.01; done; mount -t zfs {PROBE_DATASET}@ready /root/m7-late; exec sleep 30' > /dev/null 2>&1 & late=$!"
        ),
        String::from(
            "CLI_GIT_TEST_ONLY_START_PROBE=hold-attach-place CLI_GIT_TEST_ONLY_START_PROBE_DEADLINE_MS=900000 $R start-probe > /root/m7-late-run.log 2>&1 & probe=$!",
        ),
        String::from("attached=false"),
        String::from(
            "for attempt in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40; do",
        ),
        String::from("  for child in $(cat /proc/$probe/task/$probe/children 2>/dev/null); do"),
        String::from(
            "    if nsenter --mount=\"/proc/$child/ns/mnt\" cat /proc/self/mountinfo 2>/dev/null | grep -q \"git-worktree-probe@ready\"; then attached=true; break; fi",
        ),
        String::from("  done"),
        String::from("  test \"$attached\" = true && break"),
        String::from("  sleep 0.02"),
        String::from("done"),
        String::from(
            "test \"$attached\" = true || { echo \"M7 the probe never attached\"; cat /root/m7-late-run.log; kill -KILL $late 2>/dev/null || true; exit 1; }",
        ),
        String::from("touch /root/m7-go"),
        String::from("landed=false"),
        String::from(
            "for attempt in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40; do",
        ),
        String::from(
            "  if nsenter --mount=\"/proc/$late/ns/mnt\" cat /proc/self/mountinfo 2>/dev/null | grep -q \"git-worktree-probe@ready\"; then landed=true; break; fi",
        ),
        String::from("  sleep 0.02"),
        String::from("done"),
        String::from(
            "test \"$landed\" = true || { echo \"M7 the late mount never landed\"; cat /root/m7-late-run.log; kill -KILL $late 2>/dev/null || true; exit 1; }",
        ),
        String::from("wait $probe || true"),
        String::from("kill -KILL $late 2>/dev/null || true"),
        String::from("wait $late 2>/dev/null || true"),
        String::from(
            "if grep -q \"^step scan-while-held failed\" $REC; then echo \"M7 late-mount-failed-the-first-pass\"; else echo \"M7 late-mount-not-seen\"; cat $REC; exit 1; fi",
        ),
        String::from("mkdir --parents /root/m7-empty"),
        String::from("unshare --mount sh -c \"exec sleep 30\" > /dev/null 2>&1 & pinned=$!"),
        String::from("exec 9</proc/$pinned/ns/mnt"),
        String::from("kill -KILL $pinned 2>/dev/null || true"),
        String::from("wait $pinned 2>/dev/null || true"),
        String::from("$H start-probe > /root/m7-empty-run.log 2>&1 || true"),
        String::from("exec 9<&-"),
        String::from(
            "if grep -q \"^verdict passed\" $REC; then echo \"M7 empty-pinned-namespace-invisible\"; else echo \"M7 empty-pinned-namespace-named\"; cat $REC; exit 1; fi",
        ),
        String::from("echo \"M7 scan arms done\""),
    ];
    return probe_script(&lines);
}

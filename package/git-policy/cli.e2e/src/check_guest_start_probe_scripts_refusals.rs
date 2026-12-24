//! What:
//! the gate-skip and M9 busy-refusal arm scripts.
//! Why:
//! one checks the gate's skipped record without the device and the other checks the extra descriptor's EBUSY refusal.

/// What:
///  `probe_script` wraps an arm's own shell lines in the shared header that exports `PATH`,
///  the handler words,
///  the record path and the two shell helper functions.
///  Its sibling `record_line_assertion` copies the M1 controls' shared assertion lines into owned strings.
/// Why:
///  both refusal scripts below read the handler word and the record path from that header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { probeScript } from './check-guest-start-probe-scripts-base.ts';
/// ```
use crate::check_guest_start_probe_scripts_base::probe_script;

/// The F10 gate-refusal script captured from `refusal-arms.ts`.
pub fn gate_skip_script() -> String {
    let lines: Vec<String> = vec![
        String::from("rm -f $REC"),
        String::from(
            "sort /proc/self/mountinfo | sed \"s/^[0-9]* //\" > /root/skip-table-before.txt",
        ),
        String::from(
            "systemd-run --unit=git-worktree-probe-skip-test --quiet --wait --collect --expand-environment=no --pipe --property=InaccessiblePaths=/dev/zfs $H start-probe > /root/skip-run.log 2>&1; echo \"SKIP exit=$?\"",
        ),
        String::from("cat /root/skip-run.log"),
        String::from("cat $REC"),
        String::from(
            "if grep -q \"^verdict skipped\" $REC && grep -q \"^skip-reason device\" $REC; then echo \"SKIP gate-refusal-skipped\"; else echo \"SKIP gate-refusal-not-skipped\"; exit 1; fi",
        ),
        String::from(
            "sort /proc/self/mountinfo | sed \"s/^[0-9]* //\" > /root/skip-table-after.txt",
        ),
        String::from(
            "if cmp --silent /root/skip-table-before.txt /root/skip-table-after.txt; then echo \"SKIP host-table-unchanged\"; else echo \"SKIP host-table-changed\"; exit 1; fi",
        ),
        String::from("leaks | tail -n 1"),
        String::from("echo \"SKIP done\""),
    ];
    return probe_script(&lines);
}

/// The M9 extra-descriptor refusal script captured from `refusal-arms.ts`.
pub fn m9_busy_script() -> String {
    let lines: Vec<String> = vec![
        String::from("rm -f $REC"),
        String::from(
            "CLI_GIT_TEST_ONLY_START_PROBE_KEEP_DESCRIPTOR=1 $H start-probe > /root/m9-on.log 2>&1 || true",
        ),
        String::from("cp $REC /root/m9-on-record.txt"),
        String::from(
            "if grep -q \"^step unmount failed errno EBUSY\" /root/m9-on-record.txt; then echo \"M9 extra-descriptor-unmount-EBUSY\"; else echo \"M9 extra-descriptor-not-seen\"; cat /root/m9-on-record.txt; exit 1; fi",
        ),
        String::from("$H start-probe > /root/m9-off.log 2>&1 || true"),
        String::from("cp $REC /root/m9-off-record.txt"),
        String::from(
            "if grep -q \"^verdict passed\" /root/m9-off-record.txt; then echo \"M9 switch-off-passes\"; else echo \"M9 switch-off-did-not-pass\"; cat /root/m9-off-record.txt; exit 1; fi",
        ),
        String::from("echo \"M9 fixture done\""),
    ];
    return probe_script(&lines);
}

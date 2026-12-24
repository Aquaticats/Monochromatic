//! What:
//! the M3 kill matrix script.
//! Why:
//! it kills each named hold point's processes,
//! requires an unchanged mount table and next passing run,
//! and exercises the raised-deadline build.

/// What:
///  `probe_script` wraps an arm's own shell lines in the shared header that exports `PATH`,
///  the handler words,
///  the record path and the two shell helper functions.
///  Its sibling `record_line_assertion` copies the M1 controls' shared assertion lines into owned strings.
/// Why:
///  the kill matrix script below needs that same exported state as every other arm script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { probeScript } from './check-guest-start-probe-scripts-base.ts';
/// ```
use crate::check_guest_start_probe_scripts_base::probe_script;

/// The M3 kill matrix script captured from `kill-matrix-arm.ts`.
pub fn m3_kill_script() -> String {
    let steps: &str = "unshare propagate-private scratch-tmpfs scratch-tree walk-slot walk-refusal-controls attach-context attach-source attach-options attach-exclusive-create attach-mount-descriptor attach-place verify-mount scan-while-held scan-after-holder move unmount";
    let lines: Vec<String> = vec![
        String::from(
            "sort /proc/self/mountinfo | sed \"s/^[0-9]* //\" > /root/m3-table-before.txt",
        ),
        String::from("rm -f /root/m3-summary.txt"),
        String::from(
            "check_after() { label=\"$1\"; sleep 1.2; sort /proc/self/mountinfo | sed \"s/^[0-9]* //\" > /root/m3-table-after.txt; if cmp -s /root/m3-table-before.txt /root/m3-table-after.txt; then t=table-same; else t=TABLE-DIFFERS; fi; l=$(leaks | tail -n 1); left=$(pgrep -f \"$PAT\" | wc -l); st=$(grep -m1 \"^state \" $REC | cut -d\" \" -f2); $H start-probe > /root/m3-next.log 2>&1 || true; if grep -q \"^verdict passed\" $REC; then nx=next-run-passed; else nx=NEXT-RUN-DID-NOT-PASS; fi; echo \"KILL $label $t $l leftover-processes=$left record-state-after-kill=$st $nx\" | tee --append /root/m3-summary.txt; pkill -KILL -f \"$PAT\" || true; }",
        ),
        format!("for step in {steps}; do"),
        String::from(
            "  CLI_GIT_TEST_ONLY_START_PROBE=hold-$step $H start-probe > /root/m3-control.log 2>&1 || true",
        ),
        String::from(
            "  echo \"CONTROL hold-$step last-finished=$(grep \"^last-finished \" $REC | cut -d\" \" -f2) in-flight=$(grep \"^in-flight \" $REC | cut -d\" \" -f2) verdict=$(grep \"^verdict \" $REC | cut -d\" \" -f2)\"",
        ),
        String::from("done"),
        format!("for step in {steps}; do"),
        String::from("  for target in mode worker both holder child; do"),
        String::from(
            "    CLI_GIT_TEST_ONLY_START_PROBE=hold-$step $H start-probe > /root/m3-run.log 2>&1 &",
        ),
        String::from("    mode=$!"),
        String::from("    sleep 0.2"),
        String::from("    worker=$(pgrep -P $mode -o || true)"),
        String::from("    holder=$(pgrep -P $mode -n || true)"),
        String::from(
            "    child=\"\"; if test -n \"$worker\"; then child=$(pgrep -P $worker -n || true); fi",
        ),
        String::from("    case $target in"),
        String::from("      mode) kill -KILL $mode 2>/dev/null || true ;;"),
        String::from(
            "      worker) test -n \"$worker\" && kill -KILL $worker 2>/dev/null || true ;;",
        ),
        String::from(
            "      both) kill -KILL $mode 2>/dev/null || true; test -n \"$worker\" && kill -KILL $worker 2>/dev/null || true ;;",
        ),
        String::from(
            "      holder) if test -n \"$holder\" && test \"$holder\" != \"$worker\"; then kill -KILL $holder 2>/dev/null || true; else echo \"SKIP hold-$step holder no-holder-yet\" | tee --append /root/m3-summary.txt; fi ;;",
        ),
        String::from(
            "      child) if test -n \"$child\"; then kill -KILL $child 2>/dev/null || true; else echo \"SKIP hold-$step child no-child-yet\" | tee --append /root/m3-summary.txt; fi ;;",
        ),
        String::from("    esac"),
        String::from("    wait $mode 2>/dev/null || true"),
        String::from("    check_after \"hold-$step kill-$target\""),
        String::from("  done"),
        String::from("done"),
        String::from(
            "CLI_GIT_TEST_ONLY_START_PROBE=hold-unmount CLI_GIT_TEST_ONLY_START_PROBE_DEADLINE_MS=900000 $R start-probe > /root/m3-raised.log 2>&1 || true",
        ),
        String::from(
            "if grep -q \"^verdict passed\" $REC && grep -q \"^step unmount passed\" $REC; then echo \"M3 raised-deadline-control-passed\"; else echo \"M3 raised-deadline-control-failed\"; cat $REC; exit 1; fi",
        ),
        String::from(
            "$H start-probe > /root/m3-run.log 2>&1 & mode=$!; kill -KILL $mode 2>/dev/null || true; wait $mode 2>/dev/null || true; check_after \"kill-immediately mode\"",
        ),
        String::from(
            "if grep -q TABLE-DIFFERS /root/m3-summary.txt; then echo \"M3 a kill changed the host table\"; exit 1; fi",
        ),
        String::from(
            "if grep -Eq \"leaks=[1-9]\" /root/m3-summary.txt; then echo \"M3 a kill left the source in a namespace\"; exit 1; fi",
        ),
        String::from("echo \"M3 kill matrix done\""),
    ];
    return probe_script(&lines);
}

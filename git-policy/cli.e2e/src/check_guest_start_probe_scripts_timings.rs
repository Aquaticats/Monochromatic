//! What:
//! the timings and boot-first arm scripts.
//! Why:
//! both alternate the probe with the disabled control and keep every round's reading in one guest log.

/// What:
///  `POOL` is the file-backed fixture pool the timing script exports and imports to make its cold rounds,
///  and the pool the boot-first script imports after loading the ZFS modules.
///  Its sibling `POOL_IMAGE` in the same module is that pool's image file.
/// Why:
///  both timing scripts below name the pool in their import or export command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { POOL } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::POOL;
/// What:
///  `probe_script` wraps an arm's own shell lines in the shared header that exports `PATH`,
///  the handler words,
///  the record path and the two shell helper functions.
///  Its sibling `record_line_assertion` copies the M1 controls' shared assertion lines into owned strings.
/// Why:
///  the two timing scripts below call the handler through `$H` and read the verdict from `$REC`,
///  which that header defines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { probeScript } from './check-guest-start-probe-scripts-base.ts';
/// ```
use crate::check_guest_start_probe_scripts_base::probe_script;

/// The timings arm script captured from `timing-arms.ts`.
pub fn timings_script() -> String {
    let probe_line = String::from(
        "  p0=$(now_us); $H start-probe > /root/timing-probe.log 2>&1 || true; p1=$(now_us); pv=$(grep \"^verdict \" $REC | cut -d\" \" -f2)",
    );
    let control_line = String::from(
        "  c0=$(now_us); CLI_GIT_TEST_ONLY_START_PROBE=disabled $H start-probe > /root/timing-control.log 2>&1 || true; c1=$(now_us); cv=$(grep \"^verdict \" $REC | cut -d\" \" -f2)",
    );
    let many_line: String = String::from(
        "  p0=$(now_us); $H start-probe > /root/timing-scale.log 2>&1 || true; p1=$(now_us); pv=$(grep \"^verdict \" $REC | cut -d\" \" -f2)",
    );
    let mut lines: Vec<String> = vec![
        String::from("echo \"TIMING start $(date --iso-8601=seconds)\""),
        String::from("for round in 1 2 3 4 5; do"),
        probe_line.clone(),
        control_line.clone(),
        String::from(
            "  echo \"WARM round=$round probe=$((p1-p0)) control=$((c1-c0)) worker-estimate=$(( (p1-p0) - (c1-c0) )) probe-verdict=$pv control-verdict=$cv\"",
        ),
        String::from("done"),
        String::from("for round in 1 2 3; do"),
        format!("  zpool export {POOL}"),
        String::from("  sync; echo 3 > /proc/sys/vm/drop_caches"),
        format!("  zpool import -d /home -o cachefile=none {POOL}"),
        String::from("  sync; echo 3 > /proc/sys/vm/drop_caches"),
        String::from(
            "  p0=$(now_us); $H start-probe > /root/timing-cold.log 2>&1 || true; p1=$(now_us); pv=$(grep \"^verdict \" $REC | cut -d\" \" -f2)",
        ),
        control_line.clone(),
        String::from(
            "  echo \"COLD round=$round probe=$((p1-p0)) control=$((c1-c0)) worker-estimate=$(( (p1-p0) - (c1-c0) )) probe-verdict=$pv control-verdict=$cv\"",
        ),
        String::from(
            "  p0=$(now_us); $H start-probe > /root/timing-after-cold.log 2>&1 || true; p1=$(now_us); pv=$(grep \"^verdict \" $REC | cut -d\" \" -f2)",
        ),
        String::from("  echo \"AFTER-COLD round=$round probe=$((p1-p0)) probe-verdict=$pv\""),
        String::from("done"),
        String::from(
            r#"ns_make() { count=$1; i=0; while test $i -lt $count; do unshare --mount sh -c "j=0; while test \$j -lt 20; do mkdir -p /mnt/t\$j; mount -t tmpfs t /mnt/t\$j; j=\$((j+1)); done; exec sleep 900" > /dev/null 2>&1 & i=$((i+1)); done; sleep 2; }"#,
        ),
        String::from(
            "echo \"SCALE namespaces=$(for p in /proc/[0-9]*/ns/mnt; do readlink $p; done 2>/dev/null | sort -u | wc -l)\"",
        ),
        String::from("ns_make 100"),
        String::from("for round in 1 2 3 4 5; do"),
        many_line.clone(),
        control_line.clone(),
        String::from(
            "  echo \"MANY-NS namespaces=$(for p in /proc/[0-9]*/ns/mnt; do readlink $p; done 2>/dev/null | sort -u | wc -l) round=$round probe=$((p1-p0)) control=$((c1-c0)) worker-estimate=$(( (p1-p0) - (c1-c0) )) probe-verdict=$pv control-verdict=$cv\"",
        ),
        String::from("done"),
        String::from("ns_make 200"),
        String::from("for round in 1 2 3 4 5; do"),
    ];
    lines.push(many_line);
    lines.push(control_line);
    lines.push(String::from("  echo \"MANY-NS namespaces=$(for p in /proc/[0-9]*/ns/mnt; do readlink $p; done 2>/dev/null | sort -u | wc -l) round=$round probe=$((p1-p0)) control=$((c1-c0)) worker-estimate=$(( (p1-p0) - (c1-c0) )) probe-verdict=$pv control-verdict=$cv\""));
    lines.push(String::from("done"));
    lines.push(String::from("pkill -x sleep || true"));
    lines.push(String::from("echo \"TIMING done\""));
    return probe_script(&lines);
}

/// The boot-first timing arm script captured from `timing-arms.ts`.
pub fn timings_boot_first_script() -> String {
    let lines: Vec<String> = vec![
        String::from("echo \"BOOT-FIRST start $(date --iso-8601=seconds)\""),
        String::from(
            "systemctl stop zfs-zed.service zfs-mount.service zfs-load-module.service 2>/dev/null || true",
        ),
        String::from("if test -d /sys/module/zfs; then modprobe --remove zfs || true; fi"),
        String::from("if test -d /sys/module/spl; then modprobe --remove spl || true; fi"),
        String::from("insmod /lib/modules/$(uname --kernel-release)/extra/spl.ko"),
        String::from("insmod /lib/modules/$(uname --kernel-release)/extra/zfs.ko"),
        format!("zpool import -d /home -o cachefile=none {POOL}"),
        String::from(
            "p0=$(now_us); $H start-probe > /root/boot-first.log 2>&1 || true; p1=$(now_us)",
        ),
        String::from(
            "echo \"BOOT-FIRST probe=$((p1-p0)) verdict=$(grep \"^verdict \" $REC | cut -d\" \" -f2)\"",
        ),
        String::from("for round in 1 2 3 4 5; do"),
        String::from(
            "  p0=$(now_us); $H start-probe > /root/timing-probe.log 2>&1 || true; p1=$(now_us); pv=$(grep \"^verdict \" $REC | cut -d\" \" -f2)",
        ),
        String::from(
            "  c0=$(now_us); CLI_GIT_TEST_ONLY_START_PROBE=disabled $H start-probe > /root/timing-control.log 2>&1 || true; c1=$(now_us); cv=$(grep \"^verdict \" $REC | cut -d\" \" -f2)",
        ),
        String::from(
            "  echo \"AFTER-BOOT round=$round probe=$((p1-p0)) control=$((c1-c0)) worker-estimate=$(( (p1-p0) - (c1-c0) )) probe-verdict=$pv control-verdict=$cv\"",
        ),
        String::from("done"),
        String::from("echo \"BOOT-FIRST done\""),
    ];
    return probe_script(&lines);
}

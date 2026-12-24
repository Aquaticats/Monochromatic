//! What:
//! the M2 table and transaction-group control script.
//! Why:
//! it proves the fence sees a deliberate mount and a deliberate write
//! and no idle or read window holds a write.

/// What:
///  `POOL` is the file-backed fixture pool whose transaction groups the M2 control reads,
///  and `PROBE_DATASET` is the fixture dataset it mounts and writes on purpose.
///  Their sibling `POOL_IMAGE` in the same module is that pool's image file.
/// Why:
///  the M2 control script below syncs the pool and reads its txg file to prove no idle window holds a write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { POOL, PROBE_DATASET } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::{
    POOL,
    PROBE_DATASET,
};
/// What:
///  `probe_script` wraps an arm's own shell lines in the shared header that exports `PATH`,
///  the handler words,
///  the record path and the two shell helper functions.
///  Its sibling `record_line_assertion` copies the M1 controls' shared assertion lines into owned strings.
/// Why:
///  the M2 control script below needs the exported handler and record path from that header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { probeScript } from './check-guest-start-probe-scripts-base.ts';
/// ```
use crate::check_guest_start_probe_scripts_base::probe_script;

/// The M2 controls script captured from `table-window-arm.ts`.
pub fn m2_controls_script() -> String {
    let lines: Vec<String> = vec![
        String::from(
            "sort /proc/self/mountinfo | sed \"s/^[0-9]* //\" > /root/m2-table-before.txt",
        ),
        format!("zpool sync {POOL}"),
        format!("cat /proc/spl/kstat/zfs/{POOL}/txgs > /root/m2-idle-before.txt"),
        String::from(
            "t0=$(awk 'NR > 2 { if ($1 > top) top = $1 } END { print top }' /root/m2-idle-before.txt)",
        ),
        String::from("sleep 2"),
        format!("zpool sync {POOL}"),
        format!("cat /proc/spl/kstat/zfs/{POOL}/txgs > /root/m2-idle-after.txt"),
        String::from(
            "if awk -v t0=\"$t0\" 'NR > 2 && $1 >= t0 && ($4 != 0 || $6 != 0 || $8 != 0) { bad = 1 } NR > 2 && $1 >= t0 { seen = 1 } END { exit !(seen && !bad) }' /root/m2-idle-after.txt; then echo \"M2 idle-window-clean t0=$t0\"; else echo \"M2 idle-window-held-a-write\"; exit 1; fi",
        ),
        String::from("mkdir --parents /root/m2-mount"),
        String::from("mount -t zfs \"$SRC\" /root/m2-mount"),
        String::from(
            "sort /proc/self/mountinfo | sed \"s/^[0-9]* //\" > /root/m2-table-mounted.txt",
        ),
        String::from(
            "if cmp --silent /root/m2-table-before.txt /root/m2-table-mounted.txt; then echo \"M2 deliberate-mount-not-seen\"; exit 1; else echo \"M2 deliberate-mount-seen\"; fi",
        ),
        String::from("umount /root/m2-mount"),
        String::from(
            "sort /proc/self/mountinfo | sed \"s/^[0-9]* //\" > /root/m2-table-restored.txt",
        ),
        String::from(
            "if cmp --silent /root/m2-table-before.txt /root/m2-table-restored.txt; then echo \"M2 deliberate-mount-restored\"; else echo \"M2 mount-table-not-restored\"; exit 1; fi",
        ),
        format!("zfs create -o mountpoint=legacy {POOL}/nosnap/m2-write 2>/dev/null || true"),
        String::from("mkdir --parents /root/m2-write"),
        format!("mount -t zfs {POOL}/nosnap/m2-write /root/m2-write"),
        format!("zpool sync {POOL}"),
        format!("cat /proc/spl/kstat/zfs/{POOL}/txgs > /root/m2-write-before.txt"),
        String::from(
            "t0=$(awk 'NR > 2 { if ($1 > top) top = $1 } END { print top }' /root/m2-write-before.txt)",
        ),
        String::from("echo write > /root/m2-write/file"),
        format!("zpool sync {POOL}"),
        format!("cat /proc/spl/kstat/zfs/{POOL}/txgs > /root/m2-write-after.txt"),
        String::from(
            "if awk -v t0=\"$t0\" 'NR > 2 && $1 >= t0 && ($4 != 0 || $6 != 0 || $8 != 0) { seen = 1 } END { exit !seen }' /root/m2-write-after.txt; then echo \"M2 deliberate-write-seen\"; else echo \"M2 deliberate-write-not-seen\"; exit 1; fi",
        ),
        String::from("umount /root/m2-write"),
        format!("zfs destroy {POOL}/nosnap/m2-write"),
        format!("zpool sync {POOL}"),
        format!("cat /proc/spl/kstat/zfs/{POOL}/txgs > /root/m2-read-before.txt"),
        String::from(
            "t0=$(awk 'NR > 2 { if ($1 > top) top = $1 } END { print top }' /root/m2-read-before.txt)",
        ),
        format!(
            "unshare --mount sh -c \"mkdir -p /root/m2-read; mount -t zfs -o ro {PROBE_DATASET}@ready /root/m2-read; ls -a /root/m2-read > /dev/null; umount /root/m2-read\""
        ),
        format!("zpool sync {POOL}"),
        format!("cat /proc/spl/kstat/zfs/{POOL}/txgs > /root/m2-read-after.txt"),
        String::from(
            "if awk -v t0=\"$t0\" 'NR > 2 && $1 >= t0 && ($4 != 0 || $6 != 0 || $8 != 0) { bad = 1 } NR > 2 && $1 >= t0 { seen = 1 } END { exit !(seen && !bad) }' /root/m2-read-after.txt; then echo \"M2 deliberate-read-clean\"; else echo \"M2 deliberate-read-held-a-write\"; exit 1; fi",
        ),
        String::from("echo \"M2 controls done\""),
    ];
    return probe_script(&lines);
}

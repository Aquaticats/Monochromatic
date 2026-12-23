//! What:
//! the shared probe script header and the fixture arms' scripts.
//! Why:
//! every arm begins with the same exported shell state,
//! and the red and probe-dataset arms create the fixture the others read.

/// What:
///  These constants are the guest fixture's fixed names and paths:
///  `ACCOUNT` the managed account the configuration pins,
///  `CHECKOUT` the checkout path it pins,
///  `CONFIGURATION` the wrapper configuration file,
///  `HANDLER` and `RAISED_DEADLINE_HANDLER` the two installed handler word lists,
///  `OPEN_ZFS_PATH` and `OPEN_ZFS_PREFIX` the guest OpenZFS userspace,
///  `POOL` and `POOL_IMAGE` and `POOL_IMAGE_SIZE` the file-backed pool,
///  `PROBE_DATASET` and `PROBE_ENCRYPTED` the two fixture datasets,
///  `PROBE_KEY_FILE` the encrypted dataset's passphrase file,
///  `RECORD` the result file the probe writes,
///  and `RECORD_LINE_ASSERTION` the shell lines the M1 controls share.
///  Their sibling `GREEN_MARKERS` in the same module lists what a green log must hold.
/// Why:
///  the shared header below writes every one of these into the script as a shell variable,
///  and the red and probe-dataset arms build paths from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ACCOUNT, CHECKOUT, CONFIGURATION, HANDLER, OPEN_ZFS_PATH, OPEN_ZFS_PREFIX, POOL, POOL_IMAGE, POOL_IMAGE_SIZE, PROBE_DATASET, PROBE_ENCRYPTED, PROBE_KEY_FILE, RAISED_DEADLINE_HANDLER, RECORD, RECORD_LINE_ASSERTION } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::{
    ACCOUNT,
    CHECKOUT,
    CONFIGURATION,
    HANDLER,
    OPEN_ZFS_PATH,
    OPEN_ZFS_PREFIX,
    POOL,
    POOL_IMAGE,
    POOL_IMAGE_SIZE,
    PROBE_DATASET,
    PROBE_ENCRYPTED,
    PROBE_KEY_FILE,
    RAISED_DEADLINE_HANDLER,
    RECORD,
    RECORD_LINE_ASSERTION,
};

/// The record-line assertion lines as owned strings.
pub fn record_line_assertion() -> Vec<String> {
    let mut lines: Vec<String> = Vec::with_capacity(RECORD_LINE_ASSERTION.len());
    for line in RECORD_LINE_ASSERTION {
        lines.push(line.to_owned());
    }
    return lines;
}

/// Build one arm script from the shared shell header and its own lines.
pub fn probe_script(lines: &[String]) -> String {
    let mut all: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_PREFIX}/lib"),
        format!("H='{HANDLER}'"),
        format!("R='{RAISED_DEADLINE_HANDLER}'"),
        format!("REC={RECORD}"),
        format!("CONF={CONFIGURATION}"),
        format!("SRC='{PROBE_DATASET}@ready'"),
        format!("PAT='^{HANDLER} start-probe$'"),
        String::from("now_us() { echo $(( $(date +%s%N) / 1000 )); }"),
        String::from(
            "leaks() { n=0; for ns in /proc/[0-9]*/ns/mnt; do if nsenter --mount=\"$ns\" cat /proc/self/mountinfo 2>/dev/null | grep -q \"git-worktree-probe@ready\"; then n=$((n+1)); fi; done; echo \"leaks=$n\"; }",
        ),
    ];
    for line in lines {
        all.push(line.clone());
    }
    return all.join("\n");
}

/// The red arm script,
/// requiring the mode's absence before the probe exists.
pub fn red_script() -> String {
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("{HANDLER} start-probe > /root/red.log 2>&1 || status=$?"),
        String::from("status=${status:-0}"),
        String::from("cat /root/red.log"),
        String::from(
            "if grep --quiet \"start-probe\" /root/red.log && grep --quiet \"not a mode\" /root/red.log; then",
        ),
        String::from(
            "  echo \"RED the probe mode does not exist yet: $(cat /root/red.log | head --lines=1)\"",
        ),
        String::from("  exit 0"),
        String::from("fi"),
        String::from("echo \"RED the arm did not meet the absence it expected\""),
        String::from("exit 1"),
    ];
    return lines.join("\n");
}

/// The probe-dataset fixture script.
pub fn probe_dataset_script() -> String {
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_PREFIX}/lib"),
        format!("truncate --size {POOL_IMAGE_SIZE} {POOL_IMAGE}"),
        format!("zpool create -f -o cachefile=none -O mountpoint=none {POOL} {POOL_IMAGE}"),
        format!("zfs create -o canmount=off -o mountpoint=none {POOL}/nosnap"),
        format!(
            "zfs create -o mountpoint=legacy -o canmount=off -o com.sun:auto-snapshot=false {PROBE_DATASET}"
        ),
        format!("zfs set org.monochromatic:git-worktree-probe-source=v1 {PROBE_DATASET}"),
        format!("printf '%s' 'correct horse battery staple' > {PROBE_KEY_FILE}"),
        format!("chmod 0600 {PROBE_KEY_FILE}"),
        format!(
            "zfs create -o encryption=on -o keyformat=passphrase -o keylocation=file://{PROBE_KEY_FILE} -o mountpoint=legacy -o canmount=off -o com.sun:auto-snapshot=false {PROBE_ENCRYPTED}"
        ),
        format!("zfs set org.monochromatic:git-worktree-probe-source=v1 {PROBE_ENCRYPTED}"),
        format!("zfs snapshot {PROBE_ENCRYPTED}@ready"),
        format!("zfs snapshot {PROBE_DATASET}@ready"),
        format!("mkdir --parents $(dirname {CONFIGURATION})"),
        format!(
            "printf '%s\\n' '{{' '  \"startProbe\": {{' '    \"dataset\": \"'{PROBE_DATASET}'\",' '    \"checkout\": \"'{CHECKOUT}'\"' '  }},' '  \"account\": \"'{ACCOUNT}'\"' '}}' > {CONFIGURATION}"
        ),
        format!("chmod 0644 {CONFIGURATION}"),
        format!("zfs create -o mountpoint=none {POOL}/git-worktree-checkout"),
        format!(
            "zfs create -o mountpoint={CHECKOUT} {POOL}/git-worktree-checkout/monochromatic-git-checkout"
        ),
        format!("chown {ACCOUNT}:{ACCOUNT} {CHECKOUT}"),
        format!(
            "zfs list -H -o name,mountpoint,canmount,encryption {POOL} {POOL}/nosnap {PROBE_DATASET} {PROBE_ENCRYPTED}"
        ),
    ];
    return lines.join("\n");
}

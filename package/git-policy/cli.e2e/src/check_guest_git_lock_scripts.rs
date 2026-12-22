//! What:
//!  The three guest shell scripts the managed-Git-lock driver sends through `mvm exec`.
//! Why:
//!  The driver's captured reference corpus compares each script byte for byte,
//!  including quoting and line order,
//!  so the text lives away from the process steps that send it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const script = ['set -eu', 'export PATH=...', ...].join('\n');
//! ```

/// What:
///  The shared shell word quoter and the script bounds this module uses.
///  `shell_quote` returns an owned `String` because each marker line joins
///  quoted markers into one line (sibling copying into a `&str` would borrow a
///  temporary).
/// Why:
///  The arm script quotes every expected marker the same way the TypeScript did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from './mvm-guest-command-line.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;

/// What:
///  The pool name,
///  image path,
///  OpenZFS `PATH`,
///  crate folder,
///  checkout,
///  guest variable,
///  swap size,
///  arm log and marker lines.
///  These borrowed constants are copied into the scripts once per call
///  (sibling `String` constants would allocate at module start).
/// Why:
///  Every leaf of a script names one shared driver constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHECKOUT, CRATE_DIR, ... } from './managed-git-lock-guest.ts';
/// ```
use crate::check_guest_git_lock_constants::{
    ARM_LOG,
    CHECKOUT,
    CRATE_DIR,
    EXPECTED_MARKERS,
    GUEST_VARIABLE,
    OPENZFS_PATH,
    POOL,
    POOL_IMAGE,
    RETURNED_WITHOUT_RUNNING_WORD,
    SKIP_WORD,
};

/// What:
///  The swap-file size word from the shared guest bounds.
///  `&'static str` is baked into the executable (sibling `String` would
///  allocate a constant copy).
/// Why:
///  The build script's swap line reads the same bound every guest driver uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SWAP_GIBIBYTES } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;

/// What:
///  The shell script that makes the file-backed ZFS pool,
///  or reports the existing pool's name.
///  The returned `String` owns the joined lines (sibling `&str` would borrow
///  a dropped local).
/// Why:
///  The `pool` step sends it to the guest and the reference corpus pins its exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', `export PATH=${OPENZFS_PATH}`, ...].join('\n');
/// ```
pub fn pool_script() -> String {
    // What: `Vec::new()` starts an empty list of script lines.
    // Why: The lines are joined with newlines into one shell script.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    // What: `String::from("set -eu")` owns the strict-shell line.
    // Why: The script stops on its first error and refuses an unset variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push('set -eu');
    // ```
    lines.push(String::from("set -eu"));
    // What: `format!` builds the PATH export with the OpenZFS folder list.
    // Why: `zpool` lives in the recipe's `/opt` installation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`export PATH=${OPENZFS_PATH}`);
    // ```
    lines.push(format!("export PATH={OPENZFS_PATH}"));
    // What: `format!` builds the image folder's creation line.
    // Why: The pool image's parent folder may not exist yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`mkdir --parents "$(dirname ${POOL_IMAGE})"`);
    // ```
    lines.push(format!("mkdir --parents \"$(dirname {POOL_IMAGE})\""));
    // What: `format!` builds the conditional pool creation line.
    // Why: An existing pool is kept and a missing one is made on the image file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`if ! zpool list -H -o name | grep --quiet '^${POOL}$'; then truncate --size 2G ${POOL_IMAGE}; zpool create -f -O mountpoint=none ${POOL} ${POOL_IMAGE}; fi`);
    // ```
    lines.push(format!(
        "if ! zpool list -H -o name | grep --quiet '^{POOL}$'; then truncate --size 2G {POOL_IMAGE}; zpool create -f -O mountpoint=none {POOL} {POOL_IMAGE}; fi"
    ));
    // What: `format!` builds the final pool listing line.
    // Why: The guest step's log records the pool name it found or made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`zpool list -H -o name ${POOL}`);
    // ```
    lines.push(format!("zpool list -H -o name {POOL}"));
    // What: `.join("\n")` joins every line with newlines and returns the script.
    // Why: The script is sent as one quoted shell word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.join('\n');
    // ```
    return lines.join("\n");
}

/// What:
///  The shell script that unpacks the pushed snapshot in the guest,
///  adds a swap file and builds the narrowed test target.
///  The returned `String` owns the joined lines (sibling `&str` would borrow a
///  dropped local).
/// Why:
///  The build step is bounded separately and keeps its build log inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const build = ['set -eu', 'if test -f /mnt/shared/subject.tar.gz; ...', ...].join('\n');
/// ```
pub fn build_script() -> String {
    // What: `Vec::new()` starts the ordered build script lines.
    // Why: The snapshot arrives as one archive and the crate is built from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    // What: The strict shell line.
    // Why: A failed unpack or build must stop the script with its own status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push('set -eu');
    // ```
    lines.push(String::from("set -eu"));
    // What: The line copying the pushed tarball when the share holds one.
    // Why: Some backends deliver it at `/mnt/shared` and the build reads `/root`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push('if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi');
    // ```
    lines.push(String::from(
        "if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi",
    ));
    // What: `format!` builds the line removing an earlier unpacked crate.
    // Why: The unpacked tree is replaced on every run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`rm --recursive --force ${CRATE_DIR}`);
    // ```
    lines.push(format!("rm --recursive --force {CRATE_DIR}"));
    // What: `format!` builds the line making the crate folder.
    // Why: The archive is extracted into that folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`mkdir --parents ${CRATE_DIR}`);
    // ```
    lines.push(format!("mkdir --parents {CRATE_DIR}"));
    // What: `format!` builds the tar extraction line.
    // Why: The pushed snapshot becomes the guest's package tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`tar --extract --gzip --file /root/subject.tar.gz --directory ${CRATE_DIR}`);
    // ```
    lines.push(format!(
        "tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIR}"
    ));
    // What: `format!` builds the change into the wrapper package folder.
    // Why: The narrowed test target builds from the wrapper's crate directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`cd ${CRATE_DIR}/package/git-policy/cli`);
    // ```
    lines.push(format!("cd {CRATE_DIR}/package/git-policy/cli"));
    // What: The line putting cargo's bin folder on PATH.
    // Why: The recipe installed the Rust toolchain under `/root/.cargo/bin`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push('export PATH=/root/.cargo/bin:$PATH');
    // ```
    lines.push(String::from("export PATH=/root/.cargo/bin:$PATH"));
    // What: The disk and memory reports.
    // Why: The build log shows the guest's room before the swap and build.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push('df --human-readable / /mnt/shared', 'free');
    // ```
    lines.push(String::from("df --human-readable / /mnt/shared"));
    lines.push(String::from("free"));
    // What: `format!` builds the conditional swap-file setup line.
    // Why: One rustc at this crate's size needs swap beside the guest's memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`if ! swapon --show | grep --quiet /swapfile; then fallocate --length ${SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi`);
    // ```
    lines.push(format!(
        "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
    ));
    // What: The second memory report and the narrowed cargo build line with its status capture.
    // Why: The status survives the redirection and the build log stays in the guest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push('free');
    // lines.push('if cargo build --release --test native_binary --locked --features test-only-switches --jobs 1 > /root/lock-build.log 2>&1; then status=0; else status=$?; fi');
    // ```
    lines.push(String::from("free"));
    lines.push(String::from(
        "if cargo build --release --test native_binary --locked --features test-only-switches --jobs 1 > /root/lock-build.log 2>&1; then status=0; else status=$?; fi",
    ));
    // What: The three lines printing the build log excerpt and ending with its status.
    // Why: A killed or refused build prints errors before the script exits with that status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push('grep --extended-regexp "^(error|warning)" --after-context=6 /root/lock-build.log | tail --lines=80 || true');
    // lines.push('tail --lines=5 /root/lock-build.log');
    // lines.push('exit $status');
    // ```
    lines.push(String::from(
        "grep --extended-regexp \"^(error|warning)\" --after-context=6 /root/lock-build.log | tail --lines=80 || true",
    ));
    lines.push(String::from("tail --lines=5 /root/lock-build.log"));
    lines.push(String::from("exit $status"));
    // What: `.join("\n")` returns the one script text.
    // Why: The guest receives it as one quoted shell word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.join('\n');
    // ```
    return lines.join("\n");
}

/// What:
///  The shell script that runs the lock arm,
///  requires every expected marker and the absence of a `SKIP` line,
///  and copies the arm log into the shared folder.
///  `hostname: &str` borrows the guest hostname for this formatting pass
///  (sibling owned `String` would force a copy),
///  and the result owns the
///  joined script lines.
/// Why:
///  An arm that returned without running prints `SKIP` and exits zero,
///  so the script and the host both reject a log missing its claims.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arm = ['set -eu', `cd ${CRATE_DIR}/package/git-policy/cli`, ...].join('\n');
/// ```
pub fn arm_script(hostname: &str) -> String {
    // What: `Vec::new()` starts the ordered arm script lines.
    // Why: The arm runs inside the guest and copies its log to the shared folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    // What: The strict shell line and the wrapper package folder.
    // Why: `cargo nextest` must run from the crate that holds the test target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push('set -eu', `cd ${CRATE_DIR}/package/git-policy/cli`);
    // ```
    lines.push(String::from("set -eu"));
    lines.push(format!("cd {CRATE_DIR}/package/git-policy/cli"));
    // What: The cargo PATH line and the four arm environment exports.
    // Why: The arm reads the guest hostname,
    // pool,
    // OpenZFS folder and checkout from these variables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push('export PATH=/root/.cargo/bin:$PATH');
    // lines.push(`export ${GUEST_VARIABLE}=${hostname}`);
    // lines.push(`export CLI_GIT_ZFS_SWEEP_POOL=${POOL}`);
    // lines.push('export CLI_GIT_ZFS_SWEEP_SBIN=/opt/openzfs-2.4.4/sbin');
    // lines.push(`export CLI_GIT_ZFS_SWEEP_CHECKOUT=${CHECKOUT}`);
    // ```
    lines.push(String::from("export PATH=/root/.cargo/bin:$PATH"));
    lines.push(format!("export {GUEST_VARIABLE}={hostname}"));
    lines.push(format!("export CLI_GIT_ZFS_SWEEP_POOL={POOL}"));
    lines.push(String::from(
        "export CLI_GIT_ZFS_SWEEP_SBIN=/opt/openzfs-2.4.4/sbin",
    ));
    lines.push(format!("export CLI_GIT_ZFS_SWEEP_CHECKOUT={CHECKOUT}"));
    // What: The nextest command line capturing its log and status.
    // Why: The arm runs with all output captured under `/root/lock-arm.log`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level all --filterset "test(zfs_managed_lock_guest)" > /root/${ARM_LOG} 2>&1; then status=0; else status=$?; fi`);
    // ```
    lines.push(format!(
        "if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level all --filterset \"test(zfs_managed_lock_guest)\" > /root/{ARM_LOG} 2>&1; then status=0; else status=$?; fi"
    ));
    // What: The lines showing the log tail and requiring the arm's status.
    // Why: A nonzero arm stops the script before any marker check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`tail --lines=60 /root/${ARM_LOG}`, 'test "$status" = 0');
    // ```
    lines.push(format!("tail --lines=60 /root/{ARM_LOG}"));
    lines.push(String::from("test \"$status\" = 0"));
    // What: The line refusing a `SKIP` line at the start of any arm log line.
    // Why: A test binary that skipped exits zero but says it did not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`if grep --quiet '^${SKIP_WORD}' /root/${ARM_LOG}; then echo '${RETURNED_WITHOUT_RUNNING_WORD}'; exit 1; fi`);
    // ```
    lines.push(format!(
        "if grep --quiet '^{SKIP_WORD}' /root/{ARM_LOG}; then echo '{RETURNED_WITHOUT_RUNNING_WORD}'; exit 1; fi"
    ));
    // What: One fixed-string grep line for every expected marker.
    // Why: The script prints a missing claim's marker check before copying the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const marker of EXPECTED_MARKERS) lines.push(`grep --quiet --fixed-strings ${shellQuote(marker)} /root/${ARM_LOG}`);
    // ```
    for marker in EXPECTED_MARKERS {
        // What: `shell_quote(marker)` quotes the marker as one shell word.
        // Why: A marker with a space or quote must reach grep intact.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const quoted = shellQuote(marker);
        // ```
        let quoted: String = shell_quote(marker);
        // What: `format!` builds one grep line with the quoted marker and log path.
        // Why: The guest script requires every claim in the log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`grep --quiet --fixed-strings ${quoted} /root/${ARM_LOG}`);
        // ```
        lines.push(format!(
            "grep --quiet --fixed-strings {quoted} /root/{ARM_LOG}"
        ));
    }
    // What: The final line copying the arm log back into the shared folder.
    // Why: The host pulls that file after the script ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`cp /root/${ARM_LOG} /mnt/shared/${ARM_LOG}`);
    // ```
    lines.push(format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG}"));
    // What: `.join("\n")` returns the one script text.
    // Why: The guest runs it as one quoted shell word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.join('\n');
    // ```
    return lines.join("\n");
}
